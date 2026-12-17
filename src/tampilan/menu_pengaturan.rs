/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Settings menu
 * Purpose: Provides the appearance settings interface
 */

use gpui::{AppContext, ClipboardItem, Context, CursorStyle, KeyDownEvent, MouseButton, ObjectFit, PathPromptOptions, StyledImage, Window, div, img, prelude::*, px, rgb, rgba};
use super::{JendelaTerminal, ikon::{Ikon, buat_ikon}};
use waifujahat_terminal::{konfigurasi::{PengaturanTerminal, PenyimpananPengaturan}, lokalisasi::{Bahasa, Kunci}};
use crate::aset::{LatarAplikasi, TingkatLatar};
use crate::tema::komponen::{LEBAR_MENU_MAKSIMUM, LEBAR_TOMBOL_TOOLBAR, MARGIN_MENU_HORIZONTAL, TINGGI_KONTROL, UKURAN_IKON, WARNA_TAB_AKTIF, WARNA_TAB_AKTIF_KACA, WARNA_TAB_NONAKTIF, WARNA_TEKS_SEKUNDER};
use crate::tema::{POSISI_MENU_ATAS, WARNA_AKSEN, WARNA_BORDER_KACA, WARNA_KACA_MENU, WARNA_TEKS};

#[derive(Default)]
pub(super) struct EditorWarnaTema {
    teks: String,
    posisi: usize,
    pilih_semua: bool,
    fokus: bool,
}

impl EditorWarnaTema {
    fn isi(&mut self, warna: Option<&str>) {
        self.teks = warna.unwrap_or("#BC9AFF").to_owned();
        self.posisi = self.teks.len();
        self.pilih_semua = false;
        self.fokus = false;
    }
    fn hapus_pilihan(&mut self) -> bool {
        if !self.pilih_semua { return false; }
        self.teks.clear();
        self.posisi = 0;
        self.pilih_semua = false;
        true
    }
    fn sisipkan(&mut self, teks: &str) {
        let teks = teks.trim();
        if teks.is_empty() || !teks.bytes().all(|b| b == b'#' || b.is_ascii_hexdigit()) { return; }
        let mut hasil = if self.pilih_semua { String::new() } else { self.teks.clone() };
        let posisi = if self.pilih_semua { 0 } else { self.posisi };
        hasil.insert_str(posisi, teks);
        if hasil.len() > 7 || hasil.bytes().enumerate().any(|(i, b)| b == b'#' && i != 0) { return; }
        self.teks = hasil.to_ascii_uppercase();
        self.posisi = posisi + teks.len();
        self.pilih_semua = false;
    }
    fn hapus(&mut self, mundur: bool) {
        if self.hapus_pilihan() { return; }
        if mundur && self.posisi > 0 {
            self.posisi -= 1;
            self.teks.remove(self.posisi);
        } else if !mundur && self.posisi < self.teks.len() { self.teks.remove(self.posisi); }
    }
    fn warna(&self) -> Option<u32> { PengaturanTerminal::uraikan_warna_tema(&self.teks) }
}

struct TooltipPengaturan;

impl Render for TooltipPengaturan {
    fn render(&mut self, _: &mut Window, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_tab_nonaktif = tema.warna(WARNA_TAB_NONAKTIF);
        let bahasa = konteks.try_global::<super::PengaturanAplikasi>().map(|global| global.0.bahasa()).unwrap_or_default();
        div().px_2().py_1().rounded_md().bg(rgb(warna_tab_nonaktif)).text_color(rgb(WARNA_TEKS)).text_xs().child(bahasa.teks(Kunci::Pengaturan))
    }
}

