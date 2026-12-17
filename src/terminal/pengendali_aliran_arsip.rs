/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive flow controller
 * Purpose: Coordinates incremental output and nonblocking archival
 */

use std::{io, sync::mpsc, thread::{self, JoinHandle}, time::{Duration, Instant}};
use anyhow::{Context, Result, anyhow, ensure};
use super::{BufferKeluaran, HasilArsipSesi, KeadaanSesi, PenandaShell, PengarsipSesi, PengirimSinyalRuntime};

const BATAS_POTONGAN: usize = 64;
const JUMLAH_BATCH: usize = 2;
const CADANGAN_RIWAYAT: usize = 2;

#[derive(Debug, PartialEq, Eq)]
pub enum HasilLangkahAliran {
    TidakAda,
    MenungguArsip,
    ArsipTersimpan(usize),
    OutputDiproses { jumlah_byte: usize, penanda_shell: Vec<PenandaShell> },
    Dihentikan(String),
}

pub struct PengendaliAliranArsip {
    pengarsip: PengarsipSesi,
    buffer: Option<BufferKeluaran>,
    kapasitas_riwayat: usize,
    kesalahan: Option<String>,
    mode_langsung: bool,
}

impl PengendaliAliranArsip {
    pub fn baru(pengarsip: PengarsipSesi, kapasitas_riwayat: usize) -> Result<Self> {
        ensure!(kapasitas_riwayat >= 4, "Kapasitas riwayat minimal empat baris");
        Ok(Self { pengarsip, buffer: None, kapasitas_riwayat, kesalahan: None, mode_langsung: false })
    }
    pub fn ada_pekerjaan_tertunda(&self) -> bool {
        self.ada_buffer() || (!self.mode_langsung && self.pengarsip.ada_batch_tertunda())
    }
    pub fn mutasi_grid_diizinkan(&self) -> bool {
        self.mode_langsung || !self.pengarsip.ada_batch_tertunda()
    }
    pub fn ada_buffer(&self) -> bool {
        self.buffer.is_some()
    }
    pub fn ambil_buffer_untuk_pemulihan(&mut self) -> Option<BufferKeluaran> {
        self.kesalahan.as_ref()?;
        self.buffer.take()
    }
    pub fn sisa_buffer(&self) -> usize {
        self.buffer.as_ref().map_or(0, BufferKeluaran::sisa_byte)
    }
    pub fn kesalahan(&self) -> Option<&str> {
        self.kesalahan.as_deref()
    }
    pub fn aktifkan_mode_langsung(&mut self) -> Result<()> {
        ensure!(self.kesalahan.is_some(), "Mode langsung hanya dapat diaktifkan setelah pengarsipan gagal");
        self.mode_langsung = true;
        Ok(())
    }
    pub fn terima_buffer(&mut self, data: Vec<u8>) -> Result<bool> {
        ensure!(
            self.kesalahan.is_none() || self.mode_langsung,
            "Tidak dapat menerima output: pengarsipan telah dihentikan"
        );
        if self.buffer.is_some() {
            return Ok(false);
        }
        self.buffer = Some(BufferKeluaran::baru(data)?);
        Ok(true)
    }
    pub fn langkah(&mut self, keadaan: &mut KeadaanSesi) -> Result<HasilLangkahAliran> {
        if self.mode_langsung {
            return self.proses_buffer(keadaan);
        }
        if let Some(pesan) = &self.kesalahan {
            return Ok(HasilLangkahAliran::Dihentikan(pesan.clone()));
        }
        let kapasitas_motor = keadaan.motor.batas_riwayat();
        if self.kapasitas_riwayat != kapasitas_motor {
            return Ok(self.hentikan(format!(
                "Kapasitas riwayat tidak sesuai: pengendali={}, motor={}",
                self.kapasitas_riwayat, kapasitas_motor
            )));
        }
        if self.pengarsip.ada_batch_tertunda() {
            return Ok(match self.pengarsip.periksa(&mut keadaan.motor) {
                Some(HasilArsipSesi::Tersimpan(jumlah)) => HasilLangkahAliran::ArsipTersimpan(jumlah),
                Some(HasilArsipSesi::Dihentikan(pesan)) => self.hentikan(pesan),
                None => HasilLangkahAliran::MenungguArsip,
            });
        }
        let ambang = self.kapasitas_riwayat.saturating_sub(CADANGAN_RIWAYAT);
        if !keadaan.motor.layar_alternatif_aktif() && keadaan.motor.jumlah_baris_riwayat() >= ambang {
            let hasil = self.pengarsip.kirim_dari_motor(&keadaan.motor, JUMLAH_BATCH);
            return Ok(match hasil {
                Ok(true) => HasilLangkahAliran::MenungguArsip,
                Ok(false) => self.hentikan("Riwayat hampir penuh tetapi batch tidak dapat dikirim"),
                Err(kesalahan) => self.hentikan(format!("{kesalahan:#}")),
            });
        }
        if self.buffer.is_none() {
            return Ok(HasilLangkahAliran::TidakAda);
        }
        let jumlah_reservasi = self.sisa_buffer().min(BATAS_POTONGAN);
        if !keadaan.motor.cadangkan_riwayat_sebelum_output(jumlah_reservasi) {
            return Ok(self.hentikan("Gagal mencadangkan kapasitas riwayat sebelum memproses output"));
        }
        self.proses_buffer(keadaan)
    }
    fn proses_buffer(&mut self, keadaan: &mut KeadaanSesi) -> Result<HasilLangkahAliran> {
        let (potongan, selesai) = {
            let Some(buffer) = self.buffer.as_mut() else {
                return Ok(HasilLangkahAliran::TidakAda);
            };
            let Some(potongan) = buffer.ambil_potongan(BATAS_POTONGAN)? else {
                self.buffer = None;
                return Ok(HasilLangkahAliran::TidakAda);
            };
            (potongan, buffer.selesai())
        };
        let jumlah_byte = potongan.len();
        let penanda_shell = keadaan.terima(&potongan);
        if selesai {
            self.buffer = None;
        }
        Ok(HasilLangkahAliran::OutputDiproses { jumlah_byte, penanda_shell })
    }
    fn hentikan(&mut self, pesan: impl Into<String>) -> HasilLangkahAliran {
        let pesan = pesan.into();
        self.kesalahan = Some(pesan.clone());
        HasilLangkahAliran::Dihentikan(pesan)
    }
    pub fn mulai_penyelesaian(self) -> Result<TugasPenyelesaianArsip> {
        self.mulai_penyelesaian_dengan_snapshot(None)
    }
    pub fn mulai_penyelesaian_dengan_snapshot(self, snapshot: Option<Vec<String>>) -> Result<TugasPenyelesaianArsip> {
        self.mulai_penyelesaian_dengan_sinyal(snapshot, None)
    }
    pub fn mulai_penyelesaian_dengan_sinyal(
        self, snapshot: Option<Vec<String>>, sinyal: Option<PengirimSinyalRuntime>,
    ) -> Result<TugasPenyelesaianArsip> {
        let mut tugas = TugasPenyelesaianArsip {
            pekerja: None,
            pekerjaan_tertunda: Some((self, snapshot)),
            sinyal,
            kesalahan_penjadwalan: None,
            jadwal_coba_lagi: None,
            waktu_mulai: None,
        };
        tugas.coba_mulai();
        Ok(tugas)
    }
    fn jalankan_finalisasi(self, snapshot: Option<Vec<String>>) -> Result<()> {
        match snapshot {
            Some(snapshot) if self.kesalahan.is_none() && !self.mode_langsung => {
                self.pengarsip.selesaikan_dengan_snapshot(snapshot)
            }
            Some(_) => {
                let pesan = self.kesalahan.clone().unwrap_or_else(|| "mode langsung aktif".to_owned());
                self.pengarsip.selesaikan()?;
                Err(anyhow!("Snapshot akhir dilewati: {pesan}"))
            }
            None => self.pengarsip.selesaikan(),
        }
    }
    pub fn selesaikan(self) -> Result<()> {
        self.pengarsip.selesaikan()
    }
}

