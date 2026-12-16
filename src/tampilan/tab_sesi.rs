/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Session tabs
 * Purpose: Renders interactive terminal session tabs
 */

use gpui::{AppContext, Context, CursorStyle, MouseButton, Window, div, prelude::*, px, rgb, rgba};
use super::{JendelaTerminal, ikon::{Ikon, buat_ikon}};
use crate::tema::komponen::{
    JARAK_GRUP_TOOLBAR, JARAK_TAB, KETEBALAN_BORDER_KACA, LEBAR_KONTROL_SPLIT, LEBAR_LABEL_TAB_MAX,
    LEBAR_LABEL_TAB_MIN, LEBAR_TOMBOL_TAB, LEBAR_TOMBOL_TOOLBAR, MARGIN_KANVAS, PADDING_TOOLBAR_HORIZONTAL,
    TINGGI_KONTROL, TINGGI_TOOLBAR, UKURAN_IKON, UKURAN_IKON_KECIL, WARNA_BORDER_TAB_NONAKTIF, WARNA_TAB_AKTIF,
    WARNA_TAB_AKTIF_KACA, WARNA_TAB_HOVER, WARNA_TAB_NONAKTIF, WARNA_TAB_NONAKTIF_KACA,
};
use crate::tema::{WARNA_AKSEN, WARNA_TEKS};

fn rentang_tab(jumlah: usize, indeks_aktif: usize, kapasitas: usize) -> std::ops::Range<usize> {
    if jumlah == 0 {
        return 0..0;
    }
    let kapasitas = kapasitas.max(1);
    let mulai = (indeks_aktif.min(jumlah - 1) / kapasitas) * kapasitas;
    mulai..mulai.saturating_add(kapasitas).min(jumlah)
}

fn lebar_daftar_tab(lebar_jendela: f32, navigasi: bool) -> f32 {
    let bingkai = 2.0 * (MARGIN_KANVAS + KETEBALAN_BORDER_KACA + PADDING_TOOLBAR_HORIZONTAL);
    let aksi = 2.0 * LEBAR_TOMBOL_TOOLBAR + LEBAR_KONTROL_SPLIT + JARAK_GRUP_TOOLBAR;
    let pencarian = LEBAR_TOMBOL_TOOLBAR;
    let kontrol_navigasi = if navigasi { 2.0 * LEBAR_TOMBOL_TOOLBAR + JARAK_TAB } else { 0.0 };
    let sela_grup = if navigasi { 5.0 } else { 4.0 } * JARAK_GRUP_TOOLBAR;
    (lebar_jendela - bingkai - aksi - pencarian - kontrol_navigasi - sela_grup).max(0.0)
}

fn kapasitas_tab(lebar_daftar: f32) -> usize {
    let minimum_tab = LEBAR_LABEL_TAB_MIN + 2.0 * LEBAR_TOMBOL_TAB + 2.0 * KETEBALAN_BORDER_KACA;
    (((lebar_daftar.max(0.0) + JARAK_TAB) / (minimum_tab + JARAK_TAB)).floor() as usize).max(1)
}

fn lebar_label_tab(lebar_daftar: f32, jumlah_terlihat: usize) -> f32 {
    let jumlah = jumlah_terlihat.max(1) as f32;
    let sela = (jumlah - 1.0) * JARAK_TAB;
    let ruang_per_tab = (lebar_daftar - sela).max(0.0) / jumlah;
    (ruang_per_tab - 2.0 * LEBAR_TOMBOL_TAB - 2.0 * KETEBALAN_BORDER_KACA)
        .clamp(LEBAR_LABEL_TAB_MIN, LEBAR_LABEL_TAB_MAX)
}

struct TooltipPencarian;

impl Render for TooltipPencarian {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_2()
            .py_1()
            .rounded_md()
            .bg(rgb(WARNA_TAB_NONAKTIF))
            .text_color(rgb(WARNA_TEKS))
            .text_xs()
            .child("Search (Ctrl+Shift+F)")
    }
}

