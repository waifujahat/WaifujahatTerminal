/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Independent screen reducer
 * Purpose: Applies bounded VT actions with paired wide cells and selected grapheme extensions
 */

use super::AksiSemantik;

fn cocok_satu_kolom(c: char) -> bool {
    matches!(
        c,
        ' '..='~'
            | '\u{a0}'..='\u{ac}'
            | '\u{ae}'..='\u{2ff}'
            | '\u{370}'..='\u{377}'
            | '\u{37a}'..='\u{37f}'
            | '\u{384}'..='\u{38a}'
            | '\u{38c}'
            | '\u{38e}'..='\u{3a1}'
            | '\u{3a3}'..='\u{482}'
            | '\u{48a}'..='\u{52f}'
            | '\u{1e00}'..='\u{1f15}'
            | '\u{1f18}'..='\u{1f1d}'
            | '\u{1f20}'..='\u{1f45}'
            | '\u{1f48}'..='\u{1f4d}'
            | '\u{1f50}'..='\u{1f57}'
            | '\u{1f59}'
            | '\u{1f5b}'
            | '\u{1f5d}'
            | '\u{1f5f}'..='\u{1f7d}'
            | '\u{1f80}'..='\u{1fb4}'
            | '\u{1fb6}'..='\u{1fc4}'
            | '\u{1fc6}'..='\u{1fd3}'
            | '\u{1fd6}'..='\u{1fdb}'
            | '\u{1fdd}'..='\u{1fef}'
            | '\u{1ff2}'..='\u{1ff4}'
            | '\u{1ff6}'..='\u{1ffe}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2010}'..='\u{2027}'
            | '\u{202f}'..='\u{205f}'
            | '\u{2070}'..='\u{2071}'
            | '\u{2074}'..='\u{208e}'
            | '\u{2090}'..='\u{209c}'
            | '\u{20a0}'..='\u{20c0}'
            | '\u{2100}'..='\u{218b}'
            | '\u{2190}'..='\u{2319}'
            | '\u{231c}'..='\u{2328}'
            | '\u{232b}'..='\u{23e8}'
            | '\u{23ed}'..='\u{23ef}'
            | '\u{23f1}'..='\u{23f2}'
            | '\u{23f4}'..='\u{2426}'
            | '\u{2440}'..='\u{244a}'
            | '\u{2460}'..='\u{25fc}'
            | '\u{25ff}'
            | '\u{2601}'..='\u{2613}'
            | '\u{2616}'..='\u{2647}'
            | '\u{2654}'..='\u{267e}'
            | '\u{2680}'..='\u{2692}'
            | '\u{2694}'..='\u{26a0}'
            | '\u{26a2}'..='\u{26a9}'
            | '\u{26ac}'..='\u{26bc}'
            | '\u{26bf}'..='\u{26c3}'
            | '\u{26c6}'..='\u{26cd}'
            | '\u{26cf}'..='\u{26d3}'
            | '\u{26d5}'..='\u{26e9}'
            | '\u{26eb}'..='\u{26f1}'
            | '\u{26f4}'
            | '\u{26f6}'..='\u{26f9}'
            | '\u{26fb}'..='\u{26fc}'
            | '\u{26fe}'..='\u{2704}'
            | '\u{2706}'..='\u{2709}'
            | '\u{270c}'..='\u{2727}'
            | '\u{2729}'..='\u{274b}'
            | '\u{274d}'
            | '\u{274f}'..='\u{2752}'
            | '\u{2756}'
            | '\u{2758}'..='\u{2763}'
            | '\u{2765}'..='\u{2794}'
            | '\u{2798}'..='\u{27af}'
            | '\u{27b1}'..='\u{27be}'
            | '\u{303f}'
            | '\u{ff61}'..='\u{ffbe}'
            | '\u{ffc2}'..='\u{ffc7}'
            | '\u{ffca}'..='\u{ffcf}'
            | '\u{ffd2}'..='\u{ffd7}'
            | '\u{ffda}'..='\u{ffdc}'
            | '\u{ffe8}'..='\u{ffee}'
            | '\u{fffd}'
            | '\u{1f321}'..='\u{1f32c}'
            | '\u{1f336}'
            | '\u{1f37d}'
            | '\u{1f394}'..='\u{1f39f}'
            | '\u{1f3cb}'..='\u{1f3ce}'
            | '\u{1f3d4}'..='\u{1f3df}'
            | '\u{1f3f1}'..='\u{1f3f3}'
            | '\u{1f3f5}'..='\u{1f3f7}'
            | '\u{1f43f}'
            | '\u{1f441}'
            | '\u{1f4fd}'..='\u{1f4fe}'
            | '\u{1f53e}'..='\u{1f54a}'
            | '\u{1f54f}'
            | '\u{1f568}'..='\u{1f579}'
            | '\u{1f57b}'..='\u{1f594}'
            | '\u{1f597}'..='\u{1f5a3}'
            | '\u{1f5a5}'..='\u{1f5fa}'
            | '\u{1f650}'..='\u{1f67f}'
            | '\u{1f6c6}'..='\u{1f6cb}'
            | '\u{1f6cd}'..='\u{1f6cf}'
            | '\u{1f6d3}'..='\u{1f6d4}'
            | '\u{1f6e0}'..='\u{1f6ea}'
            | '\u{1f6f0}'..='\u{1f6f3}'
            | '\u{1f700}'..='\u{1f776}'
            | '\u{1f77b}'..='\u{1f7d9}'
            | '\u{1f800}'..='\u{1f80b}'
            | '\u{1f810}'..='\u{1f847}'
            | '\u{1f850}'..='\u{1f859}'
            | '\u{1f860}'..='\u{1f887}'
            | '\u{1f890}'..='\u{1f8ad}'
            | '\u{1f8b0}'..='\u{1f8b1}'
            | '\u{1f900}'..='\u{1f90b}'
            | '\u{1f93b}'
            | '\u{1f946}'
            | '\u{1fa00}'..='\u{1fa53}'
            | '\u{1fa60}'..='\u{1fa6d}'
    )
}

fn cocok_dua_kolom(c: char) -> bool {
    matches!(
        c,
        '\u{231a}'..='\u{231b}'
            | '\u{2329}'..='\u{232a}'
            | '\u{23e9}'..='\u{23ec}'
            | '\u{23f0}'
            | '\u{23f3}'
            | '\u{25fd}'..='\u{25fe}'
            | '\u{2614}'..='\u{2615}'
            | '\u{2648}'..='\u{2653}'
            | '\u{267f}'
            | '\u{2693}'
            | '\u{26a1}'
            | '\u{26aa}'..='\u{26ab}'
            | '\u{26bd}'..='\u{26be}'
            | '\u{26c4}'..='\u{26c5}'
            | '\u{26ce}'
            | '\u{26d4}'
            | '\u{26ea}'
            | '\u{26f2}'..='\u{26f3}'
            | '\u{26f5}'
            | '\u{26fa}'
            | '\u{26fd}'
            | '\u{2705}'
            | '\u{270a}'..='\u{270b}'
            | '\u{2728}'
            | '\u{274c}'
            | '\u{274e}'
            | '\u{2753}'..='\u{2755}'
            | '\u{2757}'
            | '\u{2795}'..='\u{2797}'
            | '\u{27b0}'
            | '\u{27bf}'
            | '\u{3000}'..='\u{3029}'
            | '\u{3030}'..='\u{303e}'
            | '\u{3041}'..='\u{3096}'
            | '\u{309b}'..='\u{30ff}'
            | '\u{31f0}'..='\u{31ff}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{ac00}'..='\u{d7a3}'
            | '\u{f900}'..='\u{fa6d}'
            | '\u{fa70}'..='\u{fad9}'
            | '\u{ff01}'..='\u{ff60}'
            | '\u{ffe0}'..='\u{ffe6}'
            | '\u{1f300}'..='\u{1f320}'
            | '\u{1f32d}'..='\u{1f335}'
            | '\u{1f337}'..='\u{1f37c}'
            | '\u{1f37e}'..='\u{1f393}'
            | '\u{1f3a0}'..='\u{1f3ca}'
            | '\u{1f3cf}'..='\u{1f3d3}'
            | '\u{1f3e0}'..='\u{1f3f0}'
            | '\u{1f3f4}'
            | '\u{1f3f8}'..='\u{1f3fa}'
            | '\u{1f400}'..='\u{1f43e}'
            | '\u{1f440}'
            | '\u{1f442}'..='\u{1f4fc}'
            | '\u{1f4ff}'..='\u{1f53d}'
            | '\u{1f54b}'..='\u{1f54e}'
            | '\u{1f550}'..='\u{1f567}'
            | '\u{1f57a}'
            | '\u{1f595}'..='\u{1f596}'
            | '\u{1f5a4}'
            | '\u{1f5fb}'..='\u{1f64f}'
            | '\u{1f680}'..='\u{1f6c5}'
            | '\u{1f6cc}'
            | '\u{1f6d0}'..='\u{1f6d2}'
            | '\u{1f6d5}'..='\u{1f6d7}'
            | '\u{1f6dc}'..='\u{1f6df}'
            | '\u{1f6eb}'..='\u{1f6ec}'
            | '\u{1f6f4}'..='\u{1f6fc}'
            | '\u{1f7e0}'..='\u{1f7eb}'
            | '\u{1f7f0}'
            | '\u{1f90c}'..='\u{1f93a}'
            | '\u{1f93c}'..='\u{1f945}'
            | '\u{1f947}'..='\u{1f9ff}'
            | '\u{1fa70}'..='\u{1fa7c}'
            | '\u{1fa80}'..='\u{1fa88}'
            | '\u{1fa90}'..='\u{1fabd}'
            | '\u{1fabf}'..='\u{1fac5}'
            | '\u{1face}'..='\u{1fadb}'
            | '\u{1fae0}'..='\u{1fae8}'
            | '\u{1faf0}'..='\u{1faf8}'
            | '\u{20000}'..='\u{2a6df}'
            | '\u{2a700}'..='\u{2b739}'
            | '\u{2b740}'..='\u{2b81d}'
            | '\u{2b820}'..='\u{2cea1}'
            | '\u{2ceb0}'..='\u{2ebe0}'
            | '\u{2ebf0}'..='\u{2ee5d}'
            | '\u{2f800}'..='\u{2fa1d}'
            | '\u{30000}'..='\u{3134a}'
            | '\u{31350}'..='\u{323af}'
    )
}

fn lebar_skalar(c: char) -> Option<usize> {
    if cocok_satu_kolom(c) {
        Some(1)
    } else if dasar_modifier_emoji(c)
        || indikator_regional(c)
        || dasar_vs16(c)
        || dasar_zwj(c)
        || c == '\u{1f4bb}'
        || cocok_dua_kolom(c)
        || matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{ff01}'..='\u{ff60}' | '\u{1f600}')
    {
        Some(2)
    } else {
        None
    }
}

fn dasar_modifier_emoji(c: char) -> bool {
    matches!(c, '\u{1f44b}' | '\u{1f44d}')
}

fn indikator_regional(c: char) -> bool {
    matches!(c, '\u{1f1e6}'..='\u{1f1ff}')
}

fn dasar_vs16(c: char) -> bool {
    matches!(c, '\u{2600}' | '\u{2764}')
}

fn dasar_zwj(c: char) -> bool {
    matches!(c, '\u{1f468}' | '\u{1f469}')
}

fn modifier_emoji(c: char) -> bool {
    matches!(c, '\u{1f3fb}'..='\u{1f3ff}')
}

const MAKS_TANDA: usize = 4;
type TandaSel = [char; MAKS_TANDA];

