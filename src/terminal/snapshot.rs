/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Grid snapshot
 * Purpose: Captures visible terminal cells, ANSI colors, and cursor position.
 */

use super::{WaifujahatVT, WarnaVt};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelSnapshot {
    pub teks: String,
    pub warna_teks: u32,
    pub warna_latar: u32,
    pub latar_default: bool,
    pub tersembunyi: bool,
    pub lebar_ganda: bool,
    pub pengisi_lebar_ganda: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarisSnapshot {
    pub teks: String,
    pub potongan: Vec<PotonganWarna>,
    pub sel: Vec<SelSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotTerminal {
    pub kolom: usize,
    pub tinggi: usize,
    pub posisi_kursor: (usize, usize),
    pub kursor_terlihat: bool,
    pub baris: Vec<BarisSnapshot>,
}

const PALET_ANSI: [u32; 16] = [
    0x222436, 0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7, 0xbb9af7, 0x7dcfff, 0xc0caf5, 0x414868, 0xff7a93, 0xb9f27c,
    0xffd88b, 0x9abaff, 0xd7b2ff, 0xb3eeff, 0xffffff,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PotonganWarna {
    pub teks: String,
    pub warna_teks: u32,
    pub warna_latar: u32,
    pub latar_default: bool,
    pub tersembunyi: bool,
}

pub(super) fn warna_indeks(indeks: u8) -> u32 {
    match indeks {
        0..=15 => PALET_ANSI[indeks as usize],
        16..=231 => {
            let nilai = (indeks - 16) as u32;
            let merah = nilai / 36;
            let hijau = (nilai / 6) % 6;
            let biru = nilai % 6;
            let komponen = |tingkat: u32| {
                if tingkat == 0 { 0 } else { 55 + tingkat * 40 }
            };
            (komponen(merah) << 16) | (komponen(hijau) << 8) | komponen(biru)
        }
        _ => {
            let abu = 8 + (indeks as u32 - 232) * 10;
            (abu << 16) | (abu << 8) | abu
        }
    }
}

fn rgb_vt(warna: WarnaVt, bawaan: u32) -> u32 {
    match warna {
        WarnaVt::Bawaan => bawaan,
        WarnaVt::Indeks(i) => warna_indeks(i),
        WarnaVt::Rgb(r, g, b) => (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b),
    }
}

fn snapshot_vt(
    ukuran: (usize, usize),
    posisi_kursor: (usize, usize),
    kursor_terlihat: bool,
    warna_teks: u32,
    warna_latar: u32,
    ambil_sel: impl Fn(usize, usize) -> Option<super::SelVt>,
) -> SnapshotTerminal {
    let (kolom, tinggi) = ukuran;
    let baris = (0..tinggi)
        .map(|y| {
            let mut teks = String::new();
            let mut potongan: Vec<PotonganWarna> = Vec::new();
            let sel = (0..kolom)
                .map(|x| {
                    let s = ambil_sel(y, x).expect("Sel VT tidak tersedia");
                    let mut depan = rgb_vt(s.depan, warna_teks);
                    let mut belakang = rgb_vt(s.belakang, warna_latar);
                    if s.terbalik {
                        std::mem::swap(&mut depan, &mut belakang);
                    }
                    let latar_default = !s.terbalik && s.belakang == WarnaVt::Bawaan;
                    if s.tersembunyi {
                        depan = belakang;
                    }
                    if !s.pengisi_lebar_ganda {
                        teks.push_str(&s.teks);
                        if let Some(akhir) = potongan.last_mut()
                            && akhir.warna_teks == depan
                            && akhir.warna_latar == belakang
                            && akhir.latar_default == latar_default
                            && akhir.tersembunyi == s.tersembunyi
                        {
                            akhir.teks.push_str(&s.teks);
                        } else {
                            potongan.push(PotonganWarna {
                                teks: s.teks.clone(),
                                warna_teks: depan,
                                warna_latar: belakang,
                                latar_default,
                                tersembunyi: s.tersembunyi,
                            });
                        }
                    }
                    SelSnapshot {
                        teks: s.teks,
                        warna_teks: depan,
                        warna_latar: belakang,
                        latar_default,
                        tersembunyi: s.tersembunyi,
                        lebar_ganda: s.lebar_ganda,
                        pengisi_lebar_ganda: s.pengisi_lebar_ganda,
                    }
                })
                .collect();
            while let Some(akhir) = potongan.last_mut() {
                akhir.teks.truncate(akhir.teks.trim_end_matches(' ').len());
                if akhir.teks.is_empty() {
                    potongan.pop();
                } else {
                    break;
                }
            }
            BarisSnapshot { teks: teks.trim_end_matches(' ').to_string(), potongan, sel }
        })
        .collect();
    SnapshotTerminal { kolom, tinggi, posisi_kursor, kursor_terlihat, baris }
}

impl WaifujahatVT {
    pub fn ambil_snapshot(&self, warna_teks: u32, warna_latar: u32) -> SnapshotTerminal {
        snapshot_vt(self.ukuran(), self.posisi_kursor(), self.kursor_terlihat(), warna_teks, warna_latar, |y, x| {
            self.sel(y, x)
        })
    }
}

impl super::MotorTerminalVt {
    pub fn ambil_snapshot(&self, warna_teks: u32, warna_latar: u32) -> SnapshotTerminal {
        snapshot_vt(self.ukuran(), self.posisi_kursor(), self.kursor_terlihat(), warna_teks, warna_latar, |y, x| {
            self.sel(y, x)
        })
    }
    pub fn baris_berwarna(&self, warna_teks: u32, warna_latar: u32) -> Vec<Vec<PotonganWarna>> {
        self.ambil_snapshot(warna_teks, warna_latar).baris.into_iter().map(|b| b.potongan).collect()
    }
}
