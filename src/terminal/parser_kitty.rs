/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Kitty protocol parser
 * Purpose: Parses keyboard protocol negotiation sequences
 */

use super::protokol_keyboard::PengaturanModeKitty;
use super::parser_vt::{AksiVt, ParserVt, parameter_semantik};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerintahModeKitty {
    Tanya,
    Dorong(u16),
    Keluarkan(usize),
    Atur(u16, PengaturanModeKitty),
    Reset,
    PeralihanLayar,
}

fn perintah_kitty(aksi: AksiVt) -> Option<PerintahModeKitty> {
    let (isi, akhir) = match aksi {
        AksiVt::Escape { antara, akhir: b'c' } if antara.is_empty() => {
            return Some(PerintahModeKitty::Reset);
        }
        AksiVt::Csi { isi, akhir } => (isi, akhir),
        _ => return None,
    };
    let (&awalan, parameter) = isi.split_first()?;
    let parameter = parameter_semantik(parameter)?;
    if matches!(akhir, b'h' | b'l') && awalan == b'?' {
        return parameter
            .iter()
            .any(|nilai| matches!(nilai, Some(47 | 1047 | 1049)))
            .then_some(PerintahModeKitty::PeralihanLayar);
    }
    if akhir != b'u' || parameter.len() > 2 {
        return None;
    }
    let pertama = parameter.first().copied().flatten().unwrap_or(0);
    let kedua = parameter.get(1).map(|nilai| nilai.unwrap_or(0));
    match awalan {
        b'?' if pertama == 0 && kedua.is_none() => Some(PerintahModeKitty::Tanya),
        b'>' if kedua.is_none() => Some(PerintahModeKitty::Dorong(pertama)),
        b'<' if kedua.is_none() => Some(PerintahModeKitty::Keluarkan(usize::from(pertama.max(1)))),
        b'=' => {
            let pengaturan = match kedua.unwrap_or(1) {
                0 | 1 => PengaturanModeKitty::Ganti,
                2 => PengaturanModeKitty::Tambah,
                3 => PengaturanModeKitty::Hapus,
                _ => return None,
            };
            Some(PerintahModeKitty::Atur(pertama, pengaturan))
        }
        _ => None,
    }
}

pub struct ParserModeKitty {
    parser: ParserVt,
}

impl ParserModeKitty {
    pub fn baru() -> Self {
        Self { parser: ParserVt::default() }
    }
    pub fn terima(&mut self, data: &[u8]) -> (usize, Option<PerintahModeKitty>) {
        for (indeks, byte) in data.iter().enumerate() {
            let mut perintah = None;
            self.parser.proses(std::slice::from_ref(byte), |aksi| {
                if let Some(hasil) = perintah_kitty(aksi) {
                    perintah = Some(hasil);
                }
            });
            if perintah.is_some() {
                return (indeks + 1, perintah);
            }
        }
        (data.len(), None)
    }
}

#[cfg(test)]
mod rel002b_tests {
    use super::*;
    #[test]
    fn rel002b_kitty_payload_bukan_perintah() {
        let mut parser = ParserModeKitty::baru();
        let data = b"\x1b]0;\x1b[>3u\x07\x1b[?u";
        assert_eq!(parser.terima(data), (data.len(), Some(PerintahModeKitty::Tanya)));
    }
    #[test]
    fn rel002b_kitty_parameter_invalid_dan_pemulihan() {
        let mut parser = ParserModeKitty::baru();
        for data in [b"\x1b[>65536u".as_slice(), b"\x1b[>1:2u", b"\x1b[>1;2;3u", b"\x1b[>1 u"] {
            assert_eq!(parser.terima(data), (data.len(), None));
        }
        assert_eq!(parser.terima(b"\x1b[?25;1049hrest"), (11, Some(PerintahModeKitty::PeralihanLayar)));
        assert_eq!(parser.terima(b"\x1b[>2u"), (5, Some(PerintahModeKitty::Dorong(2))));
    }
}
