/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Command lifecycle
 * Purpose: Manages command state, confirmation and execution duration
 */

use std::{collections::VecDeque, time::{Duration, Instant, SystemTime}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusPerintah {
    Siap,
    MenungguKonfirmasi,
    Berjalan { indeks_baris_awal: usize, mulai: Instant },
    SesiBerakhir,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AksiPengajuan {
    Konfirmasi,
    Jalankan,
    Abaikan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HasilEksekusi {
    Berjalan,
    Berhasil,
    Gagal,
    TidakDiketahui,
    Terhenti,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RekamanEksekusi {
    pub nomor: u64,
    pub indeks_baris_awal: usize,
    pub mulai: SystemTime,
    pub durasi: Option<Duration>,
    pub kode_keluar: Option<i32>,
    pub hasil: HasilEksekusi,
}

const BATAS_REKAMAN: usize = 128;

pub struct SiklusPerintah {
    status: StatusPerintah,
    konfirmasi_aktif: bool,
    durasi_terakhir: Option<Duration>,
    kode_keluar_terakhir: Option<i32>,
    nomor_eksekusi: u64,
    riwayat_eksekusi: VecDeque<RekamanEksekusi>,
}

impl SiklusPerintah {
    pub fn baru() -> Self { Self::baru_dengan_konfirmasi(true) }
    pub fn baru_dengan_konfirmasi(konfirmasi_aktif: bool) -> Self {
        Self {
            status: StatusPerintah::Siap,
            konfirmasi_aktif,
            durasi_terakhir: None,
            kode_keluar_terakhir: None,
            nomor_eksekusi: 0,
            riwayat_eksekusi: VecDeque::new(),
        }
    }
    pub fn kode_keluar_terakhir(&self) -> Option<i32> { self.kode_keluar_terakhir }
    pub fn status(&self) -> StatusPerintah { self.status }
    pub fn eksekusi_terakhir(&self) -> Option<&RekamanEksekusi> { self.riwayat_eksekusi.back() }
    pub fn riwayat_eksekusi(&self) -> impl DoubleEndedIterator<Item = &RekamanEksekusi> { self.riwayat_eksekusi.iter() }
    pub fn jumlah_eksekusi(&self) -> u64 { self.nomor_eksekusi }
    pub fn siap(&self) -> bool { self.status == StatusPerintah::Siap }
    pub fn berjalan(&self) -> bool {
        matches!(self.status, StatusPerintah::Berjalan { .. })
    }
    pub fn menunggu_konfirmasi(&self) -> bool { self.status == StatusPerintah::MenungguKonfirmasi }
    pub fn konfirmasi_aktif(&self) -> bool { self.konfirmasi_aktif }
    pub fn durasi_terakhir(&self) -> Option<Duration> { self.durasi_terakhir }
    pub fn indeks_baris_awal(&self) -> Option<usize> {
        match self.status {
            StatusPerintah::Berjalan { indeks_baris_awal, .. } => Some(indeks_baris_awal),
            _ => None,
        }
    }
    pub fn ubah_konfirmasi(&mut self) -> bool {
        if self.berjalan() || self.status == StatusPerintah::SesiBerakhir {
            return false;
        }
        self.konfirmasi_aktif = !self.konfirmasi_aktif;
        self.status = StatusPerintah::Siap;
        true
    }
    pub fn ajukan(&mut self) -> AksiPengajuan {
        if !self.siap() {
            return AksiPengajuan::Abaikan;
        }
        if !self.konfirmasi_aktif {
            return AksiPengajuan::Jalankan;
        }
        self.status = StatusPerintah::MenungguKonfirmasi;
        AksiPengajuan::Konfirmasi
    }
    pub fn selesaikan_konfirmasi(&mut self) -> bool {
        if !self.menunggu_konfirmasi() {
            return false;
        }
        self.status = StatusPerintah::Siap;
        true
    }
    pub fn mulai(&mut self, indeks_baris_awal: usize, waktu: Instant) -> bool {
        if !self.siap() {
            return false;
        }
        self.nomor_eksekusi = self.nomor_eksekusi.saturating_add(1);
        if self.riwayat_eksekusi.len() == BATAS_REKAMAN {
            self.riwayat_eksekusi.pop_front();
        }
        self.riwayat_eksekusi.push_back(RekamanEksekusi {
            nomor: self.nomor_eksekusi,
            indeks_baris_awal,
            mulai: SystemTime::now(),
            durasi: None,
            kode_keluar: None,
            hasil: HasilEksekusi::Berjalan,
        });
        self.status = StatusPerintah::Berjalan { indeks_baris_awal, mulai: waktu };
        true
    }
    pub fn selesai(&mut self, waktu: Instant) -> bool { self.selesai_dengan_kode(waktu, None) }
    pub fn selesai_dengan_kode(&mut self, waktu: Instant, kode_keluar: Option<i32>) -> bool {
        let StatusPerintah::Berjalan { mulai, .. } = self.status else {
            return false;
        };
        let durasi = waktu.saturating_duration_since(mulai);
        self.durasi_terakhir = Some(durasi);
        if let Some(terakhir) = self.riwayat_eksekusi.back_mut() {
            terakhir.durasi = Some(durasi);
            terakhir.kode_keluar = kode_keluar;
            terakhir.hasil = match kode_keluar {
                Some(0) => HasilEksekusi::Berhasil,
                Some(_) => HasilEksekusi::Gagal,
                None => HasilEksekusi::TidakDiketahui,
            };
        }
        self.kode_keluar_terakhir = kode_keluar;
        self.status = StatusPerintah::Siap;
        true
    }
    pub fn akhiri_sesi(&mut self) {
        if self.berjalan()
            && let Some(terakhir) = self.riwayat_eksekusi.back_mut()
        {
            terakhir.hasil = HasilEksekusi::Terhenti;
        }
        self.status = StatusPerintah::SesiBerakhir;
    }
}

#[cfg(test)]
mod pengujian_riwayat_eksekusi {
    use super::*;
    #[test]
    fn tanpa_perintah_tidak_memiliki_rekaman() {
        let siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        assert_eq!(siklus.jumlah_eksekusi(), 0);
        assert!(siklus.eksekusi_terakhir().is_none());
    }
    #[test]
    fn mencatat_perintah_berhasil_dengan_durasi() {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        let waktu = Instant::now();
        assert!(siklus.mulai(17, waktu));
        assert_eq!(siklus.eksekusi_terakhir().unwrap().hasil, HasilEksekusi::Berjalan);
        assert!(siklus.selesai_dengan_kode(waktu + Duration::from_secs(3), Some(0)));
        let rekaman = siklus.eksekusi_terakhir().unwrap();
        assert_eq!(rekaman.nomor, 1);
        assert_eq!(rekaman.indeks_baris_awal, 17);
        assert_eq!(rekaman.durasi, Some(Duration::from_secs(3)));
        assert_eq!(rekaman.kode_keluar, Some(0));
        assert_eq!(rekaman.hasil, HasilEksekusi::Berhasil);
    }
    #[test]
    fn membedakan_kode_gagal_dan_kode_tidak_diketahui() {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        let waktu = Instant::now();
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai_dengan_kode(waktu, Some(101)));
        assert_eq!(siklus.eksekusi_terakhir().unwrap().hasil, HasilEksekusi::Gagal);
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai(waktu));
        assert_eq!(siklus.eksekusi_terakhir().unwrap().hasil, HasilEksekusi::TidakDiketahui);
    }
    #[test]
    fn perintah_berulang_memiliki_nomor_berbeda() {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        let waktu = Instant::now();
        for _ in 0..3 {
            assert!(siklus.mulai(4, waktu));
            assert!(siklus.selesai_dengan_kode(waktu, Some(0)));
        }
        let nomor: Vec<_> = siklus.riwayat_eksekusi().map(|item| item.nomor).collect();
        assert_eq!(nomor, [1, 2, 3]);
    }
    #[test]
    fn konfirmasi_dan_mulai_duplikat_tidak_mencatat_eksekusi() {
        let mut siklus = SiklusPerintah::baru();
        assert_eq!(siklus.ajukan(), AksiPengajuan::Konfirmasi);
        assert!(!siklus.mulai(0, Instant::now()));
        assert_eq!(siklus.jumlah_eksekusi(), 0);
        assert!(siklus.selesaikan_konfirmasi());
        assert!(siklus.mulai(0, Instant::now()));
        assert!(!siklus.mulai(0, Instant::now()));
        assert_eq!(siklus.jumlah_eksekusi(), 1);
    }
    #[test]
    fn penutupan_sesi_menandai_eksekusi_terhenti() {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        assert!(siklus.mulai(1, Instant::now()));
        siklus.akhiri_sesi();
        assert_eq!(siklus.eksekusi_terakhir().unwrap().hasil, HasilEksekusi::Terhenti);
        assert_eq!(siklus.eksekusi_terakhir().unwrap().kode_keluar, None);
        assert!(!siklus.mulai(2, Instant::now()));
    }
    #[test]
    fn riwayat_dibatasi_tanpa_mengulang_nomor() {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        let waktu = Instant::now();
        for _ in 0..(BATAS_REKAMAN + 3) {
            assert!(siklus.mulai(0, waktu));
            assert!(siklus.selesai_dengan_kode(waktu, Some(0)));
        }
        let nomor: Vec<_> = siklus.riwayat_eksekusi().map(|item| item.nomor).collect();
        assert_eq!(nomor.len(), BATAS_REKAMAN);
        assert_eq!(nomor[0], 4);
        assert_eq!(nomor[BATAS_REKAMAN - 1], (BATAS_REKAMAN + 3) as u64);
    }
    #[test]
    fn setiap_sesi_memiliki_riwayat_sendiri() {
        let mut pertama = SiklusPerintah::baru_dengan_konfirmasi(false);
        let kedua = SiklusPerintah::baru_dengan_konfirmasi(false);
        assert!(pertama.mulai(2, Instant::now()));
        assert_eq!(pertama.jumlah_eksekusi(), 1);
        assert_eq!(kedua.jumlah_eksekusi(), 0);
        assert!(kedua.eksekusi_terakhir().is_none());
    }
}
