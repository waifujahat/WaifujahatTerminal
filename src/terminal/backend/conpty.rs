/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : WaifujahatPTY / Native Windows Backend
 * Purpose: Owns native pseudoconsole, child process and bounded output capture
 */

use super::peristiwa::{AntreanHidup, AntreanPeristiwa, JenisPeristiwa, Peristiwa};
use std::ffi::OsString;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsHandle, AsRawHandle};
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{ERROR_NOT_FOUND, ERROR_OPERATION_ABORTED, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows_sys::Win32::System::IO::CancelSynchronousIo;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectBasicAccountingInformation,
    JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
};

use windows_sys::Win32::System::Console::{
    COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, PSEUDOCONSOLE_INHERIT_CURSOR, ResizePseudoConsole,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UkuranTerminal {
    kolom: i16,
    baris: i16,
}

impl UkuranTerminal {
    pub fn baru(kolom: u16, baris: u16) -> io::Result<Self> {
        if !(1..=512).contains(&kolom) || !(1..=256).contains(&baris) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Ukuran terminal di luar batas eksperimen"));
        }
        Ok(Self { kolom: kolom as i16, baris: baris as i16 })
    }
    fn koordinat(self) -> COORD {
        COORD { X: self.kolom, Y: self.baris }
    }
}

const BATAS_REKAMAN: usize = 1024 * 1024;
const BACA_NORMAL: u8 = 0;
const BACA_BATAL_DIMINTA: u8 = 1;
const BACA_BATAL_DITERIMA: u8 = 2;
const BACA_BATAL_GAGAL: u8 = 3;

struct PembacaDapatDibatalkan<R> {
    dalam: R,
    status: Arc<AtomicU8>,
}

impl<R: Read> Read for PembacaDapatDibatalkan<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            match self.dalam.read(buffer) {
                Err(e) if e.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32) => {
                    if self
                        .status
                        .compare_exchange(BACA_BATAL_DIMINTA, BACA_BATAL_DITERIMA, Ordering::AcqRel, Ordering::Acquire)
                        .is_ok()
                    {
                        continue;
                    }
                    return Err(e);
                }
                hasil => return hasil,
            }
        }
    }
}

#[derive(Default)]
struct RekamanKeluaran {
    byte: Vec<u8>,
    terpotong: bool,
}

struct RekamanPeristiwa {
    antrean: AntreanPeristiwa,
    gagal: bool,
}

#[derive(Clone)]
enum Pencatat {
    Rekam(Arc<Mutex<RekamanPeristiwa>>),
    Hidup(Arc<AntreanHidup>),
}

fn catat(pencatat: Option<&Pencatat>, jenis: JenisPeristiwa) -> io::Result<()> {
    if let Some(Pencatat::Rekam(pencatat)) = pencatat {
        let mut rekaman = pencatat.lock().map_err(|_| io::Error::other("Antrean peristiwa poisoned"))?;
        if rekaman.gagal {
            return Err(io::Error::other("Perekaman peristiwa sudah gagal"));
        }
        if let Err(ditolak) = rekaman.antrean.masukkan(jenis) {
            rekaman.gagal = true;
            return Err(io::Error::other(format!("Peristiwa ditolak: {:?}", ditolak.alasan)));
        }
    } else if let Some(Pencatat::Hidup(antrean)) = pencatat
        && let Err((status, _payload)) = antrean.kirim(jenis, Duration::from_secs(2))
    {
        let _ = antrean.batal();
        return Err(io::Error::other(format!("Antrean hidup gagal: {status:?}")));
    }
    Ok(())
}

fn baca_keluaran(
    mut pembaca: impl Read,
    rekaman: Arc<Mutex<RekamanKeluaran>>,
    pencatat: Option<&Pencatat>,
) -> io::Result<u64> {
    let mut buffer = [0_u8; 4096];
    let mut jumlah = 0_u64;
    loop {
        let n = match pembaca.read(&mut buffer) {
            Ok(0) => {
                catat(pencatat, JenisPeristiwa::AkhirKeluaran)?;
                return Ok(jumlah);
            }
            Ok(n) => n,
            Err(e) if e.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32) => return Err(e),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        jumlah = jumlah.checked_add(n as u64).ok_or_else(|| io::Error::other("Jumlah byte habis"))?;
        if pencatat.is_some() {
            let _ = catat(pencatat, JenisPeristiwa::Keluaran(buffer[..n].to_vec()));
        }
        let mut data = rekaman.lock().map_err(|_| io::Error::other("Rekaman poisoned"))?;
        let simpan = n.min(BATAS_REKAMAN - data.byte.len());
        data.byte.extend_from_slice(&buffer[..simpan]);
        data.terpotong |= simpan != n;
    }
}

struct AtributProses {
    memori: Vec<usize>,
}

impl AtributProses {
    fn baru(handle: HPCON) -> io::Result<Self> {
        let mut ukuran = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut ukuran) };
        if ukuran == 0 || ukuran > 1024 * 1024 {
            return Err(io::Error::other("Ukuran atribut proses tidak valid"));
        }
        let mut memori = vec![0_usize; ukuran.div_ceil(size_of::<usize>())];
        let alamat = memori.as_mut_ptr().cast();
        if unsafe { InitializeProcThreadAttributeList(alamat, 1, 0, &mut ukuran) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut atribut = Self { memori };
        if unsafe {
            UpdateProcThreadAttribute(
                atribut.alamat(),
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                handle as *const _,
                size_of::<HPCON>(),
                null_mut(),
                null(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(atribut)
    }
    fn alamat(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.memori.as_mut_ptr().cast()
    }
}

impl Drop for AtributProses {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.alamat()) };
    }
}

fn buat_job_sesi() -> io::Result<OwnedHandle> {
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = unsafe { OwnedHandle::from_raw_handle(job) };
    let mut batas = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    batas.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    if unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&batas as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(job)
}

pub struct WaifujahatPtyProcess {
    handle: OwnedHandle,
    _job: Option<OwnedHandle>,
    id_proses: u32,
    pencatat: Option<Pencatat>,
    keluar_dicatat: Mutex<bool>,
}

impl AsHandle for WaifujahatPtyProcess {
    fn as_handle(&self) -> std::os::windows::io::BorrowedHandle<'_> { self.handle.as_handle() }
}