impl JendelaTerminal {
    fn buat_tombol_cari(&self, konteks: &mut Context<Self>) -> impl IntoElement {
        let aktif = self.ruang().pencarian.terbuka;
        div()
            .id("tombol-pencarian-terminal")
            .w(px(LEBAR_TOMBOL_TOOLBAR))
            .h(px(TINGGI_KONTROL))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .bg(rgba(if aktif { WARNA_TAB_AKTIF_KACA } else { 0 }))
            .cursor(CursorStyle::PointingHand)
            .hover(|gaya| gaya.bg(rgb(WARNA_TAB_AKTIF)))
            .child(buat_ikon(Ikon::Cari, UKURAN_IKON, WARNA_AKSEN))
            .tooltip(|_, aplikasi| aplikasi.new(|_| TooltipPencarian).into())
            .on_mouse_down(
                MouseButton::Left,
                konteks.listener(|terminal, _, jendela, konteks| {
                    konteks.stop_propagation();
                    terminal.ubah_pencarian(konteks);
                    jendela.focus(&terminal.fokus, konteks);
                }),
            )
    }
    fn buat_tombol_halaman_tab(
        &self,
        nama: &'static str,
        ikon: Ikon,
        tujuan: Option<waifujahat_terminal::terminal::IdTab>,
        konteks: &mut Context<Self>,
    ) -> impl IntoElement {
        let tersedia = tujuan.is_some();
        let warna = if tersedia { WARNA_AKSEN } else { WARNA_BORDER_TAB_NONAKTIF };
        let mut tombol = div()
            .id(nama)
            .w(px(LEBAR_TOMBOL_TOOLBAR))
            .h(px(TINGGI_KONTROL))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .child(buat_ikon(ikon, UKURAN_IKON, warna));
        if let Some(id) = tujuan {
            tombol =
                tombol.cursor(CursorStyle::PointingHand).hover(|gaya| gaya.bg(rgb(WARNA_TAB_AKTIF))).on_mouse_down(
                    MouseButton::Left,
                    konteks.listener(move |terminal, _, jendela, konteks| {
                        terminal.pilih_sesi(id, jendela, konteks);
                        konteks.stop_propagation();
                    }),
                );
        }
        tombol
    }
    pub(super) fn buat_tab_sesi(&self, jendela: &Window, konteks: &mut Context<Self>) -> impl IntoElement {
        let id_aktif = self.manajer.id_tab_aktif();
        let semua_id: Vec<_> = self.manajer.daftar_tab().collect();
        let indeks_aktif = semua_id.iter().position(|id| Some(*id) == id_aktif).unwrap_or(0);
        let lebar_jendela = f32::from(jendela.viewport_size().width);
        let kapasitas_tanpa_navigasi = kapasitas_tab(lebar_daftar_tab(lebar_jendela, false));
        let ada_overflow = semua_id.len() > kapasitas_tanpa_navigasi;
        let lebar_daftar = lebar_daftar_tab(lebar_jendela, ada_overflow);
        let kapasitas = kapasitas_tab(lebar_daftar);
        let rentang = rentang_tab(semua_id.len(), indeks_aktif, kapasitas);
        let lebar_label = lebar_label_tab(lebar_daftar, rentang.len());
        let sebelumnya = rentang.start.checked_sub(1).map(|posisi| semua_id[posisi]);
        let berikutnya = semua_id.get(rentang.end).copied();
        let mut daftar = div()
            .id("daftar-tab-sesi")
            .flex()
            .min_w_0()
            .max_w(px(lebar_daftar))
            .items_center()
            .gap(px(JARAK_TAB))
            .overflow_hidden();
        for id in semua_id[rentang].iter().copied() {
            let aktif = id_aktif == Some(id);
            let warna_kaca = if aktif { WARNA_TAB_AKTIF_KACA } else { WARNA_TAB_NONAKTIF_KACA };
            let mut tab = div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .h(px(TINGGI_KONTROL))
                .relative()
                .overflow_hidden()
                .rounded_sm()
                .border_1()
                .border_color(rgba(0))
                .child(
                    div()
                        .id(format!("pilih-sesi-{}", id.nilai()))
                        .px_2()
                        .w(px(lebar_label))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(rgb(WARNA_TEKS))
                        .hover(move |gaya| gaya.bg(rgba(warna_kaca)))
                        .child(self.manajer.nama_tab(id).unwrap_or("Terminal").to_owned())
                        .on_mouse_down(
                            MouseButton::Left,
                            konteks.listener(move |terminal, _, jendela, konteks| {
                                terminal.pilih_sesi(id, jendela, konteks);
                                konteks.stop_propagation();
                            }),
                        ),
                );
            tab = tab.child(
                div()
                    .id(format!("edit-nama-tab-{}", id.nilai()))
                    .w(px(LEBAR_TOMBOL_TAB))
                    .h(px(TINGGI_KONTROL))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor(CursorStyle::PointingHand)
                    .hover(|gaya| gaya.bg(rgb(WARNA_TAB_AKTIF)))
                    .child(buat_ikon(Ikon::Edit, UKURAN_IKON_KECIL, WARNA_AKSEN))
                    .on_mouse_down(
                        MouseButton::Left,
                        konteks.listener(move |terminal, _, jendela, konteks| {
                            terminal.buka_edit_nama_tab(id, jendela, konteks);
                            konteks.stop_propagation();
                        }),
                    ),
            );
            if self.manajer.jumlah_tab() > 1 {
                tab = tab.child(
                    div()
                        .id(format!("tutup-sesi-{}", id.nilai()))
                        .w(px(LEBAR_TOMBOL_TAB))
                        .h(px(TINGGI_KONTROL))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor(CursorStyle::PointingHand)
                        .hover(|gaya| gaya.bg(rgb(WARNA_TAB_HOVER)))
                        .text_color(rgb(WARNA_AKSEN))
                        .child(buat_ikon(Ikon::Tutup, UKURAN_IKON_KECIL, WARNA_AKSEN))
                        .on_mouse_down(
                            MouseButton::Left,
                            konteks.listener(move |terminal, _, jendela, konteks| {
                                terminal.tutup_sesi_dengan_id(id, jendela, konteks);
                                konteks.stop_propagation();
                            }),
                        ),
                );
            }
            if aktif {
                tab = tab.child(div().absolute().top(px(0.0)).left(px(0.0)).w_full().h(px(2.0)).bg(rgb(WARNA_AKSEN)));
            }
            daftar = daftar.child(tab);
        }
        let mut aksi = div().flex().flex_shrink_0().items_center().gap(px(JARAK_GRUP_TOOLBAR));
        aksi = aksi.child(
            div()
                .id("tambah-sesi")
                .w(px(LEBAR_TOMBOL_TOOLBAR))
                .h(px(TINGGI_KONTROL))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .text_color(rgb(WARNA_AKSEN))
                .cursor(CursorStyle::PointingHand)
                .hover(|gaya| gaya.bg(rgb(WARNA_TAB_HOVER)))
                .child(buat_ikon(Ikon::Tambah, UKURAN_IKON, WARNA_AKSEN))
                .on_mouse_down(
                    MouseButton::Left,
                    konteks.listener(|terminal, _, jendela, konteks| {
                        terminal.tambah_sesi(jendela, konteks);
                        konteks.stop_propagation();
                    }),
                ),
        );
        aksi = aksi.child(
            div()
                .id("tombol-menu-profil")
                .w(px(LEBAR_TOMBOL_TOOLBAR))
                .h(px(TINGGI_KONTROL))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .text_color(rgb(WARNA_AKSEN))
                .cursor(CursorStyle::PointingHand)
                .hover(|gaya| gaya.bg(rgb(WARNA_TAB_AKTIF)))
                .child(buat_ikon(Ikon::BukaMenu, UKURAN_IKON, WARNA_AKSEN))
                .on_mouse_down(
                    MouseButton::Left,
                    konteks.listener(|terminal, kejadian: &gpui::MouseDownEvent, _, konteks| {
                        konteks.stop_propagation();
                        terminal.ubah_menu_profil(kejadian.position.x, konteks);
                    }),
                ),
        );
        let split = div()
            .id("tombol-menu-split")
            .w(px(LEBAR_KONTROL_SPLIT))
            .h(px(TINGGI_KONTROL))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .text_color(rgb(WARNA_AKSEN))
            .cursor(CursorStyle::PointingHand)
            .hover(|gaya| gaya.bg(rgb(WARNA_TAB_AKTIF)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(buat_ikon(Ikon::Split, UKURAN_IKON, WARNA_AKSEN))
                    .child("Split")
                    .child(buat_ikon(Ikon::BukaMenu, UKURAN_IKON_KECIL, WARNA_AKSEN)),
            )
            .on_mouse_down(
                MouseButton::Left,
                konteks.listener(|terminal, kejadian: &gpui::MouseDownEvent, _, konteks| {
                    konteks.stop_propagation();
                    if terminal.ruang().mouse_tui_ditekan.is_some() {
                        return;
                    }
                    terminal.ruang_mut().keadaan.seleksi.selesai();
                    terminal.ruang_mut().arah_gulir_seleksi = 0;
                    terminal.menu_split =
                        if terminal.menu_split.is_some() { None } else { Some(kejadian.position.x) };
                    konteks.notify();
                }),
            );
        let mut toolbar = div()
            .id("tab-terminal")
            .w_full()
            .h(px(TINGGI_TOOLBAR))
            .px(px(PADDING_TOOLBAR_HORIZONTAL))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(JARAK_GRUP_TOOLBAR))
            .rounded_sm()
            .border_1()
            .border_color(rgba(0))
            .on_mouse_up(
                MouseButton::Left,
                konteks.listener(|_, _, _, konteks| {
                    konteks.stop_propagation();
                }),
            )
            .child(daftar);
        if ada_overflow {
            toolbar = toolbar.child(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(JARAK_TAB))
                    .child(self.buat_tombol_halaman_tab(
                        "halaman-tab-sebelumnya",
                        Ikon::Sebelumnya,
                        sebelumnya,
                        konteks,
                    ))
                    .child(self.buat_tombol_halaman_tab(
                        "halaman-tab-berikutnya",
                        Ikon::Berikutnya,
                        berikutnya,
                        konteks,
                    )),
            );
        }
        toolbar.child(aksi).child(div().flex_1()).child(split).child(self.buat_tombol_cari(konteks))
    }
}
