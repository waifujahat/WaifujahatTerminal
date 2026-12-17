/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Asynchronous archive writer
 * Purpose: Writes session history using a bounded background queue
 */

use std::{sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError}, thread::{self, JoinHandle}};
use anyhow::{Context, Result, anyhow, ensure};
use super::{ArsipRiwayat, PengirimSinyalRuntime};
use std::sync::{Arc, OnceLock};

const KAPASITAS_ANTREAN: usize = 256;
pub(super) const BATAS_PANJANG_BARIS: usize = 16 * 1024;
pub(super) const BATAS_BARIS_BATCH: usize = 64;
pub(super) const BATAS_UKURAN_BATCH: usize = 64 * 1024;

struct PerintahArsip {
    baris: Vec<String>,
    konfirmasi: Sender<std::result::Result<(), String>>,
}

pub struct PenulisArsip {
    arsip_penghapusan: ArsipRiwayat,
    pengirim: Option<SyncSender<PerintahArsip>>,
    penerima_kesalahan: Receiver<String>,
    pekerja: Option<JoinHandle<Result<()>>>,
}

pub struct TugasPenghapusanArsip {
    pekerja: Option<JoinHandle<Result<()>>>,
}

impl TugasPenghapusanArsip {
    pub fn periksa(&mut self) -> Option<Result<()>> {
        if !self.pekerja.as_ref()?.is_finished() {
            return None;
        }
        let pekerja = self.pekerja.take()?;
        Some(pekerja.join().map_err(|_| anyhow!("Tugas penghapusan arsip mengalami panic")).and_then(|hasil| hasil))
    }
    pub fn tunggu(mut self) -> Result<()> {
        let pekerja = self.pekerja.take().context("Tugas penghapusan arsip tidak tersedia")?;
        pekerja.join().map_err(|_| anyhow!("Tugas penghapusan arsip mengalami panic"))?
    }
}

impl PenulisArsip {
    pub fn baru(arsip: ArsipRiwayat) -> Result<Self> {
        Self::baru_dengan_sinyal(arsip, None)
    }
    pub(crate) fn baru_dengan_sinyal(
        arsip: ArsipRiwayat, sinyal: Option<Arc<OnceLock<PengirimSinyalRuntime>>>,
    ) -> Result<Self> {
        let arsip_penghapusan = arsip.clone();
        let (pengirim, penerima) = mpsc::sync_channel::<PerintahArsip>(KAPASITAS_ANTREAN);
        let (pengirim_kesalahan, penerima_kesalahan) = mpsc::channel::<String>();
        let pekerja = thread::Builder::new()
            .name("waifujahat-arsip".to_owned())
            .spawn(move || {
                for perintah in penerima {
                    let hasil = arsip
                        .validasi_batch(&perintah.baris)
                        .and_then(|()| perintah.baris.iter().try_for_each(|baris| arsip.simpan_baris(baris)))
                        .and_then(|()| arsip.sinkronkan());
                    match &hasil {
                        Ok(()) => { let _ = perintah.konfirmasi.send(Ok(())); }
                        Err(kesalahan) => {
                            let pesan = format!("{kesalahan:#}");
                            let _ = pengirim_kesalahan.send(pesan.clone());
                            let _ = perintah.konfirmasi.send(Err(pesan));
                        }
                    }
                    if let Some(pengirim) = sinyal.as_ref().and_then(|slot| slot.get()) {
                        pengirim.beri_sinyal();
                    }
                    hasil?;
                }
                Ok(())
            })
            .context("Gagal membuat pekerja arsip riwayat")?;
        Ok(Self { arsip_penghapusan, pengirim: Some(pengirim), penerima_kesalahan, pekerja: Some(pekerja) })
    }
    pub fn kirim_baris(&self, teks: &str) -> Result<()> {
        self.kirim_batch(vec![teks.to_owned()])
    }
    pub fn kirim_batch(&self, baris: Vec<String>) -> Result<()> {
        self.kirim_batch_dengan_konfirmasi(baris).map(|_| ())
    }
    pub fn kirim_batch_dengan_konfirmasi(
        &self,
        baris: Vec<String>,
    ) -> Result<Receiver<std::result::Result<(), String>>> {
        ensure!(!baris.is_empty(), "Kumpulan baris arsip kosong");
        ensure!(baris.len() <= BATAS_BARIS_BATCH, "Jumlah baris arsip melebihi batas batch");
        let mut ukuran_total = 0usize;
        for teks in &baris {
            ensure!(teks.len() <= BATAS_PANJANG_BARIS, "Baris arsip melebihi batas antrean");
            ukuran_total = ukuran_total.checked_add(teks.len()).context("Ukuran kumpulan baris arsip tidak valid")?;
        }
        ensure!(ukuran_total <= BATAS_UKURAN_BATCH, "Ukuran kumpulan baris arsip melebihi batas");
        let pengirim = self.pengirim.as_ref().context("Pekerja arsip sudah ditutup")?;
        let (pengirim_konfirmasi, penerima_konfirmasi) = mpsc::channel();
        let perintah = PerintahArsip { baris, konfirmasi: pengirim_konfirmasi };
        pengirim.try_send(perintah).map_err(|kesalahan| match kesalahan {
            TrySendError::Full(_) => {
                anyhow!("Antrean arsip penuh; batch tidak diterima")
            }
            TrySendError::Disconnected(_) => {
                anyhow!("Pekerja arsip terputus; batch tidak diterima")
            }
        })?;
        Ok(penerima_konfirmasi)
    }
    pub fn ambil_kesalahan(&self) -> Option<String> {
        self.penerima_kesalahan.try_recv().ok()
    }
    fn hentikan_pekerja(&mut self) -> Result<()> {
        self.pengirim.take();
        let pekerja = self.pekerja.take().context("Pekerja arsip tidak tersedia")?;
        pekerja.join().map_err(|_| anyhow!("Pekerja arsip berhenti karena panic"))?
    }
    pub fn selesaikan(mut self) -> Result<()> {
        self.hentikan_pekerja()
    }
    pub fn mulai_penghapusan_arsip(self) -> Result<TugasPenghapusanArsip> {
        let pekerja = thread::Builder::new()
            .name("waifujahat-penghapusan-arsip".to_owned())
            .spawn(move || self.selesaikan_dan_hapus_arsip())
            .context("Gagal memulai tugas penghapusan arsip")?;
        Ok(TugasPenghapusanArsip { pekerja: Some(pekerja) })
    }
    pub fn selesaikan_dan_hapus_arsip(mut self) -> Result<()> {
        let hasil_pekerja = self.hentikan_pekerja();
        let hasil_penghapusan = self.arsip_penghapusan.hapus_semua_berkas();
        match (hasil_pekerja, hasil_penghapusan) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(kesalahan), Ok(())) => Err(kesalahan),
            (Ok(()), Err(kesalahan)) => Err(kesalahan),
            (Err(pekerja), Err(hapus)) => {
                Err(anyhow!("Pekerja arsip gagal: {pekerja:#}; penghapusan arsip gagal: {hapus:#}"))
            }
        }
    }
}

