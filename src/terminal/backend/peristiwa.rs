/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Backend / Events
 * Purpose: Defines bounded, ordered, session-local transport events
 */

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::ops::Range;

const BATAS_PERISTIWA: usize = 4096;
const BATAS_BYTE: usize = 4 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum JenisPeristiwa {
    Keluaran(Vec<u8>),
    MasukanTerkirim { jumlah: usize },
    ResizeDiminta { id: u64, kolom: u16, baris: u16 },
    ResizeSelesai { id: u64, hasil: i32 },
    ProsesKeluar(u32),
    AkhirKeluaran,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Peristiwa {
    pub sesi: u64,
    pub nomor: u64,
    pub rentang_byte: Option<Range<u64>>,
    pub jenis: JenisPeristiwa,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AlasanTolak {
    Penuh,
    PayloadTidakValid,
    NomorHabis,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Ditolak {
    pub alasan: AlasanTolak,
    pub jenis: JenisPeristiwa,
}

pub struct AntreanPeristiwa {
    sesi: u64,
    berikutnya: u64,
    offset: u64,
    batas_peristiwa: usize,
    batas_byte: usize,
    byte_tertahan: usize,
    antrean: VecDeque<Peristiwa>,
}

impl AntreanPeristiwa {
    pub fn baru(sesi: u64, batas_peristiwa: usize, batas_byte: usize) -> Option<Self> {
        if sesi == 0 || !(1..=BATAS_PERISTIWA).contains(&batas_peristiwa) || !(1..=BATAS_BYTE).contains(&batas_byte) {
            return None;
        }
        Some(Self {
            sesi,
            berikutnya: 1,
            offset: 0,
            batas_peristiwa,
            batas_byte,
            byte_tertahan: 0,
            antrean: VecDeque::new(),
        })
    }
    pub fn masukkan(&mut self, jenis: JenisPeristiwa) -> Result<u64, Ditolak> {
        let byte = match &jenis {
            JenisPeristiwa::Keluaran(data) => {
                if data.is_empty() || data.len() > self.batas_byte {
                    return Err(Ditolak { alasan: AlasanTolak::PayloadTidakValid, jenis });
                }
                data.len()
            }
            _ => 0,
        };
        if self.antrean.len() >= self.batas_peristiwa || byte > self.batas_byte - self.byte_tertahan {
            return Err(Ditolak { alasan: AlasanTolak::Penuh, jenis });
        }
        let Some(berikutnya) = self.berikutnya.checked_add(1) else {
            return Err(Ditolak { alasan: AlasanTolak::NomorHabis, jenis });
        };
        let Some(akhir) = self.offset.checked_add(byte as u64) else {
            return Err(Ditolak { alasan: AlasanTolak::NomorHabis, jenis });
        };
        let nomor = self.berikutnya;
        let rentang_byte = (byte != 0).then_some(self.offset..akhir);
        self.antrean.push_back(Peristiwa { sesi: self.sesi, nomor, rentang_byte, jenis });
        self.berikutnya = berikutnya;
        self.offset = akhir;
        self.byte_tertahan += byte;
        Ok(nomor)
    }
    pub fn ambil(&mut self) -> Option<Peristiwa> {
        let peristiwa = self.antrean.pop_front()?;
        if let JenisPeristiwa::Keluaran(data) = &peristiwa.jenis {
            self.byte_tertahan -= data.len();
        }
        Some(peristiwa)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum StatusAntrean {
    Ditutup,
    Dibatalkan,
    Timeout,
    Poisoned,
    Ditolak(AlasanTolak),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FaseAntrean {
    Aktif,
    Ditutup,
    Dibatalkan,
}

struct KeadaanAntrean {
    antrean: AntreanPeristiwa,
    fase: FaseAntrean,
}

pub struct AntreanHidup {
    keadaan: std::sync::Mutex<KeadaanAntrean>,
    berubah: std::sync::Condvar,
}

impl AntreanHidup {
    pub fn baru(sesi: u64, batas_peristiwa: usize, batas_byte: usize) -> Option<Self> {
        Some(Self {
            keadaan: std::sync::Mutex::new(KeadaanAntrean {
                antrean: AntreanPeristiwa::baru(sesi, batas_peristiwa, batas_byte)?,
                fase: FaseAntrean::Aktif,
            }),
            berubah: std::sync::Condvar::new(),
        })
    }
    pub fn kirim(
        &self,
        mut jenis: JenisPeristiwa,
        batas: std::time::Duration,
    ) -> Result<u64, (StatusAntrean, JenisPeristiwa)> {
        let mulai = std::time::Instant::now();
        let mut keadaan = match self.keadaan.lock() {
            Ok(keadaan) => keadaan,
            Err(_) => return Err((StatusAntrean::Poisoned, jenis)),
        };
        loop {
            match keadaan.fase {
                FaseAntrean::Ditutup => return Err((StatusAntrean::Ditutup, jenis)),
                FaseAntrean::Dibatalkan => return Err((StatusAntrean::Dibatalkan, jenis)),
                FaseAntrean::Aktif => {}
            }
            match keadaan.antrean.masukkan(jenis) {
                Ok(nomor) => {
                    self.berubah.notify_all();
                    return Ok(nomor);
                }
                Err(ditolak) if ditolak.alasan == AlasanTolak::Penuh => {
                    jenis = ditolak.jenis;
                }
                Err(ditolak) => {
                    return Err((StatusAntrean::Ditolak(ditolak.alasan), ditolak.jenis));
                }
            }
            let sisa = batas.saturating_sub(mulai.elapsed());
            if sisa.is_zero() {
                return Err((StatusAntrean::Timeout, jenis));
            }
            keadaan = match self.berubah.wait_timeout(keadaan, sisa) {
                Ok((keadaan, _)) => keadaan,
                Err(_) => return Err((StatusAntrean::Poisoned, jenis)),
            };
        }
    }
    pub fn terima(&self, batas: std::time::Duration) -> Result<Option<Peristiwa>, StatusAntrean> {
        let mulai = std::time::Instant::now();
        let mut keadaan = self.keadaan.lock().map_err(|_| StatusAntrean::Poisoned)?;
        loop {
            if keadaan.fase == FaseAntrean::Dibatalkan {
                return Err(StatusAntrean::Dibatalkan);
            }
            if let Some(peristiwa) = keadaan.antrean.ambil() {
                self.berubah.notify_all();
                return Ok(Some(peristiwa));
            }
            if keadaan.fase == FaseAntrean::Ditutup {
                return Ok(None);
            }
            let sisa = batas.saturating_sub(mulai.elapsed());
            if sisa.is_zero() {
                return Err(StatusAntrean::Timeout);
            }
            keadaan = self.berubah.wait_timeout(keadaan, sisa).map_err(|_| StatusAntrean::Poisoned)?.0;
        }
    }
    pub fn tutup(&self) -> Result<(), StatusAntrean> {
        let mut keadaan = self.keadaan.lock().map_err(|_| StatusAntrean::Poisoned)?;
        if keadaan.fase == FaseAntrean::Dibatalkan {
            return Err(StatusAntrean::Dibatalkan);
        }
        keadaan.fase = FaseAntrean::Ditutup;
        self.berubah.notify_all();
        Ok(())
    }
    pub fn batal(&self) -> Result<(), StatusAntrean> {
        let mut keadaan = self.keadaan.lock().map_err(|_| StatusAntrean::Poisoned)?;
        keadaan.fase = FaseAntrean::Dibatalkan;
        self.berubah.notify_all();
        Ok(())
    }
}
