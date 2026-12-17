/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Pending PTY messages
 * Purpose: Preserves event order while terminal output is deferred
 */

use std::collections::VecDeque;
use super::PesanTerminal;

#[derive(Default)]
pub struct AntreanPesanTerminal {
    tertunda: VecDeque<PesanTerminal>,
}

impl AntreanPesanTerminal {
    pub fn ada_tertunda(&self) -> bool {
        !self.tertunda.is_empty()
    }
    pub fn ambil(&mut self, sumber: impl FnOnce() -> Option<PesanTerminal>) -> Option<PesanTerminal> {
        self.tertunda.pop_front().or_else(sumber)
    }
    pub fn tunda(&mut self, pesan: PesanTerminal) {
        self.tertunda.push_back(pesan);
    }
    pub fn tunda_di_depan(&mut self, pesan: PesanTerminal) {
        self.tertunda.push_front(pesan);
    }
}

#[cfg(test)]
mod pengujian {
    use super::*;
    #[test]
    fn pesan_tertunda_didahulukan_sebelum_sumber() {
        let mut antrean = AntreanPesanTerminal::default();
        antrean.tunda(PesanTerminal::Keluaran(b"pertama".to_vec()));
        let mut sumber_dibaca = false;
        let pesan = antrean.ambil(|| {
            sumber_dibaca = true;
            Some(PesanTerminal::Keluaran(b"kedua".to_vec()))
        });
        assert!(matches!(
            pesan,
            Some(PesanTerminal::Keluaran(data)) if data == b"pertama"
        ));
        assert!(!sumber_dibaca);
        assert!(!antrean.ada_tertunda());
    }
    #[test]
    fn beberapa_pesan_tertunda_tidak_tertimpa() {
        let mut antrean = AntreanPesanTerminal::default();
        antrean.tunda(PesanTerminal::Keluaran(b"pertama".to_vec()));
        antrean.tunda(PesanTerminal::Keluaran(b"kedua".to_vec()));
        assert!(matches!(
            antrean.ambil(|| None),
            Some(PesanTerminal::Keluaran(data)) if data == b"pertama"
        ));
        assert!(matches!(
            antrean.ambil(|| None),
            Some(PesanTerminal::Keluaran(data)) if data == b"kedua"
        ));
        assert!(!antrean.ada_tertunda());
    }
    #[test]
    fn keluaran_kesalahan_dan_berakhir_tetap_berurutan() {
        let mut antrean = AntreanPesanTerminal::default();
        antrean.tunda(PesanTerminal::Keluaran(b"output".to_vec()));
        antrean.tunda(PesanTerminal::Kesalahan("gagal".to_owned()));
        antrean.tunda(PesanTerminal::Berakhir);
        assert!(matches!(
            antrean.ambil(|| None),
            Some(PesanTerminal::Keluaran(data)) if data == b"output"
        ));
        assert!(matches!(
            antrean.ambil(|| None),
            Some(PesanTerminal::Kesalahan(pesan)) if pesan == "gagal"
        ));
        assert!(matches!(antrean.ambil(|| None), Some(PesanTerminal::Berakhir)));
        assert!(antrean.ambil(|| None).is_none());
    }
    #[test]
    fn penundaan_ulang_mempertahankan_urutan() {
        let mut antrean = AntreanPesanTerminal::default();
        antrean.tunda(PesanTerminal::Keluaran(b"pertama".to_vec()));
        antrean.tunda(PesanTerminal::Keluaran(b"kedua".to_vec()));
        antrean.tunda(PesanTerminal::Berakhir);
        let pertama = antrean.ambil(|| None).unwrap();
        antrean.tunda_di_depan(pertama);
        assert!(matches!(
            antrean.ambil(|| None),
            Some(PesanTerminal::Keluaran(data)) if data == b"pertama"
        ));
        assert!(matches!(
            antrean.ambil(|| None),
            Some(PesanTerminal::Keluaran(data)) if data == b"kedua"
        ));
        assert!(matches!(antrean.ambil(|| None), Some(PesanTerminal::Berakhir)));
        assert!(!antrean.ada_tertunda());
    }
    #[test]
    fn sumber_dibaca_setelah_antrean_tertunda_habis() {
        let mut antrean = AntreanPesanTerminal::default();
        antrean.tunda(PesanTerminal::Keluaran(b"tertunda".to_vec()));
        let mut jumlah_pembacaan = 0;
        assert!(matches!(
            antrean.ambil(|| {
                jumlah_pembacaan += 1;
                Some(PesanTerminal::Berakhir)
            }),
            Some(PesanTerminal::Keluaran(_))
        ));
        assert_eq!(jumlah_pembacaan, 0);
        assert!(matches!(
            antrean.ambil(|| {
                jumlah_pembacaan += 1;
                Some(PesanTerminal::Berakhir)
            }),
            Some(PesanTerminal::Berakhir)
        ));
        assert_eq!(jumlah_pembacaan, 1);
    }
}