fn tanda_gabung(c: char) -> bool {
    matches!(
        c,
        '\u{300}'..='\u{36f}'
            | '\u{483}'..='\u{489}'
            | '\u{1ab0}'..='\u{1ace}'
            | '\u{1dc0}'..='\u{1dff}'
            | '\u{20d0}'..='\u{20e2}'
            | '\u{20e4}'..='\u{20f0}'
            | '\u{3099}'..='\u{309a}'
            | '\u{fe20}'..='\u{fe2f}'
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum BentukSel {
    #[default]
    Tunggal,
    AwalLebar,
    Lanjutan,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WarnaVt {
    #[default]
    Bawaan,
    Indeks(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RendisiVt {
    depan: WarnaVt,
    belakang: WarnaVt,
    tebal: bool,
    miring: bool,
    garis_bawah: bool,
    terbalik: bool,
    tersembunyi: bool,
}

impl RendisiVt {
    fn ubah(mut self, parameter: &[Option<u16>]) -> Option<Self> {
        let mut i = 0;
        if parameter.is_empty() {
            return Some(Self::default());
        }
        while i < parameter.len() {
            let kode = parameter[i].unwrap_or(0);
            i += 1;
            match kode {
                0 => self = Self::default(),
                1 => self.tebal = true,
                3 => self.miring = true,
                4 => self.garis_bawah = true,
                7 => self.terbalik = true,
                8 => self.tersembunyi = true,
                22 => self.tebal = false,
                23 => self.miring = false,
                24 => self.garis_bawah = false,
                27 => self.terbalik = false,
                28 => self.tersembunyi = false,
                30..=37 => self.depan = WarnaVt::Indeks((kode - 30) as u8),
                40..=47 => self.belakang = WarnaVt::Indeks((kode - 40) as u8),
                90..=97 => self.depan = WarnaVt::Indeks((kode - 90 + 8) as u8),
                100..=107 => self.belakang = WarnaVt::Indeks((kode - 100 + 8) as u8),
                39 => self.depan = WarnaVt::Bawaan,
                49 => self.belakang = WarnaVt::Bawaan,
                38 | 48 => {
                    let mode = (*parameter.get(i)?)?;
                    i += 1;
                    let warna = match mode {
                        5 => {
                            let n = u8::try_from((*parameter.get(i)?)?).ok()?;
                            i += 1;
                            WarnaVt::Indeks(n)
                        }
                        2 => {
                            let r = u8::try_from((*parameter.get(i)?)?).ok()?;
                            let g = u8::try_from((*parameter.get(i + 1)?)?).ok()?;
                            let b = u8::try_from((*parameter.get(i + 2)?)?).ok()?;
                            i += 3;
                            WarnaVt::Rgb(r, g, b)
                        }
                        _ => return None,
                    };
                    if kode == 38 {
                        self.depan = warna;
                    } else {
                        self.belakang = warna;
                    }
                }
                _ => return None,
            }
        }
        Some(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SelLogis {
    karakter: char,
    bentuk: BentukSel,
    tanda: TandaSel,
    atribut: RendisiVt,
    tertulis: bool,
    identitas: u64,
}

#[derive(Debug, PartialEq, Eq)]
struct SegmenLogis {
    baris: usize,
    sel: Vec<SelLogis>,
    panjang_efektif: usize,
}

#[derive(Debug, PartialEq, Eq)]
struct BarisLogis {
    segmen: Vec<SegmenLogis>,
}

#[derive(Debug, PartialEq, Eq)]
struct BarisReflow {
    sel: Vec<SelLogis>,
    sambung: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct RencanaViewport {
    baris: Vec<BarisReflow>,
    terlihat: std::ops::Range<usize>,
    padding_bawah: usize,
    kursor: (usize, usize),
    bungkus: bool,
    kursor_dibatasi: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LayarUtama {
    sel: Vec<char>,
    bentuk: Vec<BentukSel>,
    tanda: Vec<TandaSel>,
    atribut: Vec<RendisiVt>,
    sambung: Vec<bool>,
    padding_bungkus: Vec<bool>,
    tertulis: Vec<bool>,
    identitas: Vec<u64>,
    rendisi: RendisiVt,
    kursor: (usize, usize),
    tersimpan: Option<(usize, usize)>,
    bungkus: bool,
    margin: (usize, usize),
    origin: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ModeMouse {
    #[default]
    Mati,
    Tombol,
    Seret,
    Gerak,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ModeMasukan {
    kursor_aplikasi: bool,
    tempel_berkurung: bool,
    fokus: bool,
    mouse: ModeMouse,
    mouse_sgr: bool,
}

const BATAS_RESPONS: usize = 4096;
const BATAS_BARIS_RIWAYAT: usize = 2048;
const BATAS_SEL_RIWAYAT: usize = 131072;
const BATAS_BARIS_SESI: usize = 100_000;
const BATAS_SEL_SESI: usize = 2_097_152;
const BATAS_CADANGAN_SESI: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq)]
struct BarisRiwayat {
    sel: Vec<SelLogis>,
    sambung: bool,
    padding_bungkus: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MesinVt {
    kolom: usize,
    baris: usize,
    sel: Vec<char>,
    bentuk: Vec<BentukSel>,
    tanda: Vec<TandaSel>,
    atribut: Vec<RendisiVt>,
    sambung: Vec<bool>,
    padding_bungkus: Vec<bool>,
    tertulis: Vec<bool>,
    identitas: Vec<u64>,
    rendisi: RendisiVt,
    bungkus_otomatis: bool,
    kursor_tampak: bool,
    kursor: (usize, usize),
    tersimpan: Option<(usize, usize)>,
    bungkus: bool,
    tidak_didukung: u64,
    mode_masukan: ModeMasukan,
    respons: Vec<u8>,
    panjang_respons: Vec<usize>,
    riwayat: std::collections::VecDeque<BarisRiwayat>,
    jumlah_sel_riwayat: usize,
    batas_riwayat_normal: usize,
    batas_riwayat_aktif: usize,
    batas_sel_riwayat: usize,
    layar_utama: Option<LayarUtama>,
    jangkar_tanda: Option<usize>,
    zwj_tertunda: bool,
    margin: (usize, usize),
    origin: bool,
}

impl MesinVt {
    fn baru(kolom: usize, baris: usize) -> Option<Self> {
        if !(1..=512).contains(&kolom) || !(1..=512).contains(&baris) {
            return None;
        }
        Some(Self {
            kolom,
            baris,
            sel: vec![' '; kolom * baris],
            bentuk: vec![BentukSel::Tunggal; kolom * baris],
            tanda: vec![['\0'; MAKS_TANDA]; kolom * baris],
            atribut: vec![RendisiVt::default(); kolom * baris],
            sambung: vec![false; baris],
            padding_bungkus: vec![false; baris],
            tertulis: vec![false; kolom * baris],
            identitas: vec![0; kolom * baris],
            rendisi: RendisiVt::default(),
            bungkus_otomatis: true,
            kursor_tampak: true,
            kursor: (0, 0),
            tersimpan: None,
            bungkus: false,
            tidak_didukung: 0,
            mode_masukan: ModeMasukan::default(),
            respons: Vec::new(),
            panjang_respons: Vec::new(),
            riwayat: std::collections::VecDeque::new(),
            jumlah_sel_riwayat: 0,
            batas_riwayat_normal: BATAS_BARIS_RIWAYAT,
            batas_riwayat_aktif: BATAS_BARIS_RIWAYAT,
            batas_sel_riwayat: BATAS_SEL_RIWAYAT,
            layar_utama: None,
            jangkar_tanda: None,
            zwj_tertunda: false,
            margin: (0, baris - 1),
            origin: false,
        })
    }
    fn indeks(&self) -> usize {
        self.kursor.0 * self.kolom + self.kursor.1
    }
    fn kosongkan(&mut self, mut rentang: std::ops::Range<usize>) {
        if rentang.is_empty() {
            return;
        }
        if self.bentuk[rentang.start] == BentukSel::Lanjutan {
            rentang.start -= 1;
        }
        if self.bentuk[rentang.end - 1] == BentukSel::AwalLebar {
            rentang.end += 1;
        }
        let awal = rentang.start / self.kolom;
        let akhir = rentang.end / self.kolom;
        if awal < akhir {
            self.padding_bungkus[awal..akhir].fill(false);
        }
        self.identitas[rentang.clone()].fill(0);
        self.tertulis[rentang.clone()].fill(false);
        self.sel[rentang.clone()].fill(' ');
        self.bentuk[rentang.clone()].fill(BentukSel::Tunggal);
        self.tanda[rentang.clone()].fill(['\0'; MAKS_TANDA]);
        self.atribut[rentang].fill(self.rendisi);
    }
    fn hapus(&mut self, rentang: std::ops::Range<usize>) {
        let awal = rentang.start.div_ceil(self.kolom);
        let akhir = rentang.end / self.kolom;
        if awal < akhir {
            self.sambung[awal..akhir].fill(false);
        }
        self.kosongkan(rentang);
    }
    fn salin_sel(&mut self, sumber: std::ops::Range<usize>, tujuan: usize) {
        self.sel.copy_within(sumber.clone(), tujuan);
        self.bentuk.copy_within(sumber.clone(), tujuan);
        self.tanda.copy_within(sumber.clone(), tujuan);
        self.atribut.copy_within(sumber.clone(), tujuan);
        self.identitas.copy_within(sumber.clone(), tujuan);
        self.tertulis.copy_within(sumber, tujuan);
    }
    fn isi_kosong(&mut self, rentang: std::ops::Range<usize>) {
        self.sel[rentang.clone()].fill(' ');
        self.bentuk[rentang.clone()].fill(BentukSel::Tunggal);
        self.tanda[rentang.clone()].fill(['\0'; MAKS_TANDA]);
        self.atribut[rentang.clone()].fill(self.rendisi);
        self.identitas[rentang.clone()].fill(0);
        self.tertulis[rentang].fill(false);
    }
    fn putus_pasangan(&mut self, batas: usize) {
        if batas < self.sel.len() && self.bentuk[batas] == BentukSel::Lanjutan {
            self.kosongkan(batas - 1..batas + 1);
        }
    }
    fn ubah_karakter(&mut self, jumlah: u16, sisip: bool) {
        let y = self.kursor.0;
        let awal = self.indeks();
        let akhir = (y + 1) * self.kolom;
        let n = usize::from(jumlah.max(1)).min(akhir - awal);
        self.bungkus = false;
        self.putus_pasangan(awal);
        if sisip {
            self.putus_pasangan(akhir - n);
            self.salin_sel(awal..akhir - n, awal + n);
            self.isi_kosong(awal..awal + n);
        } else {
            self.putus_pasangan(awal + n);
            self.salin_sel(awal + n..akhir, awal);
            self.isi_kosong(akhir - n..akhir);
        }
        self.sambung[y] = false;
        self.padding_bungkus[y] = false;
    }
    fn ubah_baris(&mut self, jumlah: u16, sisip: bool) {
        let y = self.kursor.0;
        if !(self.margin.0..=self.margin.1).contains(&y) {
            return;
        }
        let akhir = self.margin.1 + 1;
        let n = usize::from(jumlah.max(1)).min(akhir - y);
        let k = self.kolom;
        self.bungkus = false;
        if sisip {
            self.salin_sel(y * k..(akhir - n) * k, (y + n) * k);
            self.sambung.copy_within(y..akhir - n, y + n);
            self.padding_bungkus.copy_within(y..akhir - n, y + n);
            self.kosongkan(y * k..(y + n) * k);
            self.sambung[y..y + n].fill(false);
            self.padding_bungkus[y..y + n].fill(false);
        } else {
            self.salin_sel((y + n) * k..akhir * k, y * k);
            self.sambung.copy_within(y + n..akhir, y);
            self.padding_bungkus.copy_within(y + n..akhir, y);
            self.kosongkan((akhir - n) * k..akhir * k);
            self.sambung[akhir - n..akhir].fill(false);
            self.padding_bungkus[akhir - n..akhir].fill(false);
            if akhir - n > y {
                self.sambung[akhir - n - 1] = false;
                self.padding_bungkus[akhir - n - 1] = false;
            }
        }
        if y > 0 {
            self.sambung[y - 1] = false;
            self.padding_bungkus[y - 1] = false;
        }
        self.sambung[akhir - 1] = false;
        self.padding_bungkus[akhir - 1] = false;
    }
    fn rentang_logis(&self) -> Vec<std::ops::Range<usize>> {
        let mut hasil = Vec::new();
        let mut awal = 0;
        for (baris, &sambung) in self.sambung.iter().enumerate() {
            if !sambung || baris + 1 == self.baris {
                hasil.push(awal..baris + 1);
                awal = baris + 1;
            }
        }
        hasil
    }
    fn isi_logis(&self) -> Vec<BarisLogis> {
        self.rentang_logis()
            .into_iter()
            .map(|rentang| BarisLogis {
                segmen: rentang
                    .map(|baris| {
                        let awal = baris * self.kolom;
                        let sel: Vec<_> = (awal..awal + self.kolom)
                            .map(|i| SelLogis {
                                karakter: self.sel[i],
                                bentuk: self.bentuk[i],
                                tanda: self.tanda[i],
                                atribut: self.atribut[i],
                                tertulis: self.tertulis[i],
                                identitas: self.identitas[i],
                            })
                            .collect();
                        let panjang_efektif = sel
                            .iter()
                            .rposition(|s| s.tertulis || s.atribut != RendisiVt::default())
                            .map_or(0, |i| i + 1);
                        SegmenLogis { baris, sel, panjang_efektif }
                    })
                    .collect(),
            })
            .collect()
    }
    fn isi_logis_resize(&self, native: bool) -> Option<Vec<BarisLogis>> {
        let mut hasil = Vec::new();
        let mut segmen = Vec::new();
        for (baris, riwayat) in self.riwayat.iter().enumerate() {
            let mut panjang_efektif =
                riwayat.sel.iter().rposition(|s| s.tertulis || s.atribut != RendisiVt::default()).map_or(0, |i| i + 1);
            if riwayat.sambung
                && panjang_efektif != riwayat.sel.len()
                && !(riwayat.padding_bungkus && panjang_efektif + 1 == riwayat.sel.len())
            {
                if !native {
                    return None;
                }
                panjang_efektif = riwayat.sel.len();
            }
            segmen.push(SegmenLogis { baris, sel: riwayat.sel.clone(), panjang_efektif });
            if !riwayat.sambung || (native && baris + 1 == self.riwayat.len()) {
                hasil.push(BarisLogis { segmen: std::mem::take(&mut segmen) });
            }
        }
        for logis in self.isi_logis() {
            for mut bagian in logis.segmen {
                if native {
                    let y = bagian.baris;
                    if self.sambung[y] && !(self.padding_bungkus[y] && bagian.panjang_efektif + 1 == self.kolom) {
                        bagian.panjang_efektif = self.kolom;
                    }
                    if self.kursor.0 == y {
                        bagian.panjang_efektif = bagian.panjang_efektif.max(self.kursor.1 + usize::from(self.bungkus));
                    }
                    if let Some((baris, x)) = self.tersimpan
                        && baris == y
                    {
                        bagian.panjang_efektif = bagian.panjang_efektif.max(x);
                    }
                }
                bagian.baris += self.riwayat.len();
                segmen.push(bagian);
            }
            hasil.push(BarisLogis { segmen: std::mem::take(&mut segmen) });
        }
        Some(hasil)
    }
    #[cfg(test)]
    fn proyeksi_reflow(&self, kolom: usize) -> Option<Vec<BarisReflow>> {
        Self::proyeksi_logis(&self.isi_logis(), kolom)
    }
    fn proyeksi_logis(logis: &[BarisLogis], kolom: usize) -> Option<Vec<BarisReflow>> {
        if !(1..=512).contains(&kolom) {
            return None;
        }
        let mut hasil = Vec::new();
        for logis in logis {
            let mut baris = Vec::new();
            for segmen in &logis.segmen {
                let sel = segmen.sel.get(..segmen.panjang_efektif)?;
                let mut i = 0;
                while i < sel.len() {
                    let lebar = match sel[i].bentuk {
                        BentukSel::Tunggal => 1,
                        BentukSel::AwalLebar => {
                            if sel.get(i + 1)?.bentuk != BentukSel::Lanjutan {
                                return None;
                            }
                            2
                        }
                        BentukSel::Lanjutan => return None,
                    };
                    if lebar > kolom {
                        return None;
                    }
                    if baris.len() + lebar > kolom {
                        hasil.push(BarisReflow { sel: std::mem::take(&mut baris), sambung: true });
                    }
                    baris.extend_from_slice(&sel[i..i + lebar]);
                    i += lebar;
                }
            }
            hasil.push(BarisReflow { sel: baris, sambung: false });
        }
        Some(hasil)
    }
    #[cfg(test)]
    fn rencana_viewport(&self, kolom: usize, tinggi: usize) -> Option<RencanaViewport> {
        self.rencana_viewport_posisi(kolom, tinggi, self.kursor, self.bungkus)
    }
    #[cfg(test)]
    fn rencana_viewport_posisi(
        &self,
        kolom: usize,
        tinggi: usize,
        kursor: (usize, usize),
        bungkus_asal: bool,
    ) -> Option<RencanaViewport> {
        let logis = self.isi_logis();
        self.rencana_logis(&logis, self.proyeksi_reflow(kolom)?, tinggi, (kursor, bungkus_asal, false), (0, 0), kolom)
    }
    fn rencana_logis(
        &self,
        logis: &[BarisLogis],
        baris: Vec<BarisReflow>,
        tinggi: usize,
        posisi: ((usize, usize), bool, bool),
        batas_riwayat: (usize, usize),
        kolom: usize,
    ) -> Option<RencanaViewport> {
        let (kursor, bungkus_asal, izinkan_bungkus_baru) = posisi;
        let (jumlah_riwayat, awal_minimum) = batas_riwayat;
        if !(1..=512).contains(&tinggi) {
            return None;
        }
        let mut nomor_logis = 0;
        let mut offset = 0;
        let mut dibatasi = false;
        let mut ditemukan = false;
        for (nomor, logis) in logis.iter().enumerate() {
            let mut panjang = 0;
            for segmen in &logis.segmen {
                if segmen.baris == kursor.0 + jumlah_riwayat {
                    nomor_logis = nomor;
                    let posisi = kursor.1 + usize::from(bungkus_asal);
                    dibatasi = posisi > segmen.panjang_efektif
                        || (self.padding_bungkus[kursor.0] && kursor.1 == self.kolom - 1);
                    offset = panjang + posisi.min(segmen.panjang_efektif);
                    ditemukan = true;
                    break;
                }
                panjang += segmen.panjang_efektif;
            }
            if ditemukan {
                break;
            }
        }
        if !ditemukan {
            return None;
        }
        let mut nomor = 0;
        let mut tujuan = None;
        for (i, b) in baris.iter().enumerate() {
            if nomor == nomor_logis {
                let panjang = b.sel.len();
                if offset < panjang {
                    tujuan = Some((i, offset, false));
                    break;
                }
                if offset == panjang && panjang == kolom && (bungkus_asal || (izinkan_bungkus_baru && !b.sambung)) {
                    tujuan = Some((i, kolom - 1, true));
                    break;
                }
                if !b.sambung {
                    if offset != panjang {
                        return None;
                    }
                    dibatasi |= panjang == kolom;
                    tujuan = Some((i, panjang.min(kolom - 1), false));
                    break;
                }
                offset -= panjang;
            }
            if !b.sambung {
                nomor += 1;
            }
        }
        let (y, x, bungkus) = tujuan?;
        if y < awal_minimum {
            return None;
        }
        let awal = baris.len().saturating_sub(tinggi).max(awal_minimum).min(y);
        let akhir = (awal + tinggi).min(baris.len());
        Some(RencanaViewport {
            baris,
            terlihat: awal..akhir,
            padding_bawah: tinggi - (akhir - awal),
            kursor: (y - awal, x),
            bungkus,
            kursor_dibatasi: dibatasi,
        })
    }
    fn resize_fisik(&self, kolom: usize, tinggi: usize, potong: bool) -> Option<Self> {
        let mut calon = Self::baru(kolom, tinggi)?;
        calon.batas_riwayat_normal = self.batas_riwayat_normal;
        calon.batas_riwayat_aktif = self.batas_riwayat_aktif;
        calon.batas_sel_riwayat = self.batas_sel_riwayat;
        let lebar = kolom.min(self.kolom);
        let baris = tinggi.min(self.baris);
        if !potong {
            if kolom != self.kolom
                && (self.sambung.iter().any(|&s| s) || self.riwayat.back().is_some_and(|b| b.sambung))
            {
                return None;
            }
            if tinggi < self.baris && self.sambung[tinggi - 1..].iter().any(|&s| s) {
                return None;
            }
            for y in 0..self.baris {
                for x in 0..self.kolom {
                    if y < baris && x < lebar {
                        continue;
                    }
                    let i = y * self.kolom + x;
                    if self.tertulis[i]
                        || self.sel[i] != ' '
                        || self.bentuk[i] != BentukSel::Tunggal
                        || self.tanda[i] != ['\0'; MAKS_TANDA]
                        || self.atribut[i] != RendisiVt::default()
                    {
                        return None;
                    }
                }
            }
        }
        for y in 0..baris {
            for x in 0..lebar {
                let i = y * self.kolom + x;
                let j = y * kolom + x;
                if x + 1 == lebar && self.bentuk[i] == BentukSel::AwalLebar {
                    if !potong {
                        return None;
                    }
                    continue;
                }
                calon.sel[j] = self.sel[i];
                calon.bentuk[j] = self.bentuk[i];
                calon.tanda[j] = self.tanda[i];
                calon.atribut[j] = self.atribut[i];
                calon.tertulis[j] = self.tertulis[i];
                calon.identitas[j] = self.identitas[i];
            }
            if kolom == self.kolom && y + 1 < baris {
                calon.sambung[y] = self.sambung[y];
                calon.padding_bungkus[y] = self.padding_bungkus[y];
            }
        }
        calon.rendisi = self.rendisi;
        calon.bungkus_otomatis = self.bungkus_otomatis;
        calon.kursor_tampak = self.kursor_tampak;
        calon.tidak_didukung = self.tidak_didukung;
        calon.mode_masukan = self.mode_masukan;
        calon.respons.clone_from(&self.respons);
        calon.panjang_respons.clone_from(&self.panjang_respons);
        if self.layar_utama.is_none() {
            calon.riwayat.clone_from(&self.riwayat);
            calon.jumlah_sel_riwayat = self.jumlah_sel_riwayat;
        }
        let atas = self.margin.0.min(tinggi - 1);
        let bawah = self.margin.1.min(tinggi - 1);
        calon.margin =
            if self.margin == (0, self.baris - 1) || atas >= bawah { (0, tinggi - 1) } else { (atas, bawah) };
        calon.origin = self.origin;
        let margin = calon.margin;
        let origin = calon.origin;
        let batasi = |(y, x): (usize, usize)| {
            let y = y.min(tinggi - 1);
            let y = if origin { y.clamp(margin.0, margin.1) } else { y };
            (y, x.min(kolom - 1))
        };
        calon.tersimpan = self.tersimpan.map(batasi);
        calon.kursor = batasi(self.kursor);
        calon.bungkus = self.bungkus && kolom == self.kolom && calon.kursor == self.kursor;
        Some(calon)
    }
    fn ubah_ukuran(&mut self, kolom: usize, tinggi: usize) -> Option<()> {
        self.ubah_ukuran_mode(kolom, tinggi, false)
    }
    fn ubah_ukuran_mode(&mut self, kolom: usize, tinggi: usize, native: bool) -> Option<()> {
        if (kolom, tinggi) == (self.kolom, self.baris) {
            return Some(());
        }
        if !(1..=512).contains(&kolom) || !(1..=512).contains(&tinggi) || self.zwj_tertunda {
            return None;
        }
        if self.layar_utama.is_some() {
            let mut calon = self.resize_fisik(kolom, tinggi, true)?;
            let mut utama = self.clone();
            utama.layar_alternatif(false);
            utama.jangkar_tanda = None;
            if utama.ubah_ukuran_mode(kolom, tinggi, native).is_none() {
                utama = utama.resize_fisik(kolom, tinggi, false)?;
            }
            utama.layar_alternatif(true);
            calon.layar_utama = utama.layar_utama;
            calon.riwayat = utama.riwayat;
            calon.jumlah_sel_riwayat = utama.jumlah_sel_riwayat;
            *self = calon;
            return Some(());
        }
        if self.origin || self.margin != (0, self.baris - 1) {
            *self = self.resize_fisik(kolom, tinggi, false)?;
            return Some(());
        }
        for logis in self.isi_logis() {
            for segmen in logis.segmen {
                if !native
                    && self.sambung[segmen.baris]
                    && segmen.panjang_efektif != self.kolom
                    && !(self.padding_bungkus[segmen.baris] && segmen.panjang_efektif + 1 == self.kolom)
                {
                    return None;
                }
            }
        }
        let mut logis = self.isi_logis_resize(native)?;
        let awal_minimum = if native {
            let jumlah = logis
                .iter()
                .take_while(|baris| baris.segmen.last().is_some_and(|s| s.baris < self.riwayat.len()))
                .count();
            Self::proyeksi_logis(&logis[..jumlah], kolom)?.len()
        } else {
            0
        };
        let mut proyeksi = Self::proyeksi_logis(&logis, kolom)?;
        if native || (kolom < self.kolom && tinggi >= self.baris) {
            let batas =
                if native { awal_minimum.checked_add(tinggi)? } else { self.riwayat.len().checked_add(tinggi)? };
            let baris_terlindung = self.riwayat.len()
                + self
                    .kursor
                    .0
                    .max(self.tersimpan.map_or(0, |(y, _)| y))
                    .max(self.jangkar_tanda.map_or(0, |i| i / self.kolom));
            while native || proyeksi.len() > batas {
                let Some(terakhir) = logis.last() else {
                    break;
                };
                if terakhir.segmen.len() != 1
                    || terakhir.segmen[0].baris <= baris_terlindung
                    || terakhir.segmen[0].panjang_efektif != 0
                {
                    break;
                }
                logis.pop();
                proyeksi.pop();
            }
        }
        let rencana = self.rencana_logis(
            &logis,
            proyeksi,
            tinggi,
            (self.kursor, self.bungkus, native && self.bungkus_otomatis),
            (self.riwayat.len(), awal_minimum),
            kolom,
        )?;
        if rencana.kursor_dibatasi || rencana.terlihat.end != rencana.baris.len() {
            return None;
        }
        let petakan = |posisi| {
            let p = self.rencana_logis(
                &logis,
                Self::proyeksi_logis(&logis, kolom)?,
                tinggi,
                (posisi, false, false),
                (self.riwayat.len(), awal_minimum),
                kolom,
            )?;
            if p.kursor_dibatasi || p.terlihat != rencana.terlihat {
                return None;
            }
            Some(p.kursor)
        };
        let tersimpan = match self.tersimpan {
            Some(posisi) => Some(petakan(posisi)?),
            None => None,
        };
        let jangkar_tanda = match self.jangkar_tanda {
            Some(i) => {
                let (y, x) = petakan((i / self.kolom, i % self.kolom))?;
                Some(y * kolom + x)
            }
            None => None,
        };
        let mut calon = Self::baru(kolom, tinggi)?;
        calon.batas_riwayat_normal = self.batas_riwayat_normal;
        calon.batas_riwayat_aktif = self.batas_riwayat_aktif;
        calon.batas_sel_riwayat = self.batas_sel_riwayat;
        calon.rendisi = self.rendisi;
        calon.bungkus_otomatis = self.bungkus_otomatis;
        calon.kursor_tampak = self.kursor_tampak;
        calon.tidak_didukung = self.tidak_didukung;
        calon.mode_masukan = self.mode_masukan;
        calon.respons.clone_from(&self.respons);
        calon.panjang_respons.clone_from(&self.panjang_respons);
        calon.kursor = rencana.kursor;
        calon.bungkus = rencana.bungkus;
        calon.tersimpan = tersimpan;
        calon.jangkar_tanda = jangkar_tanda;
        let awal_viewport = rencana.terlihat.start;
        if self.batas_sel_riwayat == BATAS_SEL_SESI
            && (awal_viewport > calon.batas_riwayat_aktif
                || awal_viewport.checked_mul(kolom)? > calon.batas_sel_riwayat)
        {
            return None;
        }
        for (y, mut baris) in rencana.baris.into_iter().enumerate() {
            if y < awal_viewport {
                let padding_bungkus = baris.sambung && baris.sel.len() + 1 == kolom;
                baris.sel.resize(
                    kolom,
                    SelLogis {
                        karakter: ' ',
                        bentuk: BentukSel::Tunggal,
                        tanda: ['\0'; MAKS_TANDA],
                        atribut: RendisiVt::default(),
                        tertulis: false,
                        identitas: 0,
                    },
                );
                calon.tambah_baris_riwayat(BarisRiwayat { sel: baris.sel, sambung: baris.sambung, padding_bungkus });
                continue;
            }
            let y = y - awal_viewport;
            calon.sambung[y] = baris.sambung;
            calon.padding_bungkus[y] = baris.sambung && baris.sel.len() + 1 == kolom;
            for (x, sel) in baris.sel.into_iter().enumerate() {
                let i = y * kolom + x;
                calon.sel[i] = sel.karakter;
                calon.bentuk[i] = sel.bentuk;
                calon.tanda[i] = sel.tanda;
                calon.atribut[i] = sel.atribut;
                calon.tertulis[i] = sel.tertulis;
                calon.identitas[i] = sel.identitas;
            }
        }
        *self = calon;
        Some(())
    }
    fn home(&mut self) {
        self.kursor = (if self.origin { self.margin.0 } else { 0 }, 0);
        self.bungkus = false;
    }
    fn ubah_margin(&mut self, atas: Option<u16>, bawah: Option<u16>) {
        let atas = usize::from(atas.filter(|&n| n != 0).unwrap_or(1));
        let bawah = bawah.filter(|&n| n != 0).map_or(self.baris, usize::from).min(self.baris);
        if atas >= bawah && !(self.baris == 1 && atas == 1 && bawah == 1) {
            self.abaikan();
            return;
        }
        self.margin = (atas - 1, bawah - 1);
        self.home();
    }
    fn simpan_baris_riwayat(&mut self) {
        self.simpan_baris_riwayat_pada(0, false);
    }
    fn simpan_baris_riwayat_pada(&mut self, y: usize, akhir: bool) {
        let awal = y * self.kolom;
        let baris = BarisRiwayat {
            sel: (awal..awal + self.kolom)
                .map(|i| SelLogis {
                    karakter: self.sel[i],
                    bentuk: self.bentuk[i],
                    tanda: self.tanda[i],
                    atribut: self.atribut[i],
                    tertulis: self.tertulis[i],
                    identitas: self.identitas[i],
                })
                .collect(),
            sambung: !akhir && self.sambung[y],
            padding_bungkus: !akhir && self.padding_bungkus[y],
        };
        self.tambah_baris_riwayat(baris);
    }
    fn tambah_baris_riwayat(&mut self, baris: BarisRiwayat) {
        while self.riwayat.len() >= self.batas_riwayat_aktif
            || self.jumlah_sel_riwayat + baris.sel.len() > self.batas_sel_riwayat
        {
            if let Some(lama) = self.riwayat.pop_front() {
                self.jumlah_sel_riwayat -= lama.sel.len();
            } else {
                return;
            }
        }
        self.jumlah_sel_riwayat += baris.sel.len();
        self.riwayat.push_back(baris);
    }
    fn turun(&mut self) {
        self.bungkus = false;
        if self.kursor.0 == self.margin.1 {
            if self.layar_utama.is_none() && self.margin == (0, self.baris - 1) {
                self.simpan_baris_riwayat();
            }
            let awal = self.margin.0 * self.kolom;
            let akhir = (self.margin.1 + 1) * self.kolom;
            self.identitas.copy_within(awal + self.kolom..akhir, awal);
            self.tertulis.copy_within(awal + self.kolom..akhir, awal);
            self.sel.copy_within(awal + self.kolom..akhir, awal);
            self.bentuk.copy_within(awal + self.kolom..akhir, awal);
            self.tanda.copy_within(awal + self.kolom..akhir, awal);
            self.atribut.copy_within(awal + self.kolom..akhir, awal);
            self.sambung.copy_within(self.margin.0 + 1..self.margin.1 + 1, self.margin.0);
            self.padding_bungkus.copy_within(self.margin.0 + 1..self.margin.1 + 1, self.margin.0);
            self.sambung[self.margin.1.saturating_sub(1).max(self.margin.0)..=self.margin.1].fill(false);
            self.padding_bungkus[self.margin.1.saturating_sub(1).max(self.margin.0)..=self.margin.1].fill(false);
            if self.margin.0 > 0 {
                self.sambung[self.margin.0 - 1] = false;
                self.padding_bungkus[self.margin.0 - 1] = false;
            }
            self.kosongkan(akhir - self.kolom..akhir);
        } else if self.kursor.0 + 1 < self.baris {
            self.kursor.0 += 1;
        }
    }
    fn naik(&mut self) {
        self.bungkus = false;
        if self.kursor.0 == self.margin.0 {
            let awal = self.margin.0 * self.kolom;
            let akhir = self.margin.1 * self.kolom;
            self.identitas.copy_within(awal..akhir, awal + self.kolom);
            self.tertulis.copy_within(awal..akhir, awal + self.kolom);
            self.sel.copy_within(awal..akhir, awal + self.kolom);
            self.bentuk.copy_within(awal..akhir, awal + self.kolom);
            self.tanda.copy_within(awal..akhir, awal + self.kolom);
            self.atribut.copy_within(awal..akhir, awal + self.kolom);
            self.sambung.copy_within(self.margin.0..self.margin.1, self.margin.0 + 1);
            self.padding_bungkus.copy_within(self.margin.0..self.margin.1, self.margin.0 + 1);
            self.sambung[self.margin.0] = false;
            self.sambung[self.margin.1] = false;
            self.padding_bungkus[self.margin.0] = false;
            self.padding_bungkus[self.margin.1] = false;
            if self.margin.0 > 0 {
                self.sambung[self.margin.0 - 1] = false;
                self.padding_bungkus[self.margin.0 - 1] = false;
            }
            self.kosongkan(awal..awal + self.kolom);
        } else if self.kursor.0 > 0 {
            self.kursor.0 -= 1;
        }
    }
    fn tambah_tanda(&mut self, karakter: char) {
        let Some(indeks) = self.jangkar_tanda else {
            self.abaikan();
            return;
        };
        if let Some(slot) = self.tanda[indeks].iter_mut().find(|slot| **slot == '\0') {
            *slot = karakter;
        } else {
            self.abaikan();
        }
    }
    fn tambah_modifier_emoji(&mut self, karakter: char) {
        let Some(indeks) = self.jangkar_tanda else {
            self.abaikan();
            return;
        };
        if self.bentuk[indeks] != BentukSel::AwalLebar
            || !dasar_modifier_emoji(self.sel[indeks])
            || self.tanda[indeks][0] != '\0'
        {
            self.abaikan();
            return;
        }
        self.tanda[indeks][0] = karakter;
    }
    fn gabung_indikator_regional(&mut self, karakter: char) -> bool {
        let Some(indeks) = self.jangkar_tanda else {
            return false;
        };
        if self.bentuk[indeks] != BentukSel::AwalLebar
            || !indikator_regional(self.sel[indeks])
            || self.tanda[indeks][0] != '\0'
        {
            return false;
        }
        self.tanda[indeks][0] = karakter;
        true
    }
    fn tambah_vs16(&mut self) {
        let Some(indeks) = self.jangkar_tanda else {
            self.abaikan();
            return;
        };
        if self.bentuk[indeks] != BentukSel::AwalLebar || !dasar_vs16(self.sel[indeks]) || self.tanda[indeks][0] != '\0'
        {
            self.jangkar_tanda = None;
            self.abaikan();
            return;
        }
        self.tanda[indeks][0] = '\u{fe0f}';
    }
    fn mulai_zwj(&mut self) {
        if let Some(indeks) = self.jangkar_tanda
            && self.bentuk[indeks] == BentukSel::AwalLebar
            && dasar_zwj(self.sel[indeks])
            && self.tanda[indeks][0] == '\0'
        {
            self.zwj_tertunda = true;
        } else {
            self.jangkar_tanda = None;
            self.abaikan();
        }
    }
    fn selesaikan_zwj(&mut self) {
        if self.zwj_tertunda {
            self.zwj_tertunda = false;
            self.jangkar_tanda = None;
            self.abaikan();
        }
    }
    fn tulis(&mut self, karakter: char) {
        if self.zwj_tertunda {
            if karakter == '\u{1f4bb}'
                && let Some(indeks) = self.jangkar_tanda
            {
                self.tanda[indeks][0] = '\u{200d}';
                self.tanda[indeks][1] = karakter;
                self.zwj_tertunda = false;
                return;
            }
            self.selesaikan_zwj();
        }
        if karakter == '\u{200d}' {
            self.mulai_zwj();
            return;
        }
        if karakter == '\u{fe0f}' {
            self.tambah_vs16();
            return;
        }
        if indikator_regional(karakter) && self.gabung_indikator_regional(karakter) {
            return;
        }
        if modifier_emoji(karakter) {
            self.tambah_modifier_emoji(karakter);
            return;
        }
        if tanda_gabung(karakter) {
            self.tambah_tanda(karakter);
            return;
        }
        self.jangkar_tanda = None;
        let Some(lebar) = lebar_skalar(karakter) else {
            self.abaikan();
            return;
        };
        if lebar > self.kolom || (!self.bungkus_otomatis && self.kursor.1 + lebar > self.kolom) {
            self.abaikan();
            return;
        }
        if self.bungkus || self.kursor.1 + lebar > self.kolom {
            let asal = self.kursor.0;
            let i = self.indeks();
            let padding = !self.bungkus
                && (!self.sambung[asal] || self.padding_bungkus[asal])
                && !self.tertulis[i]
                && self.sel[i] == ' '
                && self.bentuk[i] == BentukSel::Tunggal
                && self.atribut[i] == RendisiVt::default();
            self.kursor.1 = 0;
            if self.baris == 1 && self.layar_utama.is_none() {
                self.sambung[0] = true;
                self.padding_bungkus[0] = padding;
            }
            self.turun();
            if self.kursor.0 > asal {
                self.sambung[asal] = true;
                self.padding_bungkus[asal] = padding;
            } else if asal == self.margin.1 && self.margin.0 < self.margin.1 {
                self.sambung[asal - 1] = true;
                self.padding_bungkus[asal - 1] = padding;
            }
        }
        let indeks = self.indeks();
        self.kosongkan(indeks..indeks + lebar);
        self.sel[indeks] = karakter;
        self.tertulis[indeks..indeks + lebar].fill(true);
        self.jangkar_tanda = Some(indeks);
        self.atribut[indeks] = self.rendisi;
        if lebar == 2 {
            self.bentuk[indeks] = BentukSel::AwalLebar;
            self.bentuk[indeks + 1] = BentukSel::Lanjutan;
        }
        if self.kursor.1 + lebar == self.kolom {
            self.kursor.1 = self.kolom - 1;
            self.bungkus = self.bungkus_otomatis;
        } else {
            self.kursor.1 += lebar;
        }
    }
    fn layar_alternatif(&mut self, aktif: bool) {
        if aktif {
            if self.layar_utama.is_some() {
                return;
            }
            let jumlah = self.kolom * self.baris;
            let sel = vec![' '; jumlah];
            let bentuk = vec![BentukSel::Tunggal; jumlah];
            let tanda = vec![['\0'; MAKS_TANDA]; jumlah];
            let atribut = vec![RendisiVt::default(); jumlah];
            self.layar_utama = Some(LayarUtama {
                sel: std::mem::replace(&mut self.sel, sel),
                bentuk: std::mem::replace(&mut self.bentuk, bentuk),
                tanda: std::mem::replace(&mut self.tanda, tanda),
                atribut: std::mem::replace(&mut self.atribut, atribut),
                sambung: std::mem::replace(&mut self.sambung, vec![false; self.baris]),
                padding_bungkus: std::mem::replace(&mut self.padding_bungkus, vec![false; self.baris]),
                tertulis: std::mem::replace(&mut self.tertulis, vec![false; jumlah]),
                identitas: std::mem::replace(&mut self.identitas, vec![0; jumlah]),
                rendisi: self.rendisi,
                kursor: self.kursor,
                tersimpan: self.tersimpan.take(),
                bungkus: self.bungkus,
                margin: self.margin,
                origin: self.origin,
            });
            self.margin = (0, self.baris - 1);
            self.origin = false;
            self.home();
        } else if let Some(utama) = self.layar_utama.take() {
            self.sel = utama.sel;
            self.bentuk = utama.bentuk;
            self.tanda = utama.tanda;
            self.atribut = utama.atribut;
            self.sambung = utama.sambung;
            self.padding_bungkus = utama.padding_bungkus;
            self.tertulis = utama.tertulis;
            self.identitas = utama.identitas;
            self.rendisi = utama.rendisi;
            self.kursor = utama.kursor;
            self.tersimpan = utama.tersimpan;
            self.bungkus = utama.bungkus && self.bungkus_otomatis;
            self.margin = utama.margin;
            self.origin = utama.origin;
        }
    }
    fn antre_respons(&mut self, data: &[u8]) {
        if data.len() <= BATAS_RESPONS.saturating_sub(self.respons.len()) {
            self.respons.extend_from_slice(data);
            self.panjang_respons.push(data.len());
        } else {
            self.abaikan();
        }
    }
    fn ambil_respons(&mut self) -> Vec<u8> {
        self.panjang_respons.clear();
        std::mem::take(&mut self.respons)
    }
    fn ambil_respons_terpisah(&mut self) -> std::collections::VecDeque<Vec<u8>> {
        let data = std::mem::take(&mut self.respons);
        let mut sisa = data.as_slice();
        let hasil = std::mem::take(&mut self.panjang_respons)
            .into_iter()
            .map(|panjang| {
                let (respons, berikutnya) = sisa.split_at(panjang);
                sisa = berikutnya;
                respons.to_vec()
            })
            .collect();
        debug_assert!(sisa.is_empty());
        hasil
    }
    fn status_perangkat(&mut self, kode: u16) {
        match kode {
            5 => self.antre_respons(b"\x1b[0n"),
            6 => {
                let baris = if self.origin { self.kursor.0.saturating_sub(self.margin.0) } else { self.kursor.0 };
                let data = format!("\x1b[{};{}R", baris + 1, self.kursor.1 + 1);
                self.antre_respons(data.as_bytes());
            }
            _ => self.abaikan(),
        }
    }
    fn reset_terminal(&mut self) {
        if let Some(mut baru) = Self::baru(self.kolom, self.baris) {
            baru.batas_riwayat_normal = self.batas_riwayat_normal;
            baru.batas_riwayat_aktif = self.batas_riwayat_aktif;
            baru.batas_sel_riwayat = self.batas_sel_riwayat;
            baru.respons = std::mem::take(&mut self.respons);
            baru.panjang_respons = std::mem::take(&mut self.panjang_respons);
            baru.tidak_didukung = self.tidak_didukung;
            *self = baru;
        }
    }
    fn ubah_mode_mouse(&mut self, mode: ModeMouse, aktif: bool) {
        if aktif {
            self.mode_masukan.mouse = mode;
        } else if self.mode_masukan.mouse == mode {
            self.mode_masukan.mouse = ModeMouse::Mati;
        }
    }
    fn abaikan(&mut self) {
        self.tidak_didukung = self.tidak_didukung.saturating_add(1);
    }
    fn terapkan(&mut self, aksi: AksiSemantik) {
        use AksiSemantik::*;
        if !matches!(&aksi, Karakter(_)) {
            self.selesaikan_zwj();
            self.jangkar_tanda = None;
        }
        match aksi {
            Karakter(c) => self.tulis(c),
            KembaliKolom => {
                self.kursor.1 = 0;
                self.bungkus = false;
            }
            Mundur => {
                self.kursor.1 = self.kursor.1.saturating_sub(1);
                self.bungkus = false;
            }
            Tab => {
                self.kursor.1 = ((self.kursor.1 / 8 + 1) * 8).min(self.kolom - 1);
                self.bungkus = false;
            }
            TurunBaris => {
                let y = self.kursor.0;
                let akhir = (y + 1) * self.kolom - 1;
                if self.kursor.1 == 0 && self.sambung[y] && !self.padding_bungkus[y] && !self.tertulis[akhir] {
                    self.sambung[y] = false;
                }
                self.turun();
            }
            Indeks => self.turun(),
            IndeksBalik => self.naik(),
            Gerak { baris, kolom } => {
                let atas = if self.origin || self.kursor.0 >= self.margin.0 { self.margin.0 } else { 0 };
                let bawah = if self.origin || self.kursor.0 <= self.margin.1 { self.margin.1 } else { self.baris - 1 };
                self.kursor.0 = self.kursor.0.saturating_add_signed(baris as isize).clamp(atas, bawah);
                self.kursor.1 = self.kursor.1.saturating_add_signed(kolom as isize).min(self.kolom - 1);
                self.bungkus = false;
            }
            Posisi { baris, kolom } => {
                let (atas, bawah) = if self.origin { self.margin } else { (0, self.baris - 1) };
                self.kursor = (
                    (atas + usize::from(baris.saturating_sub(1))).min(bawah),
                    usize::from(kolom.saturating_sub(1)).min(self.kolom - 1),
                );
                self.bungkus = false;
            }
            PosisiKolom(n) => {
                self.kursor.1 = usize::from(n.saturating_sub(1)).min(self.kolom - 1);
                self.bungkus = false;
            }
            PosisiBaris(n) => {
                let (atas, bawah) = if self.origin { self.margin } else { (0, self.baris - 1) };
                self.kursor.0 = (atas + usize::from(n.saturating_sub(1))).min(bawah);
                self.bungkus = false;
            }
            SisipKarakter(n) => self.ubah_karakter(n, true),
            BuangKarakter(n) => self.ubah_karakter(n, false),
            KosongKarakter(n) => {
                let awal = self.indeks();
                let akhir = (self.kursor.0 + 1) * self.kolom;
                self.kosongkan(awal..(awal + usize::from(n.max(1))).min(akhir));
                self.bungkus = false;
            }
            SisipBaris(n) => self.ubah_baris(n, true),
            BuangBaris(n) => self.ubah_baris(n, false),
            StatusPerangkat(kode) => self.status_perangkat(kode),
            AtributPerangkat => self.antre_respons(b"\x1b[?1;0c"),
            ResetTerminal => self.reset_terminal(),
            MarginVertikal { atas, bawah } => self.ubah_margin(atas, bawah),
            HapusLayar(0) => {
                let indeks = self.indeks();
                self.hapus(indeks..self.sel.len());
            }
            HapusLayar(1) => {
                let indeks = self.indeks();
                self.hapus(0..indeks + 1);
            }
            HapusLayar(2) => {
                if self.layar_utama.is_none() && self.batas_sel_riwayat == BATAS_SEL_SESI
                    && let Some(akhir) = self.tertulis.chunks(self.kolom).rposition(|baris| baris.iter().any(|&isi| isi))
                {
                    for y in 0..=akhir {
                        self.simpan_baris_riwayat_pada(y, y == akhir);
                    }
                }
                self.hapus(0..self.sel.len());
            }
            HapusRiwayat => {
                if self.layar_utama.is_none() {
                    self.riwayat.clear();
                    self.jumlah_sel_riwayat = 0;
                }
            }
            HapusBaris(n @ 0..=2) => {
                let awal = self.kursor.0 * self.kolom;
                let akhir = awal + self.kolom;
                let indeks = self.indeks();
                match n {
                    0 => self.hapus(indeks..akhir),
                    1 => self.hapus(awal..indeks + 1),
                    _ => self.hapus(awal..akhir),
                }
            }
            Rendisi(parameter) => {
                if let Some(rendisi) = self.rendisi.ubah(&parameter) {
                    self.rendisi = rendisi;
                } else {
                    self.abaikan();
                }
            }
            ModePrivat { kode, aktif } => {
                for n in kode {
                    match n {
                        6 => {
                            self.origin = aktif;
                            self.home();
                        }
                        7 => {
                            self.bungkus_otomatis = aktif;
                            if !aktif {
                                self.bungkus = false;
                            }
                        }
                        1 => self.mode_masukan.kursor_aplikasi = aktif,
                        25 => self.kursor_tampak = aktif,
                        1000 => self.ubah_mode_mouse(ModeMouse::Tombol, aktif),
                        1002 => self.ubah_mode_mouse(ModeMouse::Seret, aktif),
                        1003 => self.ubah_mode_mouse(ModeMouse::Gerak, aktif),
                        1004 => self.mode_masukan.fokus = aktif,
                        1006 => self.mode_masukan.mouse_sgr = aktif,
                        2004 => self.mode_masukan.tempel_berkurung = aktif,
                        1049 => self.layar_alternatif(aktif),
                        _ => self.abaikan(),
                    }
                }
            }
            SimpanKursor => self.tersimpan = Some(self.kursor),
            PulihkanKursor => {
                if let Some(kursor) = self.tersimpan {
                    self.kursor = kursor;
                    if self.origin {
                        self.kursor.0 = self.kursor.0.clamp(self.margin.0, self.margin.1);
                    }
                    self.bungkus = false;
                }
            }
            _ => self.abaikan(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelVt {
    pub teks: String,
    pub depan: WarnaVt,
    pub belakang: WarnaVt,
    pub tebal: bool,
    pub miring: bool,
    pub garis_bawah: bool,
    pub terbalik: bool,
    pub tersembunyi: bool,
    pub lebar_ganda: bool,
    pub pengisi_lebar_ganda: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModeVt {
    pub kursor_aplikasi: bool,
    pub tempel_berbingkai: bool,
    pub pelaporan_fokus: bool,
    pub pelaporan_mouse: bool,
    pub pelaporan_drag: bool,
    pub pelaporan_gerakan: bool,
    pub mouse_sgr: bool,
}

const BATAS_AKSI_SINKRONISASI: usize = 4096;
const DURASI_SINKRONISASI: std::time::Duration = std::time::Duration::from_millis(150);

#[derive(Default)]
struct SinkronisasiVt {
    batas: Option<std::time::Instant>,
    antrean: Vec<AksiSemantik>,
}

impl SinkronisasiVt {
    fn akhiri(&mut self, mesin: &mut MesinVt) {
        self.batas = None;
        for aksi in self.antrean.drain(..) {
            mesin.terapkan(aksi);
        }
    }
    fn periksa(&mut self, mesin: &mut MesinVt, sekarang: std::time::Instant) -> bool {
        if self.batas.is_some_and(|batas| sekarang >= batas) {
            self.akhiri(mesin);
            true
        } else {
            false
        }
    }
    fn terapkan(&mut self, mesin: &mut MesinVt, aksi: AksiSemantik, sekarang: std::time::Instant) {
        match aksi {
            AksiSemantik::ModePrivat { kode, aktif } if kode.contains(&2026) => {
                for nilai in kode {
                    if nilai == 2026 {
                        if aktif {
                            if self.batas.is_none() {
                                self.batas = sekarang.checked_add(DURASI_SINKRONISASI);
                            }
                        } else {
                            self.akhiri(mesin);
                        }
                    } else {
                        self.terapkan(mesin, AksiSemantik::ModePrivat { kode: vec![nilai], aktif }, sekarang);
                    }
                }
            }
            AksiSemantik::ResetTerminal => {
                self.akhiri(mesin);
                mesin.terapkan(AksiSemantik::ResetTerminal);
            }
            lainnya => {
                if self.batas.is_some() && self.antrean.len() < BATAS_AKSI_SINKRONISASI {
                    self.antrean.push(lainnya);
                } else {
                    if self.batas.is_some() {
                        self.akhiri(mesin);
                    }
                    mesin.terapkan(lainnya);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IdentitasBatasVt(u64);

static IDENTITAS_BERIKUTNYA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub struct WaifujahatVT {
    parser: super::ParserSemantik,
    mesin: MesinVt,
    sinkronisasi: SinkronisasiVt,
    generasi_riwayat: u64,
}

impl WaifujahatVT {
    pub fn baru(kolom: usize, tinggi: usize) -> Option<Self> {
        Some(Self {
            parser: super::ParserSemantik::default(),
            mesin: MesinVt::baru(kolom, tinggi)?,
            sinkronisasi: SinkronisasiVt::default(),
            generasi_riwayat: 0,
        })
    }
    pub fn terima(&mut self, data: &[u8]) {
        self.terima_pada(data, std::time::Instant::now());
    }
    fn terima_pada(&mut self, data: &[u8], sekarang: std::time::Instant) {
        self.periksa_timeout_sinkronisasi(sekarang);
        if !data.is_empty() {
            self.tandai_perubahan_riwayat();
        }
        let mesin = &mut self.mesin;
        let sinkronisasi = &mut self.sinkronisasi;
        self.parser.proses(data, |aksi| sinkronisasi.terapkan(mesin, aksi, sekarang));
    }
    pub fn sinkronisasi_aktif(&self) -> bool {
        self.sinkronisasi.batas.is_some()
    }
    pub fn periksa_timeout_sinkronisasi(&mut self, sekarang: std::time::Instant) -> bool {
        let berubah = self.sinkronisasi.periksa(&mut self.mesin, sekarang);
        if berubah {
            self.tandai_perubahan_riwayat();
        }
        berubah
    }
    pub fn akhiri_sinkronisasi(&mut self) {
        if self.sinkronisasi_aktif() {
            self.tandai_perubahan_riwayat();
        }
        self.sinkronisasi.akhiri(&mut self.mesin);
    }
    pub fn selesai(&mut self) {
        self.tandai_perubahan_riwayat();
        self.akhiri_sinkronisasi();
        let mesin = &mut self.mesin;
        self.parser.selesai(|aksi| mesin.terapkan(aksi));
        mesin.selesaikan_zwj();
    }
    pub fn ukuran(&self) -> (usize, usize) {
        (self.mesin.kolom, self.mesin.baris)
    }
    pub fn ubah_ukuran(&mut self, kolom: usize, tinggi: usize) -> bool {
        self.ubah_ukuran_dengan(kolom, tinggi, || Ok::<(), std::convert::Infallible>(())).unwrap()
    }
    pub fn ubah_ukuran_dengan<E>(
        &mut self,
        kolom: usize,
        tinggi: usize,
        terapkan_pty: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        self.ubah_ukuran_mode_dengan(kolom, tinggi, false, terapkan_pty)
    }
    pub fn ubah_ukuran_pty_dengan<E>(
        &mut self,
        kolom: usize,
        tinggi: usize,
        terapkan_pty: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        self.ubah_ukuran_mode_dengan(kolom, tinggi, true, terapkan_pty)
    }
    fn ubah_ukuran_mode_dengan<E>(
        &mut self,
        kolom: usize,
        tinggi: usize,
        native: bool,
        terapkan_pty: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        if self.sinkronisasi_aktif() {
            return Ok(false);
        }
        if self.mesin.batas_sel_riwayat == BATAS_SEL_SESI
            && self.mesin.batas_riwayat_normal.checked_mul(kolom).is_none_or(|jumlah| jumlah > BATAS_SEL_SESI)
        {
            return Ok(false);
        }
        let mut calon = self.mesin.clone();
        let rencana =
            if native { calon.ubah_ukuran_mode(kolom, tinggi, true) } else { calon.ubah_ukuran(kolom, tinggi) };
        if rencana.is_none() {
            return Ok(false);
        }
        terapkan_pty()?;
        self.mesin = calon;
        self.tandai_perubahan_riwayat();
        Ok(true)
    }
    pub fn baris_terbungkus(&self, baris: usize) -> bool {
        self.mesin.sambung.get(baris).copied().unwrap_or(false)
    }
    pub fn kapasitas_riwayat(&self) -> usize {
        self.mesin.batas_riwayat_aktif.min(self.mesin.batas_sel_riwayat / self.mesin.kolom)
    }
    pub fn konfigurasi_riwayat_sesi(&mut self, batas: usize) -> bool {
        if batas > BATAS_BARIS_SESI
            || batas.checked_mul(self.mesin.kolom).is_none_or(|sel| sel > BATAS_SEL_SESI)
            || !self.mesin.riwayat.is_empty()
            || self.layar_alternatif_aktif()
            || self.sinkronisasi_aktif()
        {
            return false;
        }
        self.mesin.batas_riwayat_normal = batas;
        self.mesin.batas_riwayat_aktif = batas;
        self.mesin.batas_sel_riwayat = BATAS_SEL_SESI;
        true
    }
    pub fn cadangkan_riwayat_sesi(&mut self, tambahan: usize) -> bool {
        self.cadangkan_riwayat_sesi_dengan_batas(tambahan, BATAS_CADANGAN_SESI)
    }
    fn cadangkan_riwayat_sesi_dengan_batas(&mut self, tambahan: usize, batas: usize) -> bool {
        if self.mesin.batas_sel_riwayat != BATAS_SEL_SESI {
            return false;
        }
        let Some(tambahan) = self
            .sinkronisasi
            .antrean
            .len()
            .checked_mul(self.mesin.baris)
            .and_then(|tertunda| tertunda.checked_add(tambahan))
        else {
            return false;
        };
        let Some(jumlah) = self.mesin.riwayat.len().checked_add(tambahan) else {
            return false;
        };
        if jumlah > self.mesin.batas_riwayat_normal + batas
            || tambahan
                .checked_mul(self.mesin.kolom)
                .and_then(|sel| sel.checked_add(self.mesin.jumlah_sel_riwayat))
                .is_none_or(|sel| sel > self.mesin.batas_sel_riwayat)
        {
            return false;
        }
        self.mesin.batas_riwayat_aktif = jumlah.max(self.mesin.batas_riwayat_normal);
        true
    }
    pub fn pulihkan_batas_riwayat_sesi(&mut self) {
        if self.mesin.batas_sel_riwayat == BATAS_SEL_SESI
            && !self.sinkronisasi_aktif()
            && self.mesin.riwayat.len() <= self.mesin.batas_riwayat_normal
        {
            self.mesin.batas_riwayat_aktif = self.mesin.batas_riwayat_normal;
        }
    }
    #[cfg(test)]
    pub(crate) fn uji_cadangkan_riwayat(&mut self, tambahan: usize, batas: usize) -> bool {
        self.cadangkan_riwayat_sesi_dengan_batas(tambahan, batas)
    }
    #[cfg(test)]
    pub(crate) fn uji_identitas_sel(&mut self, y: usize, x: usize, identitas: Option<IdentitasBatasVt>) {
        assert!(y < self.mesin.baris && x < self.mesin.kolom);
        self.mesin.identitas[y * self.mesin.kolom + x] = identitas.map_or(0, |id| id.0);
    }
    #[cfg(test)]
    pub(crate) fn uji_batas_sinkronisasi(&self) -> Option<std::time::Instant> {
        self.sinkronisasi.batas
    }
    #[cfg(test)]
    pub(crate) fn uji_jumlah_aksi_sinkronisasi(&self) -> usize {
        self.sinkronisasi.antrean.len()
    }
    pub fn posisi_kursor(&self) -> (usize, usize) {
        self.mesin.kursor
    }
    pub fn kursor_terlihat(&self) -> bool {
        self.mesin.kursor_tampak
    }
    pub fn layar_alternatif_aktif(&self) -> bool {
        self.mesin.layar_utama.is_some()
    }
    pub fn mode(&self) -> ModeVt {
        let m = self.mesin.mode_masukan;
        ModeVt {
            kursor_aplikasi: m.kursor_aplikasi,
            tempel_berbingkai: m.tempel_berkurung,
            pelaporan_fokus: m.fokus,
            pelaporan_mouse: m.mouse != ModeMouse::Mati,
            pelaporan_drag: m.mouse == ModeMouse::Seret,
            pelaporan_gerakan: m.mouse == ModeMouse::Gerak,
            mouse_sgr: m.mouse_sgr,
        }
    }
    pub fn ambil_respons(&mut self) -> Vec<u8> {
        self.mesin.ambil_respons()
    }
    pub(crate) fn ambil_respons_terpisah(&mut self) -> std::collections::VecDeque<Vec<u8>> {
        self.mesin.ambil_respons_terpisah()
    }
    pub fn jumlah_aksi_tidak_didukung(&self) -> u64 {
        self.mesin.tidak_didukung
    }
    fn proyeksi_sel(karakter: char, bentuk: BentukSel, tanda: TandaSel, atribut: RendisiVt) -> SelVt {
        let mut teks = String::new();
        if bentuk != BentukSel::Lanjutan {
            teks.push(karakter);
            teks.extend(tanda.into_iter().filter(|c| *c != '\0'));
        }
        SelVt {
            teks,
            depan: atribut.depan,
            belakang: atribut.belakang,
            tebal: atribut.tebal,
            miring: atribut.miring,
            garis_bawah: atribut.garis_bawah,
            terbalik: atribut.terbalik,
            tersembunyi: atribut.tersembunyi,
            lebar_ganda: bentuk == BentukSel::AwalLebar,
            pengisi_lebar_ganda: bentuk == BentukSel::Lanjutan,
        }
    }
    pub fn sel(&self, baris: usize, kolom: usize) -> Option<SelVt> {
        if baris >= self.mesin.baris || kolom >= self.mesin.kolom {
            return None;
        }
        let i = baris * self.mesin.kolom + kolom;
        Some(Self::proyeksi_sel(self.mesin.sel[i], self.mesin.bentuk[i], self.mesin.tanda[i], self.mesin.atribut[i]))
    }
    pub fn buat_identitas_batas_grid(&mut self, baris: usize, kolom: usize) -> Option<IdentitasBatasVt> {
        if self.layar_alternatif_aktif()
            || self.sinkronisasi_aktif()
            || baris >= self.mesin.baris
            || kolom >= self.mesin.kolom
        {
            return None;
        }
        let i = baris * self.mesin.kolom + kolom;
        if !self.mesin.tertulis[i] || self.mesin.sel[i] == ' ' || self.mesin.bentuk[i] == BentukSel::Lanjutan {
            return None;
        }
        if self.mesin.identitas[i] == 0 {
            use std::sync::atomic::Ordering::Relaxed;
            let mut nilai = IDENTITAS_BERIKUTNYA.load(Relaxed);
            loop {
                let berikutnya = nilai.checked_add(1)?;
                match IDENTITAS_BERIKUTNYA.compare_exchange_weak(nilai, berikutnya, Relaxed, Relaxed) {
                    Ok(_) => {
                        self.mesin.identitas[i] = nilai;
                        break;
                    }
                    Err(aktual) => nilai = aktual,
                }
            }
        }
        Some(IdentitasBatasVt(self.mesin.identitas[i]))
    }
    pub fn cari_identitas_batas_grid(&self, batas: &IdentitasBatasVt) -> Option<(i32, usize)> {
        if self.layar_alternatif_aktif() || self.sinkronisasi_aktif() {
            return None;
        }
        let mut hasil = None;
        let jumlah = i32::try_from(self.mesin.riwayat.len()).ok()?;
        for (y, baris) in self.mesin.riwayat.iter().enumerate() {
            for (x, sel) in baris.sel.iter().enumerate() {
                if sel.identitas == batas.0 && hasil.replace((i32::try_from(y).ok()? - jumlah, x)).is_some() {
                    return None;
                }
            }
        }
        for (i, &identitas) in self.mesin.identitas.iter().enumerate() {
            if identitas == batas.0
                && hasil.replace((i32::try_from(i / self.mesin.kolom).ok()?, i % self.mesin.kolom)).is_some()
            {
                return None;
            }
        }
        hasil
    }
    pub fn petakan_rentang_grid(
        &self,
        awal: &IdentitasBatasVt,
        akhir: &IdentitasBatasVt,
    ) -> Option<((i32, usize), (i32, usize))> {
        let awal = self.cari_identitas_batas_grid(awal)?;
        let akhir = self.cari_identitas_batas_grid(akhir)?;
        (awal <= akhir).then_some((awal, akhir))
    }
    pub fn jumlah_baris_riwayat(&self) -> usize {
        if self.layar_alternatif_aktif() { 0 } else { self.mesin.riwayat.len() }
    }
    fn tandai_perubahan_riwayat(&mut self) {
        self.generasi_riwayat = self.generasi_riwayat.wrapping_add(1);
    }
    pub fn generasi_riwayat(&self) -> u64 { self.generasi_riwayat }
    pub fn baris_riwayat(&self, indeks: usize) -> Option<String> {
        if self.layar_alternatif_aktif() {
            return None;
        }
        let baris = self.mesin.riwayat.get(indeks)?;
        let mut teks = String::new();
        for sel in &baris.sel {
            if sel.bentuk != BentukSel::Lanjutan {
                teks.push(sel.karakter);
                teks.extend(sel.tanda.iter().copied().filter(|c| *c != '\0'));
            }
        }
        Some(teks.trim_end_matches(' ').to_owned())
    }
    pub fn salin_riwayat_akhir(&self) -> Option<Vec<String>> {
        if self.layar_alternatif_aktif() || self.sinkronisasi_aktif() {
            return None;
        }
        (0..self.jumlah_baris_riwayat()).map(|indeks| self.baris_riwayat(indeks)).collect()
    }
    pub fn siapkan_batch_arsip(&self, jumlah: usize) -> Vec<String> {
        if self.layar_alternatif_aktif() {
            return Vec::new();
        }
        let jumlah = jumlah.min(64).min(self.jumlah_baris_riwayat());
        (0..jumlah).map(|indeks| self.baris_riwayat(indeks)).collect::<Option<Vec<_>>>().unwrap_or_default()
    }
    pub fn konfirmasi_batch_arsip_terverifikasi(&mut self, generasi: u64, baris: &[String]) -> bool {
        if generasi != self.generasi_riwayat
            || baris.is_empty()
            || baris.len() > 64
            || self.layar_alternatif_aktif()
            || self.siapkan_batch_arsip(baris.len()) != baris
        {
            return false;
        }
        for lama in self.mesin.riwayat.drain(..baris.len()) {
            self.mesin.jumlah_sel_riwayat -= lama.sel.len();
        }
        self.tandai_perubahan_riwayat();
        true
    }
    pub fn dapat_menampung_riwayat(&self, tambahan: usize) -> bool {
        if self.sinkronisasi_aktif() || self.layar_alternatif_aktif() {
            return false;
        }
        self.mesin.riwayat.len().checked_add(tambahan).is_some_and(|jumlah| jumlah <= self.mesin.batas_riwayat_aktif)
            && tambahan
                .checked_mul(self.mesin.kolom)
                .and_then(|sel| self.mesin.jumlah_sel_riwayat.checked_add(sel))
                .is_some_and(|jumlah| jumlah <= self.mesin.batas_sel_riwayat)
    }
    pub fn sel_riwayat(&self, baris: usize, kolom: usize) -> Option<SelVt> {
        if self.layar_alternatif_aktif() {
            return None;
        }
        let s = self.mesin.riwayat.get(baris)?.sel.get(kolom)?;
        Some(Self::proyeksi_sel(s.karakter, s.bentuk, s.tanda, s.atribut))
    }
}

#[cfg(test)]
mod rel002d2_archive_tests {
    use super::*;
    use std::time::{Duration, Instant};
    #[test]
    fn rel002d2_batch_unicode() {
        let mut m = WaifujahatVT::baru(4, 2).unwrap();
        m.terima("\x1b[31mA日e\u{0301}\r\nB\r\nC".as_bytes());
        let batch = m.siapkan_batch_arsip(64);
        assert_eq!(batch, ["A日e\u{0301}"]);
        assert_eq!(m.sel_riwayat(0, 1).unwrap().depan, WarnaVt::Indeks(1));
        assert_eq!(m.salin_riwayat_akhir().unwrap(), batch);
        let g = m.generasi_riwayat();
        assert!(m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert_eq!(m.jumlah_baris_riwayat(), 0);
        assert_eq!(m.mesin.jumlah_sel_riwayat, 0);
        assert_eq!(m.sel(0, 0).unwrap().teks, "B");
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
    }
    #[test]
    fn rel002d2_generasi_basi() {
        let mut m = WaifujahatVT::baru(4, 1).unwrap();
        m.terima(b"A\r\nA");
        let batch = m.siapkan_batch_arsip(1);
        let g = m.generasi_riwayat();
        m.terima(b"\r\nA");
        assert_eq!(m.siapkan_batch_arsip(1), batch);
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert_eq!(m.jumlah_baris_riwayat(), 2);
    }
    #[test]
    fn rel002d2_konfirmasi_atomik() {
        let mut m = WaifujahatVT::baru(4, 1).unwrap();
        m.terima(b"A\r\nB\r\nC");
        let g = m.generasi_riwayat();
        let sebelum = m.mesin.clone();
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &[]));
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &["X".to_owned()]));
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &vec!["A".to_owned(); 65]));
        assert_eq!(m.mesin, sebelum);
        assert_eq!(m.generasi_riwayat(), g);
        let batch = m.siapkan_batch_arsip(1);
        assert!(m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert_eq!(m.baris_riwayat(0).as_deref(), Some("B"));
        assert_eq!(m.mesin.jumlah_sel_riwayat, 4);
    }
    #[test]
    fn rel002d2_isolasi_mode() {
        let mut m = WaifujahatVT::baru(4, 1).unwrap();
        m.terima(b"A\r\nB\x1b[?1049h");
        assert!(m.salin_riwayat_akhir().is_none());
        assert!(m.siapkan_batch_arsip(1).is_empty());
        assert!(!m.dapat_menampung_riwayat(1));
        m.terima(b"\x1b[?1049l");
        assert_eq!(m.baris_riwayat(0).as_deref(), Some("A"));
        m.terima(b"\x1b[?2026h");
        assert!(m.salin_riwayat_akhir().is_none());
        assert!(!m.dapat_menampung_riwayat(1));
        let g = m.generasi_riwayat();
        let batch = m.siapkan_batch_arsip(1);
        assert_eq!(batch, ["A"]);
        assert!(m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert!(m.sinkronisasi_aktif());
        assert_ne!(m.generasi_riwayat(), g);
        assert_eq!(m.jumlah_baris_riwayat(), 0);
        let g = m.generasi_riwayat();
        m.akhiri_sinkronisasi();
        assert_ne!(m.generasi_riwayat(), g);
        assert_eq!(m.jumlah_baris_riwayat(), 0);
    }
    #[test]
    fn rel002d2_resize_timeout_eof() {
        let mut m = WaifujahatVT::baru(4, 2).unwrap();
        m.terima(b"A\r\nB\r\nC");
        let g = m.generasi_riwayat();
        assert!(m.ubah_ukuran(4, 3));
        assert_ne!(m.generasi_riwayat(), g);
        let t = Instant::now();
        m.terima_pada(b"\x1b[?2026hX", t);
        let g = m.generasi_riwayat();
        assert!(m.periksa_timeout_sinkronisasi(t + Duration::from_millis(151)));
        assert_ne!(m.generasi_riwayat(), g);
        let g = m.generasi_riwayat();
        m.selesai();
        assert_ne!(m.generasi_riwayat(), g);
    }
    #[test]
    fn rel002d2_batas_batch_dan_kapasitas() {
        let mut m = WaifujahatVT::baru(512, 1).unwrap();
        for _ in 0..256 {
            m.terima(b"\r\n");
        }
        assert_eq!(m.jumlah_baris_riwayat(), 256);
        assert_eq!(m.siapkan_batch_arsip(usize::MAX).len(), 64);
        assert!(!m.dapat_menampung_riwayat(1));
        assert!(!m.dapat_menampung_riwayat(usize::MAX));
        let batch = m.siapkan_batch_arsip(64);
        let g = m.generasi_riwayat();
        assert!(m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert!(m.dapat_menampung_riwayat(64));
        assert!(!m.dapat_menampung_riwayat(65));
    }
}

#[cfg(test)]
mod rel002d1_sync_tests {
    use super::*;
    use std::time::Instant;
    #[test]
    fn rel002d1_fragmentasi() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        let t = Instant::now();
        for b in b"\x1b[?2026hAB\x1b[6n" {
            m.terima_pada(&[*b], t);
        }
        assert!(m.sinkronisasi_aktif());
        assert_eq!(m.sel(0, 0).unwrap().teks, " ");
        assert!(m.ambil_respons().is_empty());
        for b in b"\x1b[?2026l" {
            m.terima_pada(&[*b], t);
        }
        assert!(!m.sinkronisasi_aktif());
        assert_eq!(m.sel(0, 0).unwrap().teks, "A");
        assert_eq!(m.sel(0, 1).unwrap().teks, "B");
        assert_eq!(m.ambil_respons(), b"\x1b[1;3R");
    }
    #[test]
    fn rel002d1_timeout_tidak_diperpanjang() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        let t = Instant::now();
        m.terima_pada(b"\x1b[?2026hA", t);
        m.terima_pada(b"\x1b[?2026hB", t + DURASI_SINKRONISASI / 2);
        assert!(!m.periksa_timeout_sinkronisasi(t + DURASI_SINKRONISASI / 2));
        assert!(m.periksa_timeout_sinkronisasi(t + DURASI_SINKRONISASI));
        assert!(!m.periksa_timeout_sinkronisasi(t + DURASI_SINKRONISASI));
        assert_eq!(m.sel(0, 1).unwrap().teks, "B");
    }
    #[test]
    fn rel002d1_batas_antrean() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        let t = Instant::now();
        m.terima_pada(b"\x1b[?2026h", t);
        m.terima_pada(&vec![b'A'; BATAS_AKSI_SINKRONISASI], t);
        assert_eq!(m.sinkronisasi.antrean.len(), BATAS_AKSI_SINKRONISASI);
        assert!(m.sinkronisasi_aktif());
        m.terima_pada(b"B", t);
        assert!(!m.sinkronisasi_aktif());
        assert!(m.sinkronisasi.antrean.is_empty());
        assert!(m.jumlah_baris_riwayat() > 0);
    }
    #[test]
    fn rel002d1_resize_dan_akhir_eksplisit() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        m.terima(b"\x1b[?2026hA");
        assert!(!m.ubah_ukuran(12, 4));
        assert_eq!(m.ukuran(), (8, 3));
        m.akhiri_sinkronisasi();
        assert!(m.ubah_ukuran(12, 4));
        assert_eq!(m.sel(0, 0).unwrap().teks, "A");
    }
    #[test]
    fn rel002d1_eof_dan_reset() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        let t = Instant::now();
        m.terima_pada(b"\x1b[?2026hA", t);
        m.selesai();
        assert!(!m.sinkronisasi_aktif());
        assert_eq!(m.sel(0, 0).unwrap().teks, "A");
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        m.terima_pada(b"\x1b[?2026hA\x1bc", t);
        assert!(!m.sinkronisasi_aktif());
        assert_eq!(m.sel(0, 0).unwrap().teks, " ");
    }
    #[test]
    fn rel002d1_mode_gabungan() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        let t = Instant::now();
        m.terima_pada(b"\x1b[?2026;2004h", t);
        assert!(m.sinkronisasi_aktif());
        assert!(!m.mode().tempel_berbingkai);
        m.terima_pada(b"\x1b[?2026l", t);
        assert!(m.mode().tempel_berbingkai);
        assert!(!m.sinkronisasi_aktif());
        assert_eq!(m.jumlah_aksi_tidak_didukung(), 0);
    }
}

#[cfg(test)]
mod rel002a_tests {
    use super::*;
    #[test]
    fn rel002a_chunk_dan_sel() {
        let mut motor = WaifujahatVT::baru(8, 3).unwrap();
        for b in "\x1b[31mA界e\u{301}".as_bytes().chunks(1) {
            motor.terima(b);
        }
        assert_eq!(motor.sel(0, 0).unwrap().depan, WarnaVt::Indeks(1));
        assert!(motor.sel(0, 1).unwrap().lebar_ganda);
        assert!(motor.sel(0, 2).unwrap().pengisi_lebar_ganda);
        assert_eq!(motor.sel(0, 3).unwrap().teks, "e\u{301}");
        assert!(motor.sel(3, 0).is_none());
        assert!(motor.sel(0, usize::MAX).is_none());
    }
    #[test]
    fn rel002a_respons_dan_mode() {
        let mut motor = WaifujahatVT::baru(8, 3).unwrap();
        motor.terima(b"\x1b[?1;2004;1002;1006h\x1b[2;3H\x1b[6n");
        assert_eq!(motor.posisi_kursor(), (1, 2));
        assert_eq!(motor.ambil_respons(), b"\x1b[2;3R");
        assert!(motor.ambil_respons().is_empty());
        let mode = motor.mode();
        assert!(mode.kursor_aplikasi && mode.tempel_berbingkai && mode.pelaporan_drag && mode.mouse_sgr);
    }
    #[test]
    fn rel002a_riwayat_terisolasi() {
        let mut motor = WaifujahatVT::baru(8, 2).unwrap();
        motor.terima(b"A\r\nB\r\nC");
        assert_eq!(motor.jumlah_baris_riwayat(), 1);
        assert_eq!(motor.sel_riwayat(0, 0).unwrap().teks, "A");
        motor.terima(b"\x1b[?1049h");
        assert_eq!(motor.jumlah_baris_riwayat(), 0);
        assert!(motor.sel_riwayat(0, 0).is_none());
        motor.terima(b"\x1b[?1049l");
        assert_eq!(motor.sel_riwayat(0, 0).unwrap().teks, "A");
    }
    #[test]
    fn rel002a_resize_invalid_atomik() {
        assert!(WaifujahatVT::baru(0, 3).is_none());
        let mut motor = WaifujahatVT::baru(8, 3).unwrap();
        motor.terima(b"ABC");
        assert!(!motor.ubah_ukuran(513, 3));
        assert_eq!(motor.ukuran(), (8, 3));
        assert_eq!(motor.sel(0, 2).unwrap().teks, "C");
    }
    #[test]
    fn rel002a_eof_utf8() {
        let mut motor = WaifujahatVT::baru(8, 3).unwrap();
        motor.terima(&[0xe2, 0x82]);
        motor.selesai();
        assert_eq!(motor.sel(0, 0).unwrap().teks, "\u{fffd}");
        motor.selesai();
        assert_eq!(motor.posisi_kursor(), (0, 1));
    }
}

#[cfg(test)]
mod tests {
    use super::super::ParserSemantik;
    use super::*;
    fn jalankan(mesin: &mut MesinVt, data: &[u8], chunk: usize) {
        let mut parser = ParserSemantik::default();
        for bagian in data.chunks(chunk) {
            parser.proses(bagian, |aksi| mesin.terapkan(aksi));
        }
        parser.selesai(|aksi| mesin.terapkan(aksi));
        mesin.selesaikan_zwj();
    }
    #[test]
    fn rel001d1_riwayat_atribut_dan_lebar() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "\x1b[31mA\u{65e5}e\u{0301}\r\nB\r\nC".as_bytes(), 1);
        assert_eq!(m.riwayat.len(), 1);
        let b = &m.riwayat[0];
        assert_eq!(b.sel.len(), 4);
        assert_eq!(b.sel[0].karakter, 'A');
        assert_eq!(b.sel[1].bentuk, BentukSel::AwalLebar);
        assert_eq!(b.sel[2].bentuk, BentukSel::Lanjutan);
        assert_eq!(b.sel[3].tanda[0], '\u{0301}');
        assert_eq!(b.sel[1].atribut.depan, WarnaVt::Indeks(1));
        assert!(b.sel.iter().all(|s| s.tertulis));
        assert!(!b.sambung);
        assert_eq!(m.jumlah_sel_riwayat, 4);
        assert_eq!(m.sel[0], 'B');
        assert_eq!(m.sel[4], 'C');
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001d1_riwayat_bungkus() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "AB\u{65e5}CDE".as_bytes(), 1);
        assert_eq!(m.riwayat.len(), 1);
        assert!(m.riwayat[0].sambung);
        assert!(m.riwayat[0].padding_bungkus);
        assert_eq!(m.riwayat[0].sel[0].karakter, 'A');
        assert!(!m.riwayat[0].sel[2].tertulis);
        let mut kecil = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut kecil, b"ABC", 1);
        assert_eq!(kecil.riwayat.len(), 2);
        assert!(kecil.riwayat.iter().all(|b| b.sambung));
        assert_eq!(kecil.riwayat[0].sel[0].karakter, 'A');
        assert_eq!(kecil.riwayat[1].sel[0].karakter, 'B');
        assert_eq!(kecil.sel[0], 'C');
    }
    #[test]
    fn rel001d1_riwayat_isolasi() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"A\r\nB\r\nC\r\nD", 1);
        let sebelum = format!("{:?}", m.riwayat);
        jalankan(&mut m, b"\x1b[?1049hX\r\nY\r\nZ\r\nQ\x1b[?1049l", 1);
        assert_eq!(format!("{:?}", m.riwayat), sebelum);
        jalankan(&mut m, b"\x1b[2;3r\x1b[3;1H\n\x1b[2;1H\x1bM", 1);
        assert_eq!(format!("{:?}", m.riwayat), sebelum);
    }
    #[test]
    fn rel001d1_riwayat_batas_baris() {
        let mut m = MesinVt::baru(1, 1).unwrap();
        m.terapkan(AksiSemantik::Karakter('A'));
        m.turun();
        for _ in 0..BATAS_BARIS_RIWAYAT {
            m.terapkan(AksiSemantik::Karakter('B'));
            m.turun();
        }
        assert_eq!(m.riwayat.len(), BATAS_BARIS_RIWAYAT);
        assert_eq!(m.jumlah_sel_riwayat, BATAS_BARIS_RIWAYAT);
        assert!(m.riwayat.iter().all(|b| b.sel[0].karakter == 'B'));
    }
    #[test]
    fn rel001d1_riwayat_batas_sel() {
        let mut m = MesinVt::baru(512, 1).unwrap();
        for _ in 0..(BATAS_SEL_RIWAYAT / 512 + 1) {
            m.turun();
        }
        assert_eq!(m.riwayat.len(), BATAS_SEL_RIWAYAT / 512);
        assert_eq!(m.jumlah_sel_riwayat, BATAS_SEL_RIWAYAT);
        assert_eq!(m.riwayat.iter().map(|b| b.sel.len()).sum::<usize>(), m.jumlah_sel_riwayat);
    }
    #[test]
    fn rel001d2_susut_dan_tumbuh() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"A\r\nB\r\nC", 1);
        assert_eq!(m.ubah_ukuran(4, 1), Some(()));
        assert_eq!(m.riwayat.len(), 2);
        assert_eq!(m.riwayat[0].sel[0].karakter, 'A');
        assert_eq!(m.riwayat[1].sel[0].karakter, 'B');
        assert_eq!(m.sel[0], 'C');
        assert_eq!(m.kursor, (0, 1));
        assert_eq!(m.ubah_ukuran(4, 3), Some(()));
        assert!(m.riwayat.is_empty());
        assert_eq!((m.sel[0], m.sel[4], m.sel[8]), ('A', 'B', 'C'));
        assert_eq!(m.kursor, (2, 1));
    }
    #[test]
    fn rel001d2_bungkus_melintasi_riwayat() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"ABCDEFG", 1);
        assert_eq!(m.riwayat.len(), 1);
        assert!(m.riwayat[0].sambung);
        assert_eq!(m.ubah_ukuran(8, 2), Some(()));
        assert!(m.riwayat.is_empty());
        assert_eq!(&m.sel[..7], &['A', 'B', 'C', 'D', 'E', 'F', 'G']);
        assert_eq!(m.kursor, (0, 7));
        jalankan(&mut m, b"H", 1);
        assert_eq!(m.sel[7], 'H');
    }
    #[test]
    fn rel001d2_lebar_dan_atribut() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "\x1b[31mAB\u{65e5}CDE".as_bytes(), 1);
        assert!(m.riwayat[0].padding_bungkus);
        assert_eq!(m.ubah_ukuran(8, 2), Some(()));
        assert!(m.riwayat.is_empty());
        assert_eq!(m.sel[2], '\u{65e5}');
        assert_eq!(m.bentuk[2], BentukSel::AwalLebar);
        assert_eq!(m.bentuk[3], BentukSel::Lanjutan);
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(1));
        assert_eq!(&m.sel[4..7], &['C', 'D', 'E']);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001d2_penolakan_atomik_riwayat() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "\u{65e5}\r\nA\r\nB".as_bytes(), 1);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(1, 2), None);
        assert_eq!(format!("{m:?}"), sebelum);
        jalankan(&mut m, b"\x1b[1;1H", 1);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(4, 1), None);
        assert_eq!(format!("{m:?}"), sebelum);
    }
    #[test]
    fn rel001d2_batas_riwayat_resize() {
        let mut m = MesinVt::baru(2, 1).unwrap();
        for _ in 0..BATAS_BARIS_RIWAYAT {
            jalankan(&mut m, b"A\r\n", 1);
        }
        jalankan(&mut m, b"B", 1);
        assert_eq!(m.ubah_ukuran(4, 2), Some(()));
        assert_eq!(m.riwayat.len(), BATAS_BARIS_RIWAYAT - 1);
        assert_eq!(m.jumlah_sel_riwayat, (BATAS_BARIS_RIWAYAT - 1) * 4);
        assert!(m.riwayat.iter().all(|b| b.sel.len() == 4));
        assert_eq!((m.sel[0], m.sel[4]), ('A', 'B'));
        assert_eq!(m.kursor, (1, 1));
    }
    #[test]
    fn rel001d1_riwayat_resize_dan_reset() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"A\r\nB\r\nC", 1);
        assert_eq!(m.ubah_ukuran(6, 3), Some(()));
        assert_eq!((m.sel[0], m.sel[6], m.sel[12]), ('A', 'B', 'C'));
        assert_eq!(m.kursor, (2, 1));
        assert!(m.riwayat.is_empty());
        assert_eq!(m.jumlah_sel_riwayat, 0);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(0, 3), None);
        assert_eq!(format!("{m:?}"), sebelum);
        jalankan(&mut m, b"\x1bc", 1);
        assert!(m.riwayat.is_empty());
        assert_eq!(m.jumlah_sel_riwayat, 0);
    }
    #[test]
    fn rel001c_skalar_satu_kolom() {
        let mut m = MesinVt::baru(8, 2).unwrap();
        jalankan(&mut m, "\u{0416}\u{03a9}\u{00d7}\u{00f7}\u{2500}\u{2588}\u{20ac}\u{ff76}".as_bytes(), 1);
        assert_eq!(
            &m.sel[..8],
            &['\u{0416}', '\u{03a9}', '\u{00d7}', '\u{00f7}', '\u{2500}', '\u{2588}', '\u{20ac}', '\u{ff76}']
        );
        assert!(m.bungkus);
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001c_skalar_dua_kolom() {
        let mut m = MesinVt::baru(10, 2).unwrap();
        jalankan(&mut m, "\u{3072}\u{30ab}\u{d55c}\u{20000}\u{1f680}".as_bytes(), 1);
        assert_eq!(
            &m.sel[..10],
            &['\u{3072}', ' ', '\u{30ab}', ' ', '\u{d55c}', ' ', '\u{20000}', ' ', '\u{1f680}', ' ']
        );
        assert_eq!(m.kursor, (0, 9));
        assert!(m.bungkus);
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001c_tanda_gabung() {
        let mut m = MesinVt::baru(8, 2).unwrap();
        jalankan(&mut m, "e\u{0327}\u{036f}\u{1ab0}\u{20dd}\u{304b}\u{3099}\u{0416}\u{0483}".as_bytes(), 1);
        assert_eq!(m.tanda[0], ['\u{0327}', '\u{036f}', '\u{1ab0}', '\u{20dd}']);
        assert_eq!(m.tanda[1][0], '\u{3099}');
        assert_eq!(m.tanda[3][0], '\u{0483}');
        assert_eq!(m.kursor, (0, 4));
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001c_utf8_pengganti() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"A\xffB", 1);
        assert_eq!(&m.sel[..4], &['A', '\u{fffd}', 'B', ' ']);
        assert_eq!(m.kursor, (0, 3));
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001c_batas_repertoar() {
        for c in ['\u{0378}', '\u{200b}', '\u{202e}', '\u{2066}', '\u{fe0e}', '\u{20e3}', '\u{1f3fb}'] {
            assert_eq!(lebar_skalar(c), None);
        }
        assert_eq!(lebar_skalar('\u{2500}'), Some(1));
        assert_eq!(lebar_skalar('\u{3000}'), Some(2));
        assert_eq!(lebar_skalar('\u{fffd}'), Some(1));
        assert!(!tanda_gabung('\u{20e3}'));
    }
    #[test]
    fn rel001c_timpa_pasangan() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, "\x1b[31m\u{d55c}\u{304b}\u{3099}\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..4], &[' ', 'X', '\u{304b}', ' ']);
        assert_eq!(m.tanda[2][0], '\u{3099}');
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(1));
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001c_resize() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, "\u{0416}\u{304b}\u{3099}\u{d55c}Z".as_bytes(), 1);
        assert_eq!(m.ubah_ukuran(3, 4), Some(()));
        assert_eq!(&m.sel[..6], &['\u{0416}', '\u{304b}', ' ', '\u{d55c}', ' ', 'Z']);
        assert_eq!(m.tanda[1][0], '\u{3099}');
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001c_independen_chunk() {
        let data = "\u{0416}\u{03a9}\u{304b}\u{3099}\u{d55c}\u{1f680}\x1b[31me\u{0327}\r\n\u{2500}\x1b[?1049h\u{ff76}\x1b[?1049l".as_bytes();
        let mut acuan = MesinVt::baru(8, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(8, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            assert_eq!(m, acuan);
            periksa_pasangan(&m);
        }
        assert_eq!(acuan.tidak_didukung, 0);
    }
    #[test]
    fn rel001b_respons_berurutan() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"\x1b[5n\x1b[3;4H\x1b[6n\x1b[c\x1b[0c", 1);
        assert_eq!(m.ambil_respons(), b"\x1b[0n\x1b[3;4R\x1b[?1;0c\x1b[?1;0c");
        assert!(m.ambil_respons().is_empty());
        assert_eq!(m.kursor, (2, 3));
        assert_eq!(m.tidak_didukung, 0);
    }
    #[test]
    fn rel001b_respons_origin() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"\x1b[2;4r\x1b[?6h\x1b[2;3H\x1b[6n", 2);
        assert_eq!(m.kursor, (2, 2));
        assert_eq!(m.ambil_respons(), b"\x1b[2;3R");
    }
    #[test]
    fn rel001b_batas_respons() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        for _ in 0..1025 {
            m.terapkan(AksiSemantik::StatusPerangkat(5));
        }
        assert_eq!(m.respons.len(), BATAS_RESPONS);
        assert_eq!(m.tidak_didukung, 1);
        let respons = m.ambil_respons();
        let (bagian, sisa) = respons.as_chunks::<4>();
        assert!(bagian.iter().all(|r| r == b"\x1b[0n"));
        assert!(sisa.is_empty());
        m.terapkan(AksiSemantik::StatusPerangkat(5));
        assert_eq!(m.ambil_respons(), b"\x1b[0n");
    }
    #[test]
    fn rel001b_mode_masukan() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"\x1b[?1;1000;1004;1006;2004h", 1);
        assert_eq!(
            m.mode_masukan,
            ModeMasukan {
                kursor_aplikasi: true,
                tempel_berkurung: true,
                fokus: true,
                mouse: ModeMouse::Tombol,
                mouse_sgr: true
            }
        );
        jalankan(&mut m, b"\x1b[?1002h\x1b[?1000l", 1);
        assert_eq!(m.mode_masukan.mouse, ModeMouse::Seret);
        jalankan(&mut m, b"\x1b[?1003h\x1b[?1;1003;1004;1006;2004l", 1);
        assert_eq!(m.mode_masukan, ModeMasukan::default());
        assert_eq!(m.tidak_didukung, 0);
    }
    #[test]
    fn rel001b_reset_alternatif() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"A\x1b[?1049hX\x1b[31m\x1b[?1;2004;25h\x1b[?25l\x1b[2;4r\x1b[?6h\x1b[5n\x1bc", 1);
        assert_eq!(m.ambil_respons(), b"\x1b[0n");
        assert_eq!(m, MesinVt::baru(8, 5).unwrap());
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m, MesinVt::baru(8, 5).unwrap());
    }
    #[test]
    fn rel001b_resize_mode_dan_respons() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"\x1b[?1;2004;1006h\x1b[5n", 1);
        let mode = m.mode_masukan;
        assert_eq!(m.ubah_ukuran(10, 6), Some(()));
        assert_eq!(m.mode_masukan, mode);
        assert_eq!(m.ambil_respons(), b"\x1b[0n");
    }
    #[test]
    fn rel001a_edit_karakter() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, b"abcdef\x1b[2G\x1b[2@", 1);
        assert_eq!(&m.sel[..6], &['a', ' ', ' ', 'b', 'c', 'd']);
        jalankan(&mut m, b"\x1b[2P", 1);
        assert_eq!(&m.sel[..6], &['a', 'b', 'c', 'd', ' ', ' ']);
        jalankan(&mut m, b"\x1b[31m\x1b[2X", 1);
        assert_eq!(&m.sel[..6], &['a', ' ', ' ', 'd', ' ', ' ']);
        assert_eq!(m.atribut[1].depan, WarnaVt::Indeks(1));
        assert_eq!(m.kursor, (0, 1));
        assert_eq!(m.tidak_didukung, 0);
    }
    #[test]
    fn rel001a_edit_lebar() {
        for aksi in ["@", "P", "X"] {
            for posisi in 1..=6 {
                for n in [1, 2, 3, 65535] {
                    let mut m = MesinVt::baru(6, 2).unwrap();
                    let data = format!("A日\u{0301}本Z\x1b[{posisi}G\x1b[{n}{aksi}");
                    jalankan(&mut m, data.as_bytes(), 1);
                    periksa_pasangan(&m);
                    assert_eq!(m.kursor, (0, posisi - 1));
                    assert_eq!(m.tidak_didukung, 0);
                }
            }
        }
        let mut m = MesinVt::baru(6, 1).unwrap();
        jalankan(&mut m, "A\x1b[31m日\u{0301}\x1b[0mB\x1b[1G\x1b[@".as_bytes(), 1);
        assert_eq!(m.sel[2], '日');
        assert_eq!(m.tanda[2][0], '\u{0301}');
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(1));
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001a_edit_baris_margin() {
        let mut m = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut m, b"AABBCCDD\x1b[2;3r\x1b[2;2H\x1b[L", 1);
        assert_eq!(&m.sel[..], &['A', 'A', ' ', ' ', 'B', 'B', 'D', 'D']);
        jalankan(&mut m, b"\x1b[M", 1);
        assert_eq!(&m.sel[..], &['A', 'A', 'B', 'B', ' ', ' ', 'D', 'D']);
        assert_eq!(m.kursor, (1, 1));
        jalankan(&mut m, b"\x1b[1;1H\x1b[65535M", 1);
        assert_eq!(&m.sel[..], &['A', 'A', 'B', 'B', ' ', ' ', 'D', 'D']);
        jalankan(&mut m, b"\x1b[2;1H\x1b[65535L", 1);
        assert_eq!(&m.sel[..], &['A', 'A', ' ', ' ', ' ', ' ', 'D', 'D']);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001a_posisi_absolut() {
        let mut m = MesinVt::baru(6, 4).unwrap();
        jalankan(&mut m, b"\x1b[3;4H\x1b[2G", 1);
        assert_eq!(m.kursor, (2, 1));
        jalankan(&mut m, b"\x1b[1d", 1);
        assert_eq!(m.kursor, (0, 1));
        jalankan(&mut m, b"\x1b[2;3r\x1b[?6h\x1b[4G\x1b[65535d", 1);
        assert_eq!(m.kursor, (2, 3));
        jalankan(&mut m, b"\x1b[0d\x1b[0G", 1);
        assert_eq!(m.kursor, (1, 0));
    }
    #[test]
    fn rel001a_independen_chunk() {
        let data = "AB日C\x1b[2G\x1b[@\x1b[2P\x1b[X\x1b[2d\x1b[L\x1b[M".as_bytes();
        let mut awal = MesinVt::baru(8, 4).unwrap();
        jalankan(&mut awal, data, data.len());
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(8, 4).unwrap();
            jalankan(&mut m, data, ukuran);
            assert_eq!(m, awal);
        }
    }
    #[test]
    fn batas_dimensi() {
        assert!(MesinVt::baru(0, 1).is_none());
        assert!(MesinVt::baru(1, 0).is_none());
        assert!(MesinVt::baru(513, 1).is_none());
        assert!(MesinVt::baru(1, 513).is_none());
        assert_eq!(MesinVt::baru(512, 512).unwrap().sel.len(), 262144);
    }
    #[test]
    fn bungkus_tertunda() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"ABC", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'C', ' ', ' ', ' ']);
        assert_eq!(m.kursor, (0, 2));
        assert!(m.bungkus);
        jalankan(&mut m, b"D", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'C', 'D', ' ', ' ']);
        assert_eq!(m.kursor, (1, 1));
    }
    #[test]
    fn kembali_dan_turun_terpisah() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"AB\nC\rD", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', ' ', ' ', 'D', ' ', 'C', ' ']);
        assert_eq!(m.kursor, (1, 1));
    }
    #[test]
    fn posisi_dan_gerak_dibatasi() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"\x1b[65535;65535H\x1b[65535A\x1b[65535D", 2);
        assert_eq!(m.kursor, (0, 0));
        jalankan(&mut m, b"\x1b[65535B\x1b[65535C", 1);
        assert_eq!(m.kursor, (2, 3));
    }
    #[test]
    fn hapus_layar_inklusif() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"abcdef\x1b[2;2H\x1b[0J", 1);
        assert_eq!(m.sel.as_slice(), &['a', 'b', 'c', 'd', ' ', ' ']);
        jalankan(&mut m, b"\x1b[1;2H\x1b[1J", 1);
        assert_eq!(m.sel.as_slice(), &[' ', ' ', 'c', 'd', ' ', ' ']);
        jalankan(&mut m, b"\x1b[2J", 1);
        assert_eq!(m.sel.as_slice(), &[' ', ' ', ' ', ' ', ' ', ' ']);
        assert_eq!(m.kursor, (0, 1));
    }
    #[test]
    fn hapus_baris_tanpa_mengubah_baris_lain() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"abcdef\x1b[1;2H\x1b[K", 1);
        assert_eq!(m.sel.as_slice(), &['a', ' ', ' ', 'd', 'e', 'f']);
        jalankan(&mut m, b"\x1b[2;2H\x1b[1K", 1);
        assert_eq!(m.sel.as_slice(), &['a', ' ', ' ', ' ', ' ', 'f']);
        jalankan(&mut m, b"\x1b[2K", 1);
        assert_eq!(m.sel.as_slice(), &['a', ' ', ' ', ' ', ' ', ' ']);
    }
    #[test]
    fn scroll_dua_arah_dan_satu_baris() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"abcdefg", 1);
        assert_eq!(m.sel.as_slice(), &['d', 'e', 'f', 'g', ' ', ' ']);
        jalankan(&mut m, b"\x1b[H\x1bM", 1);
        assert_eq!(m.sel.as_slice(), &[' ', ' ', ' ', 'd', 'e', 'f']);
        let mut kecil = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut kecil, b"AB\x1bM", 1);
        assert_eq!(kecil.sel.as_slice(), &[' ']);
    }
    #[test]
    fn tab_mundur_simpan_pulihkan() {
        let mut m = MesinVt::baru(10, 2).unwrap();
        jalankan(&mut m, b"A\t\x08\x1b7\x1b[2;10H\x1b8X", 1);
        assert_eq!(m.sel[7], 'X');
        assert_eq!(m.kursor, (0, 8));
    }
    #[test]
    fn aksi_di_luar_cakupan_tidak_memodifikasi_layar() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\u{0378}\u{0379}\u{0380}\x1b[31m\x1b[?1047h\x1b[3J\x07".as_bytes(), 1);
        assert_eq!(m.sel.as_slice(), &['A', ' ', ' ', ' ', ' ', ' ', ' ', ' ']);
        assert_eq!(m.kursor, (0, 1));
        assert_eq!(m.tidak_didukung, 5);
    }
    #[test]
    fn rendisi_per_sel_dan_reset() {
        let mut m = MesinVt::baru(5, 1).unwrap();
        jalankan(&mut m, b"\x1b[1;3;4;7;31;44mA\x1b[22;23;24;27;39;49mB\x1b[97;100mC\x1b[mD", 1);
        assert_eq!(&m.sel[..4], &['A', 'B', 'C', 'D']);
        assert_eq!(
            m.atribut[0],
            RendisiVt {
                depan: WarnaVt::Indeks(1),
                belakang: WarnaVt::Indeks(4),
                tebal: true,
                miring: true,
                garis_bawah: true,
                terbalik: true,
                tersembunyi: false,
            }
        );
        assert_eq!(m.atribut[1], RendisiVt::default());
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(15));
        assert_eq!(m.atribut[2].belakang, WarnaVt::Indeks(8));
        assert_eq!(m.atribut[3], RendisiVt::default());
    }
    #[test]
    fn warna_indeks_dan_rgb() {
        let mut m = MesinVt::baru(3, 1).unwrap();
        jalankan(&mut m, b"\x1b[38;5;255;48;2;0;128;255mA\x1b[38;2;255;0;1;48;5;0mB", 2);
        assert_eq!(m.atribut[0].depan, WarnaVt::Indeks(255));
        assert_eq!(m.atribut[0].belakang, WarnaVt::Rgb(0, 128, 255));
        assert_eq!(m.atribut[1].depan, WarnaVt::Rgb(255, 0, 1));
        assert_eq!(m.atribut[1].belakang, WarnaVt::Indeks(0));
    }
    #[test]
    fn rendisi_invalid_atomik() {
        let mut m = MesinVt::baru(6, 1).unwrap();
        jalankan(&mut m, b"\x1b[31m\x1b[1;38;5;256mA\x1b[48;2;1;2mB\x1b[38;5;mC\x1b[1;999mD\x1b[48;2;1;;3mE", 1);
        assert_eq!(m.tidak_didukung, 5);
        assert_eq!(m.rendisi.depan, WarnaVt::Indeks(1));
        assert!(!m.rendisi.tebal);
        assert!(m.atribut[..5].iter().all(|a| *a == m.rendisi));
    }
    #[test]
    fn hapus_mempertahankan_atribut_sel_lain() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"\x1b[31mabcdef\x1b[44m\x1b[1;2H\x1b[K", 1);
        assert_eq!(m.sel.as_slice(), &['a', ' ', ' ', 'd', 'e', 'f']);
        assert_eq!(m.atribut[0].belakang, WarnaVt::Bawaan);
        assert_eq!(m.atribut[1], m.rendisi);
        assert_eq!(m.atribut[2], m.rendisi);
        assert_eq!(m.atribut[3].belakang, WarnaVt::Bawaan);
        jalankan(&mut m, b"\x1b[2J", 1);
        assert!(m.atribut.iter().all(|a| *a == m.rendisi));
    }
    #[test]
    fn scroll_memindahkan_atribut() {
        let mut m = MesinVt::baru(2, 2).unwrap();
        jalankan(&mut m, b"\x1b[31mAB\x1b[32mCD\x1b[34mE", 1);
        assert_eq!(m.sel.as_slice(), &['C', 'D', 'E', ' ']);
        assert_eq!(m.atribut[0].depan, WarnaVt::Indeks(2));
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(4));
        assert_eq!(m.atribut[3], m.rendisi);
        jalankan(&mut m, b"\x1b[H\x1bM", 1);
        assert_eq!(m.sel.as_slice(), &[' ', ' ', 'C', 'D']);
        assert_eq!(m.atribut[0], m.rendisi);
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(2));
    }
    #[test]
    fn mode_bungkus_dan_kursor() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"ABC\x1b[?7;25lDE", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'E', ' ', ' ', ' ']);
        assert!(!m.bungkus);
        assert!(!m.kursor_tampak);
        jalankan(&mut m, b"\x1b[?7;25hFG", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'F', 'G', ' ', ' ']);
        assert!(m.kursor_tampak);
        assert!(m.bungkus_otomatis);
    }
    #[test]
    fn mode_campuran_dan_sgr_tidak_menggeser_kursor() {
        let mut m = MesinVt::baru(2, 2).unwrap();
        jalankan(&mut m, b"AB\x1b[?25;1047l\x1b[31m", 1);
        assert_eq!(m.kursor, (0, 1));
        assert!(m.bungkus);
        assert!(!m.kursor_tampak);
        assert_eq!(m.tidak_didukung, 1);
        jalankan(&mut m, b"C", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'C', ' ']);
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(1));
    }
    #[test]
    fn rendisi_independen_chunk() {
        let data = b"\x1b[38;2;1;2;3;48;5;7mABCDE\x1b[?7lFG\x1b[1;2H\x1b[K\x1b[0m\x1b[?7hXYZ\x1b[?25l";
        let mut acuan = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut acuan, data, data.len());
        for ukuran in 1..=data.len() {
            let mut kandidat = MesinVt::baru(4, 2).unwrap();
            jalankan(&mut kandidat, data, ukuran);
            assert_eq!(kandidat, acuan);
        }
    }
    #[test]
    fn fixture_native_independen_chunk() {
        let data: &[u8] = b"\x1b[?9001h\x1b[?1004h\x1b[?25l\x1b[2J\x1b[m\x1b[HWAIFU_READY\x0d\x0a\x1b]0;E:\x5cwaifujahat-terminal\x5ctarget\x5cdebug\x5cexamples\x5cuji_backend_conpty_waifujahat.exe\x07\x1b[?25h\x1b[8;25;100t\x1b[?25l\x1b[?9001l\x1b[?1004l\x1b[HWAIFU_READY\x1b[K\x0d\x0a\x1b[K\x0d\x0aWAIFU_ACK_937\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x0d\x0a\x1b[K\x1b[4;1H\x1b[?25h";
        let mut acuan = MesinVt::baru(100, 25).unwrap();
        jalankan(&mut acuan, data, data.len());
        assert!(acuan.sel.windows(13).any(|w| w == ['W', 'A', 'I', 'F', 'U', '_', 'A', 'C', 'K', '_', '9', '3', '7']));
        assert!(acuan.tidak_didukung > 0);
        for ukuran in 1..=data.len() {
            let mut kandidat = MesinVt::baru(100, 25).unwrap();
            jalankan(&mut kandidat, data, ukuran);
            assert_eq!(kandidat, acuan);
        }
    }
    #[test]
    fn alternatif_pulihkan_layar_dan_rendisi() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"\x1b[31mAB\x1b7\x1b[2;2H", 1);
        let sel = m.sel.clone();
        let atribut = m.atribut.clone();
        let rendisi = m.rendisi;
        jalankan(&mut m, b"\x1b[?1049h", 1);
        assert!(m.layar_utama.is_some());
        assert_eq!(m.sel.as_slice(), &[' ', ' ', ' ', ' ', ' ', ' ', ' ', ' ']);
        assert_eq!(m.kursor, (0, 0));
        assert!(m.tersimpan.is_none());
        assert!(m.atribut.iter().all(|a| *a == RendisiVt::default()));
        jalankan(&mut m, b"\x1b[32mXYZ\x1b7\x1b[2J\x1b[?1049l", 1);
        assert_eq!(m.sel, sel);
        assert_eq!(m.atribut, atribut);
        assert_eq!(m.rendisi, rendisi);
        assert_eq!(m.kursor, (1, 1));
        assert_eq!(m.tersimpan, Some((0, 2)));
        assert!(m.layar_utama.is_none());
    }
    #[test]
    fn alternatif_pengulangan_idempoten() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"ABC\x1b[?1049hX\x1b[?1049hY", 1);
        assert_eq!(m.sel.as_slice(), &['X', 'Y', ' ', ' ', ' ', ' ']);
        jalankan(&mut m, b"\x1b[?1049l\x1b[?1049l", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'C', ' ', ' ', ' ']);
        assert!(m.layar_utama.is_none());
        assert_eq!(m.tidak_didukung, 0);
    }
    #[test]
    fn alternatif_scroll_terisolasi() {
        let mut m = MesinVt::baru(2, 2).unwrap();
        jalankan(&mut m, b"\x1b[31mABCD\x1b[?1049h\x1b[32m12345", 1);
        assert_eq!(m.sel.as_slice(), &['3', '4', '5', ' ']);
        assert_eq!(m.atribut[0].depan, WarnaVt::Indeks(2));
        jalankan(&mut m, b"\x1b[H\x1bM\x1b[?1049l", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'C', 'D']);
        assert!(m.atribut.iter().all(|a| a.depan == WarnaVt::Indeks(1)));
    }
    #[test]
    fn alternatif_bungkus_tertunda_dipulihkan() {
        let mut m = MesinVt::baru(2, 2).unwrap();
        jalankan(&mut m, b"AB\x1b[?1049hX\x1b[?1049lC", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'B', 'C', ' ']);
        assert_eq!(m.kursor, (1, 1));
    }
    #[test]
    fn alternatif_mode_global() {
        let mut m = MesinVt::baru(2, 2).unwrap();
        jalankan(&mut m, b"AB\x1b[?1049h\x1b[?7;25l\x1b[?1049lC", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'C', ' ', ' ']);
        assert!(!m.bungkus_otomatis);
        assert!(!m.bungkus);
        assert!(!m.kursor_tampak);
    }
    #[test]
    fn alternatif_masuk_kembali_bersih() {
        let mut m = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut m, b"A\x1b[?1049hX\x1b[?1049l\x1b[?1049h", 1);
        assert_eq!(m.sel.as_slice(), &[' ']);
        assert!(!m.bungkus);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.sel.as_slice(), &['A']);
        assert!(m.bungkus);
    }
    #[test]
    fn alternatif_mode_lain_tetap_mentah() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"A\x1b[?47;1047;1048h", 1);
        assert_eq!(m.sel.as_slice(), &['A', ' ', ' ', ' ', ' ', ' ']);
        assert!(m.layar_utama.is_none());
        assert_eq!(m.tidak_didukung, 3);
    }
    #[test]
    fn alternatif_independen_chunk() {
        let data = b"\x1b[31mABCD\x1b[?1049h\x1b[44m12345\x1b[2J\x1b7\x1b[?1049lZ";
        let mut acuan = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut acuan, data, data.len());
        assert_eq!(acuan.sel.as_slice(), &['A', 'B', 'C', 'D', 'Z', ' ', ' ', ' ']);
        for ukuran in 1..=data.len() {
            let mut kandidat = MesinVt::baru(4, 2).unwrap();
            jalankan(&mut kandidat, data, ukuran);
            assert_eq!(kandidat, acuan);
        }
    }
    #[test]
    fn margin_scroll_turun_dan_atribut() {
        let mut m = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut m, b"AA\x1b[2;1H\x1b[31mBB\x1b[3;1H\x1b[32mCC\x1b[4;1HDD\x1b[2;3r\x1b[3;1H\x1b[44m\n", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'A', 'C', 'C', ' ', ' ', 'D', 'D']);
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(2));
        assert_eq!(m.atribut[4].belakang, WarnaVt::Indeks(4));
        assert_eq!(m.atribut[6].belakang, WarnaVt::Bawaan);
        assert_eq!(m.kursor, (2, 0));
    }
    #[test]
    fn margin_scroll_balik() {
        let mut m = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut m, b"AABBCCDD\x1b[2;3r\x1b[2;1H\x1bM", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'A', ' ', ' ', 'B', 'B', 'D', 'D']);
        assert_eq!(m.kursor, (1, 0));
    }
    #[test]
    fn margin_luar_tidak_scroll() {
        let mut m = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut m, b"AABBCCDD\x1b[2;3r\x1b[4;1H\n\x1b[1;1H\x1bM", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'A', 'B', 'B', 'C', 'C', 'D', 'D']);
        assert_eq!(m.kursor, (0, 0));
        jalankan(&mut m, b"\x1b[99B", 1);
        assert_eq!(m.kursor, (2, 0));
        jalankan(&mut m, b"\x1b[4;1H\x1b[99A", 1);
        assert_eq!(m.kursor, (1, 0));
    }
    #[test]
    fn margin_default_invalid_dan_reset() {
        let mut m = MesinVt::baru(3, 4).unwrap();
        jalankan(&mut m, b"\x1b[2;99r\x1b[4;2H", 1);
        assert_eq!(m.margin, (1, 3));
        jalankan(&mut m, b"\x1b[3;3r\x1b[5;9r\x1b[4;2r", 1);
        assert_eq!(m.margin, (1, 3));
        assert_eq!(m.kursor, (3, 1));
        assert_eq!(m.tidak_didukung, 3);
        jalankan(&mut m, b"\x1b[0;0r", 1);
        assert_eq!(m.margin, (0, 3));
        assert_eq!(m.kursor, (0, 0));
    }
    #[test]
    fn margin_origin_posisi_dan_gerak() {
        let mut m = MesinVt::baru(4, 5).unwrap();
        jalankan(&mut m, b"\x1b[2;4r\x1b[?6h", 1);
        assert_eq!(m.kursor, (1, 0));
        jalankan(&mut m, b"\x1b[99;99H\x1b[99A", 1);
        assert_eq!(m.kursor, (1, 3));
        jalankan(&mut m, b"\x1b[99B", 1);
        assert_eq!(m.kursor, (3, 3));
        jalankan(&mut m, b"\x1b[?6l\x1b[5;1H", 1);
        assert_eq!(m.kursor, (4, 0));
        assert!(!m.origin);
    }
    #[test]
    fn margin_delayed_wrap() {
        let mut m = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut m, b"AABBCCDD\x1b[2;3r\x1b[3;1HXY", 1);
        assert!(m.bungkus);
        jalankan(&mut m, b"Z", 1);
        assert_eq!(m.sel.as_slice(), &['A', 'A', 'X', 'Y', 'Z', ' ', 'D', 'D']);
        assert_eq!(m.kursor, (2, 1));
    }
    #[test]
    fn margin_alternatif_terisolasi() {
        let mut m = MesinVt::baru(3, 5).unwrap();
        jalankan(&mut m, b"\x1b[2;4r\x1b[?6h\x1b[2;2HA\x1b[?1049h", 1);
        assert_eq!(m.margin, (0, 4));
        assert!(!m.origin);
        jalankan(&mut m, b"\x1b[3;5r\x1b[?6h\x1b[?1049l", 1);
        assert_eq!(m.margin, (1, 3));
        assert!(m.origin);
        assert_eq!(m.kursor, (2, 2));
        assert_eq!(m.sel[7], 'A');
    }
    #[test]
    fn margin_independen_chunk_dan_satu_baris() {
        let data = b"AABBCCDD\x1b[2;3r\x1b[?6h\x1b[2;1HXYZ\x1bM\x1b[?1049h\x1b[r\x1b[?1049l";
        let mut acuan = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut acuan, data, data.len());
        for ukuran in 1..=data.len() {
            let mut kandidat = MesinVt::baru(2, 4).unwrap();
            jalankan(&mut kandidat, data, ukuran);
            assert_eq!(kandidat, acuan);
        }
        let mut kecil = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut kecil, b"\x1b[rA\nB\x1bM", 1);
        assert_eq!(kecil.sel.as_slice(), &[' ']);
        assert_eq!(kecil.margin, (0, 0));
        assert_eq!(kecil.tidak_didukung, 0);
    }
    #[test]
    fn skalar_latin_satu_kolom() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "Aéñÿ".as_bytes(), 1);
        assert_eq!(&m.sel[..4], &['A', 'é', 'ñ', 'ÿ']);
        assert_eq!(m.kursor, (0, 3));
        assert!(m.bungkus);
        jalankan(&mut m, "À".as_bytes(), 1);
        assert_eq!(m.sel[4], 'À');
        assert_eq!(m.kursor, (1, 1));
        assert_eq!(m.tidak_didukung, 0);
    }
    #[test]
    fn skalar_di_luar_repertoar_ditolak() {
        let mut m = MesinVt::baru(4, 1).unwrap();
        jalankan(&mut m, "A\u{0378}\u{0379}\u{0380}\u{0381}\u{0382}\u{0383}B".as_bytes(), 1);
        assert_eq!(&m.sel[..], &['A', 'B', ' ', ' ']);
        assert_eq!(m.kursor, (0, 2));
        assert_eq!(m.tidak_didukung, 6);
    }
    #[test]
    fn skalar_scroll_dan_rendisi() {
        let mut m = MesinVt::baru(2, 2).unwrap();
        jalankan(&mut m, "\x1b[31méñ\r\n\x1b[32mÀÖ\r\nZ".as_bytes(), 1);
        assert_eq!(&m.sel[..], &['À', 'Ö', 'Z', ' ']);
        assert_eq!(m.atribut[0].depan, WarnaVt::Indeks(2));
        assert_eq!(m.atribut[1].depan, WarnaVt::Indeks(2));
        jalankan(&mut m, b"\x1b[H\x1b[K", 1);
        assert_eq!(&m.sel[..], &[' ', ' ', 'Z', ' ']);
    }
    #[test]
    fn skalar_alternatif_terisolasi() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "éñ".as_bytes(), 1);
        jalankan(&mut m, "\x1b[?1049hÖ".as_bytes(), 1);
        assert_eq!(m.sel[0], 'Ö');
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(&m.sel[..3], &['é', 'ñ', ' ']);
        assert_eq!(m.kursor, (0, 2));
    }
    #[test]
    fn skalar_independen_chunk() {
        let data = "éñÀ\x1b[31mÖÿ\r\nA\u{0301}日\x1b[?1049hÇ\x1b[?1049lZ".as_bytes();
        let mut acuan = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        for chunk in 1..=data.len() {
            let mut m = MesinVt::baru(4, 3).unwrap();
            jalankan(&mut m, data, chunk);
            assert_eq!(m, acuan);
        }
    }
    fn periksa_pasangan(m: &MesinVt) {
        assert_eq!(m.sel.len(), m.bentuk.len());
        assert_eq!(m.sel.len(), m.atribut.len());
        assert_eq!(m.sel.len(), m.tanda.len());
        assert_eq!(m.sel.len(), m.tertulis.len());
        for (i, bentuk) in m.bentuk.iter().enumerate() {
            let tanda = &m.tanda[i];
            let jumlah = tanda.iter().take_while(|&&c| c != '\0').count();
            for (posisi, &c) in tanda[..jumlah].iter().enumerate() {
                assert!(
                    tanda_gabung(c)
                        || (dasar_zwj(m.sel[i])
                            && *bentuk == BentukSel::AwalLebar
                            && tanda[0] == '\u{200d}'
                            && tanda[1] == '\u{1f4bb}'
                            && posisi < 2)
                        || (posisi == 0
                            && ((modifier_emoji(c) && dasar_modifier_emoji(m.sel[i]))
                                || (indikator_regional(c) && indikator_regional(m.sel[i]))
                                || (c == '\u{fe0f}' && dasar_vs16(m.sel[i])))
                            && *bentuk == BentukSel::AwalLebar)
                );
            }
            assert!(tanda[jumlah..].iter().all(|&c| c == '\0'));
            match bentuk {
                BentukSel::Tunggal => assert_eq!(lebar_skalar(m.sel[i]), Some(1)),
                BentukSel::AwalLebar => {
                    assert!(i % m.kolom + 1 < m.kolom);
                    assert_eq!(lebar_skalar(m.sel[i]), Some(2));
                    assert_eq!(m.bentuk[i + 1], BentukSel::Lanjutan);
                    assert_eq!(m.atribut[i], m.atribut[i + 1]);
                    assert!(m.tertulis[i] && m.tertulis[i + 1]);
                }
                BentukSel::Lanjutan => {
                    assert_ne!(i % m.kolom, 0);
                    assert_eq!(m.bentuk[i - 1], BentukSel::AwalLebar);
                    assert_eq!(m.sel[i], ' ');
                    assert_eq!(m.tanda[i], ['\0'; MAKS_TANDA]);
                }
            }
        }
    }
    #[test]
    fn lebar_repertoar_terbatas() {
        assert_eq!(lebar_skalar('A'), Some(1));
        assert_eq!(lebar_skalar('é'), Some(1));
        assert_eq!(lebar_skalar('日'), Some(2));
        assert_eq!(lebar_skalar('Ａ'), Some(2));
        assert_eq!(lebar_skalar('😀'), Some(2));
        assert_eq!(lebar_skalar('\u{0301}'), None);
        assert_eq!(lebar_skalar('\u{200d}'), None);
        assert_eq!(lebar_skalar('\u{d55c}'), Some(2));
    }
    #[test]
    fn lebar_dua_kolom_dan_rendisi() {
        let mut m = MesinVt::baru(7, 2).unwrap();
        jalankan(&mut m, "A\x1b[31m日Ａ😀".as_bytes(), 1);
        assert_eq!(&m.sel[..7], &['A', '日', ' ', 'Ａ', ' ', '😀', ' ']);
        assert_eq!(m.kursor, (0, 6));
        assert!(m.bungkus);
        assert_eq!(m.atribut[6].depan, WarnaVt::Indeks(1));
        periksa_pasangan(&m);
        jalankan(&mut m, b"Z", 1);
        assert_eq!(m.sel[7], 'Z');
        assert_eq!(m.kursor, (1, 1));
        periksa_pasangan(&m);
    }
    #[test]
    fn lebar_tepi_dan_tanpa_wrap() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "AB日".as_bytes(), 1);
        assert_eq!(&m.sel[..], &['A', 'B', ' ', '日', ' ', ' ']);
        assert_eq!(m.kursor, (1, 2));
        periksa_pasangan(&m);
        jalankan(&mut m, "\x1b[?7l😀".as_bytes(), 1);
        assert_eq!(m.kursor, (1, 2));
        assert_eq!(m.tidak_didukung, 1);
        periksa_pasangan(&m);
        let mut kecil = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut kecil, "A日".as_bytes(), 1);
        assert_eq!(&kecil.sel[..], &['A']);
        assert!(kecil.bungkus);
        assert_eq!(kecil.tidak_didukung, 1);
        periksa_pasangan(&kecil);
    }
    #[test]
    fn lebar_timpa_kedua_bagian() {
        let mut m = MesinVt::baru(5, 1).unwrap();
        jalankan(&mut m, "日本Z\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..], &[' ', 'X', '本', ' ', 'Z']);
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[1;3HY", 1);
        assert_eq!(&m.sel[..], &[' ', 'X', 'Y', ' ', 'Z']);
        periksa_pasangan(&m);
        jalankan(&mut m, "\x1b[H日本\x1b[1;2H語".as_bytes(), 1);
        assert_eq!(&m.sel[..], &[' ', '語', ' ', ' ', 'Z']);
        periksa_pasangan(&m);
    }
    #[test]
    fn lebar_erase_memutus_pasangan() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "A日本\x1b[1;3H\x1b[0K".as_bytes(), 1);
        assert_eq!(&m.sel[..5], &['A', ' ', ' ', ' ', ' ']);
        periksa_pasangan(&m);
        jalankan(&mut m, "\x1b[2;1H日本Z\x1b[2;3H\x1b[1J".as_bytes(), 1);
        assert_eq!(&m.sel[5..], &[' ', ' ', ' ', ' ', 'Z']);
        periksa_pasangan(&m);
    }
    #[test]
    fn lebar_scroll_dan_margin() {
        let mut m = MesinVt::baru(4, 4).unwrap();
        jalankan(&mut m, "日\r\n本\r\n語\r\nＡ\x1b[2;3r\x1b[3;1H\n".as_bytes(), 1);
        assert_eq!(m.sel[0], '日');
        assert_eq!(m.sel[4], '語');
        assert_eq!(m.sel[8], ' ');
        assert_eq!(m.sel[12], 'Ａ');
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[2;1H\x1bM", 1);
        assert_eq!(m.sel[4], ' ');
        assert_eq!(m.sel[8], '語');
        periksa_pasangan(&m);
    }
    #[test]
    fn lebar_alternatif_dan_bungkus() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "日本\x1b[?1049hＡ".as_bytes(), 1);
        periksa_pasangan(&m);
        assert_eq!(m.sel[0], 'Ａ');
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(&m.sel[..4], &['日', ' ', '本', ' ']);
        assert!(m.bungkus);
        periksa_pasangan(&m);
        jalankan(&mut m, b"Z", 1);
        assert_eq!(m.sel[4], 'Z');
        periksa_pasangan(&m);
    }
    #[test]
    fn lebar_independen_chunk() {
        let data = "é日本😀\x1b[2;2HＡ\x1b[K\x1b[?1049h語\r\n日\x1b[?1049lZ".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        periksa_pasangan(&acuan);
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(5, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn tanda_narrow_tanpa_geser_kursor() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "e\u{0301}\u{0308}Z".as_bytes(), 1);
        assert_eq!(&m.sel[..4], &['e', 'Z', ' ', ' ']);
        assert_eq!(m.tanda[0], ['\u{0301}', '\u{0308}', '\0', '\0']);
        assert_eq!(m.kursor, (0, 2));
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_wide_dan_delayed_wrap() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "A日\u{0301}".as_bytes(), 1);
        assert_eq!(m.tanda[1], ['\u{0301}', '\0', '\0', '\0']);
        assert_eq!(m.tanda[2], ['\0'; MAKS_TANDA]);
        assert_eq!(m.kursor, (0, 2));
        assert!(m.bungkus);
        jalankan(&mut m, b"Z", 1);
        assert_eq!(m.sel[3], 'Z');
        assert_eq!(m.kursor, (1, 1));
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_batas_dan_orphan() {
        let mut m = MesinVt::baru(2, 1).unwrap();
        jalankan(&mut m, "\u{0301}A\u{0300}\u{0301}\u{0302}\u{0303}\u{0304}".as_bytes(), 1);
        assert_eq!(m.tanda[0], ['\u{0300}', '\u{0301}', '\u{0302}', '\u{0303}']);
        assert_eq!(m.tidak_didukung, 2);
        assert_eq!(m.kursor, (0, 1));
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_batas_kontrol_dan_karakter_invalid() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\x1b[31m\u{0301}B\u{0378}\u{0302}C\r\u{0303}".as_bytes(), 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        assert_eq!(&m.sel[..4], &['A', 'B', 'C', ' ']);
        assert_eq!(m.tidak_didukung, 4);
        assert_eq!(m.kursor, (0, 0));
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_hapus_dan_timpa_wide() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "日\u{0301}A\u{0302}\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..3], &[' ', 'X', 'A']);
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[2][0], '\u{0302}');
        jalankan(&mut m, b"\x1b[1;3H\x1b[K", 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_scroll_dua_arah() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "A\u{0301}\r\n日\u{0302}\r\nZ".as_bytes(), 1);
        assert_eq!(m.sel[0], '日');
        assert_eq!(m.tanda[0][0], '\u{0302}');
        assert_eq!(m.tanda[3], ['\0'; MAKS_TANDA]);
        jalankan(&mut m, b"\x1b[H\x1bM", 1);
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[3][0], '\u{0302}');
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_alternatif_terisolasi() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\u{0301}\x1b[?1049h日\u{0302}".as_bytes(), 1);
        assert_eq!(m.tanda[0][0], '\u{0302}');
        jalankan(&mut m, "\x1b[?1049l\u{0303}".as_bytes(), 1);
        assert_eq!(m.tanda[0], ['\u{0301}', '\0', '\0', '\0']);
        assert_eq!(m.tidak_didukung, 1);
        jalankan(&mut m, b"\x1b[?1049h", 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn tanda_independen_chunk() {
        let data = "e\u{0301}日\u{0308}\x1b[?1049hA\u{0302}\x1b[?1049lZ\u{0303}".as_bytes();
        let mut acuan = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut acuan, data, data.len());
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(4, 2).unwrap();
            jalankan(&mut m, data, ukuran);
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn modifier_emoji_repertoar() {
        for dasar in ['\u{1f44b}', '\u{1f44d}'] {
            for modifier in '\u{1f3fb}'..='\u{1f3ff}' {
                let mut m = MesinVt::baru(4, 2).unwrap();
                m.terapkan(AksiSemantik::Karakter(dasar));
                m.terapkan(AksiSemantik::Karakter(modifier));
                assert_eq!(&m.sel[..2], &[dasar, ' ']);
                assert_eq!(m.tanda[0], [modifier, '\0', '\0', '\0']);
                assert_eq!(m.kursor, (0, 2));
                assert_eq!(m.tidak_didukung, 0);
                periksa_pasangan(&m);
            }
        }
    }
    #[test]
    fn modifier_emoji_invalid_dan_duplikat() {
        let mut m = MesinVt::baru(10, 2).unwrap();
        jalankan(&mut m, "\u{1f3fb}A\u{1f3fc}日\u{1f3fd}👍🏽🏿👋\u{0301}🏾".as_bytes(), 1);
        assert_eq!(m.tidak_didukung, 5);
        assert_eq!(m.tanda[3], ['\u{1f3fd}', '\0', '\0', '\0']);
        assert_eq!(m.tanda[5], ['\u{0301}', '\0', '\0', '\0']);
        assert_eq!(m.kursor, (0, 7));
        periksa_pasangan(&m);
    }
    #[test]
    fn modifier_emoji_delayed_wrap() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "A👍🏽".as_bytes(), 1);
        assert_eq!(m.kursor, (0, 2));
        assert!(m.bungkus);
        assert_eq!(m.tanda[1][0], '\u{1f3fd}');
        assert_eq!(m.tanda[2], ['\0'; MAKS_TANDA]);
        jalankan(&mut m, b"B", 1);
        assert_eq!(m.sel[3], 'B');
        assert_eq!(m.kursor, (1, 1));
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn modifier_emoji_batas_kontrol() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, "👍\x1b[31m🏽👋\u{0378}🏾".as_bytes(), 1);
        assert_eq!(m.tidak_didukung, 3);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        assert_eq!(m.kursor, (0, 4));
        periksa_pasangan(&m);
    }
    #[test]
    fn modifier_emoji_erase_dan_timpa() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "👍🏽👋🏿Z\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..5], &[' ', 'X', '👋', ' ', 'Z']);
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[2][0], '\u{1f3ff}');
        jalankan(&mut m, b"\x1b[1;4H\x1b[K", 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn modifier_emoji_scroll_dan_alternatif() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\r\n👍🏽\r\nZ".as_bytes(), 1);
        assert_eq!(m.sel[0], '👍');
        assert_eq!(m.tanda[0][0], '\u{1f3fd}');
        jalankan(&mut m, "\x1b[?1049h👋🏿".as_bytes(), 1);
        assert_eq!(m.tanda[0][0], '\u{1f3ff}');
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.sel[0], '👍');
        assert_eq!(m.tanda[0][0], '\u{1f3fd}');
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn modifier_emoji_independen_chunk() {
        let data = "A👍🏽👋🏿\x1b[?1049h👋🏻\x1b[?1049lZ\u{0301}".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        assert_eq!(acuan.tidak_didukung, 0);
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(5, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn regional_repertoar_dan_pasangan() {
        for awal in '\u{1f1e6}'..='\u{1f1ff}' {
            for akhir in '\u{1f1e6}'..='\u{1f1ff}' {
                let mut m = MesinVt::baru(4, 1).unwrap();
                m.terapkan(AksiSemantik::Karakter(awal));
                m.terapkan(AksiSemantik::Karakter(akhir));
                assert_eq!(&m.sel[..2], &[awal, ' ']);
                assert_eq!(m.tanda[0], [akhir, '\0', '\0', '\0']);
                assert_eq!(m.kursor, (0, 2));
                assert_eq!(m.tidak_didukung, 0);
                periksa_pasangan(&m);
            }
        }
    }
    #[test]
    fn regional_ganjil_dan_delayed_wrap() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "A🇮🇩🇯".as_bytes(), 1);
        assert_eq!(m.sel[1], '🇮');
        assert_eq!(m.tanda[1][0], '🇩');
        assert_eq!(m.sel[3], '🇯');
        assert_eq!(m.tanda[3], ['\0'; MAKS_TANDA]);
        assert_eq!(m.kursor, (1, 2));
        jalankan(&mut m, "🇵".as_bytes(), 1);
        assert_eq!(m.tanda[3][0], '🇵');
        assert_eq!(m.kursor, (1, 2));
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn regional_batas_kontrol_dan_tanda() {
        let mut m = MesinVt::baru(8, 2).unwrap();
        jalankan(&mut m, "🇮\x1b[31m🇩\u{0301}🇯🇵".as_bytes(), 1);
        assert_eq!(m.sel[0], '🇮');
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.sel[2], '🇩');
        assert_eq!(m.tanda[2][0], '\u{0301}');
        assert_eq!(m.sel[4], '🇯');
        assert_eq!(m.tanda[4][0], '🇵');
        assert_eq!(m.kursor, (0, 6));
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn regional_erase_dan_timpa() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "🇮🇩🇯🇵Z\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..5], &[' ', 'X', '🇯', ' ', 'Z']);
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[2][0], '🇵');
        jalankan(&mut m, b"\x1b[1;4H\x1b[K", 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn regional_scroll_dan_alternatif() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\r\n🇮🇩\r\nZ".as_bytes(), 1);
        assert_eq!(m.sel[0], '🇮');
        assert_eq!(m.tanda[0][0], '🇩');
        jalankan(&mut m, "\x1b[?1049h🇯🇵".as_bytes(), 1);
        assert_eq!(m.tanda[0][0], '🇵');
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.sel[0], '🇮');
        assert_eq!(m.tanda[0][0], '🇩');
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn regional_independen_chunk() {
        let data = "A🇮🇩🇯🇵👍🏽\x1b[?1049h🇺🇸\x1b[?1049lZ\u{0301}".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        assert_eq!(acuan.tidak_didukung, 0);
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(5, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn regional_tepi_tanpa_wrap() {
        let mut m = MesinVt::baru(2, 1).unwrap();
        jalankan(&mut m, "\x1b[?7l🇮🇩🇯".as_bytes(), 1);
        assert_eq!(m.sel[0], '🇮');
        assert_eq!(m.tanda[0][0], '🇩');
        assert_eq!(m.tidak_didukung, 1);
        assert!(!m.bungkus);
        periksa_pasangan(&m);
        let mut sempit = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut sempit, "🇮🇩".as_bytes(), 1);
        assert_eq!(sempit.tidak_didukung, 2);
        assert_eq!(sempit.sel[0], ' ');
        periksa_pasangan(&sempit);
    }
    #[test]
    fn vs16_repertoar_dan_rendisi() {
        for dasar in ['\u{2600}', '\u{2764}'] {
            let mut m = MesinVt::baru(4, 2).unwrap();
            jalankan(&mut m, b"\x1b[31m", 1);
            m.terapkan(AksiSemantik::Karakter(dasar));
            let kursor = m.kursor;
            let rendisi = m.atribut[0];
            m.terapkan(AksiSemantik::Karakter('\u{fe0f}'));
            assert_eq!(&m.sel[..2], &[dasar, ' ']);
            assert_eq!(m.tanda[0], ['\u{fe0f}', '\0', '\0', '\0']);
            assert_eq!(m.kursor, kursor);
            assert_eq!(m.atribut[0], rendisi);
            assert_eq!(m.tidak_didukung, 0);
            periksa_pasangan(&m);
        }
    }
    #[test]
    fn vs16_invalid_dan_duplikat() {
        let mut m = MesinVt::baru(12, 1).unwrap();
        jalankan(&mut m, "\u{fe0f}A\u{fe0f}❤\u{fe0f}\u{fe0f}☀\u{fe0e}❤\u{0301}\u{fe0f}".as_bytes(), 1);
        assert_eq!(m.tidak_didukung, 5);
        assert_eq!(m.tanda[1][0], '\u{fe0f}');
        assert_eq!(m.tanda[3], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[5][0], '\u{0301}');
        periksa_pasangan(&m);
    }
    #[test]
    fn vs16_tepi_dan_batas_kontrol() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "A❤\u{fe0f}".as_bytes(), 1);
        assert!(m.bungkus);
        assert_eq!(m.kursor, (0, 2));
        assert_eq!(m.tanda[1][0], '\u{fe0f}');
        jalankan(&mut m, "☀\x1b[31m\u{fe0f}".as_bytes(), 1);
        assert_eq!(m.sel[3], '☀');
        assert_eq!(m.tanda[3], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tidak_didukung, 1);
        periksa_pasangan(&m);
        let mut sempit = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut sempit, "❤\u{fe0f}".as_bytes(), 1);
        assert_eq!(sempit.tidak_didukung, 2);
        periksa_pasangan(&sempit);
    }
    #[test]
    fn vs16_hapus_dan_timpa() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "❤️☀️Z\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..5], &[' ', 'X', '☀', ' ', 'Z']);
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[2][0], '\u{fe0f}');
        jalankan(&mut m, b"\x1b[1;4H\x1b[K", 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn vs16_scroll_dan_alternatif() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\r\n❤️\r\nZ".as_bytes(), 1);
        assert_eq!(m.sel[0], '❤');
        assert_eq!(m.tanda[0][0], '\u{fe0f}');
        jalankan(&mut m, "\x1b[?1049h☀️".as_bytes(), 1);
        assert_eq!(m.sel[0], '☀');
        assert_eq!(m.tanda[0][0], '\u{fe0f}');
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.sel[0], '❤');
        assert_eq!(m.tanda[0][0], '\u{fe0f}');
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn vs16_independen_chunk() {
        let data = "A❤️☀️🇮🇩👍🏽\x1b[?1049h☀️\x1b[?1049lZ\u{0301}".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        assert_eq!(acuan.tidak_didukung, 0);
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(5, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn zwj_repertoar_dan_rendisi() {
        for dasar in ['👩', '👨'] {
            let mut m = MesinVt::baru(6, 1).unwrap();
            jalankan(&mut m, b"\x1b[31m", 1);
            m.terapkan(AksiSemantik::Karakter(dasar));
            let kursor = m.kursor;
            let atribut = m.atribut[0];
            m.terapkan(AksiSemantik::Karakter('\u{200d}'));
            assert!(m.zwj_tertunda);
            assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
            m.terapkan(AksiSemantik::Karakter('💻'));
            assert!(!m.zwj_tertunda);
            assert_eq!(m.tanda[0], ['\u{200d}', '💻', '\0', '\0']);
            assert_eq!(m.kursor, kursor);
            assert_eq!(m.atribut[0], atribut);
            assert_eq!(m.tidak_didukung, 0);
            periksa_pasangan(&m);
        }
    }
    #[test]
    fn zwj_invalid_dan_duplikat() {
        let mut m = MesinVt::baru(12, 1).unwrap();
        jalankan(&mut m, "\u{200d}A\u{200d}👩\u{200d}B👨\u{200d}\u{200d}💻".as_bytes(), 1);
        assert_eq!(m.tidak_didukung, 5);
        assert_eq!(&m.sel[..8], &['A', '👩', ' ', 'B', '👨', ' ', '💻', ' ']);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn zwj_eof_dan_batas_kontrol() {
        let mut m = MesinVt::baru(8, 1).unwrap();
        jalankan(&mut m, "👩\u{200d}".as_bytes(), 1);
        assert!(!m.zwj_tertunda);
        assert_eq!(m.tidak_didukung, 1);
        m.selesaikan_zwj();
        assert_eq!(m.tidak_didukung, 1);
        jalankan(&mut m, "💻👨\u{200d}\x1b[31m💻".as_bytes(), 1);
        assert_eq!(m.tidak_didukung, 2);
        assert_eq!(&m.sel, &['👩', ' ', '💻', ' ', '👨', ' ', '💻', ' ']);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn zwj_tepi_dan_delayed_wrap() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "A👩‍💻".as_bytes(), 1);
        assert!(m.bungkus);
        assert_eq!(m.kursor, (0, 2));
        assert_eq!(m.tanda[1][1], '💻');
        jalankan(&mut m, b"Z", 1);
        assert_eq!(m.sel[3], 'Z');
        periksa_pasangan(&m);
        let mut sempit = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut sempit, "👩‍💻".as_bytes(), 1);
        assert_eq!(sempit.tidak_didukung, 3);
        periksa_pasangan(&sempit);
    }
    #[test]
    fn zwj_hapus_dan_timpa() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "👩‍💻👨‍💻Z\x1b[1;2HX".as_bytes(), 1);
        assert_eq!(&m.sel[..5], &[' ', 'X', '👨', ' ', 'Z']);
        assert_eq!(m.tanda[0], ['\0'; MAKS_TANDA]);
        assert_eq!(m.tanda[2][1], '💻');
        jalankan(&mut m, b"\x1b[1;4H\x1b[K", 1);
        assert!(m.tanda.iter().all(|t| *t == ['\0'; MAKS_TANDA]));
        periksa_pasangan(&m);
    }
    #[test]
    fn zwj_scroll_dan_alternatif() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A\r\n👩‍💻\r\nZ".as_bytes(), 1);
        assert_eq!(m.sel[0], '👩');
        assert_eq!(m.tanda[0][1], '💻');
        jalankan(&mut m, "\x1b[?1049h👨‍💻".as_bytes(), 1);
        assert_eq!(m.sel[0], '👨');
        assert_eq!(m.tanda[0][1], '💻');
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.sel[0], '👩');
        assert_eq!(m.tanda[0][1], '💻');
        assert_eq!(m.tidak_didukung, 0);
        periksa_pasangan(&m);
    }
    #[test]
    fn zwj_independen_chunk() {
        let data = "A👩‍💻❤️🇮🇩👨‍💻\x1b[?1049h👩‍💻\x1b[?1049lZ\u{0301}".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        assert_eq!(acuan.tidak_didukung, 0);
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(5, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn logis_delayed_wrap_dan_hard_break() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, b"ABC", 1);
        assert_eq!(m.sambung, [false, false, false]);
        jalankan(&mut m, b"D\r\nE", 1);
        assert_eq!(m.sambung, [true, false, false]);
        assert_eq!(m.rentang_logis(), vec![0..2, 2..3]);
    }
    #[test]
    fn logis_wide_dan_grapheme() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, "AB👩‍💻".as_bytes(), 1);
        assert_eq!(m.sambung, [true, false, false]);
        assert_eq!(&m.sel[..6], &['A', 'B', ' ', '👩', ' ', ' ']);
        assert_eq!(m.tanda[3][1], '💻');
        periksa_pasangan(&m);
    }
    #[test]
    fn logis_scroll_penuh_dan_satu_baris() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, b"ABCDEFGHIJ", 1);
        assert_eq!(m.sambung, [true, true, false]);
        assert_eq!(m.rentang_logis().len(), 1);
        assert_eq!(m.rentang_logis()[0], 0..3);
        jalankan(&mut m, b"\r\n", 1);
        assert_eq!(m.sambung, [true, false, false]);
        let mut kecil = MesinVt::baru(1, 1).unwrap();
        jalankan(&mut kecil, b"ABC", 1);
        assert_eq!(kecil.sambung, [false]);
        assert_eq!(kecil.rentang_logis().len(), 1);
        assert_eq!(kecil.rentang_logis()[0], 0..1);
    }
    #[test]
    fn logis_margin_dan_reverse_scroll() {
        let mut m = MesinVt::baru(2, 4).unwrap();
        jalankan(&mut m, b"ABCDEFG", 1);
        assert_eq!(m.sambung, [true, true, true, false]);
        jalankan(&mut m, b"\x1b[2;3r\x1b[3;1HXYQ", 1);
        assert_eq!(m.sambung, [false, true, false, false]);
        jalankan(&mut m, b"\x1b[2;1H\x1bM", 1);
        assert_eq!(m.sambung, [false, false, false, false]);
    }
    #[test]
    fn logis_erase_dan_timpa() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, b"ABCDEFG\x1b[1;2HX\x1b[K", 1);
        assert_eq!(m.sambung, [true, true, false]);
        jalankan(&mut m, b"\x1b[2;1H\x1b[2K", 1);
        assert_eq!(m.sambung, [true, false, false]);
        jalankan(&mut m, b"\x1b[2J", 1);
        assert_eq!(m.sambung, [false, false, false]);
    }
    #[test]
    fn logis_alternatif_terisolasi() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, b"ABCD\x1b[?1049h", 1);
        assert_eq!(m.sambung, [false, false, false]);
        jalankan(&mut m, b"ABCDEFGHI\x1b[?1049l", 1);
        assert_eq!(m.sambung, [true, false, false]);
        assert_eq!(&m.sel[..4], &['A', 'B', 'C', 'D']);
    }
    #[test]
    fn logis_tanpa_wrap_dan_batas_layar() {
        let mut m = MesinVt::baru(2, 3).unwrap();
        jalankan(&mut m, b"\x1b[?7lABC", 1);
        assert_eq!(m.sambung, [false, false, false]);
        jalankan(&mut m, b"\x1b[?7h\x1b[1;2r\x1b[3;1HXYZ", 1);
        assert_eq!(m.sambung, [false, false, false]);
        assert_eq!(&m.sel[4..], &['Z', 'Y']);
    }
    #[test]
    fn logis_independen_chunk() {
        let data = "AB👩‍💻CDEF\r\nG\x1b[?1049hABCDEFGHI\x1b[?1049lZ".as_bytes();
        let mut acuan = MesinVt::baru(3, 4).unwrap();
        jalankan(&mut acuan, data, data.len());
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(3, 4).unwrap();
            jalankan(&mut m, data, ukuran);
            assert_eq!(m.rentang_logis(), acuan.rentang_logis());
            periksa_pasangan(&m);
            assert_eq!(m, acuan);
        }
    }
    #[test]
    fn isi_logis_spasi_eksplisit_dan_padding() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, b"A  ", 1);
        let isi = m.isi_logis();
        assert_eq!(isi.len(), 2);
        let s = &isi[0].segmen[0];
        assert_eq!(s.baris, 0);
        assert_eq!(s.sel.len(), 5);
        assert_eq!(s.panjang_efektif, 3);
        assert!(s.sel[1].tertulis && s.sel[2].tertulis);
        assert!(!s.sel[3].tertulis);
        assert_eq!(isi[1].segmen[0].panjang_efektif, 0);
    }
    #[test]
    fn isi_logis_padding_wrap_lebar() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, "AB👩‍💻".as_bytes(), 1);
        let isi = m.isi_logis();
        assert_eq!(isi[0].segmen.len(), 2);
        let a = &isi[0].segmen[0];
        let b = &isi[0].segmen[1];
        assert_eq!(a.panjang_efektif, 2);
        assert!(!a.sel[2].tertulis);
        assert_eq!(b.panjang_efektif, 2);
        assert_eq!(b.sel[0].karakter, '👩');
        assert_eq!(b.sel[0].tanda[..2], ['\u{200d}', '💻']);
        assert_eq!(b.sel[1].bentuk, BentukSel::Lanjutan);
        assert!(b.sel[1].tertulis);
        periksa_pasangan(&m);
    }
    #[test]
    fn isi_logis_erase_dan_rendisi() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, b"ABCD\x1b[1;3H\x1b[K", 1);
        assert_eq!(m.isi_logis()[0].segmen[0].panjang_efektif, 2);
        jalankan(&mut m, b"\x1b[44m\x1b[K", 1);
        let isi = m.isi_logis();
        let s = &isi[0].segmen[0];
        assert_eq!(s.panjang_efektif, 5);
        assert!(!s.sel[4].tertulis);
        assert_eq!(s.sel[4].atribut.belakang, WarnaVt::Indeks(4));
    }
    #[test]
    fn isi_logis_timpa_pasangan_dan_celah() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "日\x1b[1;2HX\x1b[1;5HY".as_bytes(), 1);
        let isi = m.isi_logis();
        let s = &isi[0].segmen[0];
        assert_eq!(s.panjang_efektif, 5);
        assert_eq!(s.sel[0].bentuk, BentukSel::Tunggal);
        assert!(!s.sel[0].tertulis && !s.sel[2].tertulis);
        assert_eq!(s.sel[1].karakter, 'X');
        assert_eq!(s.sel[4].karakter, 'Y');
        periksa_pasangan(&m);
    }
    #[test]
    fn isi_logis_scroll_dua_arah() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, b"A\r\nB \r\nC", 1);
        assert_eq!(m.isi_logis()[0].segmen[0].panjang_efektif, 2);
        assert_eq!(m.isi_logis()[1].segmen[0].panjang_efektif, 1);
        jalankan(&mut m, b"\x1b[1;1H\x1bM", 1);
        assert_eq!(m.isi_logis()[0].segmen[0].panjang_efektif, 0);
        assert_eq!(m.isi_logis()[1].segmen[0].panjang_efektif, 2);
    }
    #[test]
    fn isi_logis_alternatif_dan_snapshot() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"A ", 1);
        let utama = m.isi_logis();
        jalankan(&mut m, b"\x1b[?1049hB", 1);
        assert_eq!(m.isi_logis()[0].segmen[0].panjang_efektif, 1);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.isi_logis(), utama);
        jalankan(&mut m, b"C", 1);
        assert_eq!(utama[0].segmen[0].panjang_efektif, 2);
        assert_eq!(m.isi_logis()[0].segmen[0].panjang_efektif, 3);
    }
    #[test]
    fn isi_logis_independen_chunk() {
        let data = "A 👩‍💻é\r\n\x1b[44m\x1b[K🇮🇩\x1b[?1049hX\x1b[?1049lZ".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        let isi = acuan.isi_logis();
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(5, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            assert_eq!(m.isi_logis(), isi);
            assert_eq!(m, acuan);
            periksa_pasangan(&m);
        }
    }
    #[test]
    fn isi_logis_rekonstruksi_grid() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "A 日e\u{0301}\x1b[31m🇮🇩".as_bytes(), 1);
        let isi = m.isi_logis();
        let mut i = 0;
        for logis in &isi {
            for segmen in &logis.segmen {
                assert_eq!(segmen.baris, i / m.kolom);
                assert_eq!(segmen.sel.len(), m.kolom);
                for s in &segmen.sel {
                    assert_eq!(s.karakter, m.sel[i]);
                    assert_eq!(s.bentuk, m.bentuk[i]);
                    assert_eq!(s.tanda, m.tanda[i]);
                    assert_eq!(s.atribut, m.atribut[i]);
                    assert_eq!(s.tertulis, m.tertulis[i]);
                    i += 1;
                }
            }
        }
        assert_eq!(i, m.kolom * m.baris);
    }
    #[test]
    fn reflow_narrow_dan_widen() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"ABCDEFG", 1);
        let kecil = m.proyeksi_reflow(3).unwrap();
        assert_eq!(kecil.iter().map(|b| b.sel.len()).collect::<Vec<_>>(), [3, 3, 1, 0]);
        assert_eq!(kecil.iter().map(|b| b.sambung).collect::<Vec<_>>(), [true, true, false, false]);
        let besar = m.proyeksi_reflow(8).unwrap();
        assert_eq!(besar[0].sel.iter().map(|s| s.karakter).collect::<String>(), "ABCDEFG");
        assert!(!besar[0].sambung);
        assert_eq!(besar.len(), 2);
    }
    #[test]
    fn reflow_pasangan_lebar_dan_padding() {
        let mut m = MesinVt::baru(3, 3).unwrap();
        jalankan(&mut m, "AB👩‍💻C".as_bytes(), 1);
        let hasil = m.proyeksi_reflow(3).unwrap();
        assert_eq!(hasil[0].sel.len(), 2);
        assert!(hasil[0].sambung);
        assert_eq!(hasil[1].sel.len(), 3);
        assert_eq!(hasil[1].sel[0].bentuk, BentukSel::AwalLebar);
        assert_eq!(hasil[1].sel[0].tanda[..2], ['\u{200d}', '💻']);
        assert_eq!(hasil[1].sel[1].bentuk, BentukSel::Lanjutan);
        let luas = m.proyeksi_reflow(5).unwrap();
        assert_eq!(luas[0].sel.len(), 5);
        assert_eq!(luas[0].sel[2..4], hasil[1].sel[..2]);
    }
    #[test]
    fn reflow_spasi_dan_celah() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, b"A \x1b[1;5HZ ", 1);
        let hasil = m.proyeksi_reflow(3).unwrap();
        assert_eq!(hasil[0].sel.iter().map(|s| s.karakter).collect::<String>(), "A  ");
        assert!(hasil[0].sel[1].tertulis);
        assert!(!hasil[0].sel[2].tertulis);
        assert!(!hasil[1].sel[0].tertulis);
        assert!(hasil[1].sel[2].tertulis);
    }
    #[test]
    fn reflow_rendisi_dan_tanda() {
        let mut m = MesinVt::baru(5, 2).unwrap();
        jalankan(&mut m, "\x1b[31me\u{0301}\x1b[44m\x1b[K".as_bytes(), 1);
        let hasil = m.proyeksi_reflow(2).unwrap();
        assert_eq!(hasil[0].sel[0].tanda[0], '\u{0301}');
        assert_eq!(hasil[0].sel[0].atribut.depan, WarnaVt::Indeks(1));
        assert_eq!(hasil[2].sel[0].atribut.belakang, WarnaVt::Indeks(4));
        assert!(!hasil[2].sel[0].tertulis);
    }
    #[test]
    fn reflow_hard_break_dan_baris_kosong() {
        let mut m = MesinVt::baru(4, 4).unwrap();
        jalankan(&mut m, b"AB\r\n\r\nCD", 1);
        let hasil = m.proyeksi_reflow(8).unwrap();
        assert_eq!(hasil.iter().map(|b| b.sel.len()).collect::<Vec<_>>(), [2, 0, 2, 0]);
        assert!(hasil.iter().all(|b| !b.sambung));
    }
    #[test]
    fn reflow_batas_dan_tidak_mutasi() {
        let mut m = MesinVt::baru(3, 2).unwrap();
        jalankan(&mut m, "日".as_bytes(), 1);
        let isi = m.isi_logis();
        let kursor = m.kursor;
        assert!(m.proyeksi_reflow(0).is_none());
        assert!(m.proyeksi_reflow(513).is_none());
        assert!(m.proyeksi_reflow(1).is_none());
        assert!(m.proyeksi_reflow(512).is_some());
        assert_eq!(m.isi_logis(), isi);
        assert_eq!(m.kursor, kursor);
    }
    #[test]
    fn reflow_alternatif_terisolasi() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"ABCDE", 1);
        let utama = m.proyeksi_reflow(2).unwrap();
        jalankan(&mut m, b"\x1b[?1049hZ", 1);
        assert_eq!(m.proyeksi_reflow(2).unwrap()[0].sel[0].karakter, 'Z');
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.proyeksi_reflow(2).unwrap(), utama);
    }
    #[test]
    fn reflow_konservasi_dan_chunk() {
        let data = "A 👩‍💻é\r\n\x1b[44m\x1b[K🇮🇩".as_bytes();
        let mut acuan = MesinVt::baru(5, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        let isi: Vec<_> = acuan
            .isi_logis()
            .into_iter()
            .flat_map(|b| b.segmen)
            .flat_map(|s| s.sel.into_iter().take(s.panjang_efektif))
            .collect();
        for kolom in 2..=8 {
            let hasil = acuan.proyeksi_reflow(kolom).unwrap();
            let pulih: Vec<_> = hasil.iter().flat_map(|b| b.sel.iter().copied()).collect();
            assert_eq!(pulih, isi);
            assert!(hasil.iter().all(|b| b.sel.len() <= kolom));
            for ukuran in 1..=data.len() {
                let mut m = MesinVt::baru(5, 3).unwrap();
                jalankan(&mut m, data, ukuran);
                assert_eq!(m.proyeksi_reflow(kolom).unwrap(), hasil);
            }
        }
    }
    #[test]
    fn viewport_kursor_narrow_dan_widen() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"ABCDEFG\x1b[2;2H", 1);
        let kecil = m.rencana_viewport(3, 4).unwrap();
        assert_eq!(kecil.kursor, (1, 2));
        assert_eq!(kecil.terlihat, 0..4);
        let besar = m.rencana_viewport(8, 4).unwrap();
        assert_eq!(besar.kursor, (0, 5));
        assert_eq!(besar.padding_bawah, 2);
    }
    #[test]
    fn viewport_kursor_pasangan_lebar() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "A日B\x1b[1;3H".as_bytes(), 1);
        let hasil = m.rencana_viewport(2, 4).unwrap();
        assert_eq!(hasil.kursor, (1, 1));
        assert_eq!(hasil.baris[1].sel[1].bentuk, BentukSel::Lanjutan);
        assert!(!hasil.kursor_dibatasi);
    }
    #[test]
    fn viewport_bungkus_tertunda() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"ABCD", 1);
        let sama = m.rencana_viewport(4, 2).unwrap();
        assert_eq!(sama.kursor, (0, 3));
        assert!(sama.bungkus);
        let besar = m.rencana_viewport(6, 2).unwrap();
        assert_eq!(besar.kursor, (0, 4));
        assert!(!besar.bungkus);
    }
    #[test]
    fn viewport_padding_dan_batas_kursor() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, b"AB\x1b[1;6H", 1);
        let hasil = m.rencana_viewport(4, 2).unwrap();
        assert_eq!(hasil.kursor, (0, 2));
        assert!(hasil.kursor_dibatasi);
        let sempit = m.rencana_viewport(2, 2).unwrap();
        assert_eq!(sempit.kursor, (0, 1));
        assert!(sempit.kursor_dibatasi);
    }
    #[test]
    fn viewport_baris_di_luar_tetap_ada() {
        let mut m = MesinVt::baru(4, 4).unwrap();
        jalankan(&mut m, b"A\r\nB\r\nC\r\nD", 1);
        let bawah = m.rencana_viewport(4, 2).unwrap();
        assert_eq!(bawah.terlihat, 2..4);
        assert_eq!(bawah.kursor, (1, 1));
        jalankan(&mut m, b"\x1b[1;1H", 1);
        let atas = m.rencana_viewport(4, 2).unwrap();
        assert_eq!(atas.terlihat, 0..2);
        assert_eq!(atas.kursor, (0, 0));
        assert_eq!(atas.baris, bawah.baris);
    }
    #[test]
    fn viewport_hard_break_dan_baris_kosong() {
        let mut m = MesinVt::baru(4, 4).unwrap();
        jalankan(&mut m, b"AB\r\n\r\nCD\x1b[2;1H", 1);
        let hasil = m.rencana_viewport(1, 6).unwrap();
        assert_eq!(hasil.kursor, (2, 0));
        assert!(hasil.baris[2].sel.is_empty());
        assert_eq!(hasil.terlihat, 0..6);
    }
    #[test]
    fn viewport_dimensi_dan_tidak_mutasi() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "日".as_bytes(), 1);
        let sebelum = m.isi_logis();
        let kursor = m.kursor;
        assert!(m.rencana_viewport(1, 2).is_none());
        assert!(m.rencana_viewport(4, 0).is_none());
        assert!(m.rencana_viewport(4, 513).is_none());
        assert!(m.rencana_viewport(513, 2).is_none());
        assert!(m.rencana_viewport(4, 2).is_some());
        assert_eq!(m.isi_logis(), sebelum);
        assert_eq!(m.kursor, kursor);
    }
    #[test]
    fn viewport_alternatif_dan_chunk() {
        let data = "ABC👩‍💻Z\x1b[?1049h日A".as_bytes();
        let mut acuan = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut acuan, data, data.len());
        let hasil = acuan.rencana_viewport(3, 2).unwrap();
        for ukuran in 1..=data.len() {
            let mut m = MesinVt::baru(4, 3).unwrap();
            jalankan(&mut m, data, ukuran);
            assert_eq!(m.rencana_viewport(3, 2).unwrap(), hasil);
        }
        jalankan(&mut acuan, b"\x1b[?1049l", 1);
        assert_ne!(acuan.rencana_viewport(3, 2).unwrap(), hasil);
    }
    #[test]
    fn rel003b2_redraw_hard_break_memutus_wrap_lama() {
        let mut m = MesinVt::baru(8, 4).unwrap();
        jalankan(&mut m, b"ABCDEFGHIJK", 1);
        assert!(m.sambung[0]);
        jalankan(&mut m, b"\x1b[HABC\x1b[44m\x1b[K\x1b[m", 1);
        assert!(m.sambung[0]);
        assert!(!m.tertulis[7]);
        jalankan(&mut m, b"\r\nOUT\x1b[K", 1);
        assert!(!m.sambung[0]);
        assert_eq!(m.ubah_ukuran_mode(16, 4, true), Some(()));
        assert_eq!(&m.sel[..3], &['A', 'B', 'C']);
        assert_eq!(&m.sel[16..19], &['O', 'U', 'T']);
        assert!(m.sel[3..16].iter().all(|&c| c == ' '));
        periksa_pasangan(&m);
    }
    #[test]
    fn rel003b2_redraw_hard_break_menjaga_wrap_penuh_dan_padding() {
        let mut penuh = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut penuh, b"ABCDX\x1b[H\r\n", 1);
        assert!(penuh.sambung[0]);
        assert!(penuh.tertulis[3]);
        let mut lebar = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut lebar, "ABC日\x1b[H\r\n".as_bytes(), 1);
        assert!(lebar.sambung[0]);
        assert!(lebar.padding_bungkus[0]);
        periksa_pasangan(&lebar);
    }
    #[test]
    fn rel003b2_native_resize_padding_vertikal() {
        let mut m = MesinVt::baru(8, 8).unwrap();
        jalankan(&mut m, b"A\r\nB", 1);
        assert_eq!(m.ubah_ukuran_mode(8, 3, true), Some(()));
        assert_eq!((m.sel[0], m.sel[8]), ('A', 'B'));
        assert_eq!(m.kursor, (1, 1));
        assert!(m.riwayat.is_empty());
    }
    #[test]
    fn rel003b2_native_resize_riwayat_tetap_tersegel() {
        let mut m = MesinVt::baru(8, 3).unwrap();
        jalankan(&mut m, b"A\r\nB\r\nC\r\nD", 1);
        assert_eq!(m.ubah_ukuran_mode(8, 2, true), Some(()));
        assert_eq!(m.riwayat.len(), 2);
        let riwayat = m.riwayat.clone();
        assert_eq!(m.ubah_ukuran_mode(8, 5, true), Some(()));
        assert_eq!(m.riwayat, riwayat);
        assert_eq!((m.sel[0], m.sel[8]), ('C', 'D'));
        jalankan(&mut m, b"\x1b[HC\x1b[K\r\nD\x1b[K", 1);
        assert_eq!(m.riwayat, riwayat);
        assert_eq!((m.sel[0], m.sel[8]), ('C', 'D'));
    }
    #[test]
    fn rel003b2_native_resize_celah_fisik() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC日".as_bytes(), 1);
        jalankan(&mut m, b"\x1b[1;4H\x1b[K\x1b[2;3H", 1);
        assert_eq!(m.ubah_ukuran_mode(8, 4, true), Some(()));
        assert_eq!(&m.sel[..5], &['A', 'B', 'C', ' ', '日']);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel003b2_native_resize_callback_gagal_atomik() {
        let mut m = WaifujahatVT::baru(8, 8).unwrap();
        m.terima(b"A\r\nB");
        let sebelum = m.mesin.clone();
        assert_eq!(m.ubah_ukuran_pty_dengan(8, 3, || Err("PTY gagal")), Err("PTY gagal"));
        assert_eq!(m.mesin, sebelum);
    }
    #[test]
    fn rel003b2_resize_horizontal_menggunakan_padding_bawah() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"\r\nABCDEFG\r\nP>", 1);
        assert!(m.riwayat.is_empty());
        assert_eq!(m.ubah_ukuran(4, 5), Some(()));
        assert!(m.riwayat.is_empty());
        assert_eq!(m.kursor, (3, 2));
        assert_eq!(&m.sel[4..11], &['A', 'B', 'C', 'D', 'E', 'F', 'G']);
        jalankan(&mut m, b"\x1b[HABCDEFG\x1b[K\r\n\x1b[K\r\nP>\x1b[K\r\n\x1b[K\r\n\x1b[K", 1);
        let teks: String = m
            .riwayat
            .iter()
            .flat_map(|baris| baris.sel.iter().map(|sel| sel.karakter))
            .chain(m.sel.iter().copied())
            .filter(|karakter| !karakter.is_whitespace())
            .collect();
        assert_eq!(teks.matches("ABCDEFG").count(), 1);
        assert_eq!(teks.matches("P>").count(), 1);
        periksa_pasangan(&m);
    }
    #[test]
    fn rel003b2_resize_horizontal_menjaga_baris_terlindung() {
        let mut m = MesinVt::baru(8, 5).unwrap();
        jalankan(&mut m, b"ABCDEFG\r\n\x1b[5;1H", 1);
        m.terapkan(AksiSemantik::SimpanKursor);
        jalankan(&mut m, b"\x1b[2;1H", 1);
        assert_eq!(m.ubah_ukuran(4, 5), Some(()));
        assert_eq!(m.tersimpan, Some((4, 0)));
        assert_eq!(m.riwayat.len(), 1);
        assert!(m.riwayat[0].sambung);
        assert_eq!(m.riwayat[0].sel[0].karakter, 'A');
        assert_eq!(&m.sel[..3], &['E', 'F', 'G']);
        periksa_pasangan(&m);
    }
    #[test]
    fn resize_aktual_narrow_widen() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"ABCDEFG\x1b[2;2H", 1);
        assert_eq!(m.ubah_ukuran(3, 4), Some(()));
        assert_eq!((m.kolom, m.baris), (3, 4));
        assert_eq!(m.kursor, (1, 2));
        assert_eq!(&m.sel[..9], &['A', 'B', 'C', 'D', 'E', 'F', 'G', ' ', ' ']);
        assert_eq!(m.sambung, [true, true, false, false]);
        assert_eq!(m.ubah_ukuran(8, 4), Some(()));
        assert_eq!(m.kursor, (0, 5));
        assert_eq!(&m.sel[..8], &['A', 'B', 'C', 'D', 'E', 'F', 'G', ' ']);
        assert_eq!(m.margin, (0, 3));
        periksa_pasangan(&m);
    }
    #[test]
    fn resize_aktual_lebar_rendisi_dan_tanda() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, "\x1b[31mA👩‍💻é\u{0301}\x1b[1;3H".as_bytes(), 1);
        let harapan = m.proyeksi_reflow(2).unwrap();
        assert_eq!(m.ubah_ukuran(2, 4), Some(()));
        assert_eq!(m.kursor, (1, 1));
        assert_eq!(m.bentuk[2], BentukSel::AwalLebar);
        assert_eq!(m.tanda[2][0], '\u{200d}');
        assert_eq!(m.tanda[4][0], '\u{0301}');
        assert_eq!(m.atribut[2].depan, WarnaVt::Indeks(1));
        assert_eq!(m.proyeksi_reflow(2).unwrap(), harapan);
        periksa_pasangan(&m);
    }
    #[test]
    fn resize_aktual_bungkus_dan_input_lanjutan() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"ABCD", 1);
        assert_eq!(m.ubah_ukuran(2, 3), Some(()));
        assert_eq!(m.kursor, (1, 1));
        assert!(m.bungkus);
        jalankan(&mut m, b"E", 1);
        assert_eq!(m.sel, ['A', 'B', 'C', 'D', 'E', ' ']);
        assert_eq!(m.kursor, (2, 1));
        assert_eq!(m.sambung, [true, true, false]);
    }
    #[test]
    fn resize_aktual_jangkar_gabungan() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        m.terapkan(AksiSemantik::Karakter('A'));
        m.terapkan(AksiSemantik::Karakter('B'));
        m.terapkan(AksiSemantik::Karakter('C'));
        assert_eq!(m.ubah_ukuran(2, 3), Some(()));
        assert_eq!(m.jangkar_tanda, Some(2));
        m.terapkan(AksiSemantik::Karakter('\u{0301}'));
        assert_eq!(m.tanda[2][0], '\u{0301}');
        periksa_pasangan(&m);
    }
    #[test]
    fn resize_aktual_kursor_tersimpan() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, b"ABCDEFG\x1b[2;2H", 1);
        m.terapkan(AksiSemantik::SimpanKursor);
        jalankan(&mut m, b"\x1b[1;1H", 1);
        assert_eq!(m.ubah_ukuran(3, 4), Some(()));
        assert_eq!(m.tersimpan, Some((1, 2)));
        m.terapkan(AksiSemantik::PulihkanKursor);
        assert_eq!(m.kursor, (1, 2));
    }
    #[test]
    fn resize_aktual_penolakan_atomik() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "A日B\r\nC\r\nD".as_bytes(), 1);
        let sebelum = format!("{m:?}");
        for (kolom, tinggi) in [(0, 3), (1, 4), (513, 3), (4, 513)] {
            assert_eq!(m.ubah_ukuran(kolom, tinggi), None);
            assert_eq!(format!("{m:?}"), sebelum);
        }
        jalankan(&mut m, b"\x1b[1;4H\x1b[2;3r", 1);
        assert_eq!(m.ubah_ukuran(8, 4), Some(()));
        assert_eq!(m.margin, (1, 2));
        assert_eq!(m.sel[0], 'A');
        assert_eq!(m.sel[8], 'C');
        assert_eq!(m.sel[16], 'D');
        periksa_pasangan(&m);
    }
    #[test]
    fn resize_aktual_alternatif_dan_noop() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"ABC\x1b[?1049hXY", 1);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(4, 2), Some(()));
        assert_eq!(format!("{m:?}"), sebelum);
        assert_eq!(m.ubah_ukuran(8, 3), Some(()));
        assert_eq!(&m.sel[..2], &['X', 'Y']);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(&m.sel[..3], &['A', 'B', 'C']);
        assert_eq!((m.kolom, m.baris), (8, 3));
    }
    #[test]
    fn rel001d3_alternatif_potong_pasangan() {
        let mut m = MesinVt::baru(6, 3).unwrap();
        jalankan(&mut m, b"A\x1b[?1049h", 1);
        jalankan(&mut m, "\x1b[31mAB\u{65e5}".as_bytes(), 1);
        assert_eq!(m.ubah_ukuran(3, 3), Some(()));
        assert_eq!(&m.sel[..3], &['A', 'B', ' ']);
        assert_eq!(m.atribut[1].depan, WarnaVt::Indeks(1));
        assert_eq!(m.bentuk[2], BentukSel::Tunggal);
        periksa_pasangan(&m);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!(m.sel[0], 'A');
        assert_eq!(m.kursor, (0, 1));
        periksa_pasangan(&m);
    }
    #[test]
    fn rel001d3_alternatif_riwayat() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"A\r\nB\r\nC\x1b[?1049hXY", 1);
        assert_eq!(m.riwayat.len(), 1);
        assert_eq!(m.ubah_ukuran(8, 2), Some(()));
        assert_eq!(m.riwayat.len(), 1);
        assert_eq!(m.riwayat[0].sel[0].karakter, 'A');
        assert_eq!(&m.sel[..2], &['X', 'Y']);
        jalankan(&mut m, b"\x1b[?1049l", 1);
        assert_eq!((m.sel[0], m.sel[8]), ('B', 'C'));
        assert_eq!(m.kursor, (1, 1));
    }
    #[test]
    fn rel001d3_margin_origin() {
        let mut m = MesinVt::baru(6, 5).unwrap();
        jalankan(&mut m, b"\x1b[2;4r\x1b[?6h\x1b[2;2HX", 1);
        assert_eq!(m.ubah_ukuran(8, 3), Some(()));
        assert_eq!(m.margin, (1, 2));
        assert!(m.origin);
        assert_eq!(m.kursor, (2, 2));
        assert_eq!(m.sel[17], 'X');
        jalankan(&mut m, b"\x1b[6n", 1);
        assert_eq!(m.ambil_respons(), b"\x1b[2;3R");
    }
    #[test]
    fn rel001d3_margin_penolakan_atomik() {
        let mut m = MesinVt::baru(6, 4).unwrap();
        jalankan(&mut m, b"\x1b[2;4r\x1b[4;5HX", 1);
        let sebelum = m.clone();
        assert_eq!(m.ubah_ukuran(4, 3), None);
        assert_eq!(m, sebelum);
    }
    #[test]
    fn rel001d3_alternatif_utama_tidak_boleh_hilang() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, "\u{65e5}\x1b[?1049hX".as_bytes(), 1);
        let sebelum = m.clone();
        assert_eq!(m.ubah_ukuran(1, 2), None);
        assert_eq!(m, sebelum);
        assert_eq!(m.ubah_ukuran(0, 2), None);
        assert_eq!(m, sebelum);
    }
    #[test]
    fn resize_aktual_padding_ambigu_dan_kursor() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC日".as_bytes(), 1);
        assert!(m.padding_bungkus[0]);
        jalankan(&mut m, b"\x1b[1;4H\x1b[K\x1b[2;3H", 1);
        assert!(m.sambung[0]);
        assert!(!m.padding_bungkus[0]);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(8, 4), None);
        assert_eq!(format!("{m:?}"), sebelum);
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, b"AB\x1b[1;6H", 1);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(4, 3), None);
        assert_eq!(format!("{m:?}"), sebelum);
    }
    #[test]
    fn resize_aktual_mode_dan_padding_bawah() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        jalankan(&mut m, b"A\x1b[?7l\x1b[?25l\x1b[44m", 1);
        m.abaikan();
        assert_eq!(m.ubah_ukuran(6, 3), Some(()));
        assert!(!m.bungkus_otomatis);
        assert!(!m.kursor_tampak);
        assert_eq!(m.rendisi.belakang, WarnaVt::Indeks(4));
        assert_eq!(m.tidak_didukung, 1);
        assert_eq!(m.margin, (0, 2));
        assert!(m.atribut[12..].iter().all(|a| *a == RendisiVt::default()));
        assert!(m.tertulis[12..].iter().all(|&t| !t));
    }
    #[test]
    fn resize_aktual_zwj_tertunda_ditolak() {
        let mut m = MesinVt::baru(4, 2).unwrap();
        m.terapkan(AksiSemantik::Karakter('👩'));
        m.terapkan(AksiSemantik::Karakter('\u{200d}'));
        assert!(m.zwj_tertunda);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(6, 3), None);
        assert_eq!(format!("{m:?}"), sebelum);
        m.terapkan(AksiSemantik::Karakter('💻'));
        assert_eq!(m.ubah_ukuran(6, 3), Some(()));
        assert_eq!(m.tanda[0][1], '💻');
    }
    #[test]
    fn padding_wrap_resize_native_grid() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC日".as_bytes(), 1);
        assert_eq!(m.padding_bungkus, [true, false, false]);
        assert_eq!(m.ubah_ukuran(8, 4), Some(()));
        assert_eq!(m.kursor, (0, 5));
        assert_eq!(&m.sel[..4], &['A', 'B', 'C', '日']);
        assert_eq!(m.bentuk[4], BentukSel::Lanjutan);
        assert!(m.padding_bungkus.iter().all(|&p| !p));
        periksa_pasangan(&m);
    }
    #[test]
    fn padding_wrap_resize_berulang() {
        let mut m = MesinVt::baru(6, 2).unwrap();
        jalankan(&mut m, "A👩‍💻B\x1b[1;1H".as_bytes(), 1);
        let harapan = m.proyeksi_reflow(6).unwrap()[0].sel.clone();
        assert_eq!(m.ubah_ukuran(2, 4), Some(()));
        assert_eq!(m.padding_bungkus, [true, false, false, false]);
        assert_eq!(m.ubah_ukuran(6, 4), Some(()));
        assert_eq!(m.proyeksi_reflow(6).unwrap()[0].sel, harapan);
        assert_eq!(m.kursor, (0, 0));
        periksa_pasangan(&m);
    }
    #[test]
    fn padding_wrap_spasi_eksplisit_dipertahankan() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC \x1b[1;4H日".as_bytes(), 1);
        assert!(m.sambung[0]);
        assert!(!m.padding_bungkus[0]);
        assert!(m.tertulis[3]);
        assert_eq!(m.ubah_ukuran(8, 4), Some(()));
        assert_eq!(&m.sel[..5], &['A', 'B', 'C', ' ', '日']);
        assert!(m.tertulis[3]);
    }
    #[test]
    fn padding_wrap_blank_beratribut_dipertahankan() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC\x1b[44m\x1b[K\x1b[0m日".as_bytes(), 1);
        assert!(m.sambung[0]);
        assert!(!m.padding_bungkus[0]);
        assert_eq!(m.ubah_ukuran(8, 4), Some(()));
        assert_eq!(m.atribut[3].belakang, WarnaVt::Indeks(4));
        assert!(!m.tertulis[3]);
        assert_eq!(m.sel[4], '日');
    }
    #[test]
    fn padding_wrap_scroll_dua_arah() {
        let mut m = MesinVt::baru(3, 4).unwrap();
        jalankan(&mut m, "A\r\nBC日".as_bytes(), 1);
        assert_eq!(m.padding_bungkus, [false, true, false, false]);
        jalankan(&mut m, b"\x1b[4;1H\n", 1);
        assert_eq!(m.padding_bungkus, [true, false, false, false]);
        jalankan(&mut m, b"\x1b[1;1H\x1bM", 1);
        assert_eq!(m.padding_bungkus, [false, true, false, false]);
        jalankan(&mut m, b"\x1b[2;1H\x1b[2K", 1);
        assert!(m.padding_bungkus.iter().all(|&p| !p));
    }
    #[test]
    fn padding_wrap_alternatif_terisolasi() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC日\x1b[?1049h".as_bytes(), 1);
        assert_eq!(m.padding_bungkus, [false, false, false]);
        jalankan(&mut m, "XYZ日\x1b[?1049l".as_bytes(), 1);
        assert_eq!(m.padding_bungkus, [true, false, false]);
        assert_eq!(&m.sel[..3], &['A', 'B', 'C']);
        assert_eq!(m.ubah_ukuran(8, 4), Some(()));
    }
    #[test]
    fn padding_wrap_kursor_dan_tersimpan_ditolak() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "ABC日\x1b[1;4H".as_bytes(), 1);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(8, 4), None);
        assert_eq!(format!("{m:?}"), sebelum);
        m.terapkan(AksiSemantik::SimpanKursor);
        jalankan(&mut m, b"\x1b[2;3H", 1);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(8, 4), None);
        assert_eq!(format!("{m:?}"), sebelum);
    }
    #[test]
    fn padding_wrap_celah_lebih_dari_satu_ditolak() {
        let mut m = MesinVt::baru(4, 3).unwrap();
        jalankan(&mut m, "A\x1b[1;4H日".as_bytes(), 1);
        assert!(m.padding_bungkus[0]);
        let sebelum = format!("{m:?}");
        assert_eq!(m.ubah_ukuran(8, 4), None);
        assert_eq!(format!("{m:?}"), sebelum);
    }
}