impl WaifujahatPtyProcess {
    pub fn id_proses(&self) -> u32 { self.id_proses }
    pub fn jumlah_proses_job_sesi(&self) -> io::Result<u32> {
        let job = self._job.as_ref().ok_or_else(|| io::Error::other("Job sesi tidak tersedia"))?;
        let mut informasi = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        if unsafe {
            QueryInformationJobObject(
                job.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                (&mut informasi as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                null_mut(),
            )
        } == 0
        {
            return Err(io::Error::last_os_error());
        }
        Ok(informasi.ActiveProcesses)
    }
    pub fn hentikan_job_sesi(&self, batas: Duration) -> io::Result<()> {
        let job = self._job.as_ref().ok_or_else(|| io::Error::other("Job sesi tidak tersedia"))?;
        if self.jumlah_proses_job_sesi()? != 0 && unsafe { TerminateJobObject(job.as_raw_handle(), 125) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mulai = Instant::now();
        while self.jumlah_proses_job_sesi()? != 0 {
            if mulai.elapsed() >= batas {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Job sesi belum kosong"));
            }
            thread::sleep(Duration::from_millis(5));
        }
        Ok(())
    }
    pub fn hentikan(&self, kode: u32, batas_ms: u32) -> io::Result<u32> {
        if batas_ms == u32::MAX {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Batas terminasi harus terbatas"));
        }
        match self.tunggu(0) {
            Ok(kode_aktual) => return Ok(kode_aktual),
            Err(kesalahan) if kesalahan.kind() == io::ErrorKind::TimedOut => {}
            Err(kesalahan) => return Err(kesalahan),
        }
        let handle = self.handle.as_raw_handle();
        if unsafe { TerminateProcess(handle, kode) } == 0 {
            let kesalahan = io::Error::last_os_error();
            if unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0 {
                return self.tunggu(0);
            }
            return Err(kesalahan);
        }
        self.tunggu(batas_ms)
    }
    pub fn tunggu(&self, batas_ms: u32) -> io::Result<u32> {
        match unsafe { WaitForSingleObject(self.handle.as_raw_handle(), batas_ms) } {
            WAIT_OBJECT_0 => {
                let mut kode = 0;
                if unsafe { GetExitCodeProcess(self.handle.as_raw_handle(), &mut kode) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                let mut dicatat = self.keluar_dicatat.lock().map_err(|_| io::Error::other("Status child poisoned"))?;
                if !*dicatat {
                    catat(self.pencatat.as_ref(), JenisPeristiwa::ProsesKeluar(kode))?;
                    *dicatat = true;
                }
                Ok(kode)
            }
            WAIT_TIMEOUT => Err(io::Error::new(io::ErrorKind::TimedOut, "Proses anak timeout")),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

impl Drop for WaifujahatPtyProcess {
    fn drop(&mut self) {
        let handle = self.handle.as_raw_handle();
        if unsafe { WaitForSingleObject(handle, 0) } == WAIT_TIMEOUT {
            unsafe {
                TerminateProcess(handle, 125);
                WaitForSingleObject(handle, 2000);
            }
        }
    }
}

fn kirim_ke_pipe(masukan: &mut PipeWriter, pencatat: Option<&Pencatat>, byte: &[u8]) -> io::Result<()> {
    let mut sisa = byte;
    while !sisa.is_empty() {
        let jumlah = match masukan.write(sisa) {
            Ok(0) => {
                return Err(io::Error::new(io::ErrorKind::WriteZero, "Input tidak terkirim"));
            }
            Ok(jumlah) => jumlah,
            Err(e) if e.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32) => return Err(e),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        catat(pencatat, JenisPeristiwa::MasukanTerkirim { jumlah })?;
        sisa = &sisa[jumlah..];
    }
    Ok(())
}

struct PermintaanMasukan {
    byte: Vec<u8>,
    hasil: SyncSender<io::Result<usize>>,
}

pub struct WaifujahatPtyWriter {
    pengirim: Option<SyncSender<PermintaanMasukan>>,
    pekerja: JoinHandle<io::Result<()>>,
    batal_diminta: bool,
}

impl WaifujahatPtyWriter {
    fn mulai(mut masukan: PipeWriter, pencatat: Option<Pencatat>) -> io::Result<Self> {
        let (pengirim, penerima) = mpsc::sync_channel::<PermintaanMasukan>(4);
        let pekerja = thread::Builder::new().name("waifujahat-conpty-probe-writer".into()).spawn(move || {
            while let Ok(permintaan) = penerima.recv() {
                match kirim_ke_pipe(&mut masukan, pencatat.as_ref(), &permintaan.byte) {
                    Ok(()) => {
                        let _ = permintaan.hasil.send(Ok(permintaan.byte.len()));
                    }
                    Err(kesalahan) => {
                        let akhir = kesalahan
                            .raw_os_error()
                            .map(io::Error::from_raw_os_error)
                            .unwrap_or_else(|| io::Error::other(kesalahan.to_string()));
                        let _ = permintaan.hasil.send(Err(kesalahan));
                        return Err(akhir);
                    }
                }
            }
            Ok(())
        })?;
        Ok(Self { pengirim: Some(pengirim), pekerja, batal_diminta: false })
    }
    pub fn dari_pipe_uji(masukan: PipeWriter) -> io::Result<Self> {
        Self::mulai(masukan, None)
    }
    pub fn minta_batal_tulis_sekali(&mut self) -> io::Result<()> {
        if self.batal_diminta {
            return Err(io::Error::other("Cancellation writer hanya sekali"));
        }
        self.batal_diminta = true;
        let mulai = Instant::now();
        loop {
            if self.pekerja.is_finished() {
                return Err(io::Error::other("Writer sudah berhenti"));
            }
            if unsafe { CancelSynchronousIo(self.pekerja.as_raw_handle()) } != 0 {
                return Ok(());
            }
            let kesalahan = io::Error::last_os_error();
            if kesalahan.raw_os_error() != Some(ERROR_NOT_FOUND as i32) {
                return Err(kesalahan);
            }
            if mulai.elapsed() >= Duration::from_secs(2) {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Tidak ada write pending"));
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
    pub fn tunggu_berhenti(&self, batas_ms: u32) -> io::Result<()> {
        if batas_ms == u32::MAX {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Timeout tak terbatas"));
        }
        match unsafe { WaitForSingleObject(self.pekerja.as_raw_handle(), batas_ms) } {
            WAIT_OBJECT_0 => Ok(()),
            WAIT_TIMEOUT => Err(io::Error::new(io::ErrorKind::TimedOut, "Writer belum berhenti")),
            _ => Err(io::Error::last_os_error()),
        }
    }
    pub fn ajukan(&self, byte: &[u8]) -> io::Result<Receiver<io::Result<usize>>> {
        if self.batal_diminta {
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Writer tidak menerima input setelah permintaan cancellation",
            ));
        }
        if byte.is_empty() || byte.len() > 4096 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Payload writer harus 1..=4096 byte"));
        }
        let (hasil, penerima) = mpsc::sync_channel(1);
        let permintaan = PermintaanMasukan { byte: byte.to_vec(), hasil };
        let pengirim = self
            .pengirim
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "Antrean writer ditutup"))?;
        match pengirim.try_send(permintaan) {
            Ok(()) => Ok(penerima),
            Err(TrySendError::Full(_)) => Err(io::Error::new(io::ErrorKind::WouldBlock, "Antrean writer penuh")),
            Err(TrySendError::Disconnected(_)) => {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "Worker writer berhenti"))
            }
        }
    }
    pub fn tutup_antrean(&mut self) {
        drop(self.pengirim.take());
    }
    pub fn selesai(self) -> io::Result<()> {
        drop(self.pengirim);
        self.pekerja.join().map_err(|_| io::Error::other("Worker writer panic"))?
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerintahKontrol {
    StatusUkuran,
    Resize(UkuranTerminal),
    Tunggu(u32),
    Hentikan { kode: u32, batas_ms: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HasilKontrol {
    Ukuran(UkuranTerminal, u64),
    Resize(bool, u64),
    Keluar(u32),
}

struct PermintaanKontrol {
    perintah: PerintahKontrol,
    hasil: SyncSender<io::Result<HasilKontrol>>,
}

pub type RekamanKontrol = (Vec<u8>, Vec<Peristiwa>);

pub struct WaifujahatPtyControl {
    pengirim: Option<SyncSender<PermintaanKontrol>>,
    pekerja: Option<JoinHandle<io::Result<RekamanKontrol>>>,
}

impl WaifujahatPtyControl {
    pub fn mulai(ukuran: UkuranTerminal, sesi: u64, program: std::path::PathBuf) -> io::Result<Self> {
        Self::mulai_internal(ukuran, sesi, program, None, false)
    }
    pub fn mulai_dengan_penulis(
        ukuran: UkuranTerminal,
        sesi: u64,
        program: std::path::PathBuf,
    ) -> io::Result<(Self, Receiver<WaifujahatPtyWriter>)> {
        let (pengirim, penerima) = mpsc::sync_channel(1);
        let kontrol = Self::mulai_internal(ukuran, sesi, program, Some(pengirim), false)?;
        Ok((kontrol, penerima))
    }
    pub fn mulai_hidup_dengan_penulis(
        ukuran: UkuranTerminal,
        sesi: u64,
        program: std::path::PathBuf,
    ) -> io::Result<(Self, Receiver<WaifujahatPtyWriter>)> {
        let (pengirim, penerima) = mpsc::sync_channel(1);
        let kontrol = Self::mulai_internal(ukuran, sesi, program, Some(pengirim), true)?;
        Ok((kontrol, penerima))
    }
    fn mulai_internal(
        ukuran: UkuranTerminal,
        sesi: u64,
        program: std::path::PathBuf,
        penyerahan: Option<SyncSender<WaifujahatPtyWriter>>,
        hidup: bool,
    ) -> io::Result<Self> {
        let (pengirim, penerima) = mpsc::sync_channel::<PermintaanKontrol>(4);
        let pekerja = thread::Builder::new().name("waifujahat-conpty-probe-control".into()).spawn(move || {
            let antrean =
                if hidup {
                    Some(Arc::new(AntreanHidup::baru(sesi, 1, 4096).ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidInput, "Konfigurasi antrean hidup invalid")
                    })?))
                } else {
                    None
                };
            let (konsumen, penerima_siap) = if let Some(antrean) = &antrean {
                let penerima = Arc::clone(antrean);
                let (siap, penerima_siap) = mpsc::sync_channel(1);
                let konsumen = thread::Builder::new().name("waifujahat-conpty-probe-live-consumer".into()).spawn(
                    move || -> io::Result<Vec<Peristiwa>> {
                        let hasil = (|| -> io::Result<_> {
                            let mut siap = Some(siap);
                            let mut daftar = Vec::new();
                            let mut byte = Vec::new();
                            while let Some(item) = penerima
                                .terima(Duration::from_secs(20))
                                .map_err(|e| io::Error::other(format!("Konsumen hidup: {e:?}")))?
                            {
                                if daftar.len() >= 4096 {
                                    return Err(io::Error::other("Batas event konsumen"));
                                }
                                if let JenisPeristiwa::Keluaran(data) = &item.jenis {
                                    if data.len() > BATAS_REKAMAN - byte.len() {
                                        return Err(io::Error::other("Batas byte konsumen"));
                                    }
                                    byte.extend_from_slice(data);
                                    if siap.is_some()
                                        && byte.windows(b"WAIFU_READY".len()).any(|b| b == b"WAIFU_READY")
                                        && let Some(siap) = siap.take()
                                    {
                                        siap.send(()).map_err(|_| io::Error::other("Penerima READY hilang"))?;
                                    }
                                }
                                daftar.push(item);
                                thread::sleep(Duration::from_millis(1));
                            }
                            Ok(daftar)
                        })();
                        if hasil.is_err() {
                            let _ = penerima.batal();
                        }
                        hasil
                    },
                )?;
                (Some(konsumen), Some(penerima_siap))
            } else {
                (None, None)
            };
            let hasil = (|| -> io::Result<RekamanKontrol> {
                let mut backend = if let Some(antrean) = &antrean {
                    WaifujahatPTY::buat_dengan_antrean_hidup(ukuran, Arc::clone(antrean))?
                } else {
                    WaifujahatPTY::buat_dengan_peristiwa(ukuran, sesi)?
                };
                let anak = backend.mulai_anak_sintetis(&program)?;
                backend.tunggu_penanda(b"WAIFU_READY", Duration::from_secs(5))?;
                if let Some(penerima_siap) = penerima_siap {
                    penerima_siap
                        .recv_timeout(Duration::from_secs(5))
                        .map_err(|e| io::Error::other(format!("Konsumen belum menerima READY: {e}")))?;
                }
                if let Some(penyerahan) = penyerahan {
                    let penulis = backend.mulai_penulis()?;
                    penyerahan.send(penulis).map_err(|_| io::Error::other("Penerima writer tidak tersedia"))?;
                }
                while let Ok(permintaan) = penerima.recv() {
                    let hasil = match permintaan.perintah {
                        PerintahKontrol::StatusUkuran => {
                            let (ukuran, generasi) = backend.keadaan_ukuran();
                            Ok(HasilKontrol::Ukuran(ukuran, generasi))
                        }
                        PerintahKontrol::Resize(ukuran) => backend
                            .ubah_ukuran(ukuran)
                            .map(|berubah| HasilKontrol::Resize(berubah, backend.keadaan_ukuran().1)),
                        PerintahKontrol::Tunggu(batas_ms) => anak.tunggu(batas_ms).map(HasilKontrol::Keluar),
                        PerintahKontrol::Hentikan { kode, batas_ms } => {
                            anak.hentikan(kode, batas_ms).map(HasilKontrol::Keluar)
                        }
                    };
                    let _ = permintaan.hasil.send(hasil);
                }
                anak.hentikan(125, 2000)?;
                drop(anak);
                if antrean.is_some() {
                    Ok((backend.tutup_dengan_rekaman()?, Vec::new()))
                } else {
                    backend.tutup_dengan_peristiwa()
                }
            })();
            if let Some(antrean) = antrean {
                let penutupan = if hasil.is_ok() {
                    antrean.tutup().map_err(|e| io::Error::other(format!("Tutup antrean: {e:?}")))
                } else {
                    let _ = antrean.batal();
                    Ok(())
                };
                if penutupan.is_err() {
                    let _ = antrean.batal();
                }
                let daftar = konsumen
                    .ok_or_else(|| io::Error::other("Konsumen tidak tersedia"))?
                    .join()
                    .map_err(|_| io::Error::other("Konsumen hidup panic"))?;
                let (raw, _) = hasil?;
                penutupan?;
                Ok((raw, daftar?))
            } else {
                hasil
            }
        })?;
        Ok(Self { pengirim: Some(pengirim), pekerja: Some(pekerja) })
    }
    pub fn ajukan(&self, perintah: PerintahKontrol) -> io::Result<Receiver<io::Result<HasilKontrol>>> {
        match perintah {
            PerintahKontrol::Tunggu(batas_ms) | PerintahKontrol::Hentikan { batas_ms, .. } if batas_ms > 5000 => {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Batas kontrol maksimum 5000 ms"));
            }
            _ => {}
        }
        let (hasil, penerima) = mpsc::sync_channel(1);
        let pengirim =
            self.pengirim.as_ref().ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "Kontrol ditutup"))?;
        match pengirim.try_send(PermintaanKontrol { perintah, hasil }) {
            Ok(()) => Ok(penerima),
            Err(TrySendError::Full(_)) => Err(io::Error::new(io::ErrorKind::WouldBlock, "Antrean kontrol penuh")),
            Err(TrySendError::Disconnected(_)) => {
                Err(io::Error::new(io::ErrorKind::BrokenPipe, "Worker kontrol berhenti"))
            }
        }
    }
    pub fn selesai(&mut self, batas_ms: u32) -> io::Result<RekamanKontrol> {
        if batas_ms == u32::MAX {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Timeout tak terbatas"));
        }
        drop(self.pengirim.take());
        let pekerja = self.pekerja.as_ref().ok_or_else(|| io::Error::other("Worker kontrol sudah di-join"))?;
        match unsafe { WaitForSingleObject(pekerja.as_raw_handle(), batas_ms) } {
            WAIT_OBJECT_0 => self
                .pekerja
                .take()
                .ok_or_else(|| io::Error::other("Worker kontrol tidak tersedia"))?
                .join()
                .map_err(|_| io::Error::other("Worker kontrol panic"))?,
            WAIT_TIMEOUT => Err(io::Error::new(io::ErrorKind::TimedOut, "Worker kontrol belum berhenti")),
            _ => Err(io::Error::last_os_error()),
        }
    }
}

fn tunggu_ffi<T>(pekerja: &JoinHandle<T>, batas: Duration) -> bool {
    let mulai = Instant::now();
    loop {
        if pekerja.is_finished() {
            return true;
        }
        let sisa = batas.saturating_sub(mulai.elapsed());
        if sisa.is_zero() {
            return false;
        }
        thread::sleep(sisa.min(Duration::from_millis(1)));
    }
}

pub struct WaifujahatPtyLaunch<'a> {
    pub program: &'a Path,
    pub argumen: &'a [OsString],
    pub direktori: Option<&'a Path>,
    pub lingkungan: &'a [(OsString, OsString)],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "GetEnvironmentStringsW"]
    fn ambil_lingkungan_windows() -> *mut u16;
    #[link_name = "FreeEnvironmentStringsW"]
    fn bebas_lingkungan_windows(blok: *mut u16) -> i32;
    #[link_name = "CompareStringOrdinal"]
    fn banding_ordinal_windows(
        kiri: *const u16,
        panjang_kiri: i32,
        kanan: *const u16,
        panjang_kanan: i32,
        abaikan_kapital: i32,
    ) -> i32;
}

