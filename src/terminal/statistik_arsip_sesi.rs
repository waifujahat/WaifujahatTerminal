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
