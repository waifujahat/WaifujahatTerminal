/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Localization / Engine
 * Purpose : Resolves typed messages using an explicit application locale
 */

mod en_us;
mod zh_cn;
mod es_es;
mod id_id;
mod ja_jp;
mod kunci;
mod status;
mod dialog;
pub use dialog::PesanDialog;
pub use status::{JenisStatusKritis, teks_status, teks_status_tampilan};
pub use kunci::Kunci;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bahasa {
    #[default]
    Inggris,
    Indonesia,
    Jepang,
    Mandarin,
    Spanyol,
}

impl Bahasa {
    pub const SEMUA: [Self; 5] = [Self::Inggris, Self::Indonesia, Self::Jepang, Self::Mandarin, Self::Spanyol];
    pub fn kode(self) -> &'static str {
        match self {
            Self::Inggris => "en-US",
            Self::Indonesia => "id-ID",
            Self::Jepang => "ja-JP",
            Self::Mandarin => "zh-CN",
            Self::Spanyol => "es-ES",
        }
    }
    pub fn nama(self) -> &'static str {
        match self {
            Self::Inggris => "English",
            Self::Indonesia => "Bahasa Indonesia",
            Self::Jepang => "日本語",
            Self::Mandarin => "简体中文",
            Self::Spanyol => "Español",
        }
    }
    pub fn dari_kode(kode: &str) -> Option<Self> {
        Self::SEMUA.into_iter().find(|bahasa| bahasa.kode().eq_ignore_ascii_case(kode))
    }
    pub fn dari_kode_atau_bawaan(kode: &str) -> Self { Self::dari_kode(kode).unwrap_or_default() }
    pub fn teks_dialog_penutupan(self, pesan: &str) -> &str {
        match pesan {
            "Tunggu penutupan tab selesai sebelum menyimpan workspace" => self.teks(Kunci::DialogTungguTab),
            "Masih ada perintah atau aplikasi interaktif yang berjalan. Selesaikan dahulu sebelum menyimpan." => self.teks(Kunci::DialogSesiSibuk),
            "Penyimpan workspace tidak tersedia" => self.teks(Kunci::DialogPenyimpanTidakAda),
            "Menunggu shell keluar dan menyelesaikan arsip sebelum menutup jendela" => self.teks(Kunci::DialogTungguShell),
            "Penutupan belum selesai setelah 20 detik. Arsip tetap dipertahankan." => self.teks(Kunci::DialogTimeout),
            _ => pesan,
        }
    }
    pub fn teks(self, kunci: Kunci) -> &'static str {
        match self {
            Self::Inggris => en_us::teks(kunci),
            Self::Indonesia => id_id::teks(kunci),
            Self::Jepang => ja_jp::teks(kunci),
            Self::Mandarin => zh_cn::teks(kunci),
            Self::Spanyol => es_es::teks(kunci),
        }
    }
}

#[cfg(test)]
mod pengujian_lokalisasi {
    use super::{Bahasa, Kunci};
    #[test]
    fn katalog_tambahan_dan_placeholder() {
        for kunci in Kunci::SEMUA {
            let asal = Bahasa::Inggris.teks(kunci);
            for bahasa in Bahasa::SEMUA {
                let teks = bahasa.teks(kunci);
                assert!(!teks.trim().is_empty());
                assert!(!teks.contains('\u{fffd}'));
                for parameter in ["{duration}", "{code}", "{detail}"] {
                    assert_eq!(asal.matches(parameter).count(), teks.matches(parameter).count());
                }
                assert_eq!(asal.matches('{').count(), teks.matches('{').count());
                assert_eq!(asal.matches('}').count(), teks.matches('}').count());
            }
        }
        assert_eq!(super::zh_cn::teks(Kunci::Pengaturan), "设置");
        assert_eq!(super::es_es::teks(Kunci::Pengaturan), "Configuración");
        assert_eq!(Bahasa::SEMUA.len(), 5);
        assert_eq!(Bahasa::dari_kode("zh-CN"), Some(Bahasa::Mandarin));
        assert_eq!(Bahasa::dari_kode("es-ES"), Some(Bahasa::Spanyol));
        assert_eq!(Bahasa::Mandarin.nama(), "简体中文");
        assert_eq!(Bahasa::Spanyol.nama(), "Español");
        assert_eq!(Bahasa::dari_kode("hi-IN"), None);
        assert_eq!(Bahasa::dari_kode("ar"), None);
        assert_eq!(Bahasa::dari_kode_atau_bawaan("hi-IN"), Bahasa::Inggris);
        assert_eq!(Bahasa::dari_kode_atau_bawaan("ar"), Bahasa::Inggris);
    }
    #[test]
    fn lokalisasi_kode_dan_fallback() {
        for bahasa in Bahasa::SEMUA {
            assert_eq!(Bahasa::dari_kode(bahasa.kode()), Some(bahasa));
            assert_eq!(Bahasa::dari_kode(&bahasa.kode().to_ascii_lowercase()), Some(bahasa));
            assert!(!bahasa.nama().is_empty());
        }
        assert_eq!(Bahasa::default(), Bahasa::Inggris);
        assert_eq!(Bahasa::dari_kode("xx-XX"), None);
        assert_eq!(Bahasa::dari_kode_atau_bawaan("xx-XX"), Bahasa::Inggris);
        assert_eq!(Bahasa::dari_kode_atau_bawaan(""), Bahasa::Inggris);
    }
    #[test]
    fn lokalisasi_katalog_lengkap() {
        for bahasa in Bahasa::SEMUA {
            for (indeks, kunci) in Kunci::SEMUA.iter().enumerate() {
                assert!(!bahasa.teks(*kunci).trim().is_empty());
                assert!(!Kunci::SEMUA[..indeks].contains(kunci));
                assert!(!bahasa.teks(*kunci).contains('\u{fffd}'));
            }
        }
    }
    #[test]
    fn lokalisasi_dialog_dan_label_ui() {
        let pesan = "Penyimpan workspace tidak tersedia";
        assert_eq!(Bahasa::Inggris.teks_dialog_penutupan(pesan), "Workspace storage is unavailable.");
        assert_eq!(Bahasa::Jepang.teks_dialog_penutupan(pesan), "ワークスペースの保存機能を利用できません。");
        assert_eq!(Bahasa::Indonesia.teks(Kunci::CariRiwayat), "Riwayat");
        assert_eq!(Bahasa::Jepang.teks(Kunci::CariRiwayat), "履歴");
        assert_eq!(Bahasa::Inggris.teks_dialog_penutupan("external error: 42"), "external error: 42");
    }
    #[test]
    fn lokalisasi_teks_spesifik_dan_unicode() {
        assert_eq!(Bahasa::Inggris.teks(Kunci::Pengaturan), "Settings");
        assert_eq!(Bahasa::Indonesia.teks(Kunci::Pengaturan), "Pengaturan");
        assert_eq!(Bahasa::Jepang.teks(Kunci::Pengaturan), "設定");
        assert_eq!(Bahasa::Jepang.nama(), "日本語");
        assert_eq!(Bahasa::Indonesia.teks(Kunci::TutupTerminal), "Tutup terminal?");
        assert_eq!(Bahasa::Inggris.teks(Kunci::TutupTerminal), "Close terminal?");
    }
}