impl JendelaTerminal {
    fn terapkan_bahasa(&mut self, bahasa: Bahasa, jendela: &mut Window, konteks: &mut Context<Self>) {
        if self.wallpaper_memuat { return; }
        self.menu_bahasa = false;
        self.editor_warna_tema.fokus = false;
        self.editor_warna_tema.pilih_semua = false;
        if self.pengaturan.bahasa() == bahasa && self.pengaturan.bahasa_pilihan.as_deref() == Some(bahasa.kode()) {
            konteks.notify();
            return;
        }
        self.wallpaper_memuat = true;
        self.menu_bahasa = false;
        self.wallpaper_pesan = None;
        konteks.notify();
        konteks.spawn_in(jendela, async move |terminal, konteks| {
            let hasil = konteks.background_executor().spawn(async move {
                let penyimpanan = PenyimpananPengaturan::bawaan()?;
                let mut pengaturan = penyimpanan.muat_atau_buat()?;
                pengaturan.bahasa_pilihan = Some(bahasa.kode().into());
                penyimpanan.simpan(&pengaturan)
            }).await;
            let _ = konteks.update(|jendela, aplikasi| {
                let _ = terminal.update(aplikasi, |terminal, konteks| {
                    terminal.wallpaper_memuat = false;
                    match hasil {
                        Ok(()) => {
                            terminal.pengaturan.bahasa_pilihan = Some(bahasa.kode().into());
                            konteks.global_mut::<super::PengaturanAplikasi>().0.bahasa_pilihan = Some(bahasa.kode().into());
                            jendela.refresh();
                        }
                        Err(kesalahan) => {
                            eprintln!("Language update failed: {kesalahan:#}");
                            terminal.wallpaper_pesan = Some(Kunci::GagalSimpanBahasa);
                        }
                    }
                    konteks.notify();
                });
            });
        }).detach();
    }
    fn buat_pilihan_bahasa(&self, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let bahasa = self.pengaturan.bahasa();
        let aksen = tema.warna(WARNA_AKSEN);
        let latar = tema.warna(WARNA_TAB_NONAKTIF);
        let aktif = tema.warna(WARNA_TAB_AKTIF);
        let sekunder = tema.warna(WARNA_TEKS_SEKUNDER);
        let border = tema.warna(WARNA_BORDER_KACA);
        let tombol = div().id("pilihan-bahasa").w_full().px_2().py_1().rounded_sm().bg(rgb(latar))
            .border_1().border_color(rgb(border)).flex().items_center().justify_between()
            .child(bahasa.nama()).child(buat_ikon(Ikon::BukaMenu, UKURAN_IKON, aksen));
        let tombol = if self.wallpaper_memuat { tombol.text_color(rgb(sekunder)) } else {
            tombol.cursor(CursorStyle::PointingHand).hover(move |gaya| gaya.bg(rgb(aktif)))
                .on_mouse_down(MouseButton::Left, konteks.listener(|terminal, _, _, konteks| {
                    konteks.stop_propagation();
                    terminal.editor_warna_tema.fokus = false;
                    terminal.editor_warna_tema.pilih_semua = false;
                    terminal.menu_bahasa = !terminal.menu_bahasa;
                    konteks.notify();
                }))
        };
        let mut bagian = div().flex().flex_col().gap_1().child(bahasa.teks(Kunci::Bahasa)).child(tombol);
        if self.menu_bahasa && !self.wallpaper_memuat {
            let mut daftar = div().flex().flex_col().gap_1();
            for pilihan in Bahasa::SEMUA {
                daftar = daftar.child(div().id(pilihan.kode()).px_2().py_1().rounded_sm()
                    .bg(rgb(if pilihan == bahasa { aktif } else { latar })).cursor(CursorStyle::PointingHand)
                    .hover(move |gaya| gaya.bg(rgb(aktif))).child(pilihan.nama())
                    .on_mouse_down(MouseButton::Left, konteks.listener(move |terminal, _, jendela, konteks| {
                        konteks.stop_propagation();
                        terminal.terapkan_bahasa(pilihan, jendela, konteks);
                    })));
            }
            bagian = bagian.child(daftar);
        }
        bagian
    }
    fn terapkan_warna_tema(&mut self, jendela: &mut Window, konteks: &mut Context<Self>) {
        if self.wallpaper_memuat || self.editor_warna_tema.warna().is_none() { return; }
        let warna = self.editor_warna_tema.teks.clone();
        self.wallpaper_memuat = true;
        self.menu_bahasa = false;
        self.wallpaper_pesan = None;
        self.editor_warna_tema.fokus = false;
        self.editor_warna_tema.pilih_semua = false;
        konteks.notify();
        konteks.spawn_in(jendela, async move |terminal, konteks| {
            let pilihan = warna.clone();
            let hasil = konteks.background_executor().spawn(async move {
                let penyimpanan = PenyimpananPengaturan::bawaan()?;
                let mut pengaturan = penyimpanan.muat_atau_buat()?;
                pengaturan.warna_tema = Some(pilihan);
                penyimpanan.simpan(&pengaturan)
            }).await;
            let _ = konteks.update(|jendela, aplikasi| {
                let _ = terminal.update(aplikasi, |terminal, konteks| {
                    terminal.wallpaper_memuat = false;
                    match hasil {
                        Ok(()) => {
                            terminal.pengaturan.warna_tema = Some(warna.clone());
                            konteks.global_mut::<super::PengaturanAplikasi>().0.warna_tema = Some(warna.clone());
                            terminal.editor_warna_tema.isi(Some(&warna));
                            jendela.refresh();
                        }
                        Err(kesalahan) => {
                            eprintln!("Theme update failed: {kesalahan:#}");
                            terminal.wallpaper_pesan = Some(Kunci::GagalSimpanWarna);
                        }
                    }
                    konteks.notify();
                });
            });
        }).detach();
    }
    pub(super) fn tangani_tombol_pengaturan(
        &mut self, kejadian: &KeyDownEvent, jendela: &mut Window, konteks: &mut Context<Self>,
    ) {
        let tombol = &kejadian.keystroke;
        let nama = tombol.key.to_ascii_lowercase();
        if matches!(nama.as_str(), "escape" | "esc") {
            if self.menu_bahasa { self.menu_bahasa = false; } else { self.menu_pengaturan = false; }
            self.editor_warna_tema.fokus = false;
            konteks.notify();
            return;
        }
        if self.wallpaper_memuat || !self.editor_warna_tema.fokus { return; }
        if matches!(nama.as_str(), "enter" | "return") {
            self.terapkan_warna_tema(jendela, konteks);
            return;
        }
        let edit = &mut self.editor_warna_tema;
        if tombol.modifiers.control {
            match nama.as_str() {
                "a" => { edit.pilih_semua = true; edit.posisi = edit.teks.len(); }
                "c" if edit.pilih_semua => konteks.write_to_clipboard(ClipboardItem::new_string(edit.teks.clone())),
                "x" if edit.pilih_semua => {
                    konteks.write_to_clipboard(ClipboardItem::new_string(edit.teks.clone()));
                    edit.hapus_pilihan();
                }
                "v" => {
                    if let Some(teks) = konteks.read_from_clipboard().and_then(|isi| isi.text()) { edit.sisipkan(&teks); }
                }
                _ => {}
            }
        } else if !tombol.modifiers.alt && !tombol.modifiers.platform {
            match nama.as_str() {
                "backspace" => edit.hapus(true),
                "delete" => edit.hapus(false),
                "left" | "arrowleft" => {
                    edit.posisi = if edit.pilih_semua { 0 } else { edit.posisi.saturating_sub(1) };
                    edit.pilih_semua = false;
                }
                "right" | "arrowright" => {
                    edit.posisi = if edit.pilih_semua { edit.teks.len() } else { (edit.posisi + 1).min(edit.teks.len()) };
                    edit.pilih_semua = false;
                }
                "home" => { edit.posisi = 0; edit.pilih_semua = false; }
                "end" => { edit.posisi = edit.teks.len(); edit.pilih_semua = false; }
                _ => { if let Some(teks) = tombol.key_char.as_deref() { edit.sisipkan(teks); } }
            }
        }
        konteks.notify();
    }
    fn buat_input_warna_tema(&self, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let aksen = tema.warna(WARNA_AKSEN);
        let border = tema.warna(WARNA_BORDER_KACA);
        let latar = tema.warna(WARNA_TAB_NONAKTIF);
        let aktif = tema.warna(WARNA_TAB_AKTIF);
        let bahasa = self.pengaturan.bahasa();
        let edit = &self.editor_warna_tema;
        let valid = edit.warna().is_some();
        let bisa = valid && !self.wallpaper_memuat;
        let warna = edit.warna().unwrap_or(aksen);
        let mut teks = div().flex().items_center().whitespace_nowrap();
        if edit.fokus && edit.pilih_semua {
            teks = teks.child(div().bg(rgb(aktif)).child(edit.teks.clone()));
        } else if edit.fokus {
            teks = teks.child(edit.teks[..edit.posisi].to_owned())
                .child(div().w(px(1.0)).h(px(14.0)).bg(rgb(aksen)))
                .child(edit.teks[edit.posisi..].to_owned());
        } else { teks = teks.child(edit.teks.clone()); }
        let tombol = div().id("terapkan-warna-tema").px_2().py_1().rounded_sm().bg(rgb(latar)).child(bahasa.teks(Kunci::Terapkan));
        let tombol = if bisa {
            tombol.cursor(CursorStyle::PointingHand).hover(move |gaya| gaya.bg(rgb(aktif)))
                .on_mouse_down(MouseButton::Left, konteks.listener(|terminal, _, jendela, konteks| {
                    konteks.stop_propagation();
                    terminal.terapkan_warna_tema(jendela, konteks);
                }))
        } else { tombol.text_color(rgb(tema.warna(WARNA_TEKS_SEKUNDER))) };
        div().flex().flex_col().gap_1().child(bahasa.teks(Kunci::WarnaTema))
            .child(div().flex().items_center().gap_2()
                .child(div().w(px(26.0)).h(px(26.0)).flex_shrink_0().rounded_sm().border_1().border_color(rgb(border)).bg(rgb(warna)))
                .child(div().id("input-warna-tema").flex_1().min_w_0().h(px(26.0)).px_2().flex().items_center()
                    .rounded_sm().border_1().border_color(rgb(if edit.fokus { aksen } else { border }))
                    .bg(rgb(latar)).cursor(CursorStyle::IBeam).overflow_hidden().child(teks)
                    .on_mouse_down(MouseButton::Left, konteks.listener(|terminal, _, jendela, konteks| {
                        konteks.stop_propagation();
                        if terminal.wallpaper_memuat { return; }
                        terminal.editor_warna_tema.fokus = true;
                        terminal.editor_warna_tema.pilih_semua = true;
                        jendela.focus(&terminal.fokus, konteks);
                        konteks.notify();
                    })))
                .child(tombol))
            .child(div().text_xs().text_color(rgb(tema.warna(WARNA_TEKS_SEKUNDER)))
                .child(if valid { "HEX - #RRGGBB" } else { bahasa.teks(Kunci::HexTidakValid) }))
    }
    fn ubah_wallpaper(&mut self, impor: bool, jendela: &mut Window, konteks: &mut Context<Self>) {
        if self.wallpaper_memuat { return; }
        self.wallpaper_memuat = true;
        self.menu_bahasa = false;
        self.wallpaper_pesan = None;
        self.editor_warna_tema.fokus = false;
        self.editor_warna_tema.pilih_semua = false;
        konteks.notify();
        let pilihan = impor.then(|| konteks.prompt_for_paths(PathPromptOptions {
            files: true, directories: false, multiple: false, prompt: Some(self.pengaturan.bahasa().teks(Kunci::ImporGambarLatar).into()),
        }));
        let tingkat = TingkatLatar::untuk_jendela(jendela).unwrap_or(TingkatLatar::Asli);
        let renderer = konteks.svg_renderer();
        konteks.spawn_in(jendela, async move |terminal, konteks| {
            let hasil = async {
                let jalur = if let Some(pilihan) = pilihan {
                    let Some(mut daftar) = pilihan.await?? else { return Ok(None); };
                    anyhow::ensure!(daftar.len() == 1, "Pilih satu gambar");
                    daftar.pop()
                } else { None };
                let hasil = konteks.background_executor().spawn(async move {
                    LatarAplikasi::siapkan_perubahan(jalur, tingkat, |gambar| gambar.to_image_data(renderer))
                }).await?;
                Ok::<_, anyhow::Error>(Some(hasil))
            }.await;
            let _ = konteks.update(|jendela, aplikasi| {
                let _ = terminal.update(aplikasi, |terminal, konteks| {
                    terminal.wallpaper_memuat = false;
                    match hasil {
                        Ok(Some((gambar, tingkat, jalur))) => {
                            LatarAplikasi::terapkan(gambar, tingkat, jendela, konteks);
                            terminal.pengaturan.gambar_latar = jalur.clone();
                            konteks.global_mut::<super::PengaturanAplikasi>().0.gambar_latar = jalur;
                            if !impor {
                                terminal.pengaturan.warna_tema = None;
                                terminal.editor_warna_tema.isi(None);
                                konteks.global_mut::<super::PengaturanAplikasi>().0.warna_tema = None;
                            }
                        }
                        Ok(None) => {}
                        Err(kesalahan) => {
                            eprintln!("Wallpaper update failed: {kesalahan:#}");
                            terminal.wallpaper_pesan = Some(if impor { Kunci::GagalUbahGambar } else { Kunci::GagalPulihkanTampilan });
                        }
                    }
                    konteks.notify();
                });
            });
        }).detach();
    }
    fn tombol_wallpaper(&self, impor: bool, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_tab_aktif = tema.warna(WARNA_TAB_AKTIF);
        let warna_tab_nonaktif = tema.warna(WARNA_TAB_NONAKTIF);
        let warna_teks_sekunder = tema.warna(WARNA_TEKS_SEKUNDER);
        let nama = self.pengaturan.bahasa().teks(if impor { Kunci::Impor } else { Kunci::Bawaan });
        let tombol = div().id(if impor { "Import" } else { "Default" }).px_2().py_1().rounded_sm().bg(rgb(warna_tab_nonaktif)).child(nama);
        if self.wallpaper_memuat { return tombol.text_color(rgb(warna_teks_sekunder)); }
        tombol.text_color(rgb(WARNA_TEKS)).cursor(CursorStyle::PointingHand)
            .hover(move |gaya| gaya.bg(rgb(warna_tab_aktif)))
            .on_mouse_down(MouseButton::Left, konteks.listener(move |terminal, _, jendela, konteks| {
                konteks.stop_propagation();
                terminal.ubah_wallpaper(impor, jendela, konteks);
            }))
    }
    pub(super) fn buat_tombol_pengaturan(&self, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_aksen = tema.warna(WARNA_AKSEN);
        let warna_tab_aktif = tema.warna(WARNA_TAB_AKTIF);
        let warna_tab_aktif_kaca = tema.kaca(WARNA_TAB_AKTIF_KACA);
        div().id("tombol-pengaturan").w(px(LEBAR_TOMBOL_TOOLBAR)).h(px(TINGGI_KONTROL)).flex_shrink_0()
            .flex().items_center().justify_center().rounded_md()
            .bg(rgba(if self.menu_pengaturan { warna_tab_aktif_kaca } else { 0 }))
            .cursor(CursorStyle::PointingHand).hover(move |gaya| gaya.bg(rgb(warna_tab_aktif)))
            .child(buat_ikon(Ikon::Pengaturan, UKURAN_IKON, warna_aksen))
            .tooltip(|_, aplikasi| aplikasi.new(|_| TooltipPengaturan).into())
            .on_mouse_down(MouseButton::Left, konteks.listener(|terminal, _, jendela, konteks| {
                konteks.stop_propagation();
                if terminal.dialog_penutupan || terminal.edit_nama_tab.is_some() || terminal.tarikan_panel.is_some()
                    || terminal.ruang().mouse_tui_ditekan.is_some() { return; }
                terminal.ruang_mut().keadaan.seleksi.selesai();
                terminal.ruang_mut().arah_gulir_seleksi = 0;
                terminal.batalkan_semua_tombol();
                terminal.menu_split = None;
                terminal.menu_profil = None;
                terminal.menu_pengaturan = !terminal.menu_pengaturan;
                terminal.menu_bahasa = false;
                if terminal.menu_pengaturan { terminal.editor_warna_tema.isi(terminal.pengaturan.warna_tema.as_deref()); }
                jendela.focus(&terminal.fokus, konteks);
                konteks.notify();
            }))
    }
    pub(super) fn buat_menu_pengaturan(&self, jendela: &Window, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_aksen = tema.warna(WARNA_AKSEN);
        let warna_tab_aktif = tema.warna(WARNA_TAB_AKTIF);
        let warna_border_kaca = tema.warna(WARNA_BORDER_KACA);
        let warna_teks_sekunder = tema.warna(WARNA_TEKS_SEKUNDER);
        let warna_kaca_menu = tema.kaca(WARNA_KACA_MENU);
        let lebar = (f32::from(jendela.viewport_size().width) - 2.0 * MARGIN_MENU_HORIZONTAL).clamp(1.0, LEBAR_MENU_MAKSIMUM);
        let gambar = konteks.global::<LatarAplikasi>().gambar();
        let bahasa = self.pengaturan.bahasa();
        div().id("lapisan-menu-pengaturan").absolute().inset_0().occlude()
            .on_mouse_down(MouseButton::Left, konteks.listener(|terminal, _, _, konteks| {
                terminal.menu_pengaturan = false;
                konteks.stop_propagation();
                konteks.notify();
            }))
            .on_mouse_up(MouseButton::Left, konteks.listener(|_, _, _, konteks| { konteks.stop_propagation(); }))
            .child(div().id("menu-pengaturan").absolute().right(px(MARGIN_MENU_HORIZONTAL)).top(px(POSISI_MENU_ATAS))
                .w(px(lebar)).max_h(px((f32::from(jendela.viewport_size().height) - POSISI_MENU_ATAS - 12.0).max(1.0)))
                .overflow_y_scroll().flex().flex_col().p_3().gap_2().rounded_md()
                .bg(rgba(warna_kaca_menu)).border_1().border_color(rgb(warna_border_kaca))
                .on_mouse_down(MouseButton::Left, konteks.listener(|_, _, _, konteks| { konteks.stop_propagation(); }))
                .child(div().flex().items_center().justify_between()
                    .child(div().text_color(rgb(warna_aksen)).child(bahasa.teks(Kunci::Pengaturan)))
                    .child(div().id("tutup-menu-pengaturan").w(px(LEBAR_TOMBOL_TOOLBAR)).h(px(TINGGI_KONTROL))
                        .flex().items_center().justify_center().rounded_md().cursor(CursorStyle::PointingHand)
                        .hover(move |gaya| gaya.bg(rgb(warna_tab_aktif)))
                        .child(buat_ikon(Ikon::Tutup, UKURAN_IKON, warna_aksen))
                        .on_mouse_down(MouseButton::Left, konteks.listener(|terminal, _, _, konteks| {
                            terminal.menu_pengaturan = false;
                            konteks.stop_propagation();
                            konteks.notify();
                        }))))
                .child(self.buat_pilihan_bahasa(konteks))
                .child(div().w_full().h(px(1.0)).flex_shrink_0().bg(rgb(warna_border_kaca)))
                .child(div().text_xs().text_color(rgb(warna_teks_sekunder)).child(bahasa.teks(Kunci::Tampilan)))
                .child(div().child(bahasa.teks(Kunci::GambarLatar)))
                .child(div().w_full().h(px(96.0)).rounded_sm().overflow_hidden().border_1()
                    .border_color(rgb(warna_border_kaca)).child(img(gambar).size_full().object_fit(ObjectFit::Cover)))
                .child(div().flex().gap_2().items_center()
                    .child(self.tombol_wallpaper(true, konteks)))
                .child(div().text_xs().text_color(rgb(warna_teks_sekunder)).child(
                    if self.wallpaper_memuat { bahasa.teks(Kunci::Memuat) }
                    else { self.wallpaper_pesan.map(|kunci| bahasa.teks(kunci)).unwrap_or("JPG, JPEG, PNG") }))
                .child(div().w_full().h(px(1.0)).flex_shrink_0().bg(rgb(warna_border_kaca)))
                .child(self.buat_input_warna_tema(konteks))
                .child(div().w_full().h(px(1.0)).flex_shrink_0().bg(rgb(warna_border_kaca)))
                .child(self.tombol_wallpaper(false, konteks)))
    }
}

