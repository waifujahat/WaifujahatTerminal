/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Persistent history archive
 * Purpose: Stores terminal history with bounded disk
 */

use std::{
    collections::VecDeque,
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};

const BATAS_BERKAS_DEFAULT: u64 = 4 * 1024 * 1024;
const JUMLAH_BERKAS_DEFAULT: usize = 4;

#[derive(Clone)]
pub struct ArsipRiwayat {
    direktori: PathBuf,
    batas_berkas: u64,
    jumlah_berkas: usize,
}

impl ArsipRiwayat {
    pub fn baru(direktori: impl Into<PathBuf>) -> Result<Self> {
        Self::dengan_batas(direktori, BATAS_BERKAS_DEFAULT, JUMLAH_BERKAS_DEFAULT)
    }
    fn dengan_batas(direktori: impl Into<PathBuf>, batas_berkas: u64, jumlah_berkas: usize) -> Result<Self> {
        ensure!(batas_berkas > 0, "Batas arsip harus lebih dari nol");
        ensure!((1..=32).contains(&jumlah_berkas), "Jumlah berkas arsip tidak valid");
        let direktori = direktori.into();
        ensure!(direktori.is_absolute(), "Direktori arsip harus menggunakan jalur absolut");
        fs::create_dir_all(&direktori).context("Gagal membuat direktori arsip riwayat")?;
        Ok(Self { direktori, batas_berkas, jumlah_berkas })
    }
    pub fn direktori(&self) -> &Path {
        &self.direktori
    }
    fn jalur_berkas(&self, indeks: usize) -> PathBuf {
        if indeks == 0 {
            self.direktori.join("scrollback.log")
        } else {
            self.direktori.join(format!("scrollback.{indeks}.log"))
        }
    }
    fn ukuran_baris_tervalidasi(&self, teks: &str) -> Result<u64> {
        ensure!(
            !teks.chars().any(|karakter| karakter.is_control() && karakter != '\t'),
            "Baris arsip mengandung karakter kontrol"
        );
        let ukuran = u64::try_from(teks.len())?.checked_add(1).context("Ukuran baris arsip tidak valid")?;
        ensure!(ukuran <= self.batas_berkas, "Baris arsip melebihi batas ukuran berkas");
        Ok(ukuran)
    }
    pub(super) fn validasi_batch(&self, baris: &[String]) -> Result<()> {
        ensure!(!baris.is_empty(), "Kumpulan baris arsip kosong");
        for teks in baris {
            self.ukuran_baris_tervalidasi(teks)?;
        }
        Ok(())
    }
    pub fn simpan_baris(&self, teks: &str) -> Result<()> {
        let ukuran_baris = self.ukuran_baris_tervalidasi(teks)?;
        let jalur = self.jalur_berkas(0);
        let ukuran_sekarang = match fs::metadata(&jalur) {
            Ok(metadata) => metadata.len(),
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => 0,
            Err(kesalahan) => {
                return Err(kesalahan).context("Gagal membaca ukuran arsip");
            }
        };
        if ukuran_sekarang.saturating_add(ukuran_baris) > self.batas_berkas {
            self.rotasi()?;
        }
        let mut berkas =
            OpenOptions::new().create(true).append(true).open(&jalur).context("Gagal membuka arsip riwayat")?;
        berkas.write_all(teks.as_bytes()).context("Gagal menulis teks arsip")?;
        berkas.write_all(b"\n").context("Gagal mengakhiri baris arsip")?;
        Ok(())
    }
    pub(crate) fn kunjungi_baris(&self, mut fungsi: impl FnMut(&str) -> Result<bool>) -> Result<bool> {
        for indeks in (0..self.jumlah_berkas).rev() {
            let jalur = self.jalur_berkas(indeks);
            let metadata = match fs::symlink_metadata(&jalur) {
                Ok(metadata) => metadata,
                Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => continue,
                Err(kesalahan) => {
                    return Err(kesalahan).with_context(|| format!("Gagal memeriksa arsip {}", jalur.display()));
                }
            };
            ensure!(metadata.is_file() && !metadata.file_type().is_symlink(), "Berkas arsip tidak valid");
            ensure!(metadata.len() <= self.batas_berkas, "Ukuran berkas arsip melebihi batas");
            let berkas = File::open(&jalur).with_context(|| format!("Gagal membuka arsip {}", jalur.display()))?;
            let metadata = berkas.metadata()?;
            ensure!(metadata.is_file(), "Berkas arsip tidak valid");
            ensure!(metadata.len() <= self.batas_berkas, "Ukuran berkas arsip melebihi batas");
            let batas = self.batas_berkas.checked_add(1).context("Batas arsip tidak valid")?;
            let mut pembaca = BufReader::new(berkas.take(batas));
            let mut sisa = self.batas_berkas;
            let mut baris = String::new();
            loop {
                baris.clear();
                let ukuran = pembaca.read_line(&mut baris)
                    .with_context(|| format!("Gagal membaca arsip {}", jalur.display()))?;
                if ukuran == 0 {
                    break;
                }
                sisa = sisa.checked_sub(ukuran as u64).context("Ukuran berkas arsip melebihi batas")?;
                if baris.ends_with('\n') {
                    baris.pop();
                    if baris.ends_with('\r') {
                        baris.pop();
                    }
                }
                if !fungsi(&baris)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
    pub fn jumlah_baris_tersedia(&self) -> Result<usize> {
        let mut jumlah = 0usize;
        self.kunjungi_baris(|_| {
            jumlah = jumlah.checked_add(1).context("Jumlah baris arsip melebihi kapasitas")?;
            Ok(true)
        })?;
        Ok(jumlah)
    }
    pub fn baca_baris_terakhir(&self, batas: usize) -> Result<Vec<String>> {
        const BATAS_PEMBACAAN: usize = 10_000;
        ensure!(batas <= BATAS_PEMBACAAN, "Jumlah baris pembacaan melebihi batas");
        if batas == 0 {
            return Ok(Vec::new());
        }
        let mut hasil = VecDeque::new();
        self.kunjungi_baris(|baris| {
            if hasil.len() == batas {
                hasil.pop_front();
            }
            hasil.push_back(baris.to_owned());
            Ok(true)
        })?;
        Ok(hasil.into_iter().collect())
    }
    pub fn sinkronkan(&self) -> Result<()> {
        let jalur = self.jalur_berkas(0);
        let berkas = OpenOptions::new().write(true).open(&jalur).context("Gagal membuka arsip untuk sinkronisasi")?;
        berkas.sync_all().context("Gagal menyinkronkan arsip ke disk")
    }
    fn rotasi(&self) -> Result<()> {
        self.sinkronkan()?;
        self.hapus_jika_ada(self.jumlah_berkas - 1)?;
        for indeks in (1..self.jumlah_berkas).rev() {
            let sumber = self.jalur_berkas(indeks - 1);
            let tujuan = self.jalur_berkas(indeks);
            match fs::rename(&sumber, &tujuan) {
                Ok(()) => {}
                Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => {}
                Err(kesalahan) => {
                    return Err(kesalahan).with_context(|| format!("Gagal merotasi arsip {indeks}"));
                }
            }
        }
        Ok(())
    }
    pub fn hapus_semua_berkas(&self) -> Result<()> {
        for indeks in 0..self.jumlah_berkas {
            self.hapus_jika_ada(indeks)?;
        }
        Ok(())
    }
    fn hapus_jika_ada(&self, indeks: usize) -> Result<()> {
        match fs::remove_file(self.jalur_berkas(indeks)) {
            Ok(()) => Ok(()),
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => Ok(()),
            Err(kesalahan) => Err(kesalahan).context("Gagal menghapus arsip terlama"),
        }
    }
}

#[cfg(test)]
mod pengujian {
    use super::*;
    #[test]
    fn semua_pembacaan_menolak_arsip_melebihi_batas() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(direktori.path(), 4, 1).unwrap();
        fs::write(arsip.jalur_berkas(0), "abcd\n").unwrap();
        assert!(arsip.kunjungi_baris(|_| panic!("Baris berlebih tidak boleh diteruskan")).is_err());
        assert!(arsip.jumlah_baris_tersedia().is_err());
        assert!(arsip.baca_baris_terakhir(1).is_err());
        fs::write(arsip.jalur_berkas(0), "a\r\nb").unwrap();
        assert_eq!(arsip.jumlah_baris_tersedia().unwrap(), 2);
        assert_eq!(arsip.baca_baris_terakhir(2).unwrap(), vec!["a", "b"]);
    }
    #[test]
    fn pembacaan_menolak_pertumbuhan_arsip_saat_dibaca() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(direktori.path(), 4, 1).unwrap();
        let jalur = arsip.jalur_berkas(0);
        fs::write(&jalur, "a\n").unwrap();
        let mut jumlah = 0;
        let hasil = arsip.kunjungi_baris(|baris| {
            assert_eq!(baris, "a");
            jumlah += 1;
            OpenOptions::new().append(true).open(&jalur)?.write_all(b"bbb\n")?;
            Ok(true)
        });
        assert!(hasil.is_err());
        assert_eq!(jumlah, 1);
    }
    #[test]
    fn penghapusan_menghapus_rotasi_tanpa_menyentuh_berkas_lain() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(direktori.path(), 6, 3).unwrap();
        for baris in ["AAAA", "BBBB", "CCCC", "DDDD"] {
            arsip.simpan_baris(baris).unwrap();
        }
        for indeks in 0..3 {
            assert!(arsip.jalur_berkas(indeks).exists());
        }
        let bukan_arsip = direktori.path().join("konfigurasi.txt");
        fs::write(&bukan_arsip, "tetap ada").unwrap();
        arsip.hapus_semua_berkas().unwrap();
        for indeks in 0..3 {
            assert!(!arsip.jalur_berkas(indeks).exists());
        }
        assert_eq!(fs::read_to_string(&bukan_arsip).unwrap(), "tetap ada");
        assert!(arsip.baca_baris_terakhir(10).unwrap().is_empty());
        arsip.simpan_baris("EEEE").unwrap();
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["EEEE"]);
    }
    #[test]
    fn penghapusan_idempoten_pada_arsip_kosong() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        arsip.hapus_semua_berkas().unwrap();
        arsip.hapus_semua_berkas().unwrap();
        assert_eq!(fs::read_dir(direktori.path()).unwrap().count(), 0);
    }
    #[test]
    fn menyimpan_baris_unicode() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        arsip.simpan_baris("Terminal 日本語 ✓").unwrap();
        assert_eq!(arsip.baca_baris_terakhir(1).unwrap(), vec!["Terminal 日本語 ✓"]);
    }
    #[test]
    fn merotasi_arsip_berdasarkan_ukuran() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(direktori.path(), 6, 3).unwrap();
        for baris in ["AAAA", "BBBB", "CCCC", "DDDD"] {
            arsip.simpan_baris(baris).unwrap();
        }
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["BBBB", "CCCC", "DDDD"]);
    }
    #[test]
    fn menolak_baris_melebihi_batas() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(direktori.path(), 4, 2).unwrap();
        assert!(arsip.simpan_baris("ABCD").is_err());
        assert!(!direktori.path().join("scrollback.log").exists());
    }
    #[test]
    fn menolak_karakter_kontrol() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert!(arsip.simpan_baris("Baris\nterlarang").is_err());
        assert!(arsip.simpan_baris("Baris\rterlarang").is_err());
        assert!(arsip.simpan_baris("Baris\tvalid").is_ok());
    }
    #[test]
    fn mempertahankan_arsip_setelah_dibuka_kembali() {
        let direktori = tempfile::tempdir().unwrap();
        {
            let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
            arsip.simpan_baris("Baris pertama").unwrap();
        }
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        arsip.simpan_baris("Baris kedua").unwrap();
        assert_eq!(arsip.baca_baris_terakhir(2).unwrap(), vec!["Baris pertama", "Baris kedua"]);
    }
    #[test]
    fn membaca_arsip_dalam_urutan_kronologis() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(direktori.path(), 6, 3).unwrap();
        for baris in ["AAAA", "BBBB", "CCCC", "DDDD"] {
            arsip.simpan_baris(baris).unwrap();
        }
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), vec!["BBBB", "CCCC", "DDDD"]);
        assert_eq!(arsip.baca_baris_terakhir(2).unwrap(), vec!["CCCC", "DDDD"]);
    }
    #[test]
    fn pembacaan_arsip_kosong_dan_batas() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert!(arsip.baca_baris_terakhir(5).unwrap().is_empty());
        assert!(arsip.baca_baris_terakhir(0).unwrap().is_empty());
        assert!(arsip.baca_baris_terakhir(10_001).is_err());
        arsip.simpan_baris("日本語 ✓").unwrap();
        assert_eq!(arsip.baca_baris_terakhir(1).unwrap(), vec!["日本語 ✓"]);
    }
    #[test]
    fn menyinkronkan_arsip_setelah_penulisan() {
        let direktori = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        assert!(arsip.sinkronkan().is_err());
        arsip.simpan_baris("Riwayat tersimpan").unwrap();
        assert!(arsip.sinkronkan().is_ok());
        assert_eq!(arsip.baca_baris_terakhir(1).unwrap(), vec!["Riwayat tersimpan"]);
    }
}

