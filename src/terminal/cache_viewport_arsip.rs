/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive viewport cache
 * Purpose: Retains bounded history pages and rejects stale read results
 */

use std::{collections::VecDeque, ops::Range};

const BATAS_BARIS: usize = 512;
const BATAS_HALAMAN: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermintaanHalamanArsip {
    pub nomor: u64,
    pub identitas: String,
    pub generasi: u64,
    pub jumlah_arsip: usize,
    pub awal: usize,
    pub lewati_terakhir: usize,
    pub batas: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TujuanArsip {
    identitas: String,
    generasi: u64,
    jumlah_arsip: usize,
    rentang: Range<usize>,
}

struct HalamanArsip {
    identitas: String,
    generasi: u64,
    jumlah_arsip: usize,
    awal: usize,
    baris: Vec<String>,
}

#[derive(Default)]
pub struct CacheViewportArsip {
    tujuan: Option<TujuanArsip>,
    halaman: VecDeque<HalamanArsip>,
    aktif: Option<PermintaanHalamanArsip>,
    nomor: u64,
}

impl CacheViewportArsip {
    pub fn baru() -> Self {
        Self::default()
    }
    pub fn atur_tujuan(
        &mut self,
        identitas: &str,
        generasi: u64,
        jumlah_arsip: usize,
        rentang: Range<usize>,
    ) -> Result<(), &'static str> {
        if identitas.is_empty() || rentang.start > rentang.end || rentang.end > jumlah_arsip {
            return Err("Identitas atau rentang arsip tidak valid");
        }
        if rentang.len() > BATAS_BARIS {
            return Err("Viewport melebihi batas halaman arsip");
        }
        let berubah = self.tujuan.as_ref().is_some_and(|lama| {
            lama.identitas != identitas || lama.generasi != generasi || lama.jumlah_arsip != jumlah_arsip
        });
        if berubah {
            self.halaman.clear();
        }
        self.tujuan = Some(TujuanArsip { identitas: identitas.to_owned(), generasi, jumlah_arsip, rentang });
        Ok(())
    }
    pub fn rencanakan(&mut self) -> Result<Option<PermintaanHalamanArsip>, &'static str> {
        let Some(tujuan) = self.tujuan.as_ref() else {
            return Ok(None);
        };
        if tujuan.rentang.is_empty() || self.aktif.is_some() {
            return Ok(None);
        }
        if self.halaman.iter().any(|halaman| {
            halaman.identitas == tujuan.identitas
                && halaman.generasi == tujuan.generasi
                && halaman.jumlah_arsip == tujuan.jumlah_arsip
                && halaman.awal <= tujuan.rentang.start
                && halaman.awal + halaman.baris.len() >= tujuan.rentang.end
        }) {
            return Ok(None);
        }
        let batas = tujuan.rentang.len();
        let lewati_terakhir = tujuan.jumlah_arsip - tujuan.rentang.end;
        let nomor = self.nomor.checked_add(1).ok_or("Nomor pembacaan habis")?;
        let permintaan = PermintaanHalamanArsip {
            nomor,
            identitas: tujuan.identitas.clone(),
            generasi: tujuan.generasi,
            jumlah_arsip: tujuan.jumlah_arsip,
            awal: tujuan.rentang.start,
            lewati_terakhir,
            batas,
        };
        self.nomor = nomor;
        self.aktif = Some(permintaan.clone());
        Ok(Some(permintaan))
    }
    pub fn gagalkan_pengiriman(&mut self, nomor: u64) {
        if self.aktif.as_ref().is_some_and(|aktif| aktif.nomor == nomor) {
            self.aktif = None;
        }
    }
    pub fn terima_hasil(&mut self, nomor: u64, hasil: Option<Vec<String>>) -> bool {
        let Some(aktif) = self.aktif.take() else {
            return false;
        };
        if aktif.nomor != nomor {
            self.aktif = Some(aktif);
            return false;
        }
        let Some(tujuan) = self.tujuan.as_ref() else {
            return false;
        };
        let Some(baris) = hasil else {
            return false;
        };
        if baris.len() != aktif.batas
            || tujuan.identitas != aktif.identitas
            || tujuan.generasi != aktif.generasi
            || tujuan.jumlah_arsip != aktif.jumlah_arsip
            || tujuan.rentang.start < aktif.awal
            || tujuan.rentang.end > aktif.awal + aktif.batas
        {
            return false;
        }
        self.halaman.push_back(HalamanArsip {
            identitas: aktif.identitas,
            generasi: aktif.generasi,
            jumlah_arsip: aktif.jumlah_arsip,
            awal: aktif.awal,
            baris,
        });
        if self.halaman.len() > BATAS_HALAMAN {
            self.halaman.pop_front();
        }
        true
    }
    pub fn baca_baris(&self, indeks: usize) -> Option<&str> {
        let tujuan = self.tujuan.as_ref()?;
        if !tujuan.rentang.contains(&indeks) {
            return None;
        }
        self.halaman.iter().rev().find_map(|halaman| {
            if halaman.identitas != tujuan.identitas
                || halaman.generasi != tujuan.generasi
                || halaman.jumlah_arsip != tujuan.jumlah_arsip
            {
                return None;
            }
            halaman.baris.get(indeks.checked_sub(halaman.awal)?).map(String::as_str)
        })
    }
    pub fn jumlah_halaman(&self) -> usize {
        self.halaman.len()
    }
}
