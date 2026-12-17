/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Shell integration
 * Purpose : Parses OSC 133 lifecycle and OSC 7 working directory sequences
 */

use std::path::{Path, PathBuf};
use super::parser_vt::{AksiVt, ParserVt};
mod direktori;
use direktori::uraikan_direktori;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenandaShell {
    AwalPrompt,
    AwalInput,
    AwalKeluaran,
    PerintahSelesai(Option<i32>),
}

#[derive(Default)]
struct PenerimaPenanda {
    penanda: Vec<PenandaShell>,
    direktori: Option<PathBuf>,
}

impl PenerimaPenanda {
    fn tangani_direktori(&mut self, parameter: &[&[u8]]) {
        if parameter.len() != 2 {
            return;
        }
        if let Some(direktori) = uraikan_direktori(parameter[1]) {
            self.direktori = Some(direktori);
        }
    }
    fn tangani_penanda_shell(&mut self, parameter: &[&[u8]]) {
        let Some(kode) = parameter.get(1) else {
            return;
        };
        let penanda = match *kode {
            b"A" => PenandaShell::AwalPrompt,
            b"B" => PenandaShell::AwalInput,
            b"C" => PenandaShell::AwalKeluaran,
            b"D" => {
                let kode_keluar = match parameter.get(2) {
                    Some(nilai) => {
                        let Some(kode) = std::str::from_utf8(nilai).ok().and_then(|teks| teks.parse::<i32>().ok())
                        else {
                            return;
                        };
                        Some(kode)
                    }
                    None => None,
                };
                PenandaShell::PerintahSelesai(kode_keluar)
            }
            _ => return,
        };
        self.penanda.push(penanda);
    }
}

impl PenerimaPenanda {
    fn tangani_aksi(&mut self, aksi: AksiVt) {
        let AksiVt::StringKontrol { jenis: b']', isi } = aksi else {
            return;
        };
        let parameter: Vec<&[u8]> = isi.splitn(4, |byte| *byte == b';').collect();
        match parameter.first().copied() {
            Some(b"7") => {
                self.tangani_direktori(&parameter);
            }
            Some(b"133") => {
                self.tangani_penanda_shell(&parameter);
            }
            _ => {}
        }
    }
}

pub struct ParserIntegrasiShell {
    parser: ParserVt,
    direktori_terakhir: Option<PathBuf>,
}

impl ParserIntegrasiShell {
    pub fn baru() -> Self {
        Self { parser: ParserVt::untuk_integrasi_shell(), direktori_terakhir: None }
    }
    pub fn terima(&mut self, data: &[u8]) -> Vec<PenandaShell> {
        let mut penerima = PenerimaPenanda::default();
        self.parser.proses(data, |aksi| penerima.tangani_aksi(aksi));
        if let Some(direktori) = penerima.direktori {
            self.direktori_terakhir = Some(direktori);
        }
        penerima.penanda
    }
    pub fn terima_dengan_posisi(&mut self, data: &[u8]) -> Vec<(usize, PenandaShell)> {
        let mut hasil = Vec::new();
        let mut penerima = PenerimaPenanda::default();
        for (indeks, byte) in data.iter().enumerate() {
            self.parser.proses(std::slice::from_ref(byte), |aksi| {
                penerima.tangani_aksi(aksi);
            });
            hasil.extend(penerima.penanda.drain(..).map(|penanda| (indeks + 1, penanda)));
        }
        if let Some(direktori) = penerima.direktori {
            self.direktori_terakhir = Some(direktori);
        }
        hasil
    }
    pub fn direktori_terakhir(&self) -> Option<&Path> {
        self.direktori_terakhir.as_deref()
    }
}

#[cfg(test)]
mod rel002c_tests {
    use super::*;
    #[test]
    fn rel002c_shell_offset_st_tepat() {
        let mut parser = ParserIntegrasiShell::baru();
        let data = b"\x1b]133;A\x1b\\PROMPT\x1b]133;B\x07INPUT";
        assert_eq!(
            parser.terima_dengan_posisi(data),
            vec![(9, PenandaShell::AwalPrompt), (23, PenandaShell::AwalInput)]
        );
    }
    #[test]
    fn rel002c_shell_semua_batas_fragmentasi() {
        let data = b"\x1b]133;C\x07hasil\x1b]133;D;-7\x1b\\prompt";
        let mut utuh = ParserIntegrasiShell::baru();
        let acuan = utuh.terima_dengan_posisi(data);
        assert_eq!(acuan.len(), 2);
        for batas in 0..=data.len() {
            let mut parser = ParserIntegrasiShell::baru();
            let mut hasil = parser.terima_dengan_posisi(&data[..batas]);
            hasil.extend(
                parser
                    .terima_dengan_posisi(&data[batas..])
                    .into_iter()
                    .map(|(posisi, penanda)| (posisi + batas, penanda)),
            );
            assert_eq!(hasil, acuan);
        }
    }
    #[test]
    fn rel002c_shell_payload_asing_dan_batal() {
        let mut parser = ParserIntegrasiShell::baru();
        assert!(parser.terima(b"\x1bP\x1b]133;A\x1b\\\x1b]133;C\x18").is_empty());
        assert_eq!(parser.terima(b"\x1b]133;D;7\x07"), vec![PenandaShell::PerintahSelesai(Some(7))]);
    }
    #[test]
    fn rel002c_shell_uri_panjang() {
        let mut parser = ParserIntegrasiShell::baru();
        let jalur = (0..16).map(|_| "a".repeat(100)).collect::<Vec<_>>().join("/");
        let data = format!("\x1b]7;file:///E:/{jalur}\x07");
        assert!(data.len() > 1024);
        for bagian in data.as_bytes().chunks(17) {
            assert!(parser.terima(bagian).is_empty());
        }
        let harapan = PathBuf::from(format!("E:\\{}", jalur.replace('/', "\\")));
        assert_eq!(parser.direktori_terakhir(), Some(harapan.as_path()));
    }
    #[test]
    fn rel002c_shell_uri_berlebih_dan_pemulihan() {
        let mut parser = ParserIntegrasiShell::baru();
        parser.terima(b"\x1b]7;file:///E:/Projects\x07");
        let awal = parser.direktori_terakhir().unwrap().to_path_buf();
        let data = format!("\x1b]7;file:///E:/{}\x07\x1b]133;B\x07", "x".repeat(32 * 1024));
        assert_eq!(parser.terima(data.as_bytes()), vec![PenandaShell::AwalInput]);
        assert_eq!(parser.direktori_terakhir(), Some(awal.as_path()));
    }
}

