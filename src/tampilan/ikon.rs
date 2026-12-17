/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Icon rendering
 * Purpose: Provides consistent SVG icons for native GPUI controls
 */

use gpui::{IntoElement, prelude::*, px, rgb, svg};

#[derive(Clone, Copy)]
pub(super) enum Ikon {
    Cari,
    Edit,
    Tambah,
    Tutup,
    BukaMenu,
    Sebelumnya,
    Berikutnya,
    Split,
    Pengaturan,
}

impl Ikon {
    fn jalur(self) -> &'static str {
        match self {
            Self::Cari => "icons/lucide/search.svg",
            Self::Edit => "icons/lucide/pencil.svg",
            Self::Tambah => "icons/lucide/plus.svg",
            Self::Tutup => "icons/lucide/x.svg",
            Self::BukaMenu => "icons/lucide/chevron-down.svg",
            Self::Sebelumnya => "icons/lucide/chevron-left.svg",
            Self::Berikutnya => "icons/lucide/chevron-right.svg",
            Self::Split => "icons/lucide/panels-top-left.svg",
            Self::Pengaturan => "icons/settings.svg",
        }
    }
}

pub(super) fn buat_ikon(ikon: Ikon, ukuran: f32, warna: u32) -> impl IntoElement {
    svg().path(ikon.jalur()).w(px(ukuran)).h(px(ukuran)).text_color(rgb(warna))
}
