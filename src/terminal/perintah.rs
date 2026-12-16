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
