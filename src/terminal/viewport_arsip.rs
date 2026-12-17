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

#[cfg(test)]
mod pengujian {
    use super::ViewportArsip;
    #[test]
    fn posisi_awal_berada_di_bawah() {
        let viewport = ViewportArsip::baru();
        assert_eq!(viewport.offset(), 0);
    }
    #[test]
    fn dapat_bergulir_ke_atas_dan_bawah() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(8, 20, 10);
        assert_eq!(viewport.offset(), 8);
        viewport.geser(-3, 20, 10);
        assert_eq!(viewport.offset(), 5);
    }
    #[test]
    fn tidak_melewati_batas_riwayat() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(100, 20, 10);
        assert_eq!(viewport.offset(), 30);
        viewport.geser(-100, 20, 10);
        assert_eq!(viewport.offset(), 0);
    }
    #[test]
    fn mendeteksi_kebutuhan_arsip_disk() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(10, 20, 10);
        assert!(!viewport.membutuhkan_arsip(20, 10));
        viewport.geser(1, 20, 10);
        assert!(viewport.membutuhkan_arsip(20, 10));
    }
    #[test]
    fn menyesuaikan_batas_setelah_rotasi_arsip() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(25, 30, 10);
        viewport.sinkronkan_batas(5, 10);
        assert_eq!(viewport.offset(), 15);
    }
    #[test]
    fn kembali_ke_bawah_mengatur_offset_nol() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(12, 20, 10);
        viewport.kembali_ke_bawah();
        assert_eq!(viewport.offset(), 0);
    }
    #[test]
    fn pergeseran_minimum_tidak_overflow() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(10, 20, 10);
        viewport.geser(isize::MIN, 20, 10);
        assert_eq!(viewport.offset(), 0);
    }
}

#[cfg(test)]
mod pengujian_rentang {
    use super::ViewportArsip;
    #[test]
    fn awal_menampilkan_layar_aktif() {
        let viewport = ViewportArsip::baru();
        let rentang = viewport.rentang(20, 10, 5);
        assert_eq!(rentang.arsip, 20..20);
        assert_eq!(rentang.riwayat, 10..10);
        assert_eq!(rentang.layar, 0..5);
    }
    #[test]
    fn gulir_membaca_riwayat_ram() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(3, 0, 10);
        let rentang = viewport.rentang(0, 10, 5);
        assert_eq!(rentang.riwayat, 7..10);
        assert_eq!(rentang.layar, 0..2);
    }
    #[test]
    fn gulir_melintasi_disk_dan_ram() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(11, 20, 10);
        let rentang = viewport.rentang(20, 10, 5);
        assert_eq!(rentang.arsip, 19..20);
        assert_eq!(rentang.riwayat, 0..4);
        assert!(rentang.layar.is_empty());
    }
    #[test]
    fn gulir_maksimum_menampilkan_arsip_tertua() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(isize::MAX, 20, 10);
        assert_eq!(viewport.rentang(20, 10, 5).arsip, 0..5);
    }
    #[test]
    fn tinggi_nol_tidak_meminta_baris() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(5, 20, 10);
        let rentang = viewport.rentang(20, 10, 0);
        assert!(rentang.arsip.is_empty());
        assert!(rentang.riwayat.is_empty());
        assert!(rentang.layar.is_empty());
    }
    #[test]
    fn menavigasi_hasil_arsip_lebih_dari_sepuluh_ribu_baris() {
        let mut viewport = ViewportArsip::baru();
        assert!(viewport.tuju_baris_arsip(3, 10_050, 50));
        assert_eq!(viewport.rentang(10_050, 50, 6).arsip, 3..9);
        assert_eq!(viewport.offset(), 10_097);
        assert!(viewport.tuju_baris_arsip(10_049, 10_050, 50));
        let rentang = viewport.rentang(10_050, 50, 6);
        assert_eq!(rentang.arsip, 10_049..10_050);
        assert_eq!(rentang.riwayat, 0..5);
    }
    #[test]
    fn tidak_mengubah_viewport_untuk_hasil_arsip_tidak_valid() {
        let mut viewport = ViewportArsip::baru();
        viewport.geser(4, 10, 10);
        assert!(!viewport.tuju_baris_arsip(10, 10, 10));
        assert!(!viewport.tuju_baris_arsip(usize::MAX, 10, 10));
        assert!(!viewport.tuju_baris_arsip(0, 0, 10));
        assert_eq!(viewport.offset(), 4);
    }
    #[test]
    fn seluruh_rentang_mengikuti_tinggi_viewport() {
        for offset in 0..=30 {
            let mut viewport = ViewportArsip::baru();
            viewport.geser(offset, 20, 10);
            let rentang = viewport.rentang(20, 10, 5);
            assert_eq!(rentang.arsip.len() + rentang.riwayat.len() + rentang.layar.len(), 5);
        }
    }
}
