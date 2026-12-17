/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / Archive viewport reader
 * Purpose: Reads bounded archive history outside the UI thread
 */

use std::{sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError}, thread};
use anyhow::{Context, Result, anyhow, ensure};
use super::PenyimpananArsip;

const BATAS_BACA: usize = 512;

struct PermintaanPembacaan {
    nomor: u64,
    identitas: String,
    batas: usize,
    lewati_terakhir: usize,
}

#[derive(Debug)]
pub struct HasilPembacaanViewport {
    pub nomor: u64,
    pub baris: Result<Vec<String>>,
}

pub struct PembacaViewportArsip {
    pengirim: SyncSender<PermintaanPembacaan>,
    penerima: Receiver<HasilPembacaanViewport>,
    sedang_membaca: bool,
}

impl PembacaViewportArsip {
    pub fn baru(penyimpanan: PenyimpananArsip) -> Result<Self> {
        let (pengirim, penerima_permintaan) = mpsc::sync_channel::<PermintaanPembacaan>(1);
        let (pengirim_hasil, penerima) = mpsc::sync_channel::<HasilPembacaanViewport>(1);
        thread::Builder::new()
            .name("waifujahat-pembaca-arsip".to_owned())
            .spawn(move || {
                while let Ok(permintaan) = penerima_permintaan.recv() {
                    let baris = penyimpanan.baca_rentang_jauh_rantai(
                        &permintaan.identitas,
                        permintaan.lewati_terakhir,
                        permintaan.batas,
                    );
                    let hasil = HasilPembacaanViewport { nomor: permintaan.nomor, baris };
                    if pengirim_hasil.send(hasil).is_err() {
                        break;
                    }
                    penyimpanan.beri_sinyal_runtime();
                }
            })
            .context("Gagal membuat pekerja pembacaan arsip")?;
        Ok(Self { pengirim, penerima, sedang_membaca: false })
    }
    pub fn minta(&mut self, nomor: u64, identitas: &str, batas: usize) -> Result<bool> {
        self.minta_rentang(nomor, identitas, 0, batas)
    }
    pub fn minta_rentang(&mut self, nomor: u64, identitas: &str, lewati_terakhir: usize, batas: usize) -> Result<bool> {
        ensure!(PenyimpananArsip::identitas_valid(identitas), "Identitas arsip tidak valid");
        ensure!((1..=BATAS_BACA).contains(&batas), "Jumlah baris pembacaan tidak valid");
        ensure!(lewati_terakhir.checked_add(batas).is_some(), "Rentang pembacaan arsip tidak valid");
        if self.sedang_membaca {
            return Ok(false);
        }
        let permintaan = PermintaanPembacaan { nomor, identitas: identitas.to_owned(), batas, lewati_terakhir };
        match self.pengirim.try_send(permintaan) {
            Ok(()) => {
                self.sedang_membaca = true;
                Ok(true)
            }
            Err(TrySendError::Full(_)) => Ok(false),
            Err(TrySendError::Disconnected(_)) => Err(anyhow!("Pekerja pembacaan arsip terputus")),
        }
    }
    pub fn periksa(&mut self) -> Result<Option<HasilPembacaanViewport>> {
        match self.penerima.try_recv() {
            Ok(hasil) => {
                self.sedang_membaca = false;
                Ok(Some(hasil))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(anyhow!("Saluran hasil pembacaan arsip terputus")),
        }
    }
}

#[cfg(test)]
mod pengujian {
    use std::{thread, time::{Duration, Instant}};
    use super::{HasilPembacaanViewport, PembacaViewportArsip, PenyimpananArsip};
    fn tunggu_hasil(pembaca: &mut PembacaViewportArsip) -> HasilPembacaanViewport {
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(hasil) = pembaca.periksa().unwrap() {
                return hasil;
            }
            assert!(Instant::now() < batas, "Pembacaan arsip tidak selesai");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn pembacaan_asinkron_mempertahankan_urutan() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let identitas = arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        for baris in ["pertama", "kedua", "ketiga"] {
            arsip.simpan_baris(baris).unwrap();
        }
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta(7, &identitas, 2).unwrap());
        let hasil = tunggu_hasil(&mut pembaca);
        assert_eq!(hasil.nomor, 7);
        assert_eq!(hasil.baris.unwrap(), ["kedua", "ketiga"]);
    }
    #[test]
    fn permintaan_kedua_menunggu_hasil_pertama() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let identitas = arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        arsip.simpan_baris("terminal").unwrap();
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta(1, &identitas, 1).unwrap());
        assert!(!pembaca.minta(2, &identitas, 1).unwrap());
        let pertama = tunggu_hasil(&mut pembaca);
        assert_eq!(pertama.nomor, 1);
        assert_eq!(pertama.baris.unwrap(), ["terminal"]);
        assert!(pembaca.minta(2, &identitas, 1).unwrap());
        let kedua = tunggu_hasil(&mut pembaca);
        assert_eq!(kedua.nomor, 2);
        assert_eq!(kedua.baris.unwrap(), ["terminal"]);
    }
    #[test]
    fn menolak_identitas_dan_batas_tidak_valid() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta(1, "../rahasia", 2).is_err());
        assert!(pembaca.minta(2, "session-Valid", 0).is_err());
        assert!(pembaca.minta(3, "session-Valid", 513).is_err());
    }
    #[test]
    fn kegagalan_disk_dikembalikan_sebagai_hasil() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta(12, "session-TidakAda", 4).unwrap());
        let hasil = tunggu_hasil(&mut pembaca);
        assert_eq!(hasil.nomor, 12);
        assert!(hasil.baris.is_err());
    }
}