#[cfg(test)]
mod pengujian_posisi_penanda {
    use super::{ParserIntegrasiShell, PenandaShell};
    #[test]
    fn offset_penanda_tunggal_berhenti_sebelum_teks_prompt() {
        let mut parser = ParserIntegrasiShell::baru();
        let awal = b"\x1b]133;A\x07";
        let data = b"\x1b]133;A\x07PS C:\\>";
        assert_eq!(parser.terima_dengan_posisi(data), vec![(awal.len(), PenandaShell::AwalPrompt)]);
    }
    #[test]
    fn beberapa_penanda_mempertahankan_urutan_dan_offset() {
        let mut parser = ParserIntegrasiShell::baru();
        let awal = b"\x1b]133;C\x07";
        let output = b"hasil\r\n";
        let akhir = b"\x1b]133;D;7\x07";
        let data = [awal.as_slice(), output.as_slice(), akhir.as_slice(), b"\x1b]133;A\x07", b"PS C:\\>"].concat();
        let posisi_akhir = awal.len() + output.len() + akhir.len();
        assert_eq!(
            parser.terima_dengan_posisi(&data),
            vec![
                (awal.len(), PenandaShell::AwalKeluaran),
                (posisi_akhir, PenandaShell::PerintahSelesai(Some(7))),
                (posisi_akhir + b"\x1b]133;A\x07".len(), PenandaShell::AwalPrompt),
            ]
        );
    }
    #[test]
    fn penanda_terfragmentasi_memakai_offset_potongan_terakhir() {
        let mut parser = ParserIntegrasiShell::baru();
        assert!(parser.terima_dengan_posisi(b"\x1b]133;").is_empty());
        assert!(parser.terima_dengan_posisi(b"D;").is_empty());
        assert_eq!(parser.terima_dengan_posisi(b"7\x07PS C:\\>"), vec![(2, PenandaShell::PerintahSelesai(Some(7)))]);
    }
    #[test]
    fn output_unicode_dan_ansi_biasa_tidak_membuat_penanda() {
        let mut parser = ParserIntegrasiShell::baru();
        assert!(parser.terima_dengan_posisi("\x1b[31mTerminal 日本語 ✓\x1b[0m\r\n".as_bytes()).is_empty());
    }
    #[test]
    fn offset_menghitung_byte_bukan_jumlah_karakter() {
        let mut parser = ParserIntegrasiShell::baru();
        let output = "日本語 ✓\r\n";
        let penanda = "\x1b]133;D;0\x07";
        let data = format!("{output}{penanda}PS C:\\>");
        assert_eq!(
            parser.terima_dengan_posisi(data.as_bytes()),
            vec![(output.len() + penanda.len(), PenandaShell::PerintahSelesai(Some(0)))]
        );
    }
    #[test]
    fn terminator_st_tetap_menghasilkan_penanda() {
        let mut parser = ParserIntegrasiShell::baru();
        let penanda = b"\x1b]133;A\x1b\\";
        let data = b"\x1b]133;A\x1b\\PS C:\\>";
        let hasil = parser.terima_dengan_posisi(data);
        assert_eq!(hasil.len(), 1);
        assert_eq!(hasil[0].1, PenandaShell::AwalPrompt);
        assert!(hasil[0].0 >= penanda.len() - 1);
        assert!(hasil[0].0 <= penanda.len());
    }
    #[test]
    fn parser_lama_dan_parser_posisional_menghasilkan_penanda_sama() {
        let mut parser_lama = ParserIntegrasiShell::baru();
        let mut parser_baru = ParserIntegrasiShell::baru();
        let data = b"\x1b]133;A\x07PS C:\\>\
            \x1b]133;B\x07Get-Date\r\n\
            \x1b]133;C\x07hasil\r\n\
            \x1b]133;D;0\x07";
        let penanda_lama = parser_lama.terima(data);
        let penanda_baru: Vec<_> =
            parser_baru.terima_dengan_posisi(data).into_iter().map(|(_, penanda)| penanda).collect();
        assert_eq!(penanda_lama, penanda_baru);
    }
}
