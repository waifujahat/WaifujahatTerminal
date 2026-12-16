/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Win32 input mode
 * Purpose: Tracks Win32 keyboard protocol negotiation
 */

use super::parser_vt::{AksiVt, ParserVt, parameter_semantik};

const MODE_INPUT_WIN32: u16 = 9001;

#[derive(Default)]
struct PenerimaModeWin32 {
    aktif: bool,
    generasi: u64,
}

impl PenerimaModeWin32 {
    fn atur(&mut self, aktif: bool) {
        if self.aktif != aktif {
            self.aktif = aktif;
            self.generasi = self.generasi.wrapping_add(1);
        }
    }
    fn terima(&mut self, aksi: AksiVt) {
        match aksi {
            AksiVt::Csi { isi, akhir } if matches!(akhir, b'h' | b'l') => {
                let Some(parameter) = isi.strip_prefix(b"?").and_then(parameter_semantik) else {
                    return;
                };
                if parameter.contains(&Some(MODE_INPUT_WIN32)) {
                    self.atur(akhir == b'h');
                }
            }
            AksiVt::Escape { antara, akhir: b'c' } if antara.is_empty() => self.atur(false),
            _ => {}
        }
    }
}

#[derive(Default)]
pub struct ModeInputWin32 {
    parser: ParserVt,
    penerima: PenerimaModeWin32,
}

impl ModeInputWin32 {
    pub fn baru() -> Self { Self::default() }
    pub fn terima(&mut self, data: &[u8]) {
        let penerima = &mut self.penerima;
        self.parser.proses(data, |aksi| penerima.terima(aksi));
    }
    pub fn aktif(&self) -> bool { self.penerima.aktif }
    pub fn generasi(&self) -> u64 { self.penerima.generasi }
}