#[cfg(test)]
mod pengujian_halaman {
    use std::{thread, time::{Duration, Instant}};
    use super::{HasilPembacaanViewport, PembacaViewportArsip, PenyimpananArsip};
    use crate::terminal::ArsipRiwayat;
    fn identitas(arsip: &ArsipRiwayat) -> String {
        arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned()
    }
    fn tunggu(pembaca: &mut PembacaViewportArsip) -> HasilPembacaanViewport {
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(hasil) = pembaca.periksa().unwrap() {
                return hasil;
            }
            assert!(Instant::now() < batas, "Pekerja tidak selesai");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn membaca_halaman_tengah_dan_terbaru() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        for indeks in 0..6 {
            arsip.simpan_baris(&format!("baris-{indeks}")).unwrap();
        }
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta_rentang(1, &id, 2, 2).unwrap());
        let hasil = tunggu(&mut pembaca);
        assert_eq!(hasil.nomor, 1);
        assert_eq!(hasil.baris.unwrap(), ["baris-2", "baris-3"]);
        assert!(pembaca.minta(2, &id, 2).unwrap());
        let hasil = tunggu(&mut pembaca);
        assert_eq!(hasil.nomor, 2);
        assert_eq!(hasil.baris.unwrap(), ["baris-4", "baris-5"]);
    }
    #[test]
    fn membaca_halaman_melintasi_rantai_sesi() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let lama = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        lama.simpan_baris("lama-0").unwrap();
        lama.simpan_baris("lama-1").unwrap();
        let baru = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        baru.simpan_baris("baru-0").unwrap();
        baru.simpan_baris("baru-1").unwrap();
        let id_lama = identitas(&lama);
        let id_baru = identitas(&baru);
        penyimpanan.simpan_induk_arsip(&id_baru, &id_lama).unwrap();
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta_rentang(7, &id_baru, 1, 2).unwrap());
        let hasil = tunggu(&mut pembaca);
        assert_eq!(hasil.nomor, 7);
        assert_eq!(hasil.baris.unwrap(), ["lama-1", "baru-0"]);
    }
    #[test]
    fn menolak_offset_dan_batas_tidak_valid() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta_rentang(1, "session-Sah123", usize::MAX, 2).is_err());
        assert!(pembaca.minta_rentang(2, "session-Sah123", usize::MAX - 1, 3).is_err());
        assert!(pembaca.minta_rentang(3, "session-Sah123", 0, 513).is_err());
    }
}
