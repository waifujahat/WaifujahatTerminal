/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Pane rendering
 * Purpose: Renders recursive pane layouts, controls and resize dividers
 */

use gpui::{AnyElement, Context, CursorStyle, MouseButton, ScrollHandle, Window, div, prelude::*, px, rgb, rgba};
use waifujahat_terminal::terminal::{ArahPanel, CabangPanel, HasilEksekusi, IdSesi, SiklusPerintah, SimpulPanel};
use super::{JendelaTerminal, ikon::{Ikon, buat_ikon}};
use crate::tema::komponen::{
    LEBAR_TOMBOL_PANEL, PADDING_PANEL_KACA, TINGGI_KONTROL_PANEL, UKURAN_IKON_KECIL, WARNA_BORDER_PANEL_NONAKTIF,
    WARNA_HOVER_TUTUP_PANEL,
};
use crate::tema::{WARNA_AKSEN, WARNA_BORDER_KACA, WARNA_KACA_PANEL};

fn dekorasi_eksekusi(siklus: &SiklusPerintah) -> Option<(String, u32)> {
    let rekaman = siklus.eksekusi_terakhir()?;
    let (simbol, warna) = match rekaman.hasil {
        HasilEksekusi::Berjalan => ("◌", WARNA_AKSEN),
        HasilEksekusi::Berhasil => ("✓", 0x72d4ab),
        HasilEksekusi::Gagal => ("×", 0xf1adad),
        HasilEksekusi::TidakDiketahui => ("?", 0x8992ab),
        HasilEksekusi::Terhenti => ("■", 0x8992ab),
    };
    Some((format!("{simbol} #{}", rekaman.nomor), warna))
}

impl JendelaTerminal {
    pub(super) fn buat_panel_terminal(&self, jendela: &mut Window, konteks: &mut Context<Self>) -> impl IntoElement {
        let susunan = self.manajer.tab_aktif().expect("Tab aktif tidak tersedia");
        div()
            .id("susunan-panel")
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .p(px(PADDING_PANEL_KACA))
            .overflow_hidden()
            .rounded_sm()
            .border_1()
            .border_color(rgb(WARNA_BORDER_KACA))
            .bg(rgba(WARNA_KACA_PANEL))
            .child(self.buat_simpul_panel(susunan.akar(), &[], susunan.jumlah() > 1, jendela, konteks))
    }
    fn buat_kontrol_panel(&self, id: IdSesi, tampilkan_tutup: bool, konteks: &mut Context<Self>) -> AnyElement {
        let ruang = self.manajer.ambil(id).expect("Sesi panel tidak tersedia");
        let mut informasi = div().flex_1().min_w_0().flex().items_center().px_1();
        if !ruang.mode_grid_aktif()
            && let Some((teks, warna)) = dekorasi_eksekusi(&ruang.keadaan.siklus)
        {
            informasi = informasi.child(
                div().id(format!("status-eksekusi-panel-{}", id.nilai())).text_xs().text_color(rgb(warna)).child(teks),
            );
        }
        let mut kontrol =
            div().w_full().h(px(TINGGI_KONTROL_PANEL)).flex_shrink_0().flex().items_center().child(informasi);
        if tampilkan_tutup {
            kontrol = kontrol.child(
                div()
                    .id(format!("tutup-panel-{}", id.nilai()))
                    .w(px(LEBAR_TOMBOL_PANEL))
                    .h(px(TINGGI_KONTROL_PANEL))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_sm()
                    .cursor(CursorStyle::PointingHand)
                    .text_color(rgb(WARNA_AKSEN))
                    .hover(|gaya| gaya.bg(rgb(WARNA_HOVER_TUTUP_PANEL)).text_color(rgb(0xffffff)))
                    .child(buat_ikon(Ikon::Tutup, UKURAN_IKON_KECIL, WARNA_AKSEN))
                    .on_mouse_down(
                        MouseButton::Left,
                        konteks.listener(move |terminal, _, jendela, konteks| {
                            konteks.stop_propagation();
                            terminal.tutup_panel_dengan_id(id, jendela, konteks);
                        }),
                    ),
            );
        }
        kontrol.into_any_element()
    }
    fn bungkus_panel(bobot: u16, isi: AnyElement) -> AnyElement {
        let mut pembungkus = div().flex().flex_col().flex_1().min_w_0().min_h_0().overflow_hidden().child(isi);
        pembungkus.style().flex_grow = Some(f32::from(bobot));
        pembungkus.into_any_element()
    }
    fn buat_simpul_panel(
        &self,
        simpul: &SimpulPanel,
        jalur: &[CabangPanel],
        tampilkan_border: bool,
        jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) -> AnyElement {
        match simpul {
            SimpulPanel::Tunggal(id) => {
                let ruang = self.manajer.ambil(*id).expect("Sesi panel tidak tersedia");
                let aktif = self.manajer.id_panel_aktif() == Some(*id);
                let mut panel = div()
                    .id(format!("panel-terminal-{}", id.nilai()))
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden();
                if tampilkan_border {
                    panel = panel
                        .border_1()
                        .border_color(rgb(if aktif { WARNA_AKSEN } else { WARNA_BORDER_PANEL_NONAKTIF }))
                        .p_2()
                        .gap_1();
                }
                panel = panel.child(self.buat_kontrol_panel(*id, tampilkan_border, konteks));
                if ruang.mode_grid_aktif() {
                    panel = panel.child(ruang.buat_keluaran_grid(*id, aktif, jendela, konteks));
                } else {
                    panel = panel.child(ruang.buat_keluaran_terminal(*id, konteks));
                }
                if ruang.pencarian.terbuka {
                    let jarak_atas = if tampilkan_border { 40.0 } else { 34.0 };
                    panel = panel.child(
                        div()
                            .absolute()
                            .top(px(jarak_atas))
                            .left(px(12.0))
                            .right(px(12.0))
                            .flex()
                            .justify_end()
                            .child(self.buat_bilah_pencarian(*id, konteks)),
                    );
                }
                panel.into_any_element()
            }
            SimpulPanel::Terbagi { arah, rasio, pertama, kedua } => {
                let batas = ScrollHandle::new();
                let kelompok = div()
                    .id(format!("kelompok-panel-{jalur:?}"))
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_hidden()
                    .track_scroll(&batas);
                let kelompok = match arah {
                    ArahPanel::Horizontal => kelompok.flex_row(),
                    ArahPanel::Vertikal => kelompok.flex_col(),
                };
                let mut jalur_pertama = jalur.to_vec();
                jalur_pertama.push(CabangPanel::Pertama);
                let mut jalur_kedua = jalur.to_vec();
                jalur_kedua.push(CabangPanel::Kedua);
                let panel_pertama = self.buat_simpul_panel(pertama, &jalur_pertama, tampilkan_border, jendela, konteks);
                let panel_kedua = self.buat_simpul_panel(kedua, &jalur_kedua, tampilkan_border, jendela, konteks);
                let pemisah = self.buat_pemisah_panel(jalur, *arah, *rasio, batas, konteks);
                kelompok
                    .child(Self::bungkus_panel(*rasio, panel_pertama))
                    .child(pemisah)
                    .child(Self::bungkus_panel(1000 - *rasio, panel_kedua))
                    .into_any_element()
            }
        }
    }
}