type PekerjaanArsip = (PengendaliAliranArsip, Option<Vec<String>>);

pub struct TugasPenyelesaianArsip {
    pekerja: Option<(JoinHandle<()>, mpsc::Receiver<Result<()>>)>,
    pekerjaan_tertunda: Option<PekerjaanArsip>,
    sinyal: Option<PengirimSinyalRuntime>,
    kesalahan_penjadwalan: Option<String>,
    jadwal_coba_lagi: Option<Instant>,
    waktu_mulai: Option<Instant>,
}

impl TugasPenyelesaianArsip {
    pub fn kesalahan_penjadwalan(&self) -> Option<&str> {
        self.kesalahan_penjadwalan.as_deref()
    }
    fn coba_mulai(&mut self) {
        let sinyal = self.sinyal.clone();
        self.coba_mulai_dengan(|penerima, pengirim_hasil| {
            thread::Builder::new().name("waifujahat-archive-finish".into()).spawn(move || {
                let hasil = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let (pengendali, snapshot) = penerima.recv().context("Pekerjaan finalisasi arsip tidak diterima")?;
                    pengendali.jalankan_finalisasi(snapshot)
                })).unwrap_or_else(|_| Err(anyhow!("Thread penyelesaian arsip mengalami panic")));
                if pengirim_hasil.send(hasil).is_ok() && let Some(sinyal) = sinyal {
                    sinyal.beri_sinyal();
                }
            })
        });
    }
    fn coba_mulai_dengan<F>(&mut self, jalankan: F)
    where
        F: FnOnce(mpsc::Receiver<PekerjaanArsip>, mpsc::Sender<Result<()>>) -> io::Result<JoinHandle<()>>,
    {
        let Some(pekerjaan) = self.pekerjaan_tertunda.take() else {
            return;
        };
        let (pengirim, penerima) = mpsc::channel();
        let (pengirim_hasil, penerima_hasil) = mpsc::channel();
        match jalankan(penerima, pengirim_hasil) {
            Ok(pekerja) => match pengirim.send(pekerjaan) {
                Ok(()) => {
                    self.pekerja = Some((pekerja, penerima_hasil));
                    self.waktu_mulai = Some(Instant::now());
                    self.kesalahan_penjadwalan = None;
                    self.jadwal_coba_lagi = None;
                }
                Err(kesalahan) => {
                    self.pekerjaan_tertunda = Some(kesalahan.0);
                    self.kesalahan_penjadwalan = Some("Kanal penjadwalan arsip terputus".to_owned());
                    self.jadwal_coba_lagi = Some(Instant::now() + Duration::from_secs(1));
                    drop(pekerja);
                }
            },
            Err(kesalahan) => {
                self.pekerjaan_tertunda = Some(pekerjaan);
                self.kesalahan_penjadwalan = Some(format!("Gagal membuat thread penyelesaian arsip: {kesalahan}"));
                self.jadwal_coba_lagi = Some(Instant::now() + Duration::from_secs(1));
            }
        }
    }
    pub fn peringatan(&self) -> Option<String> {
        if let Some(pesan) = &self.kesalahan_penjadwalan {
            return Some(format!("Pengarsipan menunggu retry: {pesan}"));
        }
        if self.pekerja.is_some() && self.waktu_mulai.is_some_and(|mulai| mulai.elapsed() >= Duration::from_secs(10)) {
            return Some("Finalisasi arsip belum selesai setelah 10 detik".to_owned());
        }
        None
    }
    pub fn periksa(&mut self) -> Option<Result<()>> {
        if self.pekerja.is_none() && self.jadwal_coba_lagi.is_none_or(|batas| Instant::now() >= batas) {
            self.coba_mulai();
        }
        let (_, penerima_hasil) = self.pekerja.as_ref()?;
        let hasil = match penerima_hasil.try_recv() {
            Ok(hasil) => hasil,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => Err(anyhow!("Worker finalisasi arsip terputus")),
        };
        drop(self.pekerja.take());
        Some(hasil)
    }
    pub fn tunggu(mut self) -> Result<()> {
        if self.pekerja.is_none() {
            self.coba_mulai();
        }
        let (pekerja, penerima_hasil) = self.pekerja.take().ok_or_else(|| {
            anyhow!(
                "Pekerja penyelesaian arsip tidak tersedia: {}",
                self.kesalahan_penjadwalan.as_deref().unwrap_or("belum dijadwalkan")
            )
        })?;
        pekerja.join().map_err(|_| anyhow!("Thread penyelesaian arsip mengalami panic"))?;
        penerima_hasil.recv().context("Worker finalisasi arsip terputus")?
    }
}

