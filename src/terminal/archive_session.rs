/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive session
 * Purpose: Coordinates verified history archival for a terminal session
 */

use std::{thread, time::Duration};
use anyhow::{Result, bail, ensure};
use super::{HasilArsip, MotorTerminalVt, PengendaliArsip};
use super::archive_writer::{BATAS_BARIS_BATCH, BATAS_PANJANG_BARIS, BATAS_UKURAN_BATCH};

pub trait MotorArsip {
    fn siapkan_batch_arsip(&self, jumlah: usize) -> Vec<String>;
    fn generasi_riwayat(&self) -> u64;
    fn konfirmasi_batch_arsip_terverifikasi(&mut self, generasi: u64, baris: &[String]) -> bool;
}

impl MotorArsip for MotorTerminalVt {
    fn siapkan_batch_arsip(&self, jumlah: usize) -> Vec<String> {
        MotorTerminalVt::siapkan_batch_arsip(self, jumlah)
    }
    fn generasi_riwayat(&self) -> u64 {
        MotorTerminalVt::generasi_riwayat(self)
    }
    fn konfirmasi_batch_arsip_terverifikasi(&mut self, generasi: u64, baris: &[String]) -> bool {
        MotorTerminalVt::konfirmasi_batch_arsip_terverifikasi(self, generasi, baris)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum HasilArsipSesi {
    Tersimpan(usize),
    Dihentikan(String),
}

pub struct PengarsipSesi {
    pengendali: PengendaliArsip,
    generasi_tertunda: Option<u64>,
    kesalahan: Option<String>,
}

impl PengarsipSesi {
    pub fn baru(pengendali: PengendaliArsip) -> Self {
        Self { pengendali, generasi_tertunda: None, kesalahan: None }
    }
    pub fn kesalahan(&self) -> Option<&str> {
        self.kesalahan.as_deref()
    }
    pub fn ada_batch_tertunda(&self) -> bool {
        self.generasi_tertunda.is_some()
    }
    pub fn kirim_dari_motor(&mut self, motor: &impl MotorArsip, jumlah: usize) -> Result<bool> {
        ensure!(self.kesalahan.is_none(), "Pengarsipan sesi telah dihentikan");
        if self.ada_batch_tertunda() {
            return Ok(false);
        }
        let baris = motor.siapkan_batch_arsip(jumlah);
        if baris.is_empty() {
            return Ok(false);
        }
        let generasi = motor.generasi_riwayat();
        match self.pengendali.kirim_batch(baris) {
            Ok(true) => {
                self.generasi_tertunda = Some(generasi);
                Ok(true)
            }
            Ok(false) => Ok(false),
            Err(kesalahan) => {
                self.kesalahan = Some(format!("{kesalahan:#}"));
                Err(kesalahan)
            }
        }
    }
    pub fn periksa(&mut self, motor: &mut impl MotorArsip) -> Option<HasilArsipSesi> {
        let hasil = self.pengendali.periksa()?;
        let generasi = self.generasi_tertunda.take();
        match hasil {
            HasilArsip::Tersimpan(baris) => {
                let sesuai =
                    generasi.is_some_and(|generasi| motor.konfirmasi_batch_arsip_terverifikasi(generasi, &baris));
                if sesuai {
                    Some(HasilArsipSesi::Tersimpan(baris.len()))
                } else {
                    Some(self.hentikan("Snapshot riwayat berubah setelah penulisan arsip"))
                }
            }
            HasilArsip::Gagal(pesan) => Some(self.hentikan(pesan)),
        }
    }
    fn hentikan(&mut self, pesan: impl Into<String>) -> HasilArsipSesi {
        let pesan = pesan.into();
        self.kesalahan = Some(pesan.clone());
        HasilArsipSesi::Dihentikan(pesan)
    }
    fn kirim_snapshot_akhir(&mut self, snapshot: Vec<String>) -> Result<()> {
        ensure!(
            self.kesalahan.is_none() && self.pengendali.kesalahan().is_none(),
            "Pengarsipan sebelumnya gagal; snapshot akhir tidak dikirim"
        );
        ensure!(!self.ada_batch_tertunda() && !self.pengendali.ada_batch_tertunda(), "Batch sebelumnya belum selesai");
        ensure!(
            snapshot.iter().all(|teks| {
                teks.len() <= BATAS_PANJANG_BARIS
                    && !teks.chars().any(|karakter| karakter.is_control() && karakter != '\t')
            }),
            "Snapshot akhir mengandung baris tidak valid"
        );
        let mut batch = Vec::new();
        let mut ukuran = 0usize;
        for teks in snapshot {
            if !batch.is_empty() && (batch.len() == BATAS_BARIS_BATCH || ukuran + teks.len() > BATAS_UKURAN_BATCH) {
                self.kirim_batch_akhir(std::mem::take(&mut batch))?;
                ukuran = 0;
            }
            ukuran += teks.len();
            batch.push(teks);
        }
        if !batch.is_empty() {
            self.kirim_batch_akhir(batch)?;
        }
        Ok(())
    }
    fn kirim_batch_akhir(&mut self, baris: Vec<String>) -> Result<()> {
        ensure!(self.pengendali.kirim_batch(baris)?, "Batch akhir tidak dapat dikirim");
        loop {
            match self.pengendali.periksa() {
                Some(HasilArsip::Tersimpan(_)) => return Ok(()),
                Some(HasilArsip::Gagal(pesan)) => {
                    bail!("Gagal menyimpan snapshot akhir: {pesan}")
                }
                None => thread::sleep(Duration::from_millis(1)),
            }
        }
    }
    pub fn selesaikan_dengan_snapshot(mut self, snapshot: Vec<String>) -> Result<()> {
        let hasil_snapshot = self.kirim_snapshot_akhir(snapshot);
        let hasil_penulis = self.pengendali.selesaikan();
        hasil_snapshot?;
        hasil_penulis
    }
    pub fn selesaikan(self) -> Result<()> {
        self.pengendali.selesaikan()
    }
}

#[cfg(test)]
mod pengujian {
    use std::{fs, thread, time::{Duration, Instant}};
    use super::*;
    use crate::terminal::{ArsipRiwayat, PenulisArsip};
    fn motor_dengan_riwayat() -> MotorTerminalVt {
        let mut motor =
            MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(6)).expect("Motor VT tidak tersedia");
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        motor
    }
    fn buat_pengarsip(direktori: &std::path::Path) -> PengarsipSesi {
        let arsip = ArsipRiwayat::baru(direktori).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let pengendali = PengendaliArsip::baru(penulis);
        PengarsipSesi::baru(pengendali)
    }
    fn tunggu_hasil(pengarsip: &mut PengarsipSesi, motor: &mut impl MotorArsip) -> HasilArsipSesi {
        let batas = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(hasil) = pengarsip.periksa(motor) {
                return hasil;
            }
            assert!(Instant::now() < batas, "Konfirmasi arsip tidak diterima dalam 10 detik");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn finalisasi_tanpa_duplikasi() {
        let direktori = tempfile::tempdir().unwrap();
        let mut motor = motor_dengan_riwayat();
        let mut pengarsip = buat_pengarsip(direktori.path());
        assert!(pengarsip.kirim_dari_motor(&motor, 2).unwrap());
        assert_eq!(tunggu_hasil(&mut pengarsip, &mut motor), HasilArsipSesi::Tersimpan(2));
        let sebelum = motor.semua_baris();
        let snapshot = motor.salin_riwayat_akhir().unwrap();
        assert_eq!(snapshot, vec!["three", "four"]);
        pengarsip.selesaikan_dengan_snapshot(snapshot).unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["one", "two", "three", "four"]);
        assert_eq!(motor.semua_baris(), sebelum);
    }
    #[test]
    fn finalisasi_melampaui_batas_batch() {
        let direktori = tempfile::tempdir().unwrap();
        let pengarsip = buat_pengarsip(direktori.path());
        let snapshot: Vec<String> = (0..150).map(|indeks| format!("baris-{indeks:03}:{}", "X".repeat(2_000))).collect();
        pengarsip.selesaikan_dengan_snapshot(snapshot.clone()).unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert_eq!(arsip.baca_baris_terakhir(200).unwrap(), snapshot);
    }
    #[test]
    fn menyimpan_dan_memangkas_snapshot_valid() {
        let direktori = tempfile::tempdir().unwrap();
        let mut motor = motor_dengan_riwayat();
        let mut pengarsip = buat_pengarsip(direktori.path());
        assert!(pengarsip.kirim_dari_motor(&motor, 2).unwrap());
        assert_eq!(tunggu_hasil(&mut pengarsip, &mut motor), HasilArsipSesi::Tersimpan(2));
        assert_eq!(motor.siapkan_batch_arsip(2), vec!["three", "four"]);
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, "one\ntwo\n");
        pengarsip.selesaikan().unwrap();
    }
    #[test]
    fn mencegah_batch_ganda_saat_tertunda() {
        let direktori = tempfile::tempdir().unwrap();
        let mut motor = motor_dengan_riwayat();
        let mut pengarsip = buat_pengarsip(direktori.path());
        assert!(pengarsip.kirim_dari_motor(&motor, 2).unwrap());
        assert!(pengarsip.ada_batch_tertunda());
        assert!(!pengarsip.kirim_dari_motor(&motor, 2).unwrap());
        assert_eq!(tunggu_hasil(&mut pengarsip, &mut motor), HasilArsipSesi::Tersimpan(2));
        assert!(!pengarsip.ada_batch_tertunda());
        pengarsip.selesaikan().unwrap();
    }
    #[test]
    fn menghentikan_pengarsipan_jika_snapshot_berubah() {
        let direktori = tempfile::tempdir().unwrap();
        let mut motor = motor_dengan_riwayat();
        let mut pengarsip = buat_pengarsip(direktori.path());
        let batch_awal = motor.siapkan_batch_arsip(2);
        assert!(pengarsip.kirim_dari_motor(&motor, 2).unwrap());
        motor.terima(b"seven\r\n");
        let jumlah_sebelum = motor.jumlah_baris_riwayat();
        assert!(matches!(tunggu_hasil(&mut pengarsip, &mut motor), HasilArsipSesi::Dihentikan(_)));
        assert_eq!(motor.jumlah_baris_riwayat(), jumlah_sebelum);
        assert!(pengarsip.kesalahan().is_some());
        assert!(pengarsip.kirim_dari_motor(&motor, 2).is_err());
        let isi = fs::read_to_string(direktori.path().join("scrollback.log")).unwrap();
        assert_eq!(isi, format!("{}\n{}\n", batch_awal[0], batch_awal[1]));
        pengarsip.selesaikan().unwrap();
    }
    #[test]
    fn rel002e1_arsip_disk_motor_vt() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengarsip = buat_pengarsip(direktori.path());
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(12, 1, Some(2)).unwrap();
        motor.terima("A界\r\nB\r\nC".as_bytes());
        assert!(motor.cadangkan_riwayat_sebelum_output(64));
        motor.terima(b"\r\nD\r\nE");
        assert!(pengarsip.kirim_dari_motor(&motor, 2).unwrap());
        assert_eq!(motor.siapkan_batch_arsip(64), ["A界", "B", "C", "D"]);
        assert_eq!(tunggu_hasil(&mut pengarsip, &mut motor), HasilArsipSesi::Tersimpan(2));
        assert_eq!(motor.siapkan_batch_arsip(64), ["C", "D"]);
        pengarsip.selesaikan_dengan_snapshot(motor.salin_riwayat_akhir().unwrap()).unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let mut baris = arsip.baca_baris_terakhir(64).unwrap();
        baris.extend(motor.baris_layar());
        assert_eq!(baris, ["A界", "B", "C", "D", "E"]);
    }
    #[test]
    fn rel002e1_arsip_disk_generasi_basi() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pengarsip = buat_pengarsip(direktori.path());
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(12, 1, Some(4)).unwrap();
        motor.terima(b"A\r\nB\r\nC");
        assert!(pengarsip.kirim_dari_motor(&motor, 1).unwrap());
        motor.terima(b"\r\nD");
        let sebelum = motor.semua_baris();
        assert!(matches!(tunggu_hasil(&mut pengarsip, &mut motor), HasilArsipSesi::Dihentikan(_)));
        assert_eq!(motor.semua_baris(), sebelum);
        assert!(pengarsip.kesalahan().is_some());
        pengarsip.selesaikan().unwrap();
    }
}