#[cfg(test)]
mod pengujian_editor_warna {
    use super::EditorWarnaTema;
    #[test]
    fn editor_warna_menerima_hex_dan_menolak_input_rusak() {
        let mut edit = EditorWarnaTema::default();
        edit.isi(None);
        edit.pilih_semua = true;
        edit.sisipkan("#00d9ff");
        assert_eq!(edit.teks, "#00D9FF");
        assert_eq!(edit.warna(), Some(0x00d9ff));
        for salah in ["X", "##", "0", "é", "#12345678"] {
            edit.sisipkan(salah);
            assert_eq!(edit.teks, "#00D9FF");
        }
        edit.pilih_semua = true;
        edit.sisipkan("#bad");
        assert_eq!(edit.warna(), None);
    }
    #[test]
    fn editor_warna_menjaga_posisi_dan_seleksi() {
        let mut edit = EditorWarnaTema::default();
        edit.isi(Some("#123456"));
        edit.posisi = 3;
        edit.hapus(true);
        assert_eq!(edit.teks, "#13456");
        edit.sisipkan("a");
        assert_eq!(edit.teks, "#1A3456");
        edit.hapus(false);
        assert_eq!(edit.teks, "#1A456");
        edit.pilih_semua = true;
        edit.hapus(false);
        assert_eq!(edit.teks, "");
        assert_eq!(edit.posisi, 0);
    }
    #[test]
    fn editor_warna_default_memulihkan_nilai_dan_fokus() {
        let mut edit = EditorWarnaTema::default();
        edit.isi(Some("#00D9FF"));
        edit.fokus = true;
        edit.pilih_semua = true;
        edit.isi(None);
        assert_eq!(edit.warna(), Some(0xbc9aff));
        assert_eq!(edit.posisi, 7);
        assert!(!edit.fokus && !edit.pilih_semua);
    }
}