#[cfg(test)]
mod rel002d3_identity_tests {
    use super::*;
    #[test]
    fn rel002d3_identik_dan_isolasi() {
        let mut m = WaifujahatVT::baru(6, 2).unwrap();
        m.terima(b"A A");
        let a = m.buat_identitas_batas_grid(0, 0).unwrap();
        let b = m.buat_identitas_batas_grid(0, 2).unwrap();
        assert_ne!(a, b);
        assert_eq!(m.buat_identitas_batas_grid(0, 0), Some(a));
        assert!(m.buat_identitas_batas_grid(0, 1).is_none());
        assert_eq!(m.petakan_rentang_grid(&a, &b), Some(((0, 0), (0, 2))));
        assert!(m.petakan_rentang_grid(&b, &a).is_none());
        let mut lain = WaifujahatVT::baru(6, 2).unwrap();
        lain.terima(b"A");
        assert_ne!(lain.buat_identitas_batas_grid(0, 0), Some(a));
        assert!(lain.cari_identitas_batas_grid(&a).is_none());
    }
    #[test]
    fn rel002d3_scroll_dan_arsip() {
        let mut m = WaifujahatVT::baru(6, 1).unwrap();
        m.terima(b"A");
        let a = m.buat_identitas_batas_grid(0, 0).unwrap();
        m.terima(b"\r\nB");
        let b = m.buat_identitas_batas_grid(0, 0).unwrap();
        assert_eq!(m.petakan_rentang_grid(&a, &b), Some(((-1, 0), (0, 0))));
        let batch = m.siapkan_batch_arsip(1);
        assert!(m.konfirmasi_batch_arsip_terverifikasi(m.generasi_riwayat(), &batch));
        assert!(m.cari_identitas_batas_grid(&a).is_none());
        assert_eq!(m.cari_identitas_batas_grid(&b), Some((0, 0)));
    }
    #[test]
    fn rel002d3_sisip_hapus() {
        let mut m = WaifujahatVT::baru(6, 3).unwrap();
        m.terima(b"ABC");
        let b = m.buat_identitas_batas_grid(0, 1).unwrap();
        m.terima(b"\r\x1b[@");
        assert_eq!(m.cari_identitas_batas_grid(&b), Some((0, 2)));
        m.terima(b"\x1b[P");
        assert_eq!(m.cari_identitas_batas_grid(&b), Some((0, 1)));
        m.terima(b"\x1b[L");
        assert_eq!(m.cari_identitas_batas_grid(&b), Some((1, 1)));
        m.terima(b"\x1b[M");
        assert_eq!(m.cari_identitas_batas_grid(&b), Some((0, 1)));
        m.terima(b"\x1b[2GX");
        assert!(m.cari_identitas_batas_grid(&b).is_none());
    }
    #[test]
    fn rel002d3_reflow() {
        let mut m = WaifujahatVT::baru(4, 3).unwrap();
        m.terima(b"ABCDEFG\x1b[2;2H");
        let f = m.buat_identitas_batas_grid(1, 1).unwrap();
        assert!(m.ubah_ukuran(3, 4));
        assert_eq!(m.cari_identitas_batas_grid(&f), Some((1, 2)));
        assert!(m.ubah_ukuran(8, 4));
        assert_eq!(m.cari_identitas_batas_grid(&f), Some((0, 5)));
    }
    #[test]
    fn rel002d3_alternatif_reset() {
        let mut m = WaifujahatVT::baru(6, 2).unwrap();
        m.terima(b"A");
        let a = m.buat_identitas_batas_grid(0, 0).unwrap();
        m.terima(b"\x1b[?1049hB");
        assert!(m.cari_identitas_batas_grid(&a).is_none());
        assert!(m.buat_identitas_batas_grid(0, 0).is_none());
        m.terima(b"\x1b[?1049l");
        assert_eq!(m.cari_identitas_batas_grid(&a), Some((0, 0)));
        m.terima(b"\x1bcA");
        assert!(m.cari_identitas_batas_grid(&a).is_none());
        assert_ne!(m.buat_identitas_batas_grid(0, 0), Some(a));
    }
    #[test]
    fn rel002d3_unicode_sinkronisasi() {
        let mut m = WaifujahatVT::baru(6, 2).unwrap();
        m.terima("\u{4e2d}A".as_bytes());
        let a = m.buat_identitas_batas_grid(0, 0).unwrap();
        assert!(m.buat_identitas_batas_grid(0, 1).is_none());
        m.terima(b"\x1b[?2026h\r\x1b[2GX");
        assert!(m.cari_identitas_batas_grid(&a).is_none());
        m.akhiri_sinkronisasi();
        assert!(m.cari_identitas_batas_grid(&a).is_none());
    }
}

