/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive selection
 * Purpose: Copies selected archive lines without losing absolute row positions
 */

use super::seleksi::{SeleksiTerminal, batas_kolom};

const BATAS_BARIS_SALIN: usize = 2_048;

pub fn teks_seleksi_arsip(seleksi: &SeleksiTerminal, mut baca: impl FnMut(usize) -> Option<String>) -> Option<String> {
    let (awal, akhir) = seleksi.rentang()?;
    let jumlah = akhir.baris.checked_sub(awal.baris)?.checked_add(1)?;
    if jumlah > BATAS_BARIS_SALIN {
        return None;
    }
    let mut hasil = String::new();
    for indeks in awal.baris..=akhir.baris {
        let teks = baca(indeks)?;
        let (mulai, selesai) = batas_kolom(awal, akhir, indeks, &teks);
        if indeks != awal.baris {
            hasil.push_str("\r\n");
        }
        hasil.extend(teks.chars().skip(mulai).take(selesai.saturating_sub(mulai)));
    }
    Some(hasil)
}
