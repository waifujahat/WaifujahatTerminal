/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive controller
 * Purpose: Coordinates archive batches and asynchronous acknowledgments
 */

use std::sync::mpsc::{Receiver, TryRecvError};
use anyhow::{Result, ensure};
use super::PenulisArsip;

#[derive(Debug, PartialEq, Eq)]
pub enum HasilArsip {
    Tersimpan(Vec<String>),
    Gagal(String),
}

struct BatchTertunda {
    baris: Vec<String>,
    konfirmasi: Receiver<std::result::Result<(), String>>,
}

pub struct PengendaliArsip {
    penulis: PenulisArsip,
    tertunda: Option<BatchTertunda>,
    kesalahan: Option<String>,
}

impl PengendaliArsip {
    pub fn baru(penulis: PenulisArsip) -> Self {
        Self { penulis, tertunda: None, kesalahan: None }
    }
    pub fn ada_batch_tertunda(&self) -> bool {
        self.tertunda.is_some()
    }
    pub fn kesalahan(&self) -> Option<&str> {
        self.kesalahan.as_deref()
    }
    pub fn kirim_batch(&mut self, baris: Vec<String>) -> Result<bool> {
        ensure!(self.kesalahan.is_none(), "Pengendali arsip tidak dapat digunakan setelah gagal");
        if self.tertunda.is_some() {
            return Ok(false);
        }
        let konfirmasi = self.penulis.kirim_batch_dengan_konfirmasi(baris.clone())?;
        self.tertunda = Some(BatchTertunda { baris, konfirmasi });
        Ok(true)
    }
    pub fn periksa(&mut self) -> Option<HasilArsip> {
        let hasil = match self.tertunda.as_ref()?.konfirmasi.try_recv() {
            Ok(Ok(())) => Ok(()),
            Ok(Err(pesan)) => Err(pesan),
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("Kanal konfirmasi arsip terputus".to_owned()),
        };
        let tertunda = self.tertunda.take()?;
        match hasil {
            Ok(()) => Some(HasilArsip::Tersimpan(tertunda.baris)),
            Err(pesan) => {
                self.kesalahan = Some(pesan.clone());
                Some(HasilArsip::Gagal(pesan))
            }
        }
    }
    pub fn selesaikan(self) -> Result<()> {
        self.penulis.selesaikan()
    }
}

#[cfg(test)]
mod pengujian {
    use std::{fs, thread, time::{Duration, Instant}};
    use super::*;
    use crate::terminal::ArsipRiwayat;
    fn tunggu_hasil(pengendali: &mut PengendaliArsip) -> HasilArsip {
        let batas = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(hasil) = pengendali.periksa() {
                return hasil;
            }
            assert!(Instant::now() < batas, "Konfirmasi arsip tidak diterima dalam 10 detik");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn menerima_konfirmasi_setelah_penulisan() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let mut pengendali = PengendaliArsip::baru(penulis);
        let baris = vec!["PowerShell".to_owned(), "SSH".to_owned()];
        assert!(pengendali.kirim_batch(baris.clone()).unwrap());
        assert!(pengendali.ada_batch_tertunda());
        let hasil = tunggu_hasil(&mut pengendali);
        assert_eq!(hasil, HasilArsip::Tersimpan(baris));
        assert!(!pengendali.ada_batch_tertunda());
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, "PowerShell\nSSH\n");
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn menolak_batch_kedua_selama_menunggu_konfirmasi() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let mut pengendali = PengendaliArsip::baru(penulis);
        assert!(pengendali.kirim_batch(vec!["Pertama".to_owned()]).unwrap());
        assert!(!pengendali.kirim_batch(vec!["Kedua".to_owned()]).unwrap());
        assert_eq!(tunggu_hasil(&mut pengendali), HasilArsip::Tersimpan(vec!["Pertama".to_owned()]));
        assert!(pengendali.kirim_batch(vec!["Kedua".to_owned()]).unwrap());
        assert_eq!(tunggu_hasil(&mut pengendali), HasilArsip::Tersimpan(vec!["Kedua".to_owned()]));
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn menghentikan_pengiriman_setelah_kegagalan() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let mut pengendali = PengendaliArsip::baru(penulis);
        assert!(pengendali.kirim_batch(vec!["Baris\nterlarang".to_owned()]).unwrap());
        assert!(matches!(tunggu_hasil(&mut pengendali), HasilArsip::Gagal(_)));
        assert!(pengendali.kesalahan().is_some());
        assert!(pengendali.kirim_batch(vec!["Baris berikutnya".to_owned()]).is_err());
        assert!(pengendali.selesaikan().is_err());
    }
}