#[cfg(test)]
mod rel002e1_capacity_tests {
    use super::*;
    #[test]
    fn rel002e1_batas_sesi_nol_dan_eviction() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        assert!(m.konfigurasi_riwayat_sesi(0));
        m.terima(b"A\r\nB");
        assert_eq!(m.jumlah_baris_riwayat(), 0);
        assert!(m.konfigurasi_riwayat_sesi(2));
        m.terima(b"\r\nC\r\nD\r\nE");
        assert_eq!(m.siapkan_batch_arsip(8), ["C", "D"]);
    }
    #[test]
    fn rel002e1_reservasi_dan_konfirmasi() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        assert!(m.konfigurasi_riwayat_sesi(2));
        m.terima(b"A\r\nB\r\nC");
        assert!(m.cadangkan_riwayat_sesi(3));
        m.terima(b"\r\nD\r\nE\r\nF");
        assert_eq!(m.siapkan_batch_arsip(8), ["A", "B", "C", "D", "E"]);
        let batch = m.siapkan_batch_arsip(3);
        assert!(m.konfirmasi_batch_arsip_terverifikasi(m.generasi_riwayat(), &batch));
        m.pulihkan_batas_riwayat_sesi();
        assert_eq!(m.kapasitas_riwayat(), 2);
        m.terima(b"\r\nG");
        assert_eq!(m.siapkan_batch_arsip(8), ["E", "F"]);
    }
    #[test]
    fn rel002e1_reservasi_sinkronisasi_dan_alternatif() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        assert!(m.konfigurasi_riwayat_sesi(2));
        m.terima(b"A\r\nB\r\nC");
        assert!(m.cadangkan_riwayat_sesi(8));
        let t = std::time::Instant::now();
        m.terima_pada(b"\x1b[?2026h\r\nD", t);
        assert!(m.cadangkan_riwayat_sesi(3));
        m.terima_pada(b"\x1b[?2026l\x1b[?1049h", t);
        assert!(m.cadangkan_riwayat_sesi(2));
        m.terima_pada(b"\x1b[?1049l\r\nE", t);
        assert_eq!(m.siapkan_batch_arsip(8), ["A", "B", "C", "D"]);
    }
    #[test]
    fn rel002e1_batas_memori_reset_dan_resize() {
        let mut m = WaifujahatVT::baru(512, 1).unwrap();
        assert!(!m.konfigurasi_riwayat_sesi(4097));
        assert!(m.konfigurasi_riwayat_sesi(4096));
        assert!(!m.cadangkan_riwayat_sesi(4097));
        assert!(!m.cadangkan_riwayat_sesi(usize::MAX));
        m.terima(b"\x1bc");
        assert_eq!(m.kapasitas_riwayat(), 4096);
        let mut kecil = WaifujahatVT::baru(4, 3).unwrap();
        assert!(kecil.konfigurasi_riwayat_sesi(1));
        kecil.terima(b"A\r\nB\r\nC");
        assert!(!kecil.ubah_ukuran(4, 1));
        assert_eq!(kecil.ukuran(), (4, 3));
        assert!(kecil.cadangkan_riwayat_sesi(2));
        assert!(kecil.ubah_ukuran(4, 1));
        assert_eq!(kecil.siapkan_batch_arsip(8), ["A", "B"]);
    }
}

