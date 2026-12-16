/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / PTY session
 * Purpose: Owns the PowerShell process, PTY, resizing, and worker lifetime.
 */

use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use super::backend::conpty::{UkuranTerminal, WaifujahatPTY, WaifujahatPtyLaunch, WaifujahatPtyProcess};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::IO::CancelSynchronousIo;
use windows_sys::Win32::System::Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE};
mod io;
const KAPASITAS_ANTREAN_PERISTIWA: usize = 64;

use super::{
    profil_shell::ProfilShell,
    sinyal_runtime::PengirimSinyalRuntime,
    proses_shell::{ProsesTerminal, cari_shell_turunan, potret_proses},
    ssh::{ClientSsh, ProfilSsh},
    tombol::TombolTerminal,
};

use io::{jalankan_pembaca_sesi, jalankan_penulis_sesi, pasang_sinyal};
use anyhow::{Context, Result, anyhow};

#[derive(Debug)]
pub enum PesanTerminal {
    Keluaran(Vec<u8>),
    Kesalahan(String),
    Berakhir,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusProsesTerminal {
    Berjalan,
    Berakhir { kode_keluar: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JenisSesiTerminal {
    Lokal(ProfilShell),
    Ssh(ProfilSsh),
}

impl JenisSesiTerminal {
    pub fn nama(&self) -> &str {
        match self {
            Self::Lokal(profil) => profil.nama(),
            Self::Ssh(profil) => &profil.nama,
        }
    }
}

pub struct WaifujahatPtyCommand {
    argv: Vec<OsString>,
    direktori: Option<PathBuf>,
    lingkungan: Vec<(OsString, OsString)>,
}

impl WaifujahatPtyCommand {
    pub fn new(program: impl AsRef<OsStr>) -> Self {
        Self { argv: vec![program.as_ref().to_owned()], direktori: None, lingkungan: Vec::new() }
    }
    pub fn arg(&mut self, nilai: impl AsRef<OsStr>) {
        self.argv.push(nilai.as_ref().to_owned());
    }
    pub fn args(&mut self, nilai: impl IntoIterator<Item = OsString>) {
        self.argv.extend(nilai);
    }
    pub fn cwd(&mut self, jalur: &Path) {
        self.direktori = Some(jalur.to_owned());
    }
    pub fn env(&mut self, nama: impl AsRef<OsStr>, nilai: impl AsRef<OsStr>) {
        self.lingkungan.push((nama.as_ref().to_owned(), nilai.as_ref().to_owned()));
    }
    pub fn get_argv(&self) -> &[OsString] {
        &self.argv
    }
    fn opsi(&self) -> WaifujahatPtyLaunch<'_> {
        WaifujahatPtyLaunch {
            program: Path::new(&self.argv[0]),
            argumen: &self.argv[1..],
            direktori: self.direktori.as_deref(),
            lingkungan: &self.lingkungan,
        }
    }
}

fn buat_event_penutupan() -> std::io::Result<OwnedHandle> {
    let handle = unsafe { CreateEventW(null(), 1, 0, null()) };
    if handle.is_null() {
        return Err(std::io::Error::last_os_error());
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

fn tunggu_proses_atau_penutupan(proses: &OwnedHandle, tutup: &OwnedHandle) -> std::io::Result<bool> {
    let handles = [tutup.as_raw_handle(), proses.as_raw_handle()];
    let hasil = unsafe { WaitForMultipleObjects(handles.len() as u32, handles.as_ptr(), 0, INFINITE) };
    if hasil == WAIT_OBJECT_0 {
        Ok(false)
    } else if hasil == WAIT_OBJECT_0 + 1 {
        Ok(true)
    } else {
        Err(std::io::Error::last_os_error())
    }
}

fn pantau_proses(
    proses: &OwnedHandle, tutup: &OwnedHandle, sinyal: &OnceLock<PengirimSinyalRuntime>,
) -> std::io::Result<()> {
    if tunggu_proses_atau_penutupan(proses, tutup)? && let Some(pengirim) = sinyal.get() {
        let hasil = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| pengirim.beri_sinyal()));
        if hasil.is_err() {
            eprintln!("Runtime signal process exit panic");
        }
    }
    Ok(())
}

struct SumberSesi {
    proses: Option<WaifujahatPtyProcess>,
    pty: Mutex<WaifujahatPTY>,
    penulis: Option<JoinHandle<()>>,
    berhenti: Arc<AtomicBool>,
}

impl SumberSesi {
    fn selesaikan(mut self) -> Result<()> {
        self.berhenti.store(true, Ordering::Release);
        let hasil_proses = self.proses.take().map_or(Ok(()), |proses| {
            let hasil_akar = proses.hentikan(125, 2000);
            let hasil_job = proses.hentikan_job_sesi(Duration::from_secs(2));
            hasil_akar.and(hasil_job)
        });
        let penulis = self.penulis.take();
        if let Some(pekerja) = &penulis {
            let batas = Instant::now() + Duration::from_secs(2);
            while !pekerja.is_finished() && Instant::now() < batas {
                unsafe {
                    CancelSynchronousIo(pekerja.as_raw_handle());
                }
                thread::sleep(Duration::from_millis(5));
            }
        }
        let pty = self.pty.into_inner().unwrap_or_else(|racun| racun.into_inner());
        let hasil_pty = pty.tutup();
        if let Some(pekerja) = penulis {
            pekerja.join().map_err(|_| anyhow!("Worker input panic"))?;
        }
        hasil_proses.context("Gagal menghentikan proses sesi")?;
        hasil_pty.context("Gagal menutup WaifujahatPTY")?;
        Ok(())
    }
}

pub struct WaifujahatSession {
    jenis: JenisSesiTerminal,
    direktori_awal: Option<PathBuf>,
    sumber: Option<SumberSesi>,
    id_proses: u32,
    kode_keluar: Option<u32>,
    pengirim_masukan: Option<Sender<Vec<u8>>>,
    penerima_peristiwa: Option<Receiver<PesanTerminal>>,
    sinyal_peristiwa: Arc<OnceLock<PengirimSinyalRuntime>>,
    pengirim_penutupan: Option<Sender<SumberSesi>>,
    event_penutupan: OwnedHandle,
    pekerja_penutupan: Option<JoinHandle<Result<()>>>,
}

pub type SesiTerminal = WaifujahatSession;

impl WaifujahatSession {
    pub fn baru() -> Result<Self> {
        let profil = ProfilShell::default_tersedia().ok_or_else(|| anyhow!("Tidak ada shell yang tersedia"))?;
        Self::baru_dengan_profil(profil)
    }
    pub fn baru_dengan_profil(profil: ProfilShell) -> Result<Self> {
        Self::baru_dengan_direktori(profil, None)
    }
    pub fn baru_dengan_direktori(profil: ProfilShell, direktori: Option<&Path>) -> Result<Self> {
        Self::baru_lokal(profil, direktori, false)
    }
    pub fn baru_dengan_warisan_kursor(profil: ProfilShell) -> Result<Self> {
        Self::baru_lokal(profil, None, true)
    }
    fn baru_lokal(profil: ProfilShell, direktori: Option<&Path>, warisi_kursor: bool) -> Result<Self> {
        let program = profil.lokasi_program().ok_or_else(|| anyhow!("Shell {} tidak tersedia", profil.nama()))?;
        let mut perintah = WaifujahatPtyCommand::new(program);
        let direktori_awal = direktori.filter(|jalur| Self::direktori_awal_valid(jalur)).map(Path::to_path_buf);
        if let Some(jalur) = direktori_awal.as_deref() {
            perintah.cwd(jalur);
            if profil == ProfilShell::GitBash {
                perintah.env("CHERE_INVOKING", "1");
            }
        }
        match profil {
            ProfilShell::WindowsPowerShell | ProfilShell::PowerShell7 => {
                perintah.arg("-NoLogo");
                perintah.arg("-NoProfile");
                perintah.arg("-NoExit");
                perintah.arg("-Command");
                perintah.arg(include_str!("integrasi_powershell.ps1"));
            }
            ProfilShell::Cmd => {
                perintah.arg("/D");
            }
            ProfilShell::GitBash => {
                perintah.arg("--login");
                perintah.arg("-i");
            }
        }
        Self::jalankan_dengan_opsi(JenisSesiTerminal::Lokal(profil), perintah, direktori_awal, warisi_kursor)
    }
    pub fn baru_dengan_ssh(profil: &ProfilSsh) -> Result<Self> {
        Self::baru_dengan_opsi_ssh(profil, None)
    }
    pub fn baru_dengan_ssh_dan_known_hosts(profil: &ProfilSsh, known_hosts: &Path) -> Result<Self> {
        Self::baru_dengan_opsi_ssh(profil, Some(known_hosts))
    }
    fn baru_dengan_opsi_ssh(profil: &ProfilSsh, known_hosts: Option<&Path>) -> Result<Self> {
        profil.validasi()?;
        let client = ClientSsh::deteksi().context("OpenSSH Client tidak tersedia")?;
        let perintah = match known_hosts {
            Some(jalur) => client.perintah_dengan_known_hosts(profil, jalur)?,
            None => client.perintah(profil)?,
        };
        Self::jalankan(JenisSesiTerminal::Ssh(profil.clone()), perintah, None)
    }
    fn jalankan(
        jenis: JenisSesiTerminal,
        perintah: WaifujahatPtyCommand,
        direktori_awal: Option<PathBuf>,
    ) -> Result<Self> {
        Self::jalankan_dengan_opsi(jenis, perintah, direktori_awal, false)
    }
    fn jalankan_dengan_opsi(
        jenis: JenisSesiTerminal,
        perintah: WaifujahatPtyCommand,
        direktori_awal: Option<PathBuf>,
        warisi_kursor: bool,
    ) -> Result<Self> {
        let event_penutupan = buat_event_penutupan().context("Gagal membuat event penutupan sesi")?;
        let event_pekerja = event_penutupan.try_clone()?;
        let (pengirim_proses, penerima_proses) = mpsc::channel::<OwnedHandle>();
        let (pengirim_penutupan, penerima_penutupan) = mpsc::channel::<SumberSesi>();
        let sinyal_peristiwa = Arc::new(OnceLock::<PengirimSinyalRuntime>::new());
        let sinyal_proses = Arc::clone(&sinyal_peristiwa);
        let pekerja_penutupan = thread::Builder::new().name("waifujahat-pty-close".into()).spawn(move || {
            if let Ok(proses) = penerima_proses.recv()
                && let Err(kesalahan) = pantau_proses(&proses, &event_pekerja, &sinyal_proses)
            {
                eprintln!("Gagal menunggu proses sesi: {kesalahan}");
            }
            match penerima_penutupan.recv() {
                Ok(sumber) => sumber.selesaikan(),
                Err(_) => Ok(()),
            }
        })?;
        let (pengirim_masukan, penerima_masukan) = mpsc::channel();
        let (pengirim_peristiwa, penerima_peristiwa) = mpsc::sync_channel(KAPASITAS_ANTREAN_PERISTIWA);
        let pengirim_pembaca = pengirim_peristiwa.clone();
        let sinyal_pembaca = Arc::clone(&sinyal_peristiwa);
        let pty = WaifujahatPTY::buat_untuk_sesi_dengan_opsi(
            UkuranTerminal::baru(80, 24)?,
            move |pembaca| {
                Ok(jalankan_pembaca_sesi(Box::new(pembaca), pengirim_pembaca, true, &sinyal_pembaca))
            },
            warisi_kursor,
        )
        .context("Gagal membuat WaifujahatPTY")?;
        let berhenti = Arc::new(AtomicBool::new(false));
        let mut sumber = SumberSesi { proses: None, pty: Mutex::new(pty), penulis: None, berhenti };
        let hasil = (|| -> Result<u32> {
            let pty = sumber.pty.get_mut().map_err(|_| anyhow!("PTY poisoned"))?;
            let penulis = pty.ambil_pipe_masukan()?;
            let berhenti = Arc::clone(&sumber.berhenti);
            let sinyal_penulis = Arc::clone(&sinyal_peristiwa);
            sumber.penulis = Some(thread::Builder::new().name("waifujahat-pty-writer".into()).spawn(move || {
                jalankan_penulis_sesi(
                    Box::new(penulis), penerima_masukan, pengirim_peristiwa, &berhenti, &sinyal_penulis,
                )
            })?);
            let proses = pty
                .mulai_program_sesi(perintah.opsi())
                .with_context(|| format!("Gagal menjalankan {}", jenis.nama()))?;
            let id = proses.id_proses();
            let handle = proses.as_handle().try_clone_to_owned();
            sumber.proses = Some(proses);
            pengirim_proses.send(handle?).map_err(|_| anyhow!("Worker penutupan terputus"))?;
            Ok(id)
        })();
        let id_proses = match hasil {
            Ok(id) => id,
            Err(kesalahan) => {
                sumber.berhenti.store(true, Ordering::Release);
                drop(pengirim_masukan);
                drop(penerima_peristiwa);
                let _ = pengirim_penutupan.send(sumber);
                return Err(kesalahan);
            }
        };
        Ok(Self {
            jenis,
            direktori_awal,
            sumber: Some(sumber),
            id_proses,
            kode_keluar: None,
            pengirim_masukan: Some(pengirim_masukan),
            penerima_peristiwa: Some(penerima_peristiwa),
            sinyal_peristiwa,
            pengirim_penutupan: Some(pengirim_penutupan),
            event_penutupan,
            pekerja_penutupan: Some(pekerja_penutupan),
        })
    }
    fn direktori_awal_valid(direktori: &Path) -> bool {
        if !direktori.is_absolute() {
            return false;
        }
        #[cfg(windows)]
        {
            use std::path::{Component, Prefix};
            let drive_valid = matches!(
                direktori.components().next(),
                Some(Component::Prefix(awalan))
                    if matches!(awalan.kind(), Prefix::Disk(_))
            );
            if !drive_valid {
                return false;
            }
        }
        direktori.is_dir()
    }
    pub fn direktori_awal(&self) -> Option<&Path> {
        self.direktori_awal.as_deref()
    }
    pub fn jenis(&self) -> &JenisSesiTerminal {
        &self.jenis
    }
    pub fn profil(&self) -> Option<ProfilShell> {
        match &self.jenis {
            JenisSesiTerminal::Lokal(profil) => Some(*profil),
            JenisSesiTerminal::Ssh(_) => None,
        }
    }
    pub fn profil_ssh(&self) -> Option<&ProfilSsh> {
        match &self.jenis {
            JenisSesiTerminal::Lokal(_) => None,
            JenisSesiTerminal::Ssh(profil) => Some(profil),
        }
    }
    pub fn id_proses(&self) -> Option<u32> {
        Some(self.id_proses)
    }
    pub fn status_proses(&mut self) -> Result<StatusProsesTerminal> {
        if let Some(kode_keluar) = self.kode_keluar {
            return Ok(StatusProsesTerminal::Berakhir { kode_keluar });
        }
        let proses = self
            .sumber
            .as_ref()
            .and_then(|sumber| sumber.proses.as_ref())
            .ok_or_else(|| anyhow!("Proses sesi tidak tersedia"))?;
        match proses.tunggu(0) {
            Ok(kode_keluar) => {
                self.kode_keluar = Some(kode_keluar);
                Ok(StatusProsesTerminal::Berakhir { kode_keluar })
            }
            Err(kesalahan) if kesalahan.kind() == ErrorKind::TimedOut => Ok(StatusProsesTerminal::Berjalan),
            Err(kesalahan) => Err(kesalahan).context("Gagal memeriksa status proses terminal"),
        }
    }
    pub fn ada_proses_turunan(&self) -> Result<bool> {
        if self.sumber.is_none() {
            return Ok(false);
        }
        Ok(potret_proses()?.iter().any(|proses| proses.id_induk == self.id_proses))
    }
    pub fn mulai_penutupan(&mut self) -> Result<()> {
        if let Some(sumber) = self.sumber.take() {
            sumber.berhenti.store(true, Ordering::Release);
            drop(self.pengirim_masukan.take());
            let pengirim = self.pengirim_penutupan.take().ok_or_else(|| anyhow!("Worker penutupan tidak tersedia"))?;
            if unsafe { SetEvent(self.event_penutupan.as_raw_handle()) } == 0 {
                let kesalahan = std::io::Error::last_os_error();
                drop(self.penerima_peristiwa.take());
                sumber.selesaikan().context("Cleanup setelah kegagalan event penutupan")?;
                return Err(kesalahan).context("Gagal memberi sinyal penutupan sesi");
            }
            if let Err(kesalahan) = pengirim.send(sumber) {
                drop(self.penerima_peristiwa.take());
                kesalahan.0.selesaikan().context("Cleanup setelah worker penutupan terputus")?;
                return Err(anyhow!("Worker penutupan terputus"));
            }
        }
        Ok(())
    }
    pub fn tutup_pty_setelah_proses_berakhir(&mut self) -> Result<()> {
        if self.kode_keluar.is_none() {
            return Err(anyhow!("Proses terminal masih berjalan"));
        }
        self.mulai_penutupan()?;
        self.penutupan_selesai()?;
        Ok(())
    }
    pub fn penutupan_selesai(&mut self) -> Result<bool> {
        if self.sumber.is_some() {
            return Ok(false);
        }
        if self.pekerja_penutupan.as_ref().is_some_and(|pekerja| pekerja.is_finished()) {
            self.pekerja_penutupan.take().unwrap().join().map_err(|_| anyhow!("Worker penutupan panic"))??;
        }
        Ok(self.pekerja_penutupan.is_none())
    }
    pub fn deteksi_shell_turunan(&self) -> Result<Vec<ProsesTerminal>> {
        if self.profil().is_none() {
            return Ok(Vec::new());
        }
        let Some(akar) = self.id_proses() else {
            return Ok(Vec::new());
        };
        let daftar = potret_proses()?;
        Ok(cari_shell_turunan(akar, &daftar))
    }
    pub fn kirim(&self, masukan: &str) -> Result<()> {
        self.kirim_bytes(masukan.as_bytes())
    }
    pub fn kirim_bytes(&self, masukan: &[u8]) -> Result<()> {
        if self.kode_keluar.is_some() {
            return Err(anyhow!("Proses terminal telah berakhir"));
        }
        self.pengirim_masukan
            .as_ref()
            .ok_or_else(|| anyhow!("Input sesi ditutup"))?
            .send(masukan.to_vec())
            .map_err(|_| anyhow!("Koneksi input terminal terputus"))
    }
    pub fn kirim_tombol(&self, tombol: TombolTerminal<'_>) -> Result<()> {
        if let Some(bytes) = tombol.ke_bytes() {
            self.kirim_bytes(&bytes)?;
        }
        Ok(())
    }
    pub fn ubah_ukuran(&self, kolom: u16, baris: u16) -> Result<()> {
        let Some(sumber) = &self.sumber else {
            return Ok(());
        };
        let ukuran = UkuranTerminal::baru(kolom.max(1), baris.max(1))?;
        sumber
            .pty
            .lock()
            .map_err(|_| anyhow!("PTY poisoned"))?
            .ubah_ukuran(ukuran)
            .context("Gagal mengubah ukuran WaifujahatPTY")?;
        Ok(())
    }
    pub fn pasang_sinyal_runtime(&self, pengirim: PengirimSinyalRuntime) -> bool {
        pasang_sinyal(&self.sinyal_peristiwa, pengirim)
    }
    pub fn try_ambil(&self) -> Option<PesanTerminal> {
        self.penerima_peristiwa.as_ref()?.try_recv().ok()
    }
}

impl Drop for WaifujahatSession {
    fn drop(&mut self) {
        drop(self.penerima_peristiwa.take());
        let _ = self.mulai_penutupan();
    }
}
