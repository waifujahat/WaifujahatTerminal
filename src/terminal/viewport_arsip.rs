/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive viewport
 * Purpose: Manages archive viewport offset and bounds
 */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewportArsip {
    offset: usize,
}

impl ViewportArsip {
    pub fn baru() -> Self {
        Self::default()
    }
    pub fn offset(&self) -> usize { self.offset }
    pub fn geser(&mut self, jumlah: isize, jumlah_arsip: usize, jumlah_riwayat: usize) {
        let maksimum = jumlah_arsip.saturating_add(jumlah_riwayat);
        let langkah = jumlah.unsigned_abs();
        self.offset = if jumlah.is_negative() {
            self.offset.saturating_sub(langkah)
        } else {
            self.offset.saturating_add(langkah)
        }
        .min(maksimum);
    }
    pub fn sinkronkan_batas(&mut self, jumlah_arsip: usize, jumlah_riwayat: usize) {
        let maksimum = jumlah_arsip.saturating_add(jumlah_riwayat);
        self.offset = self.offset.min(maksimum);
    }
    pub fn membutuhkan_arsip(&self, jumlah_arsip: usize, jumlah_riwayat: usize) -> bool {
        jumlah_arsip > 0 && self.offset > jumlah_riwayat
    }
    pub fn kembali_ke_bawah(&mut self) {
        self.offset = 0;
    }
    pub fn tuju_baris_arsip(&mut self, indeks: usize, jumlah_arsip: usize, jumlah_riwayat: usize) -> bool {
        if indeks >= jumlah_arsip {
            return false;
        }
        self.offset = jumlah_arsip.saturating_add(jumlah_riwayat).saturating_sub(indeks);
        true
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RentangViewportArsip {
    pub arsip: std::ops::Range<usize>,
    pub riwayat: std::ops::Range<usize>,
    pub layar: std::ops::Range<usize>,
}

impl ViewportArsip {
    pub fn rentang(&self, jumlah_arsip: usize, jumlah_riwayat: usize, tinggi: usize) -> RentangViewportArsip {
        let batas_riwayat = jumlah_arsip.saturating_add(jumlah_riwayat);
        let offset = self.offset.min(batas_riwayat);
        let awal = batas_riwayat.saturating_sub(offset);
        let akhir = awal.saturating_add(tinggi);
        RentangViewportArsip {
            arsip: awal.min(jumlah_arsip)..akhir.min(jumlah_arsip),
            riwayat: awal.saturating_sub(jumlah_arsip).min(jumlah_riwayat)
                ..akhir.saturating_sub(jumlah_arsip).min(jumlah_riwayat),
            layar: awal.saturating_sub(batas_riwayat).min(tinggi)..akhir.saturating_sub(batas_riwayat).min(tinggi),
        }
    }
}