#[cfg(test)]
mod rel002e2_resize_tests {
    use super::*;
    #[test]
    fn rel002e2_transaksi_resize() {
        let mut m = WaifujahatVT::baru(8, 3).unwrap();
        m.terima(b"ABC");
        let sebelum = m.mesin.clone();
        let generasi = m.generasi_riwayat();
        let mut dipanggil = false;
        assert_eq!(
            m.ubah_ukuran_dengan(513, 3, || {
                dipanggil = true;
                Ok::<(), &str>(())
            }),
            Ok(false)
        );
        assert!(!dipanggil);
        assert_eq!(m.ubah_ukuran_dengan(10, 4, || Err("PTY gagal")), Err("PTY gagal"));
        assert_eq!(m.mesin, sebelum);
        assert_eq!(m.generasi_riwayat(), generasi);
        assert_eq!(
            m.ubah_ukuran_dengan(10, 4, || {
                dipanggil = true;
                Ok::<(), &str>(())
            }),
            Ok(true)
        );
        assert!(dipanggil);
        assert_eq!(m.ukuran(), (10, 4));
        assert_eq!(m.sel(0, 0).unwrap().teks, "A");
    }
}

#[cfg(test)]
mod rel002e2r1_ed3_tests {
    use super::*;
    #[test]
    fn rel002e2r1_ed3_fragmentasi_dan_identitas() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        m.terima(b"A");
        let lama = m.buat_identitas_batas_grid(0, 0).unwrap();
        m.terima(b"\r\n\x1b[31mB");
        let aktif = m.buat_identitas_batas_grid(0, 0).unwrap();
        let sel = m.sel(0, 0).unwrap();
        let kursor = m.mesin.kursor;
        let g = m.generasi_riwayat();
        let batch = m.siapkan_batch_arsip(1);
        let diabaikan = m.jumlah_aksi_tidak_didukung();
        assert_eq!(batch, ["A"]);
        assert_eq!(m.cari_identitas_batas_grid(&lama), Some((-1, 0)));
        m.terima(b"\x1b[");
        m.terima(b"3");
        assert_eq!(m.jumlah_baris_riwayat(), 1);
        m.terima(b"J");
        assert_eq!(m.jumlah_baris_riwayat(), 0);
        assert_eq!(m.mesin.jumlah_sel_riwayat, 0);
        assert_eq!(m.sel(0, 0), Some(sel));
        assert_eq!(m.mesin.kursor, kursor);
        assert_eq!(m.jumlah_aksi_tidak_didukung(), diabaikan);
        assert_eq!(m.cari_identitas_batas_grid(&aktif), Some((0, 0)));
        assert!(m.cari_identitas_batas_grid(&lama).is_none());
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        m.terima(b"\x1b[3J\r\nC");
        assert_eq!(m.baris_riwayat(0).as_deref(), Some("B"));
        assert_eq!(m.mesin.jumlah_sel_riwayat, 8);
    }
    #[test]
    fn rel002e2r1_ed3_alternatif_terisolasi() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        m.terima(b"A\r\nB\x1b[?1049hX");
        let sel = m.sel(0, 0).unwrap();
        m.terima(b"\x1b[3J");
        assert_eq!(m.sel(0, 0), Some(sel));
        assert_eq!(m.mesin.jumlah_sel_riwayat, 8);
        m.terima(b"\x1b[?1049l");
        assert_eq!(m.baris_riwayat(0).as_deref(), Some("A"));
        assert_eq!(m.sel(0, 0).unwrap().teks, "B");
    }
    #[test]
    fn rel002e2r1_ed3_sinkronisasi() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        let t = std::time::Instant::now();
        m.terima_pada(b"A\r\nB\x1b[?2026h\x1b[3J", t);
        assert!(m.sinkronisasi_aktif());
        assert_eq!(m.jumlah_baris_riwayat(), 1);
        m.terima_pada(b"\x1b[?2026l", t);
        assert!(!m.sinkronisasi_aktif());
        assert_eq!(m.jumlah_baris_riwayat(), 0);
        assert_eq!(m.mesin.jumlah_sel_riwayat, 0);
        assert_eq!(m.sel(0, 0).unwrap().teks, "B");
    }
}