#[cfg(test)]
mod pengujian_jumlah_arsip {
    use super::ArsipRiwayat;
    use std::fs;
    #[test]
    fn menghitung_arsip_kosong_unicode_dan_baris_kosong() {
        let sementara = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(sementara.path()).unwrap();
        assert_eq!(arsip.jumlah_baris_tersedia().unwrap(), 0);
        arsip.simpan_baris("日本語").unwrap();
        arsip.simpan_baris("").unwrap();
        assert_eq!(arsip.jumlah_baris_tersedia().unwrap(), 2);
    }
    #[test]
    fn menghitung_hanya_baris_yang_bertahan_setelah_rotasi() {
        let sementara = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::dengan_batas(sementara.path(), 6, 3).unwrap();
        for baris in ["AAAA", "BBBB", "CCCC", "DDDD"] {
            arsip.simpan_baris(baris).unwrap();
        }
        assert_eq!(arsip.jumlah_baris_tersedia().unwrap(), 3);
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), ["BBBB", "CCCC", "DDDD"]);
    }
    #[test]
    fn baris_terakhir_tanpa_newline_tetap_dihitung() {
        let sementara = tempfile::tempdir().unwrap();
        let arsip = ArsipRiwayat::baru(sementara.path()).unwrap();
        fs::write(sementara.path().join("scrollback.log"), b"lengkap\ntanpa-newline").unwrap();
        assert_eq!(arsip.jumlah_baris_tersedia().unwrap(), 2);
        assert_eq!(arsip.baca_baris_terakhir(10).unwrap(), ["lengkap", "tanpa-newline"]);
    }
}
