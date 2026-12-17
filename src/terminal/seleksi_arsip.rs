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

#[cfg(test)]
mod pengujian {
    use super::teks_seleksi_arsip;
    use crate::terminal::{PosisiSeleksi, SeleksiTerminal};
    fn buat_seleksi(awal: (usize, usize), akhir: (usize, usize)) -> SeleksiTerminal {
        let mut seleksi = SeleksiTerminal::baru();
        seleksi.mulai(PosisiSeleksi::baru(awal.0, awal.1));
        seleksi.perbarui(PosisiSeleksi::baru(akhir.0, akhir.1));
        seleksi.selesai();
        seleksi
    }
    #[test]
    fn menyalin_potongan_satu_baris() {
        let seleksi = buat_seleksi((52, 2), (52, 5));
        assert_eq!(
            teks_seleksi_arsip(&seleksi, |indeks| { (indeks == 52).then(|| "ABCDEFG".to_owned()) }),
            Some("CDE".to_owned())
        );
    }
    #[test]
    fn menyalin_beberapa_baris_dengan_crlf() {
        let seleksi = buat_seleksi((90, 2), (92, 3));
        let baris = ["abcde", "tengah", "XYZ123"];
        assert_eq!(
            teks_seleksi_arsip(&seleksi, |indeks| {
                baris.get(indeks.checked_sub(90)?).map(|teks| (*teks).to_owned())
            }),
            Some("cde\r\ntengah\r\nXYZ".to_owned())
        );
    }
    #[test]
    fn seleksi_terbalik_tetap_berurutan() {
        let seleksi = buat_seleksi((101, 4), (100, 1));
        assert_eq!(
            teks_seleksi_arsip(&seleksi, |indeks| match indeks {
                100 => Some("abcdef".to_owned()),
                101 => Some("ghijk".to_owned()),
                _ => None,
            }),
            Some("bcdef\r\nghij".to_owned())
        );
    }
    #[test]
    fn unicode_dihitung_berdasarkan_karakter() {
        let seleksi = buat_seleksi((999, 1), (999, 4));
        assert_eq!(teks_seleksi_arsip(&seleksi, |_| Some("A日本語Z".to_owned())), Some("日本語".to_owned()));
    }
    #[test]
    fn halaman_yang_belum_dimuat_tidak_disalin_sebagian() {
        let seleksi = buat_seleksi((10, 0), (12, 2));
        assert_eq!(teks_seleksi_arsip(&seleksi, |indeks| { (indeks != 11).then(|| "baris".to_owned()) }), None);
    }
    #[test]
    fn seleksi_kosong_tidak_disalin() {
        let seleksi = SeleksiTerminal::baru();
        assert_eq!(teks_seleksi_arsip(&seleksi, |_| Some(String::new())), None);
    }
    #[test]
    fn batas_baris_mencegah_alokasi_besar() {
        let seleksi = buat_seleksi((0, 0), (2_048, 1));
        assert_eq!(teks_seleksi_arsip(&seleksi, |_| Some("a".into())), None);
    }
    #[test]
    fn seleksi_pendek_dapat_memuat_baris_kosong() {
        let seleksi = buat_seleksi((4, 2), (6, 0));
        let baris = ["teks", "", "akhir"];
        assert_eq!(
            teks_seleksi_arsip(&seleksi, |indeks| { baris.get(indeks.checked_sub(4)?).map(|teks| (*teks).into()) }),
            Some("ks\r\n\r\n".into())
        );
    }
}