#[cfg(test)]
mod rel002e2r2_archive_tests {
    use super::*;
    #[test]
    fn rel002e2r2_batch_riwayat_tanpa_flush() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        let t = std::time::Instant::now();
        m.terima_pada(b"A\r\nB\r\nC\x1b[?2026h\r\nD", t);
        let g = m.generasi_riwayat();
        let batch = m.siapkan_batch_arsip(1);
        let sel = m.sel(0, 0).unwrap();
        let kursor = m.posisi_kursor();
        assert_eq!(batch, ["A"]);
        assert_eq!(sel.teks, "C");
        assert_eq!(m.jumlah_baris_riwayat(), 2);
        assert!(m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert!(m.sinkronisasi_aktif());
        assert_eq!(m.sel(0, 0), Some(sel));
        assert_eq!(m.posisi_kursor(), kursor);
        assert_eq!(m.siapkan_batch_arsip(64), ["B"]);
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        assert!(m.periksa_timeout_sinkronisasi(t + DURASI_SINKRONISASI));
        assert!(!m.sinkronisasi_aktif());
        assert_eq!(m.siapkan_batch_arsip(64), ["B", "C"]);
        assert_eq!(m.sel(0, 0).unwrap().teks, "D");
        assert_eq!(m.mesin.jumlah_sel_riwayat, 16);
    }
    #[test]
    fn rel002e2r2_batch_kedaluwarsa_dan_alternatif() {
        let mut m = WaifujahatVT::baru(8, 1).unwrap();
        let t = std::time::Instant::now();
        m.terima_pada(b"A\r\nB\x1b[?2026h", t);
        let g = m.generasi_riwayat();
        let batch = m.siapkan_batch_arsip(1);
        m.terima_pada(b"\r\nC", t);
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        let g = m.generasi_riwayat();
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &["X".to_owned()]));
        assert!(m.sinkronisasi_aktif());
        assert_eq!(m.siapkan_batch_arsip(64), ["A"]);
        m.terima_pada(b"\x1b[?2026l\x1b[?1049h", t);
        let g = m.generasi_riwayat();
        assert!(m.siapkan_batch_arsip(64).is_empty());
        assert!(!m.konfirmasi_batch_arsip_terverifikasi(g, &batch));
        m.terima_pada(b"\x1b[?1049l", t);
        assert_eq!(m.siapkan_batch_arsip(64), ["A", "B"]);
    }
}
