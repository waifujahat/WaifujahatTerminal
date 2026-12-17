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

#[cfg(test)]
mod tests {
    use super::*;
    fn urai(data: &[u8], ukuran: usize) -> Vec<AksiVt> {
        let mut parser = ParserVt::default();
        let mut hasil = Vec::new();
        for bagian in data.chunks(ukuran) {
            parser.proses(bagian, |aksi| hasil.push(aksi));
        }
        parser.selesai(|aksi| hasil.push(aksi));
        hasil
    }
    #[test]
    fn teks_c0_dan_utf8_mentah() {
        assert_eq!(
            urai(b"A\r\n\x7f\xc3\xa9", 1),
            vec![AksiVt::Teks(b'A'), AksiVt::Kontrol(13), AksiVt::Kontrol(10), AksiVt::Teks(0xc3), AksiVt::Teks(0xa9),]
        );
    }
    #[test]
    fn escape_dengan_intermediate() {
        assert_eq!(
            urai(b"\x1b(B\x1b7", 1),
            vec![AksiVt::Escape { antara: vec![b'('], akhir: b'B' }, AksiVt::Escape { antara: vec![], akhir: b'7' },]
        );
    }
    #[test]
    fn csi_mempertahankan_parameter_dan_intermediate() {
        assert_eq!(
            urai(b"\x1b[?25h\x1b[38:2::1:2:3m\x1b[1 q", 2),
            vec![
                AksiVt::Csi { isi: b"?25".to_vec(), akhir: b'h' },
                AksiVt::Csi { isi: b"38:2::1:2:3".to_vec(), akhir: b'm' },
                AksiVt::Csi { isi: b"1 ".to_vec(), akhir: b'q' },
            ]
        );
    }
    #[test]
    fn string_bel_st_dan_jenis_lain() {
        assert_eq!(
            urai(b"\x1b]0;judul\x07\x1b]8;;url\x1b\\\x1bPdata\x1b\\", 1),
            vec![
                AksiVt::StringKontrol { jenis: b']', isi: b"0;judul".to_vec() },
                AksiVt::StringKontrol { jenis: b']', isi: b"8;;url".to_vec() },
                AksiVt::StringKontrol { jenis: b'P', isi: b"data".to_vec() },
            ]
        );
    }
    #[test]
    fn batal_dan_restart_escape() {
        assert_eq!(
            urai(b"\x1b[12\x18A\x1b[3\x1b[H\x1b]x\x1aB", 1),
            vec![
                AksiVt::Gangguan(GangguanVt::Batal),
                AksiVt::Teks(b'A'),
                AksiVt::Gangguan(GangguanVt::Batal),
                AksiVt::Csi { isi: vec![], akhir: b'H' },
                AksiVt::Gangguan(GangguanVt::Batal),
                AksiVt::Teks(b'B'),
            ]
        );
    }
    #[test]
    fn invalid_csi_dan_string_tidak_bocor() {
        assert_eq!(
            urai(b"\x1b[ 1mA\x1b]x\x1bXdata\x07B", 3),
            vec![
                AksiVt::Gangguan(GangguanVt::TidakValid),
                AksiVt::Teks(b'A'),
                AksiVt::Gangguan(GangguanVt::TidakValid),
                AksiVt::Teks(b'B'),
            ]
        );
    }
    #[test]
    fn batas_payload_dan_pemulihan() {
        for (awal, isi, akhir) in [
            (b"\x1b[".as_slice(), b'1', b"m".as_slice()),
            (b"\x1b]".as_slice(), b'x', b"\x07".as_slice()),
            (b"\x1b".as_slice(), b' ', b"B".as_slice()),
        ] {
            let mut data = awal.to_vec();
            data.extend(std::iter::repeat_n(isi, BATAS_PAYLOAD));
            data.extend_from_slice(akhir);
            assert_eq!(urai(&data, 7).len(), 1);
            data.insert(awal.len(), isi);
            data.extend_from_slice(b"Z");
            assert_eq!(urai(&data, 7), vec![AksiVt::Gangguan(GangguanVt::TerlaluPanjang), AksiVt::Teks(b'Z')]);
        }
    }
    #[test]
    fn eof_tidak_lengkap_dan_reset() {
        let mut parser = ParserVt::default();
        let mut hasil = Vec::new();
        parser.proses(b"\x1b]judul\x1b", |aksi| hasil.push(aksi));
        assert!(hasil.is_empty());
        parser.selesai(|aksi| hasil.push(aksi));
        parser.selesai(|aksi| hasil.push(aksi));
        parser.proses(b"Q", |aksi| hasil.push(aksi));
        assert_eq!(hasil, vec![AksiVt::Gangguan(GangguanVt::TidakLengkap), AksiVt::Teks(b'Q')]);
    }
    #[test]
    fn c0_di_dalam_csi() {
        assert_eq!(
            urai(b"\x1b[1\n;2H", 1),
            vec![AksiVt::Kontrol(10), AksiVt::Csi { isi: b"1;2".to_vec(), akhir: b'H' }]
        );
    }
    #[test]
    fn fixture_cmd_independen_chunk() {
        let data = b"\x1b\x5b\x3f\x39\x30\x30\x31\x68\x1b\x5b\x3f\x31\x30\x30\x34\x68\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x32\x4a\x1b\x5b\x6d\x1b\x5b\x48\x1b\x5d\x30\x3b\x43\x3a\x5c\x57\x49\x4e\x44\x4f\x57\x53\x5c\x53\x79\x73\x74\x65\x6d\x33\x32\x5c\x63\x6d\x64\x2e\x65\x78\x65\x20\x2d\x20\x65\x63\x68\x6f\x20\x20\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x52\x45\x41\x44\x59\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x3f\x32\x35\x6c\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x52\x45\x41\x44\x59\x1b\x5b\x33\x3b\x31\x48\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x3e\x66\x6f\x72\x20\x25\x69\x20\x69\x6e\x20\x28\x39\x33\x37\x29\x20\x64\x6f\x20\x40\x65\x63\x68\x6f\x20\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x41\x43\x4b\x5f\x25\x69\x0d\x0a\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x41\x43\x4b\x5f\x39\x33\x37\x1b\x5b\x36\x3b\x31\x48\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x3e\x1b\x5d\x30\x3b\x43\x3a\x5c\x57\x49\x4e\x44\x4f\x57\x53\x5c\x53\x79\x73\x74\x65\x6d\x33\x32\x5c\x63\x6d\x64\x2e\x65\x78\x65\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x3f\x39\x30\x30\x31\x6c\x1b\x5b\x3f\x31\x30\x30\x34\x6c\x65\x78\x69\x74\x20\x37\x0d\x0a";
        let hasil = urai(data, data.len());
        assert!(!hasil.iter().any(|aksi| matches!(aksi, AksiVt::Gangguan(_))));
        assert!(hasil.contains(&AksiVt::Csi { isi: b"?9001".to_vec(), akhir: b'h' }));
        assert!(hasil.iter().any(|aksi| matches!(aksi, AksiVt::StringKontrol { jenis: b']', .. })));
        let teks: Vec<u8> = hasil
            .iter()
            .filter_map(|aksi| match aksi {
                AksiVt::Teks(byte) => Some(*byte),
                _ => None,
            })
            .collect();
        assert!(teks.windows(b"WAIFU_CMD_ACK_937".len()).any(|bagian| bagian == b"WAIFU_CMD_ACK_937"));
        for ukuran in 1..=data.len() {
            assert_eq!(urai(data, ukuran), hasil);
        }
    }
    #[test]
    fn fixture_live_independen_chunk() {
        let data = b"\x1b\x5b\x3f\x39\x30\x30\x31\x68\x1b\x5b\x3f\x31\x30\x30\x34\x68\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x32\x4a\x1b\x5b\x6d\x1b\x5b\x48\x57\x41\x49\x46\x55\x5f\x52\x45\x41\x44\x59\x0d\x0a\x1b\x5d\x30\x3b\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x5c\x74\x61\x72\x67\x65\x74\x5c\x64\x65\x62\x75\x67\x5c\x65\x78\x61\x6d\x70\x6c\x65\x73\x5c\x75\x6a\x69\x5f\x62\x61\x63\x6b\x65\x6e\x64\x5f\x63\x6f\x6e\x70\x74\x79\x5f\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2e\x65\x78\x65\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x38\x3b\x32\x35\x3b\x31\x30\x30\x74\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x3f\x39\x30\x30\x31\x6c\x1b\x5b\x3f\x31\x30\x30\x34\x6c\x1b\x5b\x48\x57\x41\x49\x46\x55\x5f\x52\x45\x41\x44\x59\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x57\x41\x49\x46\x55\x5f\x41\x43\x4b\x5f\x39\x33\x37\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x1b\x5b\x34\x3b\x31\x48\x1b\x5b\x3f\x32\x35\x68";
        let hasil = urai(data, data.len());
        assert!(!hasil.iter().any(|aksi| matches!(aksi, AksiVt::Gangguan(_))));
        assert!(hasil.contains(&AksiVt::Csi { isi: b"?9001".to_vec(), akhir: b'h' }));
        assert!(hasil.iter().any(|aksi| matches!(aksi, AksiVt::StringKontrol { jenis: b']', .. })));
        let teks: Vec<u8> = hasil
            .iter()
            .filter_map(|aksi| match aksi {
                AksiVt::Teks(byte) => Some(*byte),
                _ => None,
            })
            .collect();
        assert!(teks.windows(b"WAIFU_ACK_937".len()).any(|bagian| bagian == b"WAIFU_ACK_937"));
        for ukuran in 1..=data.len() {
            assert_eq!(urai(data, ukuran), hasil);
        }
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

#[cfg(test)]
mod utf8_tests {
    use super::*;
    fn urai(data: &[u8], ukuran: usize) -> Vec<AksiUnicode> {
        let mut parser = ParserUnicode::default();
        let mut hasil = Vec::new();
        for bagian in data.chunks(ukuran) {
            parser.proses(bagian, |aksi| hasil.push(aksi));
        }
        parser.selesai(|aksi| hasil.push(aksi));
        hasil
    }
    fn karakter(teks: &str) -> Vec<AksiUnicode> {
        teks.chars().map(AksiUnicode::Karakter).collect()
    }
    #[test]
    fn skalar_valid_semua_panjang() {
        let teks = "A\u{80}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}é日本😀";
        for ukuran in 1..=teks.len() {
            assert_eq!(urai(teks.as_bytes(), ukuran), karakter(teks));
        }
    }
    #[test]
    fn invalid_utf8_sesuai_lossy_std() {
        for data in [
            b"\xc0\xafZ".as_slice(),
            b"\xe0\x80\x80Z",
            b"\xed\xa0\x80Z",
            b"\xf4\x90\x80\x80Z",
            b"\xf5\x80\x80\x80Z",
            b"\xe2\x82A",
            b"\xf0\x9f\xc3\xa9",
            b"\x80\xbf\xff",
            b"\xf0\x9f\x92",
        ] {
            let harapan = karakter(&String::from_utf8_lossy(data));
            for ukuran in 1..=data.len() {
                assert_eq!(urai(data, ukuran), harapan);
            }
        }
    }
    #[test]
    fn c0_memutus_utf8() {
        assert_eq!(
            urai(b"\xe2\x82\n\xacA", 1),
            vec![
                AksiUnicode::Karakter('\u{fffd}'),
                AksiUnicode::Vt(AksiVt::Kontrol(10)),
                AksiUnicode::Karakter('\u{fffd}'),
                AksiUnicode::Karakter('A'),
            ]
        );
    }
    #[test]
    fn csi_memutus_utf8() {
        assert_eq!(
            urai(b"\xc3\x1b[31m\xa9", 1),
            vec![
                AksiUnicode::Karakter('\u{fffd}'),
                AksiUnicode::Vt(AksiVt::Csi { isi: b"31".to_vec(), akhir: b'm' }),
                AksiUnicode::Karakter('\u{fffd}'),
            ]
        );
    }
    #[test]
    fn string_kontrol_tetap_mentah() {
        assert_eq!(
            urai(b"\x1b]0;\xff\xc3\xa9\x07\xc3\xa9", 1),
            vec![
                AksiUnicode::Vt(AksiVt::StringKontrol { jenis: b']', isi: b"0;\xff\xc3\xa9".to_vec() }),
                AksiUnicode::Karakter('é'),
            ]
        );
    }
    #[test]
    fn eof_reset_idempoten() {
        let mut parser = ParserUnicode::default();
        let mut hasil = Vec::new();
        parser.proses(b"\xf0\x9f", |aksi| hasil.push(aksi));
        assert!(hasil.is_empty());
        parser.selesai(|aksi| hasil.push(aksi));
        parser.selesai(|aksi| hasil.push(aksi));
        parser.proses(b"Q", |aksi| hasil.push(aksi));
        assert_eq!(hasil, karakter("\u{fffd}Q"));
    }
    #[test]
    fn gangguan_lexical_memutus_utf8() {
        assert_eq!(
            urai(b"\xc3\x1b[12\x18\xa9", 1),
            vec![
                AksiUnicode::Karakter('\u{fffd}'),
                AksiUnicode::Vt(AksiVt::Gangguan(GangguanVt::Batal)),
                AksiUnicode::Karakter('\u{fffd}'),
            ]
        );
    }
    #[test]
    fn del_dan_escape_memutus_utf8() {
        assert_eq!(urai(b"\xc3\x7f\xa9", 1), karakter("\u{fffd}\u{fffd}"));
        let mut parser = ParserUnicode::default();
        let mut hasil = Vec::new();
        parser.proses(b"\xc3\x1b", |aksi| hasil.push(aksi));
        assert_eq!(hasil, karakter("\u{fffd}"));
        parser.selesai(|aksi| hasil.push(aksi));
        assert_eq!(
            hasil,
            vec![AksiUnicode::Karakter('\u{fffd}'), AksiUnicode::Vt(AksiVt::Gangguan(GangguanVt::TidakLengkap)),]
        );
    }
    #[test]
    fn fixture_native_unicode_independen_chunk() {
        let cmd = b"\x1b\x5b\x3f\x39\x30\x30\x31\x68\x1b\x5b\x3f\x31\x30\x30\x34\x68\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x32\x4a\x1b\x5b\x6d\x1b\x5b\x48\x1b\x5d\x30\x3b\x43\x3a\x5c\x57\x49\x4e\x44\x4f\x57\x53\x5c\x53\x79\x73\x74\x65\x6d\x33\x32\x5c\x63\x6d\x64\x2e\x65\x78\x65\x20\x2d\x20\x65\x63\x68\x6f\x20\x20\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x52\x45\x41\x44\x59\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x3f\x32\x35\x6c\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x52\x45\x41\x44\x59\x1b\x5b\x33\x3b\x31\x48\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x3e\x66\x6f\x72\x20\x25\x69\x20\x69\x6e\x20\x28\x39\x33\x37\x29\x20\x64\x6f\x20\x40\x65\x63\x68\x6f\x20\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x41\x43\x4b\x5f\x25\x69\x0d\x0a\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x41\x43\x4b\x5f\x39\x33\x37\x1b\x5b\x36\x3b\x31\x48\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x3e\x1b\x5d\x30\x3b\x43\x3a\x5c\x57\x49\x4e\x44\x4f\x57\x53\x5c\x53\x79\x73\x74\x65\x6d\x33\x32\x5c\x63\x6d\x64\x2e\x65\x78\x65\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x3f\x39\x30\x30\x31\x6c\x1b\x5b\x3f\x31\x30\x30\x34\x6c\x65\x78\x69\x74\x20\x37\x0d\x0a";
        let live = b"\x1b\x5b\x3f\x39\x30\x30\x31\x68\x1b\x5b\x3f\x31\x30\x30\x34\x68\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x32\x4a\x1b\x5b\x6d\x1b\x5b\x48\x57\x41\x49\x46\x55\x5f\x52\x45\x41\x44\x59\x0d\x0a\x1b\x5d\x30\x3b\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x5c\x74\x61\x72\x67\x65\x74\x5c\x64\x65\x62\x75\x67\x5c\x65\x78\x61\x6d\x70\x6c\x65\x73\x5c\x75\x6a\x69\x5f\x62\x61\x63\x6b\x65\x6e\x64\x5f\x63\x6f\x6e\x70\x74\x79\x5f\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2e\x65\x78\x65\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x38\x3b\x32\x35\x3b\x31\x30\x30\x74\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x3f\x39\x30\x30\x31\x6c\x1b\x5b\x3f\x31\x30\x30\x34\x6c\x1b\x5b\x48\x57\x41\x49\x46\x55\x5f\x52\x45\x41\x44\x59\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x57\x41\x49\x46\x55\x5f\x41\x43\x4b\x5f\x39\x33\x37\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x1b\x5b\x34\x3b\x31\x48\x1b\x5b\x3f\x32\x35\x68";
        for data in [cmd.as_slice(), live.as_slice()] {
            let mut parser = ParserVt::default();
            let mut harapan = Vec::new();
            let mut terima = |aksi| match aksi {
                AksiVt::Teks(byte) => {
                    assert!(byte.is_ascii());
                    harapan.push(AksiUnicode::Karakter(char::from(byte)));
                }
                lainnya => harapan.push(AksiUnicode::Vt(lainnya)),
            };
            parser.proses(data, &mut terima);
            parser.selesai(terima);
            for ukuran in 1..=data.len() {
                assert_eq!(urai(data, ukuran), harapan);
            }
        }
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

#[cfg(test)]
mod semantik_tests {
    use super::*;
    use AksiSemantik::*;
    fn urai(data: &[u8], ukuran: usize) -> Vec<AksiSemantik> {
        let mut parser = ParserSemantik::default();
        let mut hasil = Vec::new();
        for bagian in data.chunks(ukuran) {
            parser.proses(bagian, |aksi| hasil.push(aksi));
        }
        parser.selesai(|aksi| hasil.push(aksi));
        hasil
    }
    fn csi_mentah(isi: &[u8], akhir: u8) -> AksiSemantik {
        BelumDidukung(AksiVt::Csi { isi: isi.to_vec(), akhir })
    }
    #[test]
    fn rel001b_permintaan_perangkat() {
        let data = b"\x1b[5n\x1b[6n\x1b[c\x1b[0c\x1bc";
        for ukuran in 1..=data.len() {
            assert_eq!(
                urai(data, ukuran),
                vec![StatusPerangkat(5), StatusPerangkat(6), AtributPerangkat, AtributPerangkat, ResetTerminal]
            );
        }
    }
    #[test]
    fn rel001b_permintaan_invalid() {
        for (isi, akhir) in
            [(b"0".as_slice(), b'n'), (b"7", b'n'), (b"6;1", b'n'), (b"?6", b'n'), (b"1", b'c'), (b">0", b'c')]
        {
            assert_eq!(terjemahkan(AksiUnicode::Vt(AksiVt::Csi { isi: isi.to_vec(), akhir })), csi_mentah(isi, akhir));
        }
    }
    #[test]
    fn karakter_dan_c0() {
        assert_eq!(
            urai("é\x07\x08\t\n\x0b\x0c\r".as_bytes(), 1),
            vec![Karakter('é'), Bel, Mundur, Tab, TurunBaris, TurunBaris, TurunBaris, KembaliKolom,]
        );
    }
    #[test]
    fn gerak_dan_default() {
        assert_eq!(
            urai(b"\x1b[A\x1b[0B\x1b[9C\x1b[65535D", 1),
            vec![
                Gerak { baris: -1, kolom: 0 },
                Gerak { baris: 1, kolom: 0 },
                Gerak { baris: 0, kolom: 9 },
                Gerak { baris: 0, kolom: -65535 },
            ]
        );
    }
    #[test]
    fn rel001a_operasi_csi() {
        let data = b"\x1b[@\x1b[0P\x1b[65535X\x1b[2L\x1b[M\x1b[3G\x1b[4d";
        let expected = vec![
            SisipKarakter(1),
            BuangKarakter(1),
            KosongKarakter(65535),
            SisipBaris(2),
            BuangBaris(1),
            PosisiKolom(3),
            PosisiBaris(4),
        ];
        for ukuran in 1..=data.len() {
            assert_eq!(urai(data, ukuran), expected);
        }
        for akhir in b"@PXL MGd".iter().copied().filter(|&c| c != b' ') {
            for isi in [b"1;2".as_slice(), b"65536", b"?1", b"1 "] {
                assert_eq!(urai(&[b"\x1b[", isi, &[akhir]].concat(), 1), vec![csi_mentah(isi, akhir)]);
            }
        }
    }
    #[test]
    fn posisi_satu_basis() {
        assert_eq!(
            urai(b"\x1b[H\x1b[3H\x1b[0;4f\x1b[;0H", 2),
            vec![
                Posisi { baris: 1, kolom: 1 },
                Posisi { baris: 3, kolom: 1 },
                Posisi { baris: 1, kolom: 4 },
                Posisi { baris: 1, kolom: 1 },
            ]
        );
    }
    #[test]
    fn margin_vertikal_parameter() {
        assert_eq!(
            urai(b"\x1b[r\x1b[2r\x1b[;4r\x1b[0;0r", 1),
            vec![
                MarginVertikal { atas: None, bawah: None },
                MarginVertikal { atas: Some(2), bawah: None },
                MarginVertikal { atas: None, bawah: Some(4) },
                MarginVertikal { atas: Some(0), bawah: Some(0) },
            ]
        );
    }
    #[test]
    fn margin_vertikal_sintaks_invalid() {
        for isi in [b"1;2;3".as_slice(), b"?2", b"65536", b"2 "] {
            assert_eq!(urai(&[b"\x1b[", isi, b"r"].concat(), 1), vec![csi_mentah(isi, b'r')]);
        }
    }
    #[test]
    fn hapus_dan_rendisi() {
        assert_eq!(
            urai(b"\x1b[J\x1b[3J\x1b[2K\x1b[m\x1b[1;38;2;1;2;3m\x1b[38;2;;0;3m", 1),
            vec![
                HapusLayar(0),
                HapusRiwayat,
                HapusBaris(2),
                Rendisi(vec![None]),
                Rendisi(vec![Some(1), Some(38), Some(2), Some(1), Some(2), Some(3)]),
                Rendisi(vec![Some(38), Some(2), None, Some(0), Some(3)]),
            ]
        );
    }
    #[test]
    fn mode_privat_tidak_mengubah_state() {
        assert_eq!(
            urai(b"\x1b[?25;1004h\x1b[?9001l", 1),
            vec![ModePrivat { kode: vec![25, 1004], aktif: true }, ModePrivat { kode: vec![9001], aktif: false },]
        );
    }
    #[test]
    fn escape_dan_judul() {
        assert_eq!(
            urai("\x1bD\x1bM\x1b7\x1b8\x1b]2;日本;A\x07\x1b]0;\x1b\\".as_bytes(), 1),
            vec![
                Indeks,
                IndeksBalik,
                SimpanKursor,
                PulihkanKursor,
                Judul { kode: 2, teks: "日本;A".to_owned() },
                Judul { kode: 0, teks: String::new() },
            ]
        );
    }
    #[test]
    fn parameter_invalid_tidak_dieksekusi() {
        for (isi, akhir) in [
            (b"65536".as_slice(), b'A'),
            (b"1;2", b'A'),
            (b"?2", b'J'),
            (b"4", b'J'),
            (b"3", b'K'),
            (b"38:2:1:2:3", b'm'),
            (b"?;25", b'h'),
            (b"?0", b'l'),
            (b"1 ", b'H'),
            (b"8;25;100", b't'),
        ] {
            assert_eq!(terjemahkan(AksiUnicode::Vt(AksiVt::Csi { isi: isi.to_vec(), akhir })), csi_mentah(isi, akhir));
        }
        let isi = vec![b';'; 32];
        assert_eq!(terjemahkan(AksiUnicode::Vt(AksiVt::Csi { isi: isi.clone(), akhir: b'm' })), csi_mentah(&isi, b'm'));
    }
    #[test]
    fn string_tidak_didukung_tetap_mentah() {
        for isi in [b"52;c;YWJj".as_slice(), b"8;;https://example.com", b"2;\xff", b"0;\x01"] {
            let aksi = AksiVt::StringKontrol { jenis: b']', isi: isi.to_vec() };
            assert_eq!(terjemahkan(AksiUnicode::Vt(aksi.clone())), BelumDidukung(aksi));
        }
        let aksi = AksiVt::StringKontrol { jenis: b'P', isi: b"q123".to_vec() };
        assert_eq!(terjemahkan(AksiUnicode::Vt(aksi.clone())), BelumDidukung(aksi));
    }
    #[test]
    fn gangguan_dan_eof() {
        assert_eq!(
            urai(b"\x1b[12\x18\xc3\x1b[", 1),
            vec![Gangguan(GangguanVt::Batal), Karakter('\u{fffd}'), Gangguan(GangguanVt::TidakLengkap),]
        );
        let mut parser = ParserSemantik::default();
        let mut hasil = Vec::new();
        parser.proses(b"\xc3", |aksi| hasil.push(aksi));
        parser.selesai(|aksi| hasil.push(aksi));
        parser.selesai(|aksi| hasil.push(aksi));
        assert_eq!(hasil, vec![Karakter('\u{fffd}')]);
    }
    #[test]
    fn fixture_native_semantik_independen_chunk() {
        let cmd = b"\x1b\x5b\x3f\x39\x30\x30\x31\x68\x1b\x5b\x3f\x31\x30\x30\x34\x68\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x32\x4a\x1b\x5b\x6d\x1b\x5b\x48\x1b\x5d\x30\x3b\x43\x3a\x5c\x57\x49\x4e\x44\x4f\x57\x53\x5c\x53\x79\x73\x74\x65\x6d\x33\x32\x5c\x63\x6d\x64\x2e\x65\x78\x65\x20\x2d\x20\x65\x63\x68\x6f\x20\x20\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x52\x45\x41\x44\x59\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x3f\x32\x35\x6c\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x52\x45\x41\x44\x59\x1b\x5b\x33\x3b\x31\x48\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x3e\x66\x6f\x72\x20\x25\x69\x20\x69\x6e\x20\x28\x39\x33\x37\x29\x20\x64\x6f\x20\x40\x65\x63\x68\x6f\x20\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x41\x43\x4b\x5f\x25\x69\x0d\x0a\x57\x41\x49\x46\x55\x5f\x43\x4d\x44\x5f\x41\x43\x4b\x5f\x39\x33\x37\x1b\x5b\x36\x3b\x31\x48\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x3e\x1b\x5d\x30\x3b\x43\x3a\x5c\x57\x49\x4e\x44\x4f\x57\x53\x5c\x53\x79\x73\x74\x65\x6d\x33\x32\x5c\x63\x6d\x64\x2e\x65\x78\x65\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x3f\x39\x30\x30\x31\x6c\x1b\x5b\x3f\x31\x30\x30\x34\x6c\x65\x78\x69\x74\x20\x37\x0d\x0a";
        let live = b"\x1b\x5b\x3f\x39\x30\x30\x31\x68\x1b\x5b\x3f\x31\x30\x30\x34\x68\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x32\x4a\x1b\x5b\x6d\x1b\x5b\x48\x57\x41\x49\x46\x55\x5f\x52\x45\x41\x44\x59\x0d\x0a\x1b\x5d\x30\x3b\x45\x3a\x5c\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2d\x74\x65\x72\x6d\x69\x6e\x61\x6c\x5c\x74\x61\x72\x67\x65\x74\x5c\x64\x65\x62\x75\x67\x5c\x65\x78\x61\x6d\x70\x6c\x65\x73\x5c\x75\x6a\x69\x5f\x62\x61\x63\x6b\x65\x6e\x64\x5f\x63\x6f\x6e\x70\x74\x79\x5f\x77\x61\x69\x66\x75\x6a\x61\x68\x61\x74\x2e\x65\x78\x65\x07\x1b\x5b\x3f\x32\x35\x68\x1b\x5b\x38\x3b\x32\x35\x3b\x31\x30\x30\x74\x1b\x5b\x3f\x32\x35\x6c\x1b\x5b\x3f\x39\x30\x30\x31\x6c\x1b\x5b\x3f\x31\x30\x30\x34\x6c\x1b\x5b\x48\x57\x41\x49\x46\x55\x5f\x52\x45\x41\x44\x59\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x57\x41\x49\x46\x55\x5f\x41\x43\x4b\x5f\x39\x33\x37\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x0d\x0a\x1b\x5b\x4b\x1b\x5b\x34\x3b\x31\x48\x1b\x5b\x3f\x32\x35\x68";
        for data in [cmd.as_slice(), live.as_slice()] {
            let hasil = urai(data, data.len());
            assert!(hasil.contains(&ModePrivat { kode: vec![9001], aktif: true }));
            assert!(hasil.contains(&HapusLayar(2)));
            assert!(hasil.contains(&Rendisi(vec![None])));
            assert!(hasil.iter().any(|aksi| matches!(aksi, Judul { kode: 0, .. })));
            assert!(!hasil.iter().any(|aksi| matches!(aksi, Gangguan(_))));
            for ukuran in 1..=data.len() {
                assert_eq!(urai(data, ukuran), hasil);
            }
        }
        assert!(urai(live, 1).contains(&csi_mentah(b"8;25;100", b't')));
        for (data, penanda) in [(cmd.as_slice(), "WAIFU_CMD_ACK_937"), (live.as_slice(), "WAIFU_ACK_937")] {
            let teks: String = urai(data, 1)
                .into_iter()
                .filter_map(|aksi| match aksi {
                    Karakter(karakter) => Some(karakter),
                    _ => None,
                })
                .collect();
            assert!(teks.contains(penanda));
        }
    }
}

#[cfg(test)]
mod rel002c_vt_tests {
    use super::*;
    #[test]
    fn rel002c_vt_osc7_batas_khusus_shell() {
        let mut data = b"\x1b]7;".to_vec();
        data.extend(std::iter::repeat_n(b'x', BATAS_OSC7_SHELL - 2));
        data.push(7);
        let mut hasil = Vec::new();
        ParserVt::default().proses(&data, |aksi| hasil.push(aksi));
        assert_eq!(hasil, vec![AksiVt::Gangguan(GangguanVt::TerlaluPanjang)]);
        hasil.clear();
        ParserVt::untuk_integrasi_shell().proses(&data, |aksi| hasil.push(aksi));
        assert!(
            matches!(hasil.as_slice(), [AksiVt::StringKontrol { jenis: b']', isi }] if isi.len() == BATAS_OSC7_SHELL)
        );
        data.insert(data.len() - 1, b'x');
        data.extend_from_slice(b"\x1b]133;A\x07");
        hasil.clear();
        ParserVt::untuk_integrasi_shell().proses(&data, |aksi| hasil.push(aksi));
        assert_eq!(
            hasil,
            vec![
                AksiVt::Gangguan(GangguanVt::TerlaluPanjang),
                AksiVt::StringKontrol { jenis: b']', isi: b"133;A".to_vec() }
            ]
        );
    }
    #[test]
    fn rel002c_vt_batas_lain_tidak_berubah() {
        for (awal, akhir) in [
            (b"\x1b]133;".as_slice(), b"\x07".as_slice()),
            (b"\x1bP".as_slice(), b"\x1b\\".as_slice()),
            (b"\x1b[".as_slice(), b"m".as_slice()),
        ] {
            let mut data = awal.to_vec();
            data.extend(std::iter::repeat_n(b'1', BATAS_PAYLOAD + 1));
            data.extend_from_slice(akhir);
            let mut hasil = Vec::new();
            ParserVt::untuk_integrasi_shell().proses(&data, |aksi| hasil.push(aksi));
            assert_eq!(hasil, vec![AksiVt::Gangguan(GangguanVt::TerlaluPanjang)]);
        }
    }
}

#[path = "mesin_vt.rs"]
mod mesin_vt;
pub use mesin_vt::{IdentitasBatasVt, ModeVt, SelVt, WaifujahatVT, WarnaVt};
