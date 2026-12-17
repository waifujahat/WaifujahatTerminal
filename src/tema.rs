/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Theme
 * Purpose: Defines colors shared by the native interface.
 */

pub(crate) mod komponen;
pub(crate) mod kontras;
pub(crate) const WARNA_LATAR: u32 = 0x0c1021;
pub(crate) const WARNA_TEKS: u32 = 0xe7eaf4;
pub(crate) const WARNA_AKSEN: u32 = 0xbc9aff;
pub(crate) const WARNA_KACA_PANEL: u32 = 0x231d3148;
pub(crate) const WARNA_KACA_STATUS: u32 = 0x463c5dca;
pub(crate) const WARNA_BORDER_KACA: u32 = 0x625571;
pub(crate) const WARNA_KACA_MENU: u32 = 0x211b2eee;
pub(crate) const WARNA_KACA_PENCARIAN: u32 = 0x211b2eec;
pub(crate) const POSISI_MENU_ATAS: f32 = 41.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PaletTema(Option<u32>);

impl PaletTema {
    pub(crate) fn baru(warna: Option<u32>) -> Self {
        Self(warna.filter(|warna| *warna <= 0xffffff && *warna != WARNA_AKSEN).map(aksen_terbaca))
    }
    pub(crate) fn dari_konteks<T: 'static>(konteks: &gpui::Context<T>) -> Self {
        let warna = konteks.try_global::<crate::tampilan::PengaturanAplikasi>()
            .and_then(|global| global.0.warna_tema.as_deref())
            .and_then(waifujahat_terminal::konfigurasi::PengaturanTerminal::uraikan_warna_tema);
        Self::baru(warna)
    }
    pub(crate) fn warna(self, asli: u32) -> u32 {
        use komponen::*;
        let Some(aksen) = self.0 else { return asli; };
        if asli == WARNA_AKSEN { return aksen; }
        let (dasar, bobot) = match asli {
            WARNA_TAB_AKTIF => (0x10121a, 35),
            WARNA_TAB_NONAKTIF => (0x10121a, 15),
            WARNA_TAB_HOVER => (0x10121a, 23),
            WARNA_BORDER_KACA => (0x20222a, 43),
            WARNA_BORDER_TAB_NONAKTIF | WARNA_BORDER_PANEL_NONAKTIF => (0x20222a, 30),
            WARNA_HOVER_MENU => (0x10121a, 30),
            WARNA_TEKS_SEKUNDER => (0xaeb4c2, 24),
            WARNA_BILAH_PENCARIAN => (0x10121a, 7),
            WARNA_HOVER_PENCARIAN => (0x10121a, 20),
            WARNA_EDITOR_TAB => (0x10121a, 13),
            0x493663 => (0x10121a, 32),
            0x231d31 => (0x10121a, 13),
            0x463c5d => (0x10121a, 30),
            0x211b2e => (0x10121a, 12),
            _ => return asli,
        };
        campur(dasar, aksen, bobot)
    }
    pub(crate) fn kaca(self, asli: u32) -> u32 {
        (self.warna(asli >> 8) << 8) | (asli & 0xff)
    }
}

fn campur(asal: u32, tujuan: u32, persen: u32) -> u32 {
    let kanal = |geser: u32| (((asal >> geser) & 0xffu32) * (100u32 - persen)
        + ((tujuan >> geser) & 0xffu32) * persen + 50u32) / 100u32;
    (kanal(16) << 16) | (kanal(8) << 8) | kanal(0)
}

fn aksen_terbaca(warna: u32) -> u32 {
    let terang = |rgb: u32| 299 * ((rgb >> 16) & 0xff) + 587 * ((rgb >> 8) & 0xff) + 114 * (rgb & 0xff);
    if terang(warna) >= 150_000 { return warna; }
    (1..=100).map(|persen| campur(warna, 0xffffff, persen))
        .find(|&rgb| terang(rgb) >= 150_000).unwrap_or(0xffffff)
}

#[cfg(test)]
mod pengujian_tema {
    use super::{*, komponen::*};
    #[test]
    fn tema_default_mempertahankan_semua_token() {
        for tema in [PaletTema::default(), PaletTema::baru(Some(WARNA_AKSEN))] {
            for asli in [WARNA_AKSEN, WARNA_BORDER_KACA, WARNA_TAB_AKTIF, WARNA_TAB_NONAKTIF, WARNA_TAB_HOVER,
                WARNA_BORDER_TAB_NONAKTIF, WARNA_BORDER_PANEL_NONAKTIF, WARNA_HOVER_MENU, WARNA_TEKS_SEKUNDER,
                WARNA_BILAH_PENCARIAN, WARNA_HOVER_PENCARIAN, WARNA_EDITOR_TAB, WARNA_INPUT_EDITOR_TAB,
                WARNA_SELEKSI_EDITOR_TAB, 0x493663, WARNA_TEKS, WARNA_LATAR] {
                assert_eq!(tema.warna(asli), asli);
            }
            for asli in [WARNA_KACA_PANEL, WARNA_KACA_STATUS, WARNA_KACA_MENU, WARNA_KACA_PENCARIAN,
                WARNA_TAB_AKTIF_KACA, WARNA_TAB_NONAKTIF_KACA, WARNA_OVERLAY_EDITOR_TAB] {
                assert_eq!(tema.kaca(asli), asli);
            }
        }
    }
    #[test]
    fn tema_custom_mengubah_chrome_dan_menjaga_alpha() {
        let tema = PaletTema::baru(Some(0x00d9ff));
        assert_eq!(tema.warna(WARNA_AKSEN), 0x00d9ff);
        for asli in [WARNA_TAB_AKTIF, WARNA_BORDER_KACA, WARNA_HOVER_MENU, 0x493663] {
            assert_ne!(tema.warna(asli), asli);
        }
        for asli in [WARNA_KACA_PANEL, WARNA_KACA_STATUS, WARNA_KACA_MENU, WARNA_TAB_AKTIF_KACA] {
            assert_eq!(tema.kaca(asli) & 0xff, asli & 0xff);
            assert_ne!(tema.kaca(asli), asli);
        }
        for asli in [WARNA_TEKS, WARNA_LATAR, WARNA_ERROR_PENCARIAN, WARNA_HOVER_TUTUP_PANEL] {
            assert_eq!(tema.warna(asli), asli);
        }
    }
    #[test]
    fn tema_gelap_dan_ekstrem_tetap_memiliki_aksen_terang() {
        let gelap = PaletTema::baru(Some(0)).warna(WARNA_AKSEN);
        assert_eq!(gelap, 0x969696);
        assert_eq!(PaletTema::baru(Some(0xffffff)).warna(WARNA_AKSEN), 0xffffff);
        assert_eq!(PaletTema::baru(Some(0x1000000)).warna(WARNA_AKSEN), WARNA_AKSEN);
    }
}
