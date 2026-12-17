/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / Archive viewport controller
 * Purpose: Coordinates viewport cache and asynchronous archive reading
 */

use std::ops::Range;
use anyhow::{Context, Result};
use crate::terminal::{CacheViewportArsip, PermintaanHalamanArsip};
use super::{PembacaViewportArsip, PenyimpananArsip};

#[derive(Clone, Debug, PartialEq, Eq)]
struct TujuanViewport {
    identitas: String,
    generasi: u64,
    jumlah_arsip: usize,
    rentang: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PerkembanganViewportArsip {
    Diam,
    Diajukan(u64),
    Ditunda,
    Diterima(u64),
    Diabaikan(u64),
    Gagal { nomor: u64, pesan: String },
}

pub struct PengendaliViewportArsip {
    cache: CacheViewportArsip,
    pembaca: PembacaViewportArsip,
    tujuan: Option<TujuanViewport>,
    permintaan_berjalan: Option<PermintaanHalamanArsip>,
    jeda_kegagalan: bool,
}

impl PengendaliViewportArsip {
    pub fn baru(penyimpanan: PenyimpananArsip) -> Result<Self> {
        Ok(Self {
            cache: CacheViewportArsip::baru(),
            pembaca: PembacaViewportArsip::baru(penyimpanan)?,
            tujuan: None,
            permintaan_berjalan: None,
            jeda_kegagalan: false,
        })
    }
    pub fn atur_tujuan(
        &mut self,
        identitas: &str,
        generasi: u64,
        jumlah_arsip: usize,
        rentang: Range<usize>,
    ) -> Result<()> {
        self.cache.atur_tujuan(identitas, generasi, jumlah_arsip, rentang.clone()).map_err(anyhow::Error::msg)?;
        let tujuan = TujuanViewport { identitas: identitas.to_owned(), generasi, jumlah_arsip, rentang };
        if self.tujuan.as_ref() != Some(&tujuan) {
            self.tujuan = Some(tujuan);
            self.jeda_kegagalan = false;
        }
        Ok(())
    }
    pub fn coba_lagi(&mut self) {
        self.jeda_kegagalan = false;
    }
    pub fn sedang_membaca(&self) -> bool {
        self.permintaan_berjalan.is_some()
    }
    pub fn baca_baris(&self, indeks: usize) -> Option<&str> {
        self.cache.baca_baris(indeks)
    }
    pub fn jumlah_halaman(&self) -> usize {
        self.cache.jumlah_halaman()
    }
    fn permintaan_masih_relevan(&self, permintaan: &PermintaanHalamanArsip) -> bool {
        self.tujuan.as_ref().is_some_and(|tujuan| {
            tujuan.identitas == permintaan.identitas
                && tujuan.generasi == permintaan.generasi
                && tujuan.jumlah_arsip == permintaan.jumlah_arsip
                && tujuan.rentang.start >= permintaan.awal
                && tujuan.rentang.end <= permintaan.awal.saturating_add(permintaan.batas)
        })
    }
    pub fn perbarui(&mut self) -> Result<PerkembanganViewportArsip> {
        let hasil = match self.pembaca.periksa() {
            Ok(hasil) => hasil,
            Err(error) => {
                if let Some(permintaan) = self.permintaan_berjalan.take() {
                    self.cache.gagalkan_pengiriman(permintaan.nomor);
                }
                self.jeda_kegagalan = true;
                return Err(error).context("Gagal memeriksa worker arsip");
            }
        };
        if let Some(hasil) = hasil {
            let nomor = hasil.nomor;
            let Some(permintaan) = self.permintaan_berjalan.take() else {
                return Ok(PerkembanganViewportArsip::Diabaikan(nomor));
            };
            if permintaan.nomor != nomor {
                self.permintaan_berjalan = Some(permintaan);
                return Ok(PerkembanganViewportArsip::Diabaikan(nomor));
            }
            let relevan = self.permintaan_masih_relevan(&permintaan);
            return match hasil.baris {
                Ok(baris) => {
                    if self.cache.terima_hasil(nomor, Some(baris)) {
                        Ok(PerkembanganViewportArsip::Diterima(nomor))
                    } else {
                        Ok(PerkembanganViewportArsip::Diabaikan(nomor))
                    }
                }
                Err(error) => {
                    self.cache.terima_hasil(nomor, None);
                    if relevan {
                        self.jeda_kegagalan = true;
                        Ok(PerkembanganViewportArsip::Gagal { nomor, pesan: error.to_string() })
                    } else {
                        Ok(PerkembanganViewportArsip::Diabaikan(nomor))
                    }
                }
            };
        }
        if self.permintaan_berjalan.is_some() || self.jeda_kegagalan {
            return Ok(PerkembanganViewportArsip::Diam);
        }
        let Some(permintaan) = self.cache.rencanakan().map_err(anyhow::Error::msg)? else {
            return Ok(PerkembanganViewportArsip::Diam);
        };
        let nomor = permintaan.nomor;
        match self.pembaca.minta_rentang(nomor, &permintaan.identitas, permintaan.lewati_terakhir, permintaan.batas) {
            Ok(true) => {
                self.permintaan_berjalan = Some(permintaan);
                Ok(PerkembanganViewportArsip::Diajukan(nomor))
            }
            Ok(false) => {
                self.cache.gagalkan_pengiriman(nomor);
                Ok(PerkembanganViewportArsip::Ditunda)
            }
            Err(error) => {
                self.cache.gagalkan_pengiriman(nomor);
                self.jeda_kegagalan = true;
                Err(error).context("Gagal mengirim permintaan arsip")
            }
        }
    }
}

#[cfg(test)]
mod pengujian {
    use std::{thread, time::{Duration, Instant}};
    use super::{PengendaliViewportArsip, PenyimpananArsip, PerkembanganViewportArsip};
    use crate::terminal::ArsipRiwayat;
    fn identitas(arsip: &ArsipRiwayat) -> String {
        arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned()
    }
    fn tunggu(
        pengendali: &mut PengendaliViewportArsip,
        kondisi: impl Fn(&PerkembanganViewportArsip) -> bool,
    ) -> PerkembanganViewportArsip {
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            let hasil = pengendali.perbarui().unwrap();
            if kondisi(&hasil) {
                return hasil;
            }
            assert!(Instant::now() < batas, "Pengendali tidak selesai");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn meminta_dan_menyimpan_halaman_arsip() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        for indeks in 0..6 {
            arsip.simpan_baris(&format!("baris-{indeks}")).unwrap();
        }
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan(&id, 1, 6, 2..4).unwrap();
        assert!(matches!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diajukan(_)));
        assert!(pengendali.sedang_membaca());
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diterima(_)));
        assert_eq!(pengendali.baca_baris(2), Some("baris-2"));
        assert_eq!(pengendali.baca_baris(3), Some("baris-3"));
        assert!(!pengendali.sedang_membaca());
    }
    #[test]
    fn cache_mencegah_permohonan_berulang() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        arsip.simpan_baris("tersimpan").unwrap();
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan(&id, 1, 1, 0..1).unwrap();
        pengendali.perbarui().unwrap();
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diterima(_)));
        pengendali.atur_tujuan(&id, 1, 1, 0..1).unwrap();
        assert_eq!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diam);
        assert_eq!(pengendali.jumlah_halaman(), 1);
    }
    #[test]
    fn mengabaikan_hasil_lama_setelah_gulir_cepat() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        for indeks in 0..6 {
            arsip.simpan_baris(&format!("baris-{indeks}")).unwrap();
        }
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan(&id, 1, 6, 0..2).unwrap();
        pengendali.perbarui().unwrap();
        pengendali.atur_tujuan(&id, 1, 6, 4..6).unwrap();
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diabaikan(_)));
        assert!(matches!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diajukan(_)));
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diterima(_)));
        assert_eq!(pengendali.baca_baris(4), Some("baris-4"));
        assert_eq!(pengendali.baca_baris(5), Some("baris-5"));
    }
    #[test]
    fn kegagalan_dihentikan_sampai_retry_eksplisit() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan("session-TidakAda", 1, 1, 0..1).unwrap();
        pengendali.perbarui().unwrap();
        let hasil = tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Gagal { .. }));
        assert!(matches!(hasil, PerkembanganViewportArsip::Gagal { .. }));
        pengendali.atur_tujuan("session-TidakAda", 1, 1, 0..1).unwrap();
        assert_eq!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diam);
        pengendali.coba_lagi();
        assert!(matches!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diajukan(_)));
    }
    #[test]
    fn kegagalan_permohonan_usang_tidak_memblokir_tujuan_baru() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        arsip.simpan_baris("tersedia").unwrap();
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan("session-TidakAda", 1, 1, 0..1).unwrap();
        pengendali.perbarui().unwrap();
        pengendali.atur_tujuan(&id, 1, 1, 0..1).unwrap();
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diabaikan(_)));
        assert!(matches!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diajukan(_)));
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diterima(_)));
        assert_eq!(pengendali.baca_baris(0), Some("tersedia"));
    }
    #[test]
    fn generasi_baru_mengharuskan_pembacaan_ulang() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        arsip.simpan_baris("awal").unwrap();
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan(&id, 1, 1, 0..1).unwrap();
        pengendali.perbarui().unwrap();
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diterima(_)));
        assert_eq!(pengendali.baca_baris(0), Some("awal"));
        pengendali.atur_tujuan(&id, 2, 1, 0..1).unwrap();
        assert_eq!(pengendali.baca_baris(0), None);
        assert!(matches!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diajukan(_)));
    }
    #[test]
    fn menolak_tujuan_tidak_valid() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        assert!(pengendali.atur_tujuan("", 1, 10, 0..1).is_err());
        assert!(pengendali.atur_tujuan("sesi", 1, 10, 0..11).is_err());
        assert_eq!(pengendali.perbarui().unwrap(), PerkembanganViewportArsip::Diam);
    }
    #[test]
    fn membaca_halaman_arsip_di_luar_sepuluhribu_baris() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        let isi: String = (0..10_050).map(|indeks| format!("baris-{indeks:05}\n")).collect();
        std::fs::write(arsip.direktori().join("scrollback.log"), isi).unwrap();
        let mut pengendali = PengendaliViewportArsip::baru(penyimpanan).unwrap();
        pengendali.atur_tujuan(&id, 1, 10_050, 0..2).unwrap();
        tunggu(&mut pengendali, |hasil| matches!(hasil, PerkembanganViewportArsip::Diterima(_)));
        assert_eq!(pengendali.baca_baris(0), Some("baris-00000"));
        assert_eq!(pengendali.baca_baris(1), Some("baris-00001"));
    }
}