struct LingkunganWindows(*mut u16);

impl Drop for LingkunganWindows {
    fn drop(&mut self) {
        unsafe {
            bebas_lingkungan_windows(self.0);
        }
    }
}

const BATAS_LINGKUNGAN_UTF16: usize = 1024 * 1024;

fn nama_lingkungan(entri: &[u16]) -> io::Result<&[u16]> {
    let awal = if entri.first() == Some(&61) { 1 } else { 0 };
    let posisi = entri
        .get(awal..)
        .and_then(|sisa| sisa.iter().position(|&unit| unit == 61))
        .map(|pos| awal + pos)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Entri environment invalid"))?;
    if posisi == awal {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Nama environment kosong"));
    }
    Ok(&entri[..posisi])
}

fn banding_lingkungan(kiri: &[u16], kanan: &[u16]) -> io::Result<std::cmp::Ordering> {
    let hasil =
        unsafe { banding_ordinal_windows(kiri.as_ptr(), kiri.len() as i32, kanan.as_ptr(), kanan.len() as i32, 1) };
    match hasil {
        1 => Ok(std::cmp::Ordering::Less),
        2 => Ok(std::cmp::Ordering::Equal),
        3 => Ok(std::cmp::Ordering::Greater),
        _ => Err(io::Error::last_os_error()),
    }
}

