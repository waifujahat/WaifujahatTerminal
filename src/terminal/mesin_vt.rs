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
    fn rencana_logis(
        &self,
        logis: &[BarisLogis],
        baris: Vec<BarisReflow>,
        tinggi: usize,
        posisi: ((usize, usize), bool),
        batas_riwayat: (usize, usize),
        kolom: usize,
    ) -> Option<RencanaViewport> {
        let (kursor, bungkus_asal) = posisi;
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
                if offset == panjang && bungkus_asal && panjang == kolom {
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
            (self.kursor, self.bungkus),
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
                (posisi, false),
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
