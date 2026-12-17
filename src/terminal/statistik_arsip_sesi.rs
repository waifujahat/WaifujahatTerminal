/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Session archive statistics
 * Purpose: Tracks confirmed archive writes independently per session
 */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatistikArsipSesi {
    jumlah_baris_terkonfirmasi: usize,
    jumlah_baris_tersedia: Option<usize>,
    generasi: u64,
}

impl StatistikArsipSesi {
    pub fn baru() -> Self {
        Self::default()
    }
    pub fn jumlah_baris_sesi_ini(&self) -> usize { self.jumlah_baris_terkonfirmasi }
    pub fn jumlah_baris_tersedia(&self) -> Option<usize> { self.jumlah_baris_tersedia }
    pub fn sinkronkan_baris_tersedia(&mut self, jumlah: usize) -> Result<bool, &'static str> {
        if self.jumlah_baris_tersedia == Some(jumlah) {
            return Ok(false);
        }
        let generasi_baru = self.generasi.checked_add(1).ok_or("Generasi arsip melebihi kapasitas")?;
        self.jumlah_baris_tersedia = Some(jumlah);
        self.generasi = generasi_baru;
        Ok(true)
    }
    pub fn generasi(&self) -> u64 { self.generasi }
    pub fn konfirmasi_batch(&mut self, jumlah: usize) -> Result<(), &'static str> {
        if jumlah == 0 {
            return Err("Batch arsip kosong tidak dapat dikonfirmasi");
        }
        let jumlah_baru =
            self.jumlah_baris_terkonfirmasi.checked_add(jumlah).ok_or("Jumlah baris arsip melebihi kapasitas")?;
        let generasi_baru = self.generasi.checked_add(1).ok_or("Generasi arsip melebihi kapasitas")?;
        self.jumlah_baris_terkonfirmasi = jumlah_baru;
        self.generasi = generasi_baru;
        self.jumlah_baris_tersedia = None;
        Ok(())
    }
}

#[cfg(test)]
mod pengujian {
    use super::StatistikArsipSesi;
    #[test]
    fn sesi_baru_belum_memiliki_konfirmasi() {
        let statistik = StatistikArsipSesi::baru();
        assert_eq!(statistik.jumlah_baris_sesi_ini(), 0);
        assert_eq!(statistik.generasi(), 0);
    }
    #[test]
    fn konfirmasi_memperbarui_jumlah_dan_generasi() {
        let mut statistik = StatistikArsipSesi::baru();
        statistik.konfirmasi_batch(2).unwrap();
        assert_eq!(statistik.jumlah_baris_sesi_ini(), 2);
        assert_eq!(statistik.generasi(), 1);
    }
    #[test]
    fn beberapa_batch_diakumulasi_berurutan() {
        let mut statistik = StatistikArsipSesi::baru();
        for jumlah in [2, 4, 3] {
            statistik.konfirmasi_batch(jumlah).unwrap();
        }
        assert_eq!(statistik.jumlah_baris_sesi_ini(), 9);
        assert_eq!(statistik.generasi(), 3);
    }
    #[test]
    fn batch_kosong_ditolak_tanpa_perubahan() {
        let mut statistik = StatistikArsipSesi::baru();
        assert!(statistik.konfirmasi_batch(0).is_err());
        assert_eq!(statistik, StatistikArsipSesi::baru());
    }
    #[test]
    fn overflow_jumlah_tidak_mengubah_statistik() {
        let mut statistik =
            StatistikArsipSesi { jumlah_baris_terkonfirmasi: usize::MAX, jumlah_baris_tersedia: None, generasi: 7 };
        let sebelum = statistik;
        assert!(statistik.konfirmasi_batch(1).is_err());
        assert_eq!(statistik, sebelum);
    }
    #[test]
    fn overflow_generasi_tidak_mengubah_jumlah() {
        let mut statistik =
            StatistikArsipSesi { jumlah_baris_terkonfirmasi: 8, jumlah_baris_tersedia: None, generasi: u64::MAX };
        let sebelum = statistik;
        assert!(statistik.konfirmasi_batch(2).is_err());
        assert_eq!(statistik, sebelum);
    }
    #[test]
    fn setiap_sesi_memiliki_statistik_sendiri() {
        let mut pertama = StatistikArsipSesi::baru();
        let mut kedua = StatistikArsipSesi::baru();
        pertama.konfirmasi_batch(8).unwrap();
        kedua.konfirmasi_batch(3).unwrap();
        assert_eq!(pertama.jumlah_baris_sesi_ini(), 8);
        assert_eq!(kedua.jumlah_baris_sesi_ini(), 3);
        assert_eq!(pertama.generasi(), 1);
        assert_eq!(kedua.generasi(), 1);
    }
}

#[cfg(test)]
mod pengujian_metadata_tersedia {
    use super::StatistikArsipSesi;
    #[test]
    fn metadata_awal_tidak_diketahui_dan_sinkronisasi_idempoten() {
        let mut statistik = StatistikArsipSesi::baru();
        assert_eq!(statistik.jumlah_baris_tersedia(), None);
        assert!(statistik.sinkronkan_baris_tersedia(0).unwrap());
        assert_eq!(statistik.jumlah_baris_tersedia(), Some(0));
        let generasi = statistik.generasi();
        assert!(!statistik.sinkronkan_baris_tersedia(0).unwrap());
        assert_eq!(statistik.generasi(), generasi);
    }
    #[test]
    fn penulisan_baru_menginvalidasi_metadata_tersedia() {
        let mut statistik = StatistikArsipSesi::baru();
        statistik.sinkronkan_baris_tersedia(5).unwrap();
        statistik.konfirmasi_batch(2).unwrap();
        assert_eq!(statistik.jumlah_baris_tersedia(), None);
        assert_eq!(statistik.jumlah_baris_sesi_ini(), 2);
    }
    #[test]
    fn rotasi_dapat_mengurangi_jumlah_baris_tersedia() {
        let mut statistik = StatistikArsipSesi::baru();
        statistik.sinkronkan_baris_tersedia(50).unwrap();
        let generasi = statistik.generasi();
        statistik.sinkronkan_baris_tersedia(30).unwrap();
        assert_eq!(statistik.jumlah_baris_tersedia(), Some(30));
        assert!(statistik.generasi() > generasi);
    }
}
