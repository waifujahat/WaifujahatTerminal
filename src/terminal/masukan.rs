/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Input
 * Purpose: Edits local input, tracks commands and encodes bracketed paste.
 */

use std::ops::Range;

#[derive(Default)]
pub struct MasukanTerminal {
    teks: String,
    posisi: usize,
}

impl MasukanTerminal {
    pub fn baru() -> Self {
        Self::default()
    }
    pub fn teks(&self) -> &str {
        &self.teks
    }
    pub fn posisi(&self) -> usize { self.posisi }
    pub fn bagian_kursor(&self) -> (&str, &str) {
        let indeks = self.indeks_byte(self.posisi);
        self.teks.split_at(indeks)
    }
    fn indeks_byte(&self, posisi: usize) -> usize {
        self.teks.char_indices().nth(posisi).map(|(indeks, _)| indeks).unwrap_or(self.teks.len())
    }
    pub fn teks_rentang(&self, rentang: Range<usize>) -> &str {
        let awal = self.indeks_byte(rentang.start);
        let akhir = self.indeks_byte(rentang.end);
        self.teks.get(awal..akhir).unwrap_or("")
    }
    pub fn hapus_rentang(&mut self, rentang: Range<usize>) {
        let awal = self.indeks_byte(rentang.start);
        let akhir = self.indeks_byte(rentang.end);
        if awal >= akhir {
            return;
        }
        self.teks.replace_range(awal..akhir, "");
        self.posisi = rentang.start.min(self.teks.chars().count());
    }
    pub fn sisipkan(&mut self, teks: &str) {
        let indeks = self.indeks_byte(self.posisi);
        self.teks.insert_str(indeks, teks);
        self.posisi += teks.chars().count();
    }
    pub fn hapus_sebelum(&mut self) {
        if self.posisi == 0 {
            return;
        }
        let awal = self.indeks_byte(self.posisi - 1);
        let akhir = self.indeks_byte(self.posisi);
        self.teks.replace_range(awal..akhir, "");
        self.posisi -= 1;
    }
    pub fn hapus_sesudah(&mut self) {
        if self.posisi >= self.teks.chars().count() {
            return;
        }
        let awal = self.indeks_byte(self.posisi);
        let akhir = self.indeks_byte(self.posisi + 1);
        self.teks.replace_range(awal..akhir, "");
    }
    pub fn pindah_kiri(&mut self) {
        self.posisi = self.posisi.saturating_sub(1);
    }
    pub fn pindah_kanan(&mut self) {
        self.posisi = (self.posisi + 1).min(self.teks.chars().count());
    }
    pub fn pindah_ke(&mut self, posisi: usize) {
        self.posisi = posisi.min(self.teks.chars().count());
    }
    pub fn pindah_awal(&mut self) {
        self.posisi = 0;
    }
    pub fn pindah_akhir(&mut self) {
        self.posisi = self.teks.chars().count();
    }
    pub fn ganti(&mut self, teks: String) {
        self.posisi = teks.chars().count();
        self.teks = teks;
    }
    pub fn bersihkan(&mut self) {
        self.teks.clear();
        self.posisi = 0;
    }
    pub fn ambil(&mut self) -> String {
        self.posisi = 0;
        std::mem::take(&mut self.teks)
    }
    pub fn tampilkan(&self, awalan: &str) -> String {
        let indeks = self.indeks_byte(self.posisi);
        format!("{awalan}{}▏{}", &self.teks[..indeks], &self.teks[indeks..])
    }
}

pub fn sandi_tempel(teks: &str, berbingkai: bool) -> Vec<u8> {
    let tambahan = if berbingkai { 12 } else { 0 };
    let mut hasil = Vec::with_capacity(teks.len() + tambahan);
    let pemisah = if berbingkai { b'\n' } else { b' ' };
    if berbingkai {
        hasil.extend_from_slice(b"\x1b[200~");
    }
    let mut byte = teks.bytes().peekable();
    while let Some(nilai) = byte.next() {
        match nilai {
            b'\r' => {
                if byte.peek() == Some(&b'\n') {
                    let _ = byte.next();
                }
                hasil.push(pemisah);
            }
            b'\n' => hasil.push(pemisah),
            b'\x1b' if berbingkai => {}
            _ => hasil.push(nilai),
        }
    }
    if berbingkai {
        hasil.extend_from_slice(b"\x1b[201~");
    }
    hasil
}

const BATAS_RIWAYAT: usize = 100;

#[derive(Default)]
pub struct RiwayatPerintah {
    daftar: Vec<String>,
    indeks: Option<usize>,
    draf: String,
}

impl RiwayatPerintah {
    pub fn baru() -> Self {
        Self::default()
    }
    pub fn catat(&mut self, perintah: String) {
        if !perintah.trim().is_empty() {
            if self.daftar.len() >= BATAS_RIWAYAT {
                self.daftar.remove(0);
            }
            self.daftar.push(perintah);
        }
        self.selesai();
    }
    pub fn sebelumnya(&mut self, masukan: &str) -> Option<String> {
        if self.daftar.is_empty() {
            return None;
        }
        let indeks = match self.indeks {
            Some(indeks) => indeks.saturating_sub(1),
            None => {
                self.draf = masukan.to_string();
                self.daftar.len() - 1
            }
        };
        self.indeks = Some(indeks);
        Some(self.daftar[indeks].clone())
    }
    pub fn berikutnya(&mut self) -> Option<String> {
        let indeks = self.indeks?;
        if indeks + 1 < self.daftar.len() {
            let berikutnya = indeks + 1;
            self.indeks = Some(berikutnya);
            Some(self.daftar[berikutnya].clone())
        } else {
            self.indeks = None;
            Some(std::mem::take(&mut self.draf))
        }
    }
    pub fn selesai(&mut self) {
        self.indeks = None;
        self.draf.clear();
    }
}

#[cfg(test)]
mod pengujian {
    use super::sandi_tempel;
    #[test]
    fn tempel_biasa_menggabungkan_baris() {
        let hasil = sandi_tempel("baris satu\nbaris dua", false);
        assert_eq!(hasil, b"baris satu baris dua");
    }
    #[test]
    fn tempel_berbingkai_mempertahankan_baris() {
        let hasil = sandi_tempel("baris satu\r\nbaris dua", true);
        assert_eq!(hasil, b"\x1b[200~baris satu\nbaris dua\x1b[201~");
    }
    #[test]
    fn tempel_berbingkai_menghapus_escape() {
        let hasil = sandi_tempel("awal\x1bakhir", true);
        assert_eq!(hasil, b"\x1b[200~awalakhir\x1b[201~");
    }
    #[test]
    fn tempel_utf8_dan_urutan_normalisasi() {
        let teks = "é\r\n\r\x1b\n界\x1b[201~";
        assert_eq!(sandi_tempel(teks, false), "é  \x1b 界\x1b[201~".as_bytes());
        assert_eq!(sandi_tempel(teks, true), "\x1b[200~é\n\n\n界[201~\x1b[201~".as_bytes());
        assert!(sandi_tempel("", false).is_empty());
        assert_eq!(sandi_tempel("", true), b"\x1b[200~\x1b[201~");
    }
}
