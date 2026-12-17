/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Localization / Exit dialog messages
 * Purpose : Preserves dialog identity and diagnostic details across locale changes
 */

use super::{Bahasa, Kunci};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PesanDialog {
    TungguTab,
    SesiSibuk,
    PenyimpanTidakAda,
    TungguShell,
    Timeout,
    ArsipPernahGagal(String),
    MintaKeluarGagal(String),
    ResetGagal(String),
    FinalisasiGagal(String),
    JendelaGagalTutup(String),
    SimpanAkhirGagal(String),
}

impl PesanDialog {
    pub fn teks(&self, bahasa: Bahasa) -> String {
        let (kunci, detail) = match self {
            Self::TungguTab => (Kunci::DialogTungguTab, None),
            Self::SesiSibuk => (Kunci::DialogSesiSibuk, None),
            Self::PenyimpanTidakAda => (Kunci::DialogPenyimpanTidakAda, None),
            Self::TungguShell => (Kunci::DialogTungguShell, None),
            Self::Timeout => (Kunci::DialogTimeout, None),
            Self::ArsipPernahGagal(detail) => (Kunci::DialogArsipPernahGagal, Some(detail.as_str())),
            Self::MintaKeluarGagal(detail) => (Kunci::DialogMintaKeluarGagal, Some(detail.as_str())),
            Self::ResetGagal(detail) => (Kunci::DialogResetGagal, Some(detail.as_str())),
            Self::FinalisasiGagal(detail) => (Kunci::DialogFinalisasiGagal, Some(detail.as_str())),
            Self::JendelaGagalTutup(detail) => (Kunci::DialogJendelaGagalTutup, Some(detail.as_str())),
            Self::SimpanAkhirGagal(detail) => (Kunci::DialogSimpanAkhirGagal, Some(detail.as_str())),
        };
        let templat = bahasa.teks(kunci);
        match detail {
            Some(detail) => templat.replacen("{detail}", detail, 1),
            None => templat.to_owned(),
        }
    }
}

#[cfg(test)]
mod pengujian_dialog {
    use super::*;
    #[test]
    fn dialog_statis_setara_dengan_pemetaan_lama() {
        let pasangan = [
            (PesanDialog::TungguTab, "Tunggu penutupan tab selesai sebelum menyimpan workspace"),
            (PesanDialog::SesiSibuk, "Masih ada perintah atau aplikasi interaktif yang berjalan. Selesaikan dahulu sebelum menyimpan."),
            (PesanDialog::PenyimpanTidakAda, "Penyimpan workspace tidak tersedia"),
            (PesanDialog::TungguShell, "Menunggu shell keluar dan menyelesaikan arsip sebelum menutup jendela"),
            (PesanDialog::Timeout, "Penutupan belum selesai setelah 20 detik. Arsip tetap dipertahankan."),
        ];
        for bahasa in Bahasa::SEMUA {
            for (pesan, lama) in &pasangan {
                assert_eq!(pesan.teks(bahasa), bahasa.teks_dialog_penutupan(lama));
            }
        }
    }
    #[test]
    fn dialog_dinamis_mempertahankan_detail_dan_locale() {
        let detail = "Access denied (5): C:\\Temp\\日本語 {detail}\nsecond line";
        let pesan = [
            (PesanDialog::ArsipPernahGagal(detail.to_owned()), Kunci::DialogArsipPernahGagal),
            (PesanDialog::MintaKeluarGagal(detail.to_owned()), Kunci::DialogMintaKeluarGagal),
            (PesanDialog::ResetGagal(detail.to_owned()), Kunci::DialogResetGagal),
            (PesanDialog::FinalisasiGagal(detail.to_owned()), Kunci::DialogFinalisasiGagal),
            (PesanDialog::JendelaGagalTutup(detail.to_owned()), Kunci::DialogJendelaGagalTutup),
            (PesanDialog::SimpanAkhirGagal(detail.to_owned()), Kunci::DialogSimpanAkhirGagal),
        ];
        for (pesan, kunci) in pesan {
            for bahasa in Bahasa::SEMUA {
                let templat = bahasa.teks(kunci);
                assert_eq!(templat.matches("{detail}").count(), 1);
                assert_eq!(pesan.teks(bahasa), templat.replacen("{detail}", detail, 1));
                assert_eq!(pesan.teks(bahasa).matches(detail).count(), 1);
                assert!(pesan.teks(bahasa).ends_with(detail));
            }
            assert_ne!(pesan.teks(Bahasa::Inggris), pesan.teks(Bahasa::Indonesia));
            assert_ne!(pesan.teks(Bahasa::Inggris), pesan.teks(Bahasa::Jepang));
        }
    }
}