#[cfg(test)]
mod pengujian {
    use std::{path::Path, thread, time::{Duration, Instant}};
    use super::*;
    use crate::terminal::{ArsipRiwayat, PengendaliArsip, PenulisArsip};
    fn buat_pengendali(direktori: &Path, kapasitas: usize) -> PengendaliAliranArsip {
        let arsip = ArsipRiwayat::baru(direktori).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let pengarsip = PengarsipSesi::baru(PengendaliArsip::baru(penulis));
        PengendaliAliranArsip::baru(pengarsip, kapasitas).unwrap()
    }
    fn buat_keadaan(kapasitas: usize) -> KeadaanSesi {
        KeadaanSesi::baru_dengan_pengaturan(40, 3, false, Some(kapasitas))
    }
    fn proses_hingga_selesai(pengendali: &mut PengendaliAliranArsip, keadaan: &mut KeadaanSesi) {
        let batas = Instant::now() + Duration::from_secs(10);
        loop {
            assert!(Instant::now() < batas, "Pengendali aliran melewati batas pengujian");
            match pengendali.langkah(keadaan).unwrap() {
                HasilLangkahAliran::TidakAda => break,
                HasilLangkahAliran::MenungguArsip => {
                    thread::sleep(Duration::from_millis(1));
                }
                HasilLangkahAliran::Dihentikan(pesan) => {
                    panic!("Aliran arsip dihentikan: {pesan}");
                }
                HasilLangkahAliran::ArsipTersimpan(_) | HasilLangkahAliran::OutputDiproses { .. } => {}
            }
        }
    }
    fn finalisasi_dengan_sinyal(gagal: bool) {
        use std::{future::Future, pin::Pin, sync::Arc, task::{Context, Poll, Wake, Waker}};
        struct Bangunkan(mpsc::Sender<()>);
        impl Wake for Bangunkan {
            fn wake(self: Arc<Self>) { let _ = self.0.send(()); }
        }
        let direktori = tempfile::tempdir().unwrap();
        let (pengirim, mut penerima) = crate::terminal::kanal_sinyal_runtime();
        let (tx, rx) = mpsc::channel();
        let waker = Waker::from(Arc::new(Bangunkan(tx)));
        let mut konteks = Context::from_waker(&waker);
        let mut tunggu = penerima.tunggu();
        assert_eq!(Pin::new(&mut tunggu).poll(&mut konteks), Poll::Pending);
        let pengendali = buat_pengendali(direktori.path(), 6);
        let snapshot = if gagal { "snapshot-akhir\ninvalid" } else { "snapshot-akhir" };
        let mut tugas = pengendali.mulai_penyelesaian_dengan_sinyal(
            Some(vec![snapshot.to_owned()]), Some(pengirim),
        ).unwrap();
        rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(Pin::new(&mut tunggu).poll(&mut konteks), Poll::Ready(()));
        assert_eq!(tugas.periksa().expect("Hasil harus tersedia sebelum wake").is_err(), gagal);
        assert!(tugas.periksa().is_none());
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let baris = arsip.baca_baris_terakhir(10).unwrap();
        assert_eq!(baris.iter().any(|baris| baris == "snapshot-akhir"), !gagal);
    }
    #[test]
    fn finalisasi_sukses_mempublikasikan_hasil_sebelum_sinyal() { finalisasi_dengan_sinyal(false); }
    #[test]
    fn finalisasi_gagal_mempublikasikan_hasil_sebelum_sinyal() { finalisasi_dengan_sinyal(true); }
    #[test]
    fn snapshot_akhir_tanpa_duplikasi() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert!(pengendali.terima_buffer(b"seven\r\n".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["one", "two"]);
        let snapshot = keadaan.motor.salin_riwayat_akhir().unwrap();
        assert_eq!(snapshot, vec!["three", "four", "five"]);
        let layar_sebelum = keadaan.motor.semua_baris();
        pengendali.mulai_penyelesaian_dengan_snapshot(Some(snapshot)).unwrap().tunggu().unwrap();
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["one", "two", "three", "four", "five"]);
        assert_eq!(keadaan.motor.semua_baris(), layar_sebelum);
    }
    #[test]
    fn fallback_tidak_terkunci_batch_lama() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert!(pengendali.terima_buffer(b"seven\r\n".to_vec()).unwrap());
        assert_eq!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::MenungguArsip);
        assert!(pengendali.pengarsip.ada_batch_tertunda());
        let mut keadaan_baru = buat_keadaan(8);
        assert!(matches!(pengendali.langkah(&mut keadaan_baru).unwrap(), HasilLangkahAliran::Dihentikan(_)));
        pengendali.aktifkan_mode_langsung().unwrap();
        proses_hingga_selesai(&mut pengendali, &mut keadaan_baru);
        assert!(pengendali.pengarsip.ada_batch_tertunda());
        assert!(!pengendali.ada_pekerjaan_tertunda());
        let tugas = pengendali.mulai_penyelesaian_dengan_snapshot(Some(vec!["jangan-arsipkan".to_owned()])).unwrap();
        assert!(tugas.tunggu().is_err());
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let tersimpan = arsip.baca_baris_terakhir(10).unwrap();
        assert!(!tersimpan.iter().any(|baris| baris == "jangan-arsipkan"));
    }
    #[test]
    fn finalisasi_180_baris_dengan_riwayat_100() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 100);
        let mut keadaan = KeadaanSesi::baru_dengan_pengaturan(80, 35, false, Some(100));
        let diharapkan: Vec<String> = (1..=180).map(|nomor| format!("WJ-E3-{nomor:03}")).collect();
        let data = diharapkan.join("\r\n") + "\r\n";
        assert!(pengendali.terima_buffer(data.into_bytes()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        let sebelum = keadaan.motor.semua_baris();
        let snapshot = keadaan.motor.salin_riwayat_akhir().unwrap();
        pengendali.mulai_penyelesaian_dengan_snapshot(Some(snapshot)).unwrap().tunggu().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let mut gabungan = arsip.baca_baris_terakhir(300).unwrap();
        gabungan.extend(keadaan.motor.baris_layar());
        while gabungan.last().is_some_and(String::is_empty) {
            gabungan.pop();
        }
        assert_eq!(gabungan, diharapkan);
        assert_eq!(keadaan.motor.semua_baris(), sebelum);
    }
    #[test]
    fn kegagalan_thread_mempertahankan_snapshot() {
        let direktori = tempfile::tempdir().unwrap();
        let pengendali = buat_pengendali(direktori.path(), 6);
        let mut tugas = TugasPenyelesaianArsip {
            pekerja: None,
            pekerjaan_tertunda: Some((pengendali, Some(vec!["snapshot-tetap-ada".to_owned()]))),
            sinyal: None,
            kesalahan_penjadwalan: None,
            jadwal_coba_lagi: None,
            waktu_mulai: None,
        };
        tugas.coba_mulai_dengan(|_, _| Err(std::io::Error::other("simulasi kegagalan thread")));
        assert!(tugas.pekerjaan_tertunda.is_some());
        assert!(tugas.kesalahan_penjadwalan().is_some());
        assert!(tugas.pekerja.is_none());
        assert!(tugas.periksa().is_none());
        assert!(tugas.pekerjaan_tertunda.is_some());
        tugas.coba_mulai();
        tugas.tunggu().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["snapshot-tetap-ada"]);
    }
    #[test]
    fn peringatan_worker_lambat() {
        let direktori = tempfile::tempdir().unwrap();
        let pengendali = buat_pengendali(direktori.path(), 6);
        let mut tugas = pengendali.mulai_penyelesaian_dengan_snapshot(Some(vec!["snapshot-aman".to_owned()])).unwrap();
        assert!(tugas.pekerja.is_some());
        assert!(tugas.peringatan().is_none());
        tugas.waktu_mulai = Some(Instant::now() - Duration::from_secs(11));
        assert!(tugas.peringatan().is_some_and(|pesan| pesan.contains("10 detik")));
        tugas.tunggu().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["snapshot-aman"]);
    }
    #[test]
    fn penyelesaian_nonblocking_dapat_dipantau() {
        let direktori = tempfile::tempdir().unwrap();
        let pengendali = buat_pengendali(direktori.path(), 6);
        let mut tugas = pengendali.mulai_penyelesaian().unwrap();
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(hasil) = tugas.periksa() {
                hasil.unwrap();
                break;
            }
            assert!(Instant::now() < batas, "Penyelesaian arsip melewati batas pengujian");
            thread::sleep(Duration::from_millis(1));
        }
        assert!(tugas.periksa().is_none());
    }
    #[test]
    fn penyelesaian_menunggu_batch_tertunda() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert!(pengendali.terima_buffer(b"seven\r\n".to_vec()).unwrap());
        assert_eq!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::MenungguArsip);
        let tugas = pengendali.mulai_penyelesaian().unwrap();
        tugas.tunggu().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let tersimpan = arsip.baca_baris_terakhir(10).unwrap();
        assert_eq!(tersimpan, vec!["one", "two"]);
    }
    #[test]
    fn kegagalan_kapasitas_memungkinkan_pemulihan_buffer() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(8);
        let masukan = b"one\r\ntwo\r\nthree\r\n".to_vec();
        assert!(pengendali.terima_buffer(masukan.clone()).unwrap());
        assert!(pengendali.ambil_buffer_untuk_pemulihan().is_none());
        assert!(matches!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::Dihentikan(_)));
        let mut buffer = pengendali.ambil_buffer_untuk_pemulihan().unwrap();
        let mut dipulihkan = Vec::new();
        while let Some(potongan) = buffer.ambil_potongan(64).unwrap() {
            dipulihkan.extend_from_slice(&potongan);
        }
        assert_eq!(dipulihkan, masukan);
        assert!(!pengendali.ada_buffer());
        keadaan.terima(&dipulihkan);
        let mut pembanding = buat_keadaan(8);
        pembanding.terima(&masukan);
        assert_eq!(keadaan.motor.semua_baris(), pembanding.motor.semua_baris());
        assert!(pengendali.terima_buffer(b"berikutnya\r\n".to_vec()).is_err());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn kegagalan_setelah_output_sebagian_mempertahankan_sisa() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 20);
        let mut keadaan = buat_keadaan(20);
        let masukan = vec![b'X'; 128];
        assert!(pengendali.terima_buffer(masukan.clone()).unwrap());
        assert!(matches!(
            pengendali.langkah(&mut keadaan).unwrap(),
            HasilLangkahAliran::OutputDiproses { jumlah_byte: 64, .. }
        ));
        assert_eq!(pengendali.sisa_buffer(), 64);
        keadaan.ubah_ukuran(40, 300);
        assert!(matches!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::Dihentikan(_)));
        let mut buffer = pengendali.ambil_buffer_untuk_pemulihan().unwrap();
        let mut dipulihkan = Vec::new();
        while let Some(potongan) = buffer.ambil_potongan(64).unwrap() {
            dipulihkan.extend_from_slice(&potongan);
        }
        assert_eq!(dipulihkan, masukan[64..]);
        keadaan.terima(&dipulihkan);
        let mut pembanding = buat_keadaan(20);
        pembanding.terima(&masukan[..64]);
        pembanding.ubah_ukuran(40, 300);
        pembanding.terima(&masukan[64..]);
        assert_eq!(keadaan.motor.semua_baris(), pembanding.motor.semua_baris());
        assert_eq!(pengendali.sisa_buffer(), 0);
        assert!(!pengendali.ada_buffer());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn mode_langsung_memulihkan_sisa_dan_output_baru() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 20);
        let mut keadaan = buat_keadaan(20);
        assert!(pengendali.aktifkan_mode_langsung().is_err());
        let masukan = vec![b'X'; 128];
        assert!(pengendali.terima_buffer(masukan.clone()).unwrap());
        assert!(matches!(
            pengendali.langkah(&mut keadaan).unwrap(),
            HasilLangkahAliran::OutputDiproses { jumlah_byte: 64, .. }
        ));
        keadaan.ubah_ukuran(40, 300);
        assert!(matches!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::Dihentikan(_)));
        assert_eq!(pengendali.sisa_buffer(), 64);
        pengendali.aktifkan_mode_langsung().unwrap();
        assert!(!pengendali.terima_buffer(b"ditolak\r\n".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        assert!(!pengendali.ada_buffer());
        assert!(pengendali.terima_buffer(b"lanjut\r\n".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        let mut pembanding = buat_keadaan(20);
        pembanding.terima(&masukan[..64]);
        pembanding.ubah_ukuran(40, 300);
        pembanding.terima(&masukan[64..]);
        pembanding.terima(b"lanjut\r\n");
        assert_eq!(keadaan.motor.semua_baris(), pembanding.motor.semua_baris());
        assert!(pengendali.kesalahan().is_some());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn mode_langsung_memulihkan_setelah_snapshot_berubah() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        let masukan = b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n";
        keadaan.terima(masukan);
        assert!(pengendali.terima_buffer(b"seven\r\n".to_vec()).unwrap());
        assert_eq!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::MenungguArsip);
        keadaan.ubah_ukuran(20, 4);
        let batas = Instant::now() + Duration::from_secs(5);
        let hasil = loop {
            let hasil = pengendali.langkah(&mut keadaan).unwrap();
            match hasil {
                HasilLangkahAliran::MenungguArsip => {
                    assert!(Instant::now() < batas, "Konfirmasi arsip tidak diterima");
                    thread::sleep(Duration::from_millis(1));
                }
                lainnya => break lainnya,
            }
        };
        assert!(matches!(hasil, HasilLangkahAliran::Dihentikan(_)));
        pengendali.aktifkan_mode_langsung().unwrap();
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        assert!(pengendali.terima_buffer(b"eight\r\n".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        let mut pembanding = buat_keadaan(6);
        pembanding.terima(masukan);
        pembanding.ubah_ukuran(20, 4);
        pembanding.terima(b"seven\r\n");
        pembanding.terima(b"eight\r\n");
        assert_eq!(keadaan.motor.semua_baris(), pembanding.motor.semua_baris());
        assert!(pengendali.kesalahan().is_some());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn menolak_buffer_kedua_tanpa_menghapus_yang_pertama() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 20);
        let mut keadaan = buat_keadaan(20);
        assert!(pengendali.terima_buffer(b"one\r\ntwo\r\n".to_vec()).unwrap());
        assert!(!pengendali.terima_buffer(b"three\r\n".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        assert!(!pengendali.ada_buffer());
        assert!(pengendali.terima_buffer(b"three\r\n".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        let mut langsung = buat_keadaan(20);
        langsung.terima(b"one\r\ntwo\r\nthree\r\n");
        assert_eq!(keadaan.motor.semua_baris(), langsung.motor.semua_baris());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn menahan_output_saat_pengarsipan_dimulai() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert_eq!(keadaan.motor.jumlah_baris_riwayat(), 4);
        let generasi_sebelum = keadaan.motor.generasi_riwayat();
        assert!(pengendali.terima_buffer(b"seven\r\n".to_vec()).unwrap());
        let sisa_sebelum = pengendali.sisa_buffer();
        assert_eq!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::MenungguArsip);
        assert_eq!(keadaan.motor.generasi_riwayat(), generasi_sebelum);
        assert_eq!(pengendali.sisa_buffer(), sisa_sebelum);
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        assert_eq!(keadaan.motor.siapkan_batch_arsip(2), vec!["three", "four"]);
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn mengarsipkan_aliran_panjang_secara_nonblocking() {
        const JUMLAH_BARIS: usize = 90;
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        let baris_diharapkan: Vec<String> = (0..JUMLAH_BARIS).map(|indeks| format!("baris-{indeks:03}")).collect();
        let mut data = Vec::new();
        for baris in &baris_diharapkan {
            data.extend_from_slice(baris.as_bytes());
            data.extend_from_slice(b"\r\n");
        }
        assert!(data.len() <= 4096);
        assert!(pengendali.terima_buffer(data).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        assert!(!pengendali.ada_buffer());
        assert_eq!(pengendali.sisa_buffer(), 0);
        pengendali.selesaikan().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let mut seluruh_baris = arsip.baca_baris_terakhir(1000).unwrap();
        seluruh_baris.extend(keadaan.motor.semua_baris());
        while seluruh_baris.last().is_some_and(String::is_empty) {
            seluruh_baris.pop();
        }
        assert_eq!(seluruh_baris, baris_diharapkan);
    }
    #[test]
    fn menghentikan_aliran_saat_kapasitas_berbeda() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(8);
        assert!(pengendali.terima_buffer(b"one\r\ntwo\r\n".to_vec()).unwrap());
        let generasi_sebelum = keadaan.motor.generasi_riwayat();
        let hasil = pengendali.langkah(&mut keadaan).unwrap();
        assert!(matches!(
            hasil,
            HasilLangkahAliran::Dihentikan(pesan)
                if pesan.contains("Kapasitas riwayat tidak sesuai")
        ));
        assert_eq!(keadaan.motor.generasi_riwayat(), generasi_sebelum);
        assert!(pengendali.ada_buffer());
        assert!(pengendali.terima_buffer(b"three\r\n".to_vec()).is_err());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn reservasi_melindungi_baris_saat_soft_wrapping() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = KeadaanSesi::baru_dengan_pengaturan(8, 3, false, Some(6));
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
        assert_eq!(keadaan.motor.jumlah_baris_riwayat(), 3);
        assert_eq!(keadaan.motor.siapkan_batch_arsip(1), vec!["one"]);
        assert!(pengendali.terima_buffer(vec![b'X'; 64]).unwrap());
        let hasil = pengendali.langkah(&mut keadaan).unwrap();
        assert!(matches!(hasil, HasilLangkahAliran::OutputDiproses { jumlah_byte: 64, .. }));
        assert_eq!(keadaan.motor.siapkan_batch_arsip(1), vec!["one"]);
        assert!(keadaan.motor.jumlah_baris_riwayat() > 6);
        let semua_sebelum = keadaan.motor.semua_baris();
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        pengendali.selesaikan().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let mut seluruh_baris = arsip.baca_baris_terakhir(1000).unwrap();
        seluruh_baris.extend(keadaan.motor.semua_baris());
        assert_eq!(seluruh_baris, semua_sebelum);
        assert_eq!(seluruh_baris.first().map(String::as_str), Some("one"));
    }
    #[test]
    fn kegagalan_reservasi_mempertahankan_buffer() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = KeadaanSesi::baru_dengan_pengaturan(8, 300, false, Some(6));
        assert!(pengendali.terima_buffer(vec![b'X'; 64]).unwrap());
        let generasi_sebelum = keadaan.motor.generasi_riwayat();
        let sisa_sebelum = pengendali.sisa_buffer();
        let hasil = pengendali.langkah(&mut keadaan).unwrap();
        assert!(matches!(
            hasil,
            HasilLangkahAliran::Dihentikan(pesan)
                if pesan.contains("Gagal mencadangkan kapasitas riwayat")
        ));
        assert_eq!(keadaan.motor.generasi_riwayat(), generasi_sebelum);
        assert_eq!(pengendali.sisa_buffer(), sisa_sebelum);
        assert!(pengendali.ada_buffer());
        assert!(pengendali.kesalahan().is_some());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn resize_saat_batch_tertunda_menghentikan_aliran() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert_eq!(keadaan.motor.jumlah_baris_riwayat(), 4);
        assert!(pengendali.terima_buffer(b"seven\r\n".to_vec()).unwrap());
        let sisa_sebelum = pengendali.sisa_buffer();
        assert_eq!(pengendali.langkah(&mut keadaan).unwrap(), HasilLangkahAliran::MenungguArsip);
        let generasi_sebelum = keadaan.motor.generasi_riwayat();
        keadaan.ubah_ukuran(20, 4);
        assert_ne!(keadaan.motor.generasi_riwayat(), generasi_sebelum);
        let batas = Instant::now() + Duration::from_secs(5);
        let hasil = loop {
            let hasil = pengendali.langkah(&mut keadaan).unwrap();
            match hasil {
                HasilLangkahAliran::MenungguArsip => {
                    assert!(Instant::now() < batas, "Acknowledgment arsip tidak diterima");
                    thread::sleep(Duration::from_millis(1));
                }
                hasil_lain => break hasil_lain,
            }
        };
        assert!(matches!(hasil, HasilLangkahAliran::Dihentikan(_)));
        assert_eq!(pengendali.sisa_buffer(), sisa_sebelum);
        assert!(pengendali.ada_buffer());
        assert!(pengendali.kesalahan().is_some());
        assert!(pengendali.terima_buffer(b"eight\r\n".to_vec()).is_err());
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn ed3_menghapus_ram_tetapi_arsip_disk_bertahan() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengendali = buat_pengendali(direktori.path(), 6);
        let mut keadaan = buat_keadaan(6);
        keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert_eq!(keadaan.motor.jumlah_baris_riwayat(), 4);
        assert!(pengendali.terima_buffer(b"\x1b[3J".to_vec()).unwrap());
        proses_hingga_selesai(&mut pengendali, &mut keadaan);
        assert_eq!(keadaan.motor.jumlah_baris_riwayat(), 0);
        pengendali.selesaikan().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let tersimpan = arsip.baca_baris_terakhir(10).unwrap();
        assert!(tersimpan.iter().any(|baris| baris == "one"), "Arsip disk tidak berisi baris yang sudah disimpan");
    }
}
