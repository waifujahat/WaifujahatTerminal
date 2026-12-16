/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / VT lexical parser
 * Purpose: Frames bounded VT byte sequences independently of terminal state
 */

#![forbid(unsafe_code)]

const BATAS_PAYLOAD: usize = 1024;
const BATAS_OSC7_SHELL: usize = 32 * 1024 + 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GangguanVt {
    Batal,
    TidakValid,
    TerlaluPanjang,
    TidakLengkap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AksiVt {
    Teks(u8),
    Kontrol(u8),
    Escape { antara: Vec<u8>, akhir: u8 },
    Csi { isi: Vec<u8>, akhir: u8 },
    StringKontrol { jenis: u8, isi: Vec<u8> },
    Gangguan(GangguanVt),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keadaan {
    Dasar,
    Escape,
    Csi,
    StringKontrol { jenis: u8, escape: bool },
}

pub struct ParserVt {
    keadaan: Keadaan,
    isi: Vec<u8>,
    buang: bool,
    antara: bool,
    batas_osc7: usize,
}

impl Default for ParserVt {
    fn default() -> Self {
        Self { keadaan: Keadaan::Dasar, isi: Vec::new(), buang: false, antara: false, batas_osc7: BATAS_PAYLOAD }
    }
}

impl ParserVt {
    pub fn untuk_integrasi_shell() -> Self {
        Self { batas_osc7: BATAS_OSC7_SHELL, ..Self::default() }
    }
    fn mulai(&mut self, keadaan: Keadaan) {
        self.keadaan = keadaan;
        self.isi.clear();
        self.buang = false;
        self.antara = false;
    }
    fn gangguan(&mut self, alasan: GangguanVt, terima: &mut impl FnMut(AksiVt)) {
        if !self.buang {
            terima(AksiVt::Gangguan(alasan));
        }
        self.isi.clear();
        self.buang = true;
    }
    fn simpan(&mut self, byte: u8, terima: &mut impl FnMut(AksiVt)) {
        if self.buang {
            return;
        }
        let batas = if matches!(self.keadaan, Keadaan::StringKontrol { jenis: b']', .. }) && self.isi.starts_with(b"7;")
        {
            self.batas_osc7
        } else {
            BATAS_PAYLOAD
        };
        if self.isi.len() == batas {
            self.gangguan(GangguanVt::TerlaluPanjang, terima);
        } else {
            self.isi.push(byte);
        }
    }
    fn akhiri_escape(&mut self, akhir: u8, terima: &mut impl FnMut(AksiVt)) {
        if !self.buang {
            terima(AksiVt::Escape { antara: std::mem::take(&mut self.isi), akhir });
        }
        self.mulai(Keadaan::Dasar);
    }
    fn akhiri_csi(&mut self, akhir: u8, terima: &mut impl FnMut(AksiVt)) {
        if !self.buang {
            terima(AksiVt::Csi { isi: std::mem::take(&mut self.isi), akhir });
        }
        self.mulai(Keadaan::Dasar);
    }
    fn akhiri_string(&mut self, jenis: u8, terima: &mut impl FnMut(AksiVt)) {
        if !self.buang {
            terima(AksiVt::StringKontrol { jenis, isi: std::mem::take(&mut self.isi) });
        }
        self.mulai(Keadaan::Dasar);
    }
    pub fn proses(&mut self, data: &[u8], mut terima: impl FnMut(AksiVt)) {
        for &byte in data {
            self.proses_byte(byte, &mut terima);
        }
    }
    fn proses_byte(&mut self, byte: u8, terima: &mut impl FnMut(AksiVt)) {
        if let Keadaan::StringKontrol { jenis, escape } = self.keadaan {
            match byte {
                0x18 | 0x1a => {
                    self.gangguan(GangguanVt::Batal, terima);
                    self.mulai(Keadaan::Dasar);
                }
                b'\\' if escape => self.akhiri_string(jenis, terima),
                0x07 if jenis == b']' => {
                    if escape {
                        self.gangguan(GangguanVt::TidakValid, terima);
                    }
                    self.akhiri_string(jenis, terima);
                }
                0x1b => {
                    if escape {
                        self.gangguan(GangguanVt::TidakValid, terima);
                    }
                    self.keadaan = Keadaan::StringKontrol { jenis, escape: true };
                }
                _ => {
                    if escape {
                        self.gangguan(GangguanVt::TidakValid, terima);
                        self.keadaan = Keadaan::StringKontrol { jenis, escape: false };
                    }
                    self.simpan(byte, terima);
                }
            }
            return;
        }
        if byte == 0x1b {
            if self.keadaan != Keadaan::Dasar {
                self.gangguan(GangguanVt::Batal, terima);
            }
            self.mulai(Keadaan::Escape);
            return;
        }
        if matches!(byte, 0x18 | 0x1a) && self.keadaan != Keadaan::Dasar {
            self.gangguan(GangguanVt::Batal, terima);
            self.mulai(Keadaan::Dasar);
            return;
        }
        if byte <= 0x1f {
            terima(AksiVt::Kontrol(byte));
            return;
        }
        if byte == 0x7f {
            return;
        }
        match self.keadaan {
            Keadaan::Dasar => terima(AksiVt::Teks(byte)),
            Keadaan::Escape => match byte {
                b'[' if self.isi.is_empty() && !self.buang => self.mulai(Keadaan::Csi),
                b']' | b'P' | b'X' | b'^' | b'_' if self.isi.is_empty() && !self.buang => {
                    self.mulai(Keadaan::StringKontrol { jenis: byte, escape: false });
                }
                0x20..=0x2f => self.simpan(byte, terima),
                0x30..=0x7e => self.akhiri_escape(byte, terima),
                _ => self.gangguan(GangguanVt::TidakValid, terima),
            },
            Keadaan::Csi => match byte {
                0x20..=0x2f => {
                    self.antara = true;
                    self.simpan(byte, terima);
                }
                0x30..=0x3f if !self.antara => self.simpan(byte, terima),
                0x40..=0x7e => self.akhiri_csi(byte, terima),
                _ => self.gangguan(GangguanVt::TidakValid, terima),
            },
            Keadaan::StringKontrol { .. } => unreachable!(),
        }
    }
    pub fn selesai(&mut self, mut terima: impl FnMut(AksiVt)) {
        if self.keadaan != Keadaan::Dasar {
            self.gangguan(GangguanVt::TidakLengkap, &mut terima);
        }
        self.mulai(Keadaan::Dasar);
    }
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AksiUnicode {
    Karakter(char),
    Vt(AksiVt),
}

#[derive(Default)]
struct DekoderUtf8 {
    tertunda: [u8; 4],
    panjang: usize,
}

impl DekoderUtf8 {
    fn byte(&mut self, byte: u8, terima: &mut impl FnMut(AksiUnicode)) {
        self.tertunda[self.panjang] = byte;
        self.panjang += 1;
        loop {
            match std::str::from_utf8(&self.tertunda[..self.panjang]) {
                Ok(teks) => {
                    for karakter in teks.chars() {
                        terima(AksiUnicode::Karakter(karakter));
                    }
                    self.panjang = 0;
                    return;
                }
                Err(galat) => {
                    let Some(jumlah) = galat.error_len() else {
                        return;
                    };
                    debug_assert_eq!(galat.valid_up_to(), 0);
                    terima(AksiUnicode::Karakter('\u{fffd}'));
                    self.tertunda.copy_within(jumlah..self.panjang, 0);
                    self.panjang -= jumlah;
                }
            }
        }
    }
    fn batas(&mut self, terima: &mut impl FnMut(AksiUnicode)) {
        if self.panjang != 0 {
            self.panjang = 0;
            terima(AksiUnicode::Karakter('\u{fffd}'));
        }
    }
    fn aksi(&mut self, aksi: AksiVt, terima: &mut impl FnMut(AksiUnicode)) {
        match aksi {
            AksiVt::Teks(byte) => self.byte(byte, terima),
            lainnya => {
                self.batas(terima);
                terima(AksiUnicode::Vt(lainnya));
            }
        }
    }
}

#[derive(Default)]
pub struct ParserUnicode {
    leksikal: ParserVt,
    dekoder: DekoderUtf8,
}

impl ParserUnicode {
    pub fn proses(&mut self, data: &[u8], mut terima: impl FnMut(AksiUnicode)) {
        let dekoder = &mut self.dekoder;
        for &byte in data {
            if self.leksikal.keadaan == Keadaan::Dasar && matches!(byte, 0x1b | 0x7f) {
                dekoder.batas(&mut terima);
            }
            self.leksikal.proses_byte(byte, &mut |aksi| dekoder.aksi(aksi, &mut terima));
        }
    }
    pub fn selesai(&mut self, mut terima: impl FnMut(AksiUnicode)) {
        let dekoder = &mut self.dekoder;
        self.leksikal.selesai(|aksi| dekoder.aksi(aksi, &mut terima));
        dekoder.batas(&mut terima);
    }
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AksiSemantik {
    Karakter(char),
    Bel,
    Mundur,
    Tab,
    TurunBaris,
    KembaliKolom,
    Gerak { baris: i32, kolom: i32 },
    Posisi { baris: u16, kolom: u16 },
    MarginVertikal { atas: Option<u16>, bawah: Option<u16> },
    HapusLayar(u16),
    HapusRiwayat,
    HapusBaris(u16),
    SisipKarakter(u16),
    BuangKarakter(u16),
    KosongKarakter(u16),
    SisipBaris(u16),
    BuangBaris(u16),
    PosisiKolom(u16),
    PosisiBaris(u16),
    StatusPerangkat(u16),
    AtributPerangkat,
    ResetTerminal,
    Rendisi(Vec<Option<u16>>),
    ModePrivat { kode: Vec<u16>, aktif: bool },
    Indeks,
    IndeksBalik,
    SimpanKursor,
    PulihkanKursor,
    Judul { kode: u8, teks: String },
    BelumDidukung(AksiVt),
    Gangguan(GangguanVt),
}

pub(crate) fn parameter_semantik(isi: &[u8]) -> Option<Vec<Option<u16>>> {
    let mut hasil = Vec::new();
    for bagian in isi.split(|&byte| byte == b';') {
        if hasil.len() == 32 {
            return None;
        }
        if bagian.is_empty() {
            hasil.push(None);
        } else {
            if !bagian.iter().all(u8::is_ascii_digit) {
                return None;
            }
            hasil.push(Some(std::str::from_utf8(bagian).ok()?.parse().ok()?));
        }
    }
    Some(hasil)
}

fn satu(n: Option<u16>) -> u16 {
    n.filter(|&nilai| nilai != 0).unwrap_or(1)
}

fn csi_semantik(isi: &[u8], akhir: u8) -> Option<AksiSemantik> {
    use AksiSemantik::*;
    if let Some(privat) = isi.strip_prefix(b"?") {
        if !matches!(akhir, b'h' | b'l') {
            return None;
        }
        let kode = parameter_semantik(privat)?.into_iter().collect::<Option<Vec<_>>>()?;
        if kode.contains(&0) {
            return None;
        }
        return Some(ModePrivat { kode, aktif: akhir == b'h' });
    }
    let parameter = parameter_semantik(isi)?;
    if akhir == b'm' {
        return Some(Rendisi(parameter));
    }
    match (akhir, parameter.as_slice()) {
        (b'A' | b'B' | b'C' | b'D', [n]) => {
            let n = i32::from(satu(*n));
            let (baris, kolom) = match akhir {
                b'A' => (-n, 0),
                b'B' => (n, 0),
                b'C' => (0, n),
                _ => (0, -n),
            };
            Some(Gerak { baris, kolom })
        }
        (b'H' | b'f', [baris]) => Some(Posisi { baris: satu(*baris), kolom: 1 }),
        (b'H' | b'f', [baris, kolom]) => Some(Posisi { baris: satu(*baris), kolom: satu(*kolom) }),
        (b'r', [atas]) => Some(MarginVertikal { atas: *atas, bawah: None }),
        (b'r', [atas, bawah]) => Some(MarginVertikal { atas: *atas, bawah: *bawah }),
        (b'J', [n]) if n.unwrap_or(0) <= 2 => Some(HapusLayar(n.unwrap_or(0))),
        (b'J', [Some(3)]) => Some(HapusRiwayat),
        (b'K', [n]) if n.unwrap_or(0) <= 2 => Some(HapusBaris(n.unwrap_or(0))),
        (b'@', [n]) => Some(SisipKarakter(satu(*n))),
        (b'P', [n]) => Some(BuangKarakter(satu(*n))),
        (b'X', [n]) => Some(KosongKarakter(satu(*n))),
        (b'L', [n]) => Some(SisipBaris(satu(*n))),
        (b'M', [n]) => Some(BuangBaris(satu(*n))),
        (b'G', [n]) => Some(PosisiKolom(satu(*n))),
        (b'd', [n]) => Some(PosisiBaris(satu(*n))),
        (b'n', [Some(n @ (5 | 6))]) => Some(StatusPerangkat(*n)),
        (b'c', [None | Some(0)]) => Some(AtributPerangkat),
        _ => None,
    }
}

pub fn terjemahkan(aksi: AksiUnicode) -> AksiSemantik {
    use AksiSemantik::*;
    let vt = match aksi {
        AksiUnicode::Karakter(karakter) => return Karakter(karakter),
        AksiUnicode::Vt(vt) => vt,
    };
    let hasil = match &vt {
        AksiVt::Kontrol(7) => Some(Bel),
        AksiVt::Kontrol(8) => Some(Mundur),
        AksiVt::Kontrol(9) => Some(Tab),
        AksiVt::Kontrol(10..=12) => Some(TurunBaris),
        AksiVt::Kontrol(13) => Some(KembaliKolom),
        AksiVt::Escape { antara, akhir } if antara.is_empty() => match akhir {
            b'D' => Some(Indeks),
            b'M' => Some(IndeksBalik),
            b'7' => Some(SimpanKursor),
            b'8' => Some(PulihkanKursor),
            b'c' => Some(ResetTerminal),
            _ => None,
        },
        AksiVt::Csi { isi, akhir } => csi_semantik(isi, *akhir),
        AksiVt::StringKontrol { jenis: b']', isi } => {
            let judul =
                isi.strip_prefix(b"0;").map(|teks| (0, teks)).or_else(|| isi.strip_prefix(b"2;").map(|teks| (2, teks)));
            judul.and_then(|(kode, byte)| {
                let teks = std::str::from_utf8(byte).ok()?;
                if teks.chars().any(char::is_control) {
                    return None;
                }
                Some(Judul { kode, teks: teks.to_owned() })
            })
        }
        AksiVt::Gangguan(alasan) => Some(Gangguan(*alasan)),
        _ => None,
    };
    hasil.unwrap_or(BelumDidukung(vt))
}

#[derive(Default)]
pub struct ParserSemantik {
    unicode: ParserUnicode,
}

impl ParserSemantik {
    pub fn proses(&mut self, data: &[u8], mut terima: impl FnMut(AksiSemantik)) {
        self.unicode.proses(data, |aksi| terima(terjemahkan(aksi)));
    }
    pub fn selesai(&mut self, mut terima: impl FnMut(AksiSemantik)) {
        self.unicode.selesai(|aksi| terima(terjemahkan(aksi)));
    }
}



#[path = "mesin_vt.rs"]
mod mesin_vt;
pub use mesin_vt::{IdentitasBatasVt, ModeVt, SelVt, WaifujahatVT, WarnaVt};