fn blok_lingkungan(tambahan: &[(OsString, OsString)]) -> io::Result<Option<Vec<u16>>> {
    if tambahan.is_empty() {
        return Ok(None);
    }
    if tambahan.len() > 64 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Terlalu banyak perubahan environment"));
    }
    let mut perubahan = Vec::<(Vec<u16>, Vec<u16>)>::new();
    let mut total_perubahan = 0usize;
    for (nama, nilai) in tambahan {
        let nama: Vec<u16> = nama.encode_wide().collect();
        let nilai: Vec<u16> = nilai.encode_wide().collect();
        if nama.is_empty()
            || nama.len() > 32767
            || nilai.len() > 32767
            || nama.contains(&0)
            || nama.contains(&61)
            || nilai.contains(&0)
        {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Environment proses invalid"));
        }
        total_perubahan = total_perubahan.saturating_add(nama.len()).saturating_add(nilai.len()).saturating_add(2);
        if total_perubahan > BATAS_LINGKUNGAN_UTF16 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Perubahan environment terlalu besar"));
        }
        for (lama, _) in &perubahan {
            if banding_lingkungan(lama, &nama)?.is_eq() {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Environment proses duplikat"));
            }
        }
        perubahan.push((nama, nilai));
    }
    let ptr = unsafe { ambil_lingkungan_windows() };
    if ptr.is_null() {
        return Err(io::Error::last_os_error());
    }
    let induk = LingkunganWindows(ptr);
    let mut entri = Vec::<Vec<u16>>::new();
    let mut posisi = 0;
    let mut awal = 0;
    loop {
        if posisi >= BATAS_LINGKUNGAN_UTF16 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Environment induk terlalu besar"));
        }
        let unit = unsafe { *induk.0.add(posisi) };
        if unit == 0 {
            if posisi == awal {
                break;
            }
            let nilai = unsafe { std::slice::from_raw_parts(induk.0.add(awal), posisi - awal) }.to_vec();
            nama_lingkungan(&nilai)?;
            entri.push(nilai);
            awal = posisi + 1;
        }
        posisi += 1;
    }
    drop(induk);
    for (nama, nilai) in perubahan {
        let mut hasil = Vec::with_capacity(entri.len() + 1);
        for lama in entri {
            if !banding_lingkungan(nama_lingkungan(&lama)?, &nama)?.is_eq() {
                hasil.push(lama);
            }
        }
        let mut baru = nama;
        baru.push(61);
        baru.extend(nilai);
        hasil.push(baru);
        entri = hasil;
    }
    let mut kesalahan = None;
    entri.sort_by(|kiri, kanan| {
        match nama_lingkungan(kiri).and_then(|k| nama_lingkungan(kanan).and_then(|n| banding_lingkungan(k, n))) {
            Ok(urutan) => urutan,
            Err(e) => {
                kesalahan = Some(e);
                kiri.cmp(kanan)
            }
        }
    });
    if let Some(e) = kesalahan {
        return Err(e);
    }
    let mut blok = Vec::new();
    for nilai in entri {
        if blok.len().saturating_add(nilai.len()).saturating_add(2) > BATAS_LINGKUNGAN_UTF16 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Environment proses terlalu besar"));
        }
        blok.extend(nilai);
        blok.push(0);
    }
    if blok.is_empty() {
        blok.push(0);
    }
    blok.push(0);
    Ok(Some(blok))
}