#[cfg(test)]
mod pengujian {
    use std::{fs, thread, time::{Duration, Instant}};
    use super::*;
    #[test]
    fn penghapusan_nonblocking_menyelesaikan_antrean() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let catatan = direktori.path().join("catatan.txt");
        fs::write(&catatan, "tetap ada").unwrap();
        penulis.kirim_batch(vec!["Baris pertama".to_owned(), "Baris kedua".to_owned()]).unwrap();
        let mut tugas = penulis.mulai_penghapusan_arsip().unwrap();
        let batas = Instant::now() + Duration::from_secs(5);
        let hasil = loop {
            if let Some(hasil) = tugas.periksa() {
                break hasil;
            }
            assert!(Instant::now() < batas, "Tugas penghapusan melewati batas waktu");
            thread::sleep(Duration::from_millis(1));
        };
        assert!(hasil.is_ok());
        assert!(tugas.periksa().is_none());
        assert!(!direktori.path().join("scrollback.log").exists());
        assert_eq!(fs::read_to_string(catatan).unwrap(), "tetap ada");
    }
    #[test]
    fn penghapusan_nonblocking_melaporkan_kegagalan_worker() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let berhasil = penulis.kirim_batch_dengan_konfirmasi(vec!["Baris tersimpan".to_owned()]).unwrap();
        assert!(berhasil.recv_timeout(Duration::from_secs(5)).unwrap().is_ok());
        let jalur = direktori.path().join("scrollback.log");
        assert!(jalur.exists());
        let gagal = penulis.kirim_batch_dengan_konfirmasi(vec!["Baris\nterlarang".to_owned()]).unwrap();
        assert!(gagal.recv_timeout(Duration::from_secs(5)).unwrap().is_err());
        let tugas = penulis.mulai_penghapusan_arsip().unwrap();
        assert!(tugas.tunggu().is_err());
        assert!(!jalur.exists());
    }
    #[test]
    fn menghapus_arsip_setelah_pekerja_selesai() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let catatan = direktori.path().join("catatan.txt");
        fs::write(&catatan, "dipertahankan").unwrap();
        penulis.kirim_batch(vec!["Baris pertama".to_owned(), "Baris kedua".to_owned()]).unwrap();
        penulis.selesaikan_dan_hapus_arsip().unwrap();
        assert!(!direktori.path().join("scrollback.log").exists());
        assert_eq!(fs::read_to_string(&catatan).unwrap(), "dipertahankan");
    }
    #[test]
    fn kegagalan_worker_tetap_mencoba_menghapus_arsip() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let berhasil = penulis.kirim_batch_dengan_konfirmasi(vec!["Baris tersimpan".to_owned()]).unwrap();
        assert!(berhasil.recv_timeout(Duration::from_secs(5)).unwrap().is_ok());
        let jalur = direktori.path().join("scrollback.log");
        assert!(jalur.exists());
        let gagal = penulis.kirim_batch_dengan_konfirmasi(vec!["Baris\nterlarang".to_owned()]).unwrap();
        assert!(gagal.recv_timeout(Duration::from_secs(5)).unwrap().is_err());
        assert!(penulis.selesaikan_dan_hapus_arsip().is_err());
        assert!(!jalur.exists());
    }
    #[test]
    fn mengirim_baris_ke_pekerja() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        penulis.kirim_baris("Baris pertama").unwrap();
        penulis.kirim_baris("Baris kedua").unwrap();
        penulis.selesaikan().unwrap();
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, "Baris pertama\nBaris kedua\n");
    }
    #[test]
    fn menyimpan_unicode_tanpa_perubahan() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        penulis.kirim_baris("Terminal 日本語 ✓").unwrap();
        penulis.selesaikan().unwrap();
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, "Terminal 日本語 ✓\n");
    }
    #[test]
    fn memisahkan_arsip_antar_sesi() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip_a = ArsipRiwayat::baru(direktori.path().join("sesi-a")).unwrap();
        let arsip_b = ArsipRiwayat::baru(direktori.path().join("sesi-b")).unwrap();
        let penulis_a = PenulisArsip::baru(arsip_a).unwrap();
        let penulis_b = PenulisArsip::baru(arsip_b).unwrap();
        penulis_a.kirim_baris("PowerShell").unwrap();
        penulis_b.kirim_baris("SSH").unwrap();
        penulis_a.selesaikan().unwrap();
        penulis_b.selesaikan().unwrap();
        let isi_a = fs::read_to_string(direktori.path().join("sesi-a/scrollback.log")).unwrap();
        let isi_b = fs::read_to_string(direktori.path().join("sesi-b/scrollback.log")).unwrap();
        assert_eq!(isi_a, "PowerShell\n");
        assert_eq!(isi_b, "SSH\n");
    }
    #[test]
    fn menolak_baris_terlalu_panjang() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let teks = "A".repeat(BATAS_PANJANG_BARIS + 1);
        assert!(penulis.kirim_baris(&teks).is_err());
        penulis.selesaikan().unwrap();
        assert!(!direktori.path().join("scrollback.log").exists());
    }
    #[test]
    fn melaporkan_kegagalan_penulisan() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let konfirmasi = penulis.kirim_batch_dengan_konfirmasi(vec!["Baris\nterlarang".to_owned()]).unwrap();
        let hasil = konfirmasi.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(hasil.is_err());
        assert!(penulis.ambil_kesalahan().is_some());
        assert!(penulis.selesaikan().is_err());
    }
    #[test]
    fn mengirim_batch_dalam_urutan_yang_benar() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        penulis
            .kirim_batch(vec!["Baris pertama".to_owned(), "Baris kedua".to_owned(), "Baris ketiga".to_owned()])
            .unwrap();
        penulis.selesaikan().unwrap();
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, "Baris pertama\nBaris kedua\nBaris ketiga\n");
    }
    #[test]
    fn menolak_seluruh_batch_yang_terlalu_besar() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let baris = vec!["A".repeat(BATAS_PANJANG_BARIS); 5];
        assert!(penulis.kirim_batch(baris).is_err());
        penulis.selesaikan().unwrap();
        assert!(!direktori.path().join("scrollback.log").exists());
    }
    #[test]
    fn konfirmasi_dikirim_setelah_batch_ditulis() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let konfirmasi =
            penulis.kirim_batch_dengan_konfirmasi(vec!["Baris pertama".to_owned(), "Baris kedua".to_owned()]).unwrap();
        let hasil = konfirmasi.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(hasil.is_ok());
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, "Baris pertama\nBaris kedua\n");
        penulis.selesaikan().unwrap();
    }
    #[test]
    fn konfirmasi_melaporkan_kegagalan_worker() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let konfirmasi =
            penulis.kirim_batch_dengan_konfirmasi(vec!["Baris dengan\nkarakter terlarang".to_owned()]).unwrap();
        let hasil = konfirmasi.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(hasil.is_err());
        assert!(penulis.selesaikan().is_err());
    }
    #[test]
    fn batch_tidak_valid_tidak_ditulis_sebagian() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let konfirmasi = penulis
            .kirim_batch_dengan_konfirmasi(vec![
                "Baris pertama valid".to_owned(),
                "Baris kedua valid".to_owned(),
                "Baris\nketiga tidak valid".to_owned(),
            ])
            .unwrap();
        let hasil = konfirmasi.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(hasil.is_err());
        assert!(!direktori.path().join("scrollback.log").exists());
        assert!(penulis.selesaikan().is_err());
    }
}
