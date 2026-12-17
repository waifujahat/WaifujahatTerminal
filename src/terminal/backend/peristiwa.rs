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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::thread;
    #[test]
    fn batas_konfigurasi() {
        assert!(AntreanPeristiwa::baru(0, 1, 1).is_none());
        assert!(AntreanPeristiwa::baru(1, 0, 1).is_none());
        assert!(AntreanPeristiwa::baru(1, BATAS_PERISTIWA + 1, 1).is_none());
        assert!(AntreanPeristiwa::baru(1, 1, 0).is_none());
        assert!(AntreanPeristiwa::baru(1, 1, BATAS_BYTE + 1).is_none());
        assert!(AntreanPeristiwa::baru(1, BATAS_PERISTIWA, BATAS_BYTE).is_some());
    }
    #[test]
    fn byte_penuh_dapat_dicoba_ulang_tanpa_gap() {
        let mut antrean = AntreanPeristiwa::baru(1, 4, 4).unwrap();
        assert_eq!(antrean.masukkan(JenisPeristiwa::Keluaran(vec![1, 2, 3])), Ok(1));
        let ditolak = antrean.masukkan(JenisPeristiwa::Keluaran(vec![4, 5])).unwrap_err();
        assert_eq!(ditolak.alasan, AlasanTolak::Penuh);
        assert_eq!(antrean.ambil().unwrap().rentang_byte, Some(0..3));
        assert_eq!(antrean.masukkan(ditolak.jenis), Ok(2));
        let hasil = antrean.ambil().unwrap();
        assert_eq!(hasil.rentang_byte, Some(3..5));
        assert_eq!(hasil.jenis, JenisPeristiwa::Keluaran(vec![4, 5]));
        assert!(antrean.ambil().is_none());
    }
    #[test]
    fn batas_jumlah_juga_berlaku_pada_event_kontrol() {
        let mut antrean = AntreanPeristiwa::baru(1, 1, 4).unwrap();
        assert_eq!(antrean.masukkan(JenisPeristiwa::ProsesKeluar(7)), Ok(1));
        let ditolak = antrean.masukkan(JenisPeristiwa::AkhirKeluaran).unwrap_err();
        assert_eq!(ditolak.alasan, AlasanTolak::Penuh);
        assert_eq!(antrean.ambil().unwrap().jenis, JenisPeristiwa::ProsesKeluar(7));
        assert_eq!(antrean.masukkan(ditolak.jenis), Ok(2));
        assert_eq!(antrean.ambil().unwrap().jenis, JenisPeristiwa::AkhirKeluaran);
    }
    #[test]
    fn event_kontrol_tidak_mengubah_offset_output() {
        let mut antrean = AntreanPeristiwa::baru(9, 8, 32).unwrap();
        let jenis = [
            JenisPeristiwa::Keluaran(vec![1]),
            JenisPeristiwa::ResizeDiminta { id: 3, kolom: 80, baris: 24 },
            JenisPeristiwa::Keluaran(vec![2, 3]),
            JenisPeristiwa::ResizeSelesai { id: 3, hasil: 0 },
            JenisPeristiwa::MasukanTerkirim { jumlah: 2 },
            JenisPeristiwa::ProsesKeluar(7),
            JenisPeristiwa::Keluaran(vec![4]),
            JenisPeristiwa::AkhirKeluaran,
        ];
        for (i, item) in jenis.into_iter().enumerate() {
            assert_eq!(antrean.masukkan(item), Ok(i as u64 + 1));
        }
        for (i, rentang) in [Some(0..1), None, Some(1..3), None, None, None, Some(3..4), None].into_iter().enumerate() {
            let hasil = antrean.ambil().unwrap();
            assert_eq!(hasil.sesi, 9);
            assert_eq!(hasil.nomor, i as u64 + 1);
            assert_eq!(hasil.rentang_byte, rentang);
        }
        assert!(antrean.ambil().is_none());
    }
    #[test]
    fn payload_invalid_tidak_mengubah_state() {
        let mut antrean = AntreanPeristiwa::baru(1, 2, 4).unwrap();
        for data in [vec![], vec![1; 5]] {
            let ditolak = antrean.masukkan(JenisPeristiwa::Keluaran(data.clone())).unwrap_err();
            assert_eq!(ditolak.alasan, AlasanTolak::PayloadTidakValid);
            assert_eq!(ditolak.jenis, JenisPeristiwa::Keluaran(data));
        }
        assert_eq!(antrean.masukkan(JenisPeristiwa::Keluaran(vec![1])), Ok(1));
        assert_eq!(antrean.ambil().unwrap().rentang_byte, Some(0..1));
    }
    #[test]
    fn overflow_nomor_dan_offset_ditolak() {
        let mut antrean = AntreanPeristiwa::baru(1, 2, 4).unwrap();
        antrean.berikutnya = u64::MAX;
        assert_eq!(antrean.masukkan(JenisPeristiwa::AkhirKeluaran).unwrap_err().alasan, AlasanTolak::NomorHabis);
        antrean.berikutnya = 1;
        antrean.offset = u64::MAX;
        assert_eq!(antrean.masukkan(JenisPeristiwa::Keluaran(vec![1])).unwrap_err().alasan, AlasanTolak::NomorHabis);
        assert_eq!(antrean.masukkan(JenisPeristiwa::AkhirKeluaran), Ok(1));
        assert_eq!(antrean.ambil().unwrap().nomor, 1);
    }
    #[test]
    fn sesi_terisolasi() {
        let mut pertama = AntreanPeristiwa::baru(1, 2, 4).unwrap();
        let mut kedua = AntreanPeristiwa::baru(2, 2, 4).unwrap();
        pertama.masukkan(JenisPeristiwa::Keluaran(vec![1, 2])).unwrap();
        kedua.masukkan(JenisPeristiwa::Keluaran(vec![3])).unwrap();
        let a = pertama.ambil().unwrap();
        let b = kedua.ambil().unwrap();
        assert_eq!((a.sesi, a.nomor, a.rentang_byte), (1, 1, Some(0..2)));
        assert_eq!((b.sesi, b.nomor, b.rentang_byte), (2, 1, Some(0..1)));
    }
    #[test]
    fn produsen_konkuren_mendapat_nomor_unik() {
        let antrean = Arc::new(Mutex::new(AntreanPeristiwa::baru(1, 256, 256).unwrap()));
        let pekerja: Vec<_> = (0..4_u8)
            .map(|id| {
                let antrean = Arc::clone(&antrean);
                thread::spawn(move || {
                    for indeks in 0..32_u8 {
                        antrean.lock().unwrap().masukkan(JenisPeristiwa::Keluaran(vec![id, indeks])).unwrap();
                    }
                })
            })
            .collect();
        for pekerja in pekerja {
            pekerja.join().unwrap();
        }
        let mut antrean = antrean.lock().unwrap();
        let mut jumlah = [0_u8; 4];
        for i in 0..128_u64 {
            let hasil = antrean.ambil().unwrap();
            assert_eq!(hasil.nomor, i + 1);
            assert_eq!(hasil.rentang_byte, Some(i * 2..i * 2 + 2));
            let JenisPeristiwa::Keluaran(data) = hasil.jenis else { panic!("Event salah") };
            let id = data[0] as usize;
            assert_eq!(data[1], jumlah[id]);
            jumlah[id] += 1;
        }
        assert_eq!(jumlah, [32; 4]);
        assert!(antrean.ambil().is_none());
    }
    #[test]
    fn hidup_timeout_mempertahankan_payload_dan_nomor() {
        use std::time::Duration;
        let a = AntreanHidup::baru(1, 1, 4).unwrap();
        assert_eq!(a.kirim(JenisPeristiwa::Keluaran(vec![1, 2]), Duration::ZERO), Ok(1));
        let ditolak = a.kirim(JenisPeristiwa::Keluaran(vec![3]), Duration::ZERO).unwrap_err();
        assert_eq!(ditolak.0, StatusAntrean::Timeout);
        assert_eq!(a.terima(Duration::ZERO).unwrap().unwrap().rentang_byte, Some(0..2));
        assert_eq!(a.kirim(ditolak.1, Duration::ZERO), Ok(2));
        assert_eq!(a.terima(Duration::ZERO).unwrap().unwrap().rentang_byte, Some(2..3));
        assert_eq!(a.terima(Duration::ZERO), Err(StatusAntrean::Timeout));
    }
    #[test]
    fn hidup_penutupan_menguras_fifo() {
        use std::time::Duration;
        let a = AntreanHidup::baru(2, 2, 8).unwrap();
        a.kirim(JenisPeristiwa::Keluaran(vec![1]), Duration::ZERO).unwrap();
        a.kirim(JenisPeristiwa::AkhirKeluaran, Duration::ZERO).unwrap();
        a.tutup().unwrap();
        a.tutup().unwrap();
        assert_eq!(
            a.kirim(JenisPeristiwa::ProsesKeluar(7), Duration::ZERO),
            Err((StatusAntrean::Ditutup, JenisPeristiwa::ProsesKeluar(7)))
        );
        assert_eq!(a.terima(Duration::ZERO).unwrap().unwrap().nomor, 1);
        assert_eq!(a.terima(Duration::ZERO).unwrap().unwrap().jenis, JenisPeristiwa::AkhirKeluaran);
        assert_eq!(a.terima(Duration::ZERO), Ok(None));
    }
    #[test]
    fn hidup_payload_invalid_tidak_menunggu() {
        use std::time::Duration;
        let a = AntreanHidup::baru(3, 1, 2).unwrap();
        assert_eq!(
            a.kirim(JenisPeristiwa::Keluaran(vec![0; 3]), Duration::ZERO),
            Err((StatusAntrean::Ditolak(AlasanTolak::PayloadTidakValid), JenisPeristiwa::Keluaran(vec![0; 3])))
        );
        assert_eq!(a.kirim(JenisPeristiwa::AkhirKeluaran, Duration::ZERO), Ok(1));
    }
    #[test]
    fn hidup_backpressure_membangunkan_produsen() {
        use std::time::Duration;
        let a = AntreanHidup::baru(4, 1, 4).unwrap();
        a.kirim(JenisPeristiwa::Keluaran(vec![1]), Duration::ZERO).unwrap();
        thread::scope(|s| {
            let (siap, tunggu) = std::sync::mpsc::channel();
            let (selesai, hasil) = std::sync::mpsc::channel();
            let antrean = &a;
            s.spawn(move || {
                siap.send(()).unwrap();
                selesai.send(antrean.kirim(JenisPeristiwa::Keluaran(vec![2]), Duration::from_secs(5))).unwrap();
            });
            tunggu.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(hasil.recv_timeout(Duration::from_millis(30)).is_err());
            assert_eq!(a.terima(Duration::ZERO).unwrap().unwrap().nomor, 1);
            assert_eq!(hasil.recv_timeout(Duration::from_secs(2)).unwrap(), Ok(2));
            assert_eq!(a.terima(Duration::ZERO).unwrap().unwrap().rentang_byte, Some(1..2));
        });
    }
    #[test]
    fn hidup_batal_membangunkan_produsen() {
        use std::time::Duration;
        let a = AntreanHidup::baru(5, 1, 1).unwrap();
        a.kirim(JenisPeristiwa::Keluaran(vec![1]), Duration::ZERO).unwrap();
        thread::scope(|s| {
            let (siap, tunggu) = std::sync::mpsc::channel();
            let (selesai, hasil) = std::sync::mpsc::channel();
            let antrean = &a;
            s.spawn(move || {
                siap.send(()).unwrap();
                selesai.send(antrean.kirim(JenisPeristiwa::Keluaran(vec![2]), Duration::from_secs(5))).unwrap();
            });
            tunggu.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(hasil.recv_timeout(Duration::from_millis(30)).is_err());
            a.batal().unwrap();
            assert_eq!(
                hasil.recv_timeout(Duration::from_secs(2)).unwrap(),
                Err((StatusAntrean::Dibatalkan, JenisPeristiwa::Keluaran(vec![2])))
            );
        });
        assert_eq!(a.terima(Duration::ZERO), Err(StatusAntrean::Dibatalkan));
        assert_eq!(a.tutup(), Err(StatusAntrean::Dibatalkan));
    }
    #[test]
    fn hidup_batal_membangunkan_konsumen() {
        use std::time::Duration;
        let a = AntreanHidup::baru(6, 1, 1).unwrap();
        thread::scope(|s| {
            let (siap, tunggu) = std::sync::mpsc::channel();
            let (selesai, hasil) = std::sync::mpsc::channel();
            let antrean = &a;
            s.spawn(move || {
                siap.send(()).unwrap();
                selesai.send(antrean.terima(Duration::from_secs(5))).unwrap();
            });
            tunggu.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(hasil.recv_timeout(Duration::from_millis(30)).is_err());
            a.batal().unwrap();
            assert_eq!(hasil.recv_timeout(Duration::from_secs(2)).unwrap(), Err(StatusAntrean::Dibatalkan));
        });
    }
}