fn argumen_win32_terstruktur(argumen: &[OsString]) -> io::Result<Vec<u16>> {
    let mut hasil = Vec::new();
    for arg in argumen {
        let unit: Vec<u16> = arg.encode_wide().collect();
        if unit.contains(&0) || unit.len() > 32766 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Argumen proses invalid"));
        }
        if !hasil.is_empty() {
            hasil.push(32);
        }
        let kutip = unit.is_empty() || unit.iter().any(|&c| matches!(c, 9 | 32 | 34));
        if kutip {
            hasil.push(34);
            let mut garis = 0;
            for c in unit {
                if c == 92 {
                    garis += 1;
                    continue;
                }
                if c == 34 {
                    hasil.extend(std::iter::repeat_n(92, garis * 2 + 1));
                } else {
                    hasil.extend(std::iter::repeat_n(92, garis));
                }
                garis = 0;
                hasil.push(c);
            }
            hasil.extend(std::iter::repeat_n(92, garis * 2));
            hasil.push(34);
        } else {
            hasil.extend(unit);
        }
        if hasil.len() > 32766 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Argumen proses terlalu panjang"));
        }
    }
    Ok(hasil)
}

pub struct WaifujahatPTY {
    handle: Option<HPCON>,
    masukan: Option<PipeWriter>,
    pembaca: Option<JoinHandle<io::Result<u64>>>,
    status_batal_baca: Arc<AtomicU8>,
    pekerja_batal_baca: Option<JoinHandle<io::Result<()>>>,
    rekaman: Arc<Mutex<RekamanKeluaran>>,
    ukuran: UkuranTerminal,
    generasi: u64,
    pencatat: Option<Pencatat>,
    id_resize: u64,
}

fn periksa_hresult(operasi: &str, hasil: i32) -> io::Result<()> {
    if hasil < 0 {
        return Err(io::Error::other(format!("{operasi} gagal: HRESULT 0x{:08X}", hasil as u32)));
    }
    Ok(())
}

