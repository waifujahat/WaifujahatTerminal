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