impl WaifujahatPTY {
    pub fn buat(ukuran: UkuranTerminal) -> io::Result<Self> {
        Self::buat_internal(ukuran, None)
    }
    pub fn buat_dengan_peristiwa(ukuran: UkuranTerminal, sesi: u64) -> io::Result<Self> {
        let antrean = AntreanPeristiwa::baru(sesi, 4096, 4 * 1024 * 1024)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Identitas sesi tidak valid"))?;
        let pencatat = Arc::new(Mutex::new(RekamanPeristiwa { antrean, gagal: false }));
        Self::buat_internal(ukuran, Some(Pencatat::Rekam(pencatat)))
    }
    pub fn buat_dengan_antrean_hidup(ukuran: UkuranTerminal, antrean: Arc<AntreanHidup>) -> io::Result<Self> {
        Self::buat_internal(ukuran, Some(Pencatat::Hidup(antrean)))
    }
    fn buat_internal(ukuran: UkuranTerminal, pencatat: Option<Pencatat>) -> io::Result<Self> {
        Self::buat_dengan_worker(ukuran, pencatat, None, false)
    }
    pub fn buat_untuk_sesi(
        ukuran: UkuranTerminal,
        pembaca: impl FnOnce(PipeReader) -> io::Result<u64> + Send + 'static,
    ) -> io::Result<Self> {
        Self::buat_untuk_sesi_dengan_opsi(ukuran, pembaca, false)
    }
    pub(crate) fn buat_untuk_sesi_dengan_opsi(
        ukuran: UkuranTerminal,
        pembaca: impl FnOnce(PipeReader) -> io::Result<u64> + Send + 'static,
        warisi_kursor: bool,
    ) -> io::Result<Self> {
        Self::buat_dengan_worker(ukuran, None, Some(Box::new(pembaca)), warisi_kursor)
    }
    fn buat_dengan_worker(
        ukuran: UkuranTerminal,
        pencatat: Option<Pencatat>,
        pekerja_sesi: Option<Box<dyn FnOnce(PipeReader) -> io::Result<u64> + Send>>,
        warisi_kursor: bool,
    ) -> io::Result<Self> {
        let (masukan_host, masukan) = io::pipe()?;
        let (keluaran, keluaran_host) = io::pipe()?;
        let rekaman = Arc::new(Mutex::new(RekamanKeluaran::default()));
        let rekaman_pembaca = Arc::clone(&rekaman);
        let pencatat_pembaca = pencatat.clone();
        let status_batal_baca = Arc::new(AtomicU8::new(BACA_NORMAL));
        let status_pembaca = Arc::clone(&status_batal_baca);
        let nama = if pekerja_sesi.is_some() { "waifujahat-pty-reader" } else { "waifujahat-conpty-probe-reader" };
        let pembaca = thread::Builder::new().name(nama.into()).spawn(move || {
            if let Some(pekerja) = pekerja_sesi {
                pekerja(keluaran)
            } else {
                let pembaca_native = PembacaDapatDibatalkan { dalam: keluaran, status: status_pembaca };
                baca_keluaran(pembaca_native, rekaman_pembaca, pencatat_pembaca.as_ref())
            }
        })?;
        let mut handle: HPCON = 0;
        let hasil = unsafe {
            CreatePseudoConsole(
                ukuran.koordinat(),
                masukan_host.as_raw_handle(),
                keluaran_host.as_raw_handle(),
                if warisi_kursor { PSEUDOCONSOLE_INHERIT_CURSOR } else { 0 },
                &mut handle,
            )
        };
        drop(masukan_host);
        drop(keluaran_host);
        if let Err(kesalahan) = periksa_hresult("CreatePseudoConsole", hasil) {
            drop(masukan);
            let _ = pembaca.join();
            return Err(kesalahan);
        }
        if handle == 0 {
            drop(masukan);
            let _ = pembaca.join();
            return Err(io::Error::other("HPCON kosong setelah create"));
        }
        Ok(Self {
            handle: Some(handle),
            masukan: Some(masukan),
            pembaca: Some(pembaca),
            status_batal_baca,
            pekerja_batal_baca: None,
            rekaman,
            ukuran,
            generasi: 0,
            pencatat,
            id_resize: 0,
        })
    }
    pub fn batal_baca_sekali(&mut self) -> io::Result<u32> {
        self.batal_baca_sekali_dengan_diagnostik(|_| {})
    }
    pub fn batal_baca_sekali_dengan_diagnostik(&mut self, mut diagnostik: impl FnMut(&'static str)) -> io::Result<u32> {
        diagnostik("REQUEST_ENTER");
        if self.pekerja_batal_baca.is_some() {
            return Err(io::Error::other("Worker cancellation tertunda; sesi tidak boleh digunakan kembali"));
        }
        let pembaca = self.pembaca.as_ref().ok_or_else(|| io::Error::other("Pembaca tidak tersedia"))?;
        self.status_batal_baca
            .compare_exchange(BACA_NORMAL, BACA_BATAL_DIMINTA, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| io::Error::other("Cancellation pembaca hanya sekali per sesi"))?;
        diagnostik("REQUEST_OK");
        let mut diajukan = false;
        let hasil = (|| -> io::Result<u32> {
            let mulai = Instant::now();
            loop {
                if pembaca.is_finished() {
                    return Err(io::Error::other("Pembaca selesai sebelum cancellation"));
                }
                let sisa = Duration::from_secs(2).saturating_sub(mulai.elapsed());
                if sisa.is_zero() {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "Batas pengajuan cancellation habis"));
                }
                let handle = pembaca.as_handle().try_clone_to_owned()?;
                diagnostik("FFI_DISPATCH");
                let pekerja = thread::Builder::new().name("waifujahat-reader-cancel-ffi".into()).spawn(move || {
                    if unsafe { CancelSynchronousIo(handle.as_raw_handle()) } != 0 {
                        Ok(())
                    } else {
                        Err(io::Error::last_os_error())
                    }
                })?;
                if !tunggu_ffi(&pekerja, sisa) {
                    diajukan = true;
                    self.pekerja_batal_baca = Some(pekerja);
                    diagnostik("FFI_WAIT_TIMEOUT");
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Worker FFI belum selesai; status cancellation tidak pasti",
                    ));
                }
                let hasil_ffi = pekerja.join().map_err(|_| io::Error::other("Worker FFI panic"))?;
                let kesalahan = match hasil_ffi {
                    Ok(()) => {
                        diajukan = true;
                        diagnostik("FFI_OK");
                        break;
                    }
                    Err(kesalahan) => kesalahan,
                };
                if kesalahan.raw_os_error() != Some(ERROR_NOT_FOUND as i32) {
                    diagnostik("FFI_ERR");
                    return Err(kesalahan);
                }
                diagnostik("FFI_NOT_FOUND");
                if mulai.elapsed() >= Duration::from_secs(2) {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "Tidak ada read pending"));
                }
                thread::sleep(Duration::from_millis(5));
            }
            diagnostik("CONFIRM_ENTER");
            let mulai = Instant::now();
            loop {
                if self.status_batal_baca.load(Ordering::Acquire) == BACA_BATAL_DITERIMA {
                    diagnostik("CONFIRM_OK");
                    return Ok(ERROR_OPERATION_ABORTED);
                }
                if pembaca.is_finished() {
                    return Err(io::Error::other("Pembaca berhenti tanpa konfirmasi cancellation"));
                }
                if mulai.elapsed() >= Duration::from_secs(2) {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "Read cancellation belum terkonfirmasi"));
                }
                thread::sleep(Duration::from_millis(5));
            }
        })();
        if hasil.is_err() && !diajukan {
            let _ = self.status_batal_baca.compare_exchange(
                BACA_BATAL_DIMINTA,
                BACA_BATAL_GAGAL,
                Ordering::AcqRel,
                Ordering::Acquire,
            );
        }
        diagnostik(if hasil.is_ok() { "METHOD_EXIT_OK" } else { "METHOD_EXIT_ERR" });
        hasil
    }
    pub fn mulai_anak_sintetis(&self, program: &Path) -> io::Result<WaifujahatPtyProcess> {
        self.mulai_program(program, "--anak-sintetis")
    }
    pub fn mulai_program(&self, program: &Path, argumen_win32: &str) -> io::Result<WaifujahatPtyProcess> {
        self.mulai_program_dengan_direktori(program, argumen_win32, None)
    }
    pub fn mulai_program_dengan_direktori(
        &self,
        program: &Path,
        argumen_win32: &str,
        direktori: Option<&Path>,
    ) -> io::Result<WaifujahatPtyProcess> {
        let argumen: Vec<u16> = argumen_win32.encode_utf16().collect();
        self.mulai_program_internal(program, &argumen, direktori, None, false)
    }
    pub fn mulai_program_dengan_opsi(&self, opsi: WaifujahatPtyLaunch<'_>) -> io::Result<WaifujahatPtyProcess> {
        let argumen = argumen_win32_terstruktur(opsi.argumen)?;
        let lingkungan = blok_lingkungan(opsi.lingkungan)?;
        self.mulai_program_internal(opsi.program, &argumen, opsi.direktori, lingkungan.as_deref(), false)
    }
    pub fn mulai_program_sesi(&self, opsi: WaifujahatPtyLaunch<'_>) -> io::Result<WaifujahatPtyProcess> {
        let argumen = argumen_win32_terstruktur(opsi.argumen)?;
        let lingkungan = blok_lingkungan(opsi.lingkungan)?;
        self.mulai_program_internal(opsi.program, &argumen, opsi.direktori, lingkungan.as_deref(), true)
    }
    fn mulai_program_internal(
        &self,
        program: &Path,
        argumen_win32: &[u16],
        direktori: Option<&Path>,
        lingkungan: Option<&[u16]>,
        gunakan_job: bool,
    ) -> io::Result<WaifujahatPtyProcess> {
        let handle = self.handle.ok_or_else(|| io::Error::other("ConPTY ditutup"))?;
        if !program.is_absolute() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Program harus absolut"));
        }
        let jalur: Vec<u16> = program.as_os_str().encode_wide().collect();
        if jalur.contains(&0) || jalur.contains(&(b'"' as u16)) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Jalur program tidak valid"));
        }
        let mut aplikasi = jalur.clone();
        aplikasi.push(0);
        let mut perintah = vec![b'"' as u16];
        perintah.extend(jalur);
        perintah.push(b'"' as u16);
        if !argumen_win32.is_empty() {
            if argumen_win32.contains(&0) {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Argumen mengandung NUL"));
            }
            perintah.push(b' ' as u16);
            perintah.extend_from_slice(argumen_win32);
        }
        perintah.push(0);
        if perintah.len() > 32767 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Command line terlalu panjang"));
        }
        let direktori_utf16 = if let Some(jalur) = direktori {
            if !jalur.is_absolute() {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Direktori harus absolut"));
            }
            let mut nilai: Vec<u16> = jalur.as_os_str().encode_wide().collect();
            if nilai.contains(&0) {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Direktori mengandung NUL"));
            }
            if !jalur.is_dir() {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "Direktori tidak tersedia"));
            }
            nilai.push(0);
            Some(nilai)
        } else {
            None
        };
        let alamat_direktori = direktori_utf16.as_ref().map_or(null(), |nilai| nilai.as_ptr());
        let mut atribut = AtributProses::baru(handle)?;
        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = null_mut();
        startup.StartupInfo.hStdOutput = null_mut();
        startup.StartupInfo.hStdError = null_mut();
        startup.lpAttributeList = atribut.alamat();
        let job = if gunakan_job { Some(buat_job_sesi()?) } else { None };
        let flags =
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT | if gunakan_job { CREATE_SUSPENDED } else { 0 };
        let mut proses = PROCESS_INFORMATION::default();
        let hasil = unsafe {
            CreateProcessW(
                aplikasi.as_ptr(),
                perintah.as_mut_ptr(),
                null(),
                null(),
                0,
                flags,
                lingkungan.map_or(null(), |blok| blok.as_ptr().cast()),
                alamat_direktori,
                &startup.StartupInfo,
                &mut proses,
            )
        };
        if hasil == 0 {
            return Err(io::Error::last_os_error());
        }
        let handle_proses = unsafe { OwnedHandle::from_raw_handle(proses.hProcess) };
        let handle_thread = unsafe { OwnedHandle::from_raw_handle(proses.hThread) };
        if let Some(job) = &job {
            let hasil = if unsafe { AssignProcessToJobObject(job.as_raw_handle(), handle_proses.as_raw_handle()) } == 0
            {
                Err(io::Error::last_os_error())
            } else if unsafe { ResumeThread(handle_thread.as_raw_handle()) } != 1 {
                Err(io::Error::other("ResumeThread tidak mengembalikan suspend count 1"))
            } else {
                Ok(())
            };
            if let Err(kesalahan) = hasil {
                unsafe {
                    TerminateProcess(handle_proses.as_raw_handle(), 125);
                    WaitForSingleObject(handle_proses.as_raw_handle(), 2000);
                }
                return Err(kesalahan);
            }
        }
        drop(handle_thread);
        Ok(WaifujahatPtyProcess {
            handle: handle_proses,
            _job: job,
            id_proses: proses.dwProcessId,
            pencatat: self.pencatat.clone(),
            keluar_dicatat: Mutex::new(false),
        })
    }
    pub fn kirim(&mut self, byte: &[u8]) -> io::Result<()> {
        let masukan = self.masukan.as_mut().ok_or_else(|| io::Error::other("Input ditutup atau dimiliki worker"))?;
        kirim_ke_pipe(masukan, self.pencatat.as_ref(), byte)
    }
    pub fn ambil_pipe_masukan(&mut self) -> io::Result<PipeWriter> {
        self.masukan.take().ok_or_else(|| io::Error::other("Input ditutup atau dimiliki worker"))
    }
    pub fn mulai_penulis(&mut self) -> io::Result<WaifujahatPtyWriter> {
        let masukan = self.masukan.take().ok_or_else(|| io::Error::other("Input ditutup atau dimiliki worker"))?;
        WaifujahatPtyWriter::mulai(masukan, self.pencatat.clone())
    }
    pub fn tunggu_penanda(&self, penanda: &[u8], batas: Duration) -> io::Result<()> {
        if penanda.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "Penanda kosong"));
        }
        let mulai = Instant::now();
        loop {
            {
                let data = self.rekaman.lock().map_err(|_| io::Error::other("Rekaman poisoned"))?;
                if data.terpotong {
                    return Err(io::Error::other("Rekaman melewati batas"));
                }
                if data.byte.windows(penanda.len()).any(|bagian| bagian == penanda) {
                    return Ok(());
                }
            }
            if mulai.elapsed() >= batas {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Penanda tidak diterima"));
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
    pub fn rekaman_sementara(&self) -> io::Result<(Vec<u8>, bool)> {
        let data = self.rekaman.lock().map_err(|_| io::Error::other("Rekaman poisoned"))?;
        Ok((data.byte.clone(), data.terpotong))
    }
    pub fn tutup_dengan_rekaman(self) -> io::Result<Vec<u8>> {
        let rekaman = Arc::clone(&self.rekaman);
        let jumlah = self.tutup()?;
        let data = rekaman.lock().map_err(|_| io::Error::other("Rekaman poisoned"))?;
        if data.terpotong || jumlah != data.byte.len() as u64 {
            return Err(io::Error::other("Rekaman output tidak lengkap"));
        }
        Ok(data.byte.clone())
    }
    pub fn tutup_dengan_peristiwa(self) -> io::Result<(Vec<u8>, Vec<Peristiwa>)> {
        let Some(Pencatat::Rekam(pencatat)) = self.pencatat.clone() else {
            return Err(io::Error::other("Pencatat rekaman tidak aktif"));
        };
        let byte = self.tutup_dengan_rekaman()?;
        let mut data = pencatat.lock().map_err(|_| io::Error::other("Antrean peristiwa poisoned"))?;
        if data.gagal {
            return Err(io::Error::other("Perekaman peristiwa tidak lengkap"));
        }
        let mut peristiwa = Vec::new();
        while let Some(item) = data.antrean.ambil() {
            peristiwa.push(item);
        }
        Ok((byte, peristiwa))
    }
    pub fn ubah_ukuran(&mut self, ukuran: UkuranTerminal) -> io::Result<bool> {
        if self.ukuran == ukuran {
            return Ok(false);
        }
        let handle = self.handle.ok_or_else(|| io::Error::other("ConPTY sudah ditutup"))?;
        let generasi = self.generasi.checked_add(1).ok_or_else(|| io::Error::other("Generasi resize habis"))?;
        let id = self.id_resize.checked_add(1).ok_or_else(|| io::Error::other("ID resize habis"))?;
        catat(
            self.pencatat.as_ref(),
            JenisPeristiwa::ResizeDiminta { id, kolom: ukuran.kolom as u16, baris: ukuran.baris as u16 },
        )?;
        self.id_resize = id;
        let hasil = unsafe { ResizePseudoConsole(handle, ukuran.koordinat()) };
        if hasil >= 0 {
            self.ukuran = ukuran;
            self.generasi = generasi;
        }
        let rekam = catat(self.pencatat.as_ref(), JenisPeristiwa::ResizeSelesai { id, hasil });
        periksa_hresult("ResizePseudoConsole", hasil)?;
        rekam?;
        Ok(true)
    }
    pub fn keadaan_ukuran(&self) -> (UkuranTerminal, u64) {
        (self.ukuran, self.generasi)
    }
    pub fn tutup(mut self) -> io::Result<u64> {
        self.tutup_native();
        self.pembaca
            .take()
            .ok_or_else(|| io::Error::other("Pembaca tidak tersedia"))?
            .join()
            .map_err(|_| io::Error::other("Pembaca ConPTY panic"))?
    }
    fn tutup_native(&mut self) {
        drop(self.masukan.take());
        if let Some(handle) = self.handle.take() {
            unsafe { ClosePseudoConsole(handle) };
        }
    }
}

impl Drop for WaifujahatPTY {
    fn drop(&mut self) {
        self.tutup_native();
        if let Some(pembaca) = self.pembaca.take() {
            let _ = pembaca.join();
        }
        if let Some(pekerja) = self.pekerja_batal_baca.take()
            && pekerja.is_finished()
        {
            let _ = pekerja.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ffi_berbatas_sukses() {
        let pekerja = thread::spawn(|| Ok::<_, io::Error>(7));
        assert!(tunggu_ffi(&pekerja, Duration::from_secs(2)));
        assert_eq!(pekerja.join().unwrap().unwrap(), 7);
    }
    #[test]
    fn ffi_berbatas_error_dipertahankan() {
        let pekerja = thread::spawn(|| io::Error::from_raw_os_error(ERROR_NOT_FOUND as i32));
        assert!(tunggu_ffi(&pekerja, Duration::from_secs(2)));
        assert_eq!(pekerja.join().unwrap().raw_os_error(), Some(ERROR_NOT_FOUND as i32));
    }
    #[test]
    fn ffi_berbatas_stall_dan_join_setelah_dilepas() {
        let (siap_tx, siap_rx) = mpsc::sync_channel(0);
        let (lepas_tx, lepas_rx) = mpsc::channel();
        let pekerja = thread::spawn(move || {
            siap_tx.send(()).unwrap();
            lepas_rx.recv().unwrap();
        });
        siap_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        let selesai = tunggu_ffi(&pekerja, Duration::from_millis(25));
        lepas_tx.send(()).unwrap();
        pekerja.join().unwrap();
        assert!(!selesai);
    }
    struct PembacaUjiBatal {
        sudah: bool,
        isi: io::Cursor<[u8; 2]>,
    }
    impl Read for PembacaUjiBatal {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if !self.sudah {
                self.sudah = true;
                return Err(io::Error::from_raw_os_error(ERROR_OPERATION_ABORTED as i32));
            }
            self.isi.read(buffer)
        }
    }
    #[test]
    fn pembaca_batal_terkonfirmasi_melanjutkan_read() {
        let status = Arc::new(AtomicU8::new(BACA_BATAL_DIMINTA));
        let mut pembaca = PembacaDapatDibatalkan {
            dalam: PembacaUjiBatal { sudah: false, isi: io::Cursor::new(*b"OK") },
            status: Arc::clone(&status),
        };
        let mut buffer = [0; 2];
        pembaca.read_exact(&mut buffer).unwrap();
        assert_eq!(&buffer, b"OK");
        assert_eq!(status.load(Ordering::Acquire), BACA_BATAL_DITERIMA);
    }
    #[test]
    fn pembaca_batal_tanpa_permintaan_ditolak() {
        let status = Arc::new(AtomicU8::new(BACA_NORMAL));
        let mut pembaca = PembacaDapatDibatalkan {
            dalam: PembacaUjiBatal { sudah: false, isi: io::Cursor::new(*b"OK") },
            status: Arc::clone(&status),
        };
        let kesalahan = pembaca.read(&mut [0; 2]).unwrap_err();
        assert_eq!(kesalahan.raw_os_error(), Some(ERROR_OPERATION_ABORTED as i32));
        assert_eq!(status.load(Ordering::Acquire), BACA_NORMAL);
    }
    #[test]
    fn rekaman_terbatas_tetap_menguras() {
        let rekaman = Arc::new(Mutex::new(RekamanKeluaran::default()));
        let masukan = vec![b'x'; BATAS_REKAMAN + 17];
        assert_eq!(baca_keluaran(masukan.as_slice(), Arc::clone(&rekaman), None).unwrap(), masukan.len() as u64);
        let data = rekaman.lock().unwrap();
        assert_eq!(data.byte.len(), BATAS_REKAMAN);
        assert!(data.terpotong);
    }
    #[test]
    fn pembaca_mencatat_byte_dan_eof() {
        let rekaman = Arc::new(Mutex::new(RekamanKeluaran::default()));
        let pencatat =
            Arc::new(Mutex::new(RekamanPeristiwa { antrean: AntreanPeristiwa::baru(1, 8, 16).unwrap(), gagal: false }));
        assert_eq!(baca_keluaran(&b"abc"[..], rekaman, Some(&Pencatat::Rekam(Arc::clone(&pencatat)))).unwrap(), 3);
        let mut data = pencatat.lock().unwrap();
        assert_eq!(data.antrean.ambil().unwrap().jenis, JenisPeristiwa::Keluaran(b"abc".to_vec()));
        assert_eq!(data.antrean.ambil().unwrap().jenis, JenisPeristiwa::AkhirKeluaran);
        assert!(data.antrean.ambil().is_none());
        assert!(!data.gagal);
    }
    #[test]
    fn antrean_penuh_tetap_menguras_dan_gagal_eksplisit() {
        let rekaman = Arc::new(Mutex::new(RekamanKeluaran::default()));
        let pencatat = Arc::new(Mutex::new(RekamanPeristiwa {
            antrean: AntreanPeristiwa::baru(1, 1, 4096).unwrap(),
            gagal: false,
        }));
        let input = vec![b'x'; 8192];
        assert!(
            baca_keluaran(input.as_slice(), Arc::clone(&rekaman), Some(&Pencatat::Rekam(Arc::clone(&pencatat))))
                .is_err()
        );
        assert_eq!(rekaman.lock().unwrap().byte, input);
        assert!(pencatat.lock().unwrap().gagal);
    }
    #[test]
    fn pembaca_hidup_menerbitkan_byte_dan_eof() {
        let antrean = Arc::new(AntreanHidup::baru(55, 2, 4096).unwrap());
        let pencatat = Pencatat::Hidup(Arc::clone(&antrean));
        let rekaman = Arc::new(Mutex::new(RekamanKeluaran::default()));
        assert_eq!(baca_keluaran(&b"abc"[..], rekaman, Some(&pencatat)).unwrap(), 3);
        let data = antrean.terima(Duration::ZERO).unwrap().unwrap();
        assert_eq!(data.rentang_byte, Some(0..3));
        assert_eq!(data.jenis, JenisPeristiwa::Keluaran(b"abc".to_vec()));
        assert_eq!(antrean.terima(Duration::ZERO).unwrap().unwrap().jenis, JenisPeristiwa::AkhirKeluaran);
    }
    #[test]
    fn pembaca_hidup_batal_tetap_menguras_dan_gagal() {
        let antrean = Arc::new(AntreanHidup::baru(55, 1, 4096).unwrap());
        antrean.batal().unwrap();
        let pencatat = Pencatat::Hidup(antrean);
        let rekaman = Arc::new(Mutex::new(RekamanKeluaran::default()));
        let input = vec![b'x'; 8192];
        assert!(baca_keluaran(input.as_slice(), Arc::clone(&rekaman), Some(&pencatat)).is_err());
        assert_eq!(rekaman.lock().unwrap().byte, input);
    }
    #[test]
    fn batas_ukuran_valid() {
        assert!(UkuranTerminal::baru(1, 1).is_ok());
        assert!(UkuranTerminal::baru(512, 256).is_ok());
    }
    #[test]
    fn ukuran_tidak_valid_ditolak() {
        for (kolom, baris) in [(0, 1), (1, 0), (513, 256), (512, 257), (u16::MAX, 1)] {
            assert!(UkuranTerminal::baru(kolom, baris).is_err());
        }
    }
    #[test]
    fn hresult_gagal_dipertahankan() {
        let kesalahan = periksa_hresult("resize", 0x8007_0057_u32 as i32).unwrap_err();
        assert!(kesalahan.to_string().contains("0x80070057"));
        assert!(periksa_hresult("resize", 0).is_ok());
    }
}
