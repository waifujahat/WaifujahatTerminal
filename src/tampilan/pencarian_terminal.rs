/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Terminal search
 * Purpose: Manages pane-local search input and navigation
 */

use waifujahat_terminal::lokalisasi::Kunci;
use gpui::{Context, CursorStyle, KeyDownEvent, MouseButton, Window, div, prelude::*, px, rgb};
use waifujahat_terminal::konfigurasi::PenyimpananArsip;
use waifujahat_terminal::terminal::{
    CakupanPencarian, HasilPencarian, IdSesi, OpsiPencarian, PembacaPencarianArsip, PencarianTerminal,
};

use super::{JendelaTerminal, ruang_sesi::RuangSesi};
use crate::tema::komponen::{
    LEBAR_PENCARIAN_MAKSIMUM, TINGGI_BARIS_PENCARIAN, TINGGI_OPSI_PENCARIAN, TINGGI_TOMBOL_PENCARIAN,
    WARNA_BILAH_PENCARIAN, WARNA_ERROR_PENCARIAN, WARNA_HOVER_PENCARIAN,
};
use crate::tema::{WARNA_AKSEN, WARNA_BORDER_KACA, WARNA_KACA_PENCARIAN, WARNA_LATAR, WARNA_TEKS};

const BATAS_KATA: usize = 512;

#[derive(Default)]
pub(super) struct PencarianPanel {
    pub(super) terbuka: bool,
    pub(super) input_aktif: bool,
    pub(super) lanjutan: bool,
    pub(super) kata: String,
    pub(super) hasil: PencarianTerminal,
    pub(super) cakupan: CakupanPencarian,
    pub(super) opsi: OpsiPencarian,
    pub(super) pembaca_arsip: Option<PembacaPencarianArsip>,
    pub(super) hasil_arsip: Vec<HasilPencarian>,
    pub(super) mencari_arsip: bool,
    pub(super) kesalahan_arsip: Option<String>,
    pub(super) hasil_arsip_dibatasi: bool,
    pub(super) indeks_aktif_arsip: Option<usize>,
}

#[derive(Clone, Copy)]
enum AksiPencarian {
    Sebelumnya,
    Berikutnya,
    Tutup,
    Lanjutan,
    Cakupan(CakupanPencarian),
    PekaHuruf,
    KataUtuh,
    Regex,
}

fn indeks_navigasi_terpadu(
    jumlah_disk: usize,
    jumlah_ram: usize,
    indeks_disk: Option<usize>,
    indeks_ram: Option<usize>,
    mundur: bool,
) -> Option<usize> {
    let jumlah = jumlah_disk.checked_add(jumlah_ram)?;
    if jumlah == 0 {
        return None;
    }
    let sekarang = indeks_disk
        .filter(|&indeks| indeks < jumlah_disk)
        .or_else(|| indeks_ram.filter(|&indeks| indeks < jumlah_ram).map(|indeks| jumlah_disk + indeks));
    Some(match sekarang {
        Some(0) if mundur => jumlah - 1,
        Some(indeks) if mundur => indeks - 1,
        Some(indeks) => (indeks + 1) % jumlah,
        None if mundur => jumlah - 1,
        None => 0,
    })
}

impl RuangSesi {
    pub(super) fn perbarui_pencarian(&mut self, kata_berubah: bool) {
        if !self.pencarian.terbuka {
            return;
        }
        if !self.mode_grid_aktif() || self.keadaan.motor.layar_alternatif_aktif() {
            self.pencarian = PencarianPanel::default();
            return;
        }
        if self.pencarian.kata.is_empty() {
            self.pencarian.hasil.bersihkan();
            self.batalkan_pencarian_arsip();
            return;
        }
        let baris = self.keadaan.motor.semua_baris();
        let jumlah_riwayat = self.keadaan.motor.jumlah_baris_riwayat();
        let cakupan = self.pencarian.cakupan;
        let opsi = self.pencarian.opsi;
        if kata_berubah {
            self.pencarian.hasil.cari_dengan_opsi(&baris, &self.pencarian.kata, jumlah_riwayat, cakupan, opsi);
            self.tuju_hasil_pencarian();
            self.mulai_pencarian_arsip();
        } else {
            self.pencarian.hasil.perbarui_dengan_opsi(&baris, &self.pencarian.kata, jumlah_riwayat, cakupan, opsi);
        }
    }
    fn batalkan_pencarian_arsip(&mut self) {
        if let Some(pembaca) = self.pencarian.pembaca_arsip.as_mut() {
            pembaca.batalkan();
        }
        self.pencarian.mencari_arsip = false;
        self.pencarian.hasil_arsip.clear();
        self.pencarian.kesalahan_arsip = None;
        self.pencarian.hasil_arsip_dibatasi = false;
        self.pencarian.indeks_aktif_arsip = None;
    }
    fn mulai_pencarian_arsip(&mut self) {
        self.batalkan_pencarian_arsip();
        if self.pencarian.cakupan == CakupanPencarian::LayarAktif || self.pencarian.hasil.kesalahan().is_some() {
            return;
        }
        let Some(identitas) = self.identitas_arsip_snapshot.as_deref() else {
            return;
        };
        if self.pencarian.pembaca_arsip.is_none() {
            let pembaca = PenyimpananArsip::bawaan()
                .map(|penyimpanan| penyimpanan.dengan_sinyal(std::sync::Arc::clone(&self.sinyal_arsip)))
                .and_then(PembacaPencarianArsip::baru);
            match pembaca {
                Ok(pembaca) => self.pencarian.pembaca_arsip = Some(pembaca),
                Err(kesalahan) => {
                    self.pencarian.kesalahan_arsip = Some(format!("{kesalahan:#}"));
                    return;
                }
            }
        }
        if let Some(pembaca) = self.pencarian.pembaca_arsip.as_mut() {
            match pembaca.minta(identitas, &self.pencarian.kata, self.pencarian.opsi) {
                Ok(_) => self.pencarian.mencari_arsip = true,
                Err(kesalahan) => {
                    self.pencarian.kesalahan_arsip = Some(format!("{kesalahan:#}"));
                }
            }
        }
    }
    pub(super) fn periksa_pencarian_arsip(&mut self) -> bool {
        if !self.pencarian.terbuka || !self.pencarian.mencari_arsip {
            return false;
        }
        let Some(pembaca) = self.pencarian.pembaca_arsip.as_mut() else {
            return false;
        };
        match pembaca.periksa() {
            Ok(None) => false,
            Ok(Some(hasil)) => {
                self.pencarian.hasil_arsip = hasil.hasil;
                self.pencarian.indeks_aktif_arsip = None;
                self.pencarian.hasil_arsip_dibatasi = hasil.dibatasi;
                self.pencarian.kesalahan_arsip = hasil.kesalahan;
                self.pencarian.mencari_arsip = false;
                true
            }
            Err(kesalahan) => {
                self.pencarian.kesalahan_arsip = Some(format!("{kesalahan:#}"));
                self.pencarian.mencari_arsip = false;
                true
            }
        }
    }
    fn tuju_hasil_pencarian(&mut self) {
        if let Some(hasil) = self.pencarian.hasil.aktif() {
            if self.keadaan.motor.tampilkan_baris(hasil.baris) {
                self.keadaan.batalkan_navigasi_perintah();
            }
            self.keadaan.viewport_arsip.kembali_ke_bawah();
            self.seleksi_arsip.bersihkan();
            self.keadaan.seleksi.bersihkan();
            self.arah_gulir_seleksi = 0;
        }
    }
    fn tuju_hasil_pencarian_arsip(&mut self) {
        let Some(hasil) =
            self.pencarian.indeks_aktif_arsip.and_then(|indeks| self.pencarian.hasil_arsip.get(indeks)).copied()
        else {
            return;
        };
        let jumlah_arsip = self.keadaan.statistik_arsip.jumlah_baris_tersedia().unwrap_or(0);
        let jumlah_riwayat = self.keadaan.motor.jumlah_baris_riwayat();
        if self.pengendali_viewport_arsip.is_none()
            || !self.keadaan.viewport_arsip.tuju_baris_arsip(hasil.baris, jumlah_arsip, jumlah_riwayat)
        {
            self.pencarian.kesalahan_arsip = Some("Baris arsip belum tersedia pada metadata viewport".to_owned());
            return;
        }
        self.keadaan.batalkan_navigasi_perintah();
        self.pencarian.kesalahan_arsip = None;
        self.sesuaikan_offset_motor();
        self.seleksi_arsip.bersihkan();
        self.keadaan.seleksi.bersihkan();
        self.arah_gulir_seleksi = 0;
    }
    fn navigasi_pencarian(&mut self, mundur: bool) {
        let jumlah_disk = self.pencarian.hasil_arsip.len();
        let jumlah_ram = self.pencarian.hasil.jumlah();
        let indeks_ram = self.pencarian.hasil.nomor_aktif().and_then(|nomor| nomor.checked_sub(1));
        let Some(indeks) =
            indeks_navigasi_terpadu(jumlah_disk, jumlah_ram, self.pencarian.indeks_aktif_arsip, indeks_ram, mundur)
        else {
            return;
        };
        if indeks < jumlah_disk {
            self.pencarian.indeks_aktif_arsip = Some(indeks);
            self.tuju_hasil_pencarian_arsip();
        } else {
            self.pencarian.indeks_aktif_arsip = None;
            if self.pencarian.hasil.pilih_indeks(indeks - jumlah_disk).is_some() {
                self.tuju_hasil_pencarian();
            }
        }
    }
    fn tambah_kata_pencarian(&mut self, teks: &str) {
        self.pencarian.input_aktif = true;
        let sisa = BATAS_KATA.saturating_sub(self.pencarian.kata.chars().count());
        let panjang_sebelum = self.pencarian.kata.len();
        self.pencarian.kata.extend(teks.chars().filter(|karakter| !karakter.is_control()).take(sisa));
        if self.pencarian.kata.len() != panjang_sebelum {
            self.perbarui_pencarian(true);
        }
    }
}

impl JendelaTerminal {
    pub(super) fn tangani_tombol_pencarian(&mut self, kejadian: &KeyDownEvent, konteks: &mut Context<Self>) -> bool {
        let tombol = &kejadian.keystroke;
        let nama = tombol.key.to_ascii_lowercase();
        let buka = nama == "f"
            && tombol.modifiers.control
            && tombol.modifiers.shift
            && !tombol.modifiers.alt
            && !tombol.modifiers.platform;
        if buka {
            self.buka_pencarian(konteks);
            return true;
        }
        if !self.ruang().pencarian.terbuka {
            return false;
        }
        if nama == "v" && tombol.modifiers.control {
            self.ruang_mut().pencarian.input_aktif = true;
            if let Some(teks) = konteks.read_from_clipboard().and_then(|isi| isi.text()) {
                self.ruang_mut().tambah_kata_pencarian(&teks);
            }
            konteks.notify();
            return true;
        }
        let ruang = self.ruang_mut();
        match nama.as_str() {
            "escape" | "esc" => {
                ruang.pencarian = PencarianPanel::default();
            }
            "enter" => {
                ruang.navigasi_pencarian(tombol.modifiers.shift);
            }
            "backspace" => {
                ruang.pencarian.input_aktif = true;
                if ruang.pencarian.kata.pop().is_some() {
                    ruang.perbarui_pencarian(true);
                }
            }
            _ => {
                if !tombol.modifiers.control
                    && !tombol.modifiers.alt
                    && !tombol.modifiers.platform
                    && let Some(teks) = tombol.key_char.as_deref()
                {
                    ruang.tambah_kata_pencarian(teks);
                }
            }
        }
        konteks.notify();
        true
    }
    fn fokus_panel_pencarian(&mut self, id: IdSesi, jendela: &mut Window, konteks: &mut Context<Self>) -> bool {
        if self.tarikan_panel.is_some() {
            return false;
        }
        if self.manajer.id_panel_aktif() != Some(id) {
            if self.ruang().mouse_tui_ditekan.is_some() {
                return false;
            }
            self.ruang_mut().keadaan.seleksi.selesai();
            self.ruang_mut().arah_gulir_seleksi = 0;
            if !self.manajer.pilih_panel(id) {
                return false;
            }
        }
        jendela.focus(&self.fokus, konteks);
        true
    }
    fn buat_tombol_pencarian(
        id: IdSesi,
        label: &'static str,
        aksi: AksiPencarian,
        aktif: bool,
        konteks: &mut Context<Self>,
    ) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_aksen = tema.warna(WARNA_AKSEN);
        let warna_bilah_pencarian = tema.warna(WARNA_BILAH_PENCARIAN);
        let warna_hover_pencarian = tema.warna(WARNA_HOVER_PENCARIAN);
        let bahasa = konteks.try_global::<super::PengaturanAplikasi>().map(|global| global.0.bahasa()).unwrap_or_default();
        div()
            .id(format!("pencarian-{label}-{}", id.nilai()))
            .h(px(TINGGI_TOMBOL_PENCARIAN))
            .px_2()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_sm()
            .bg(rgb(if aktif { warna_hover_pencarian } else { warna_bilah_pencarian }))
            .cursor(CursorStyle::PointingHand)
            .text_color(rgb(warna_aksen))
            .hover(move |gaya| gaya.bg(rgb(warna_hover_pencarian)))
            .child(match label {
                "All" => bahasa.teks(Kunci::CariSemua),
                "Screen" => bahasa.teks(Kunci::CariLayar),
                "History" => bahasa.teks(Kunci::CariRiwayat),
                _ => label,
            })
            .on_mouse_down(
                MouseButton::Left,
                konteks.listener(move |terminal, _, jendela, konteks| {
                    konteks.stop_propagation();
                    if !terminal.fokus_panel_pencarian(id, jendela, konteks) {
                        return;
                    }
                    let ruang = terminal.ruang_mut();
                    match aksi {
                        AksiPencarian::Tutup => {
                            ruang.pencarian = PencarianPanel::default();
                        }
                        AksiPencarian::Sebelumnya => {
                            ruang.navigasi_pencarian(true);
                        }
                        AksiPencarian::Berikutnya => {
                            ruang.navigasi_pencarian(false);
                        }
                        AksiPencarian::Lanjutan => {
                            ruang.pencarian.lanjutan = !ruang.pencarian.lanjutan;
                        }
                        AksiPencarian::Cakupan(cakupan) => {
                            if ruang.pencarian.cakupan != cakupan {
                                ruang.pencarian.cakupan = cakupan;
                                ruang.perbarui_pencarian(true);
                            }
                        }
                        AksiPencarian::PekaHuruf => {
                            ruang.pencarian.opsi.peka_huruf = !ruang.pencarian.opsi.peka_huruf;
                            ruang.perbarui_pencarian(true);
                        }
                        AksiPencarian::KataUtuh => {
                            ruang.pencarian.opsi.kata_utuh = !ruang.pencarian.opsi.kata_utuh;
                            ruang.perbarui_pencarian(true);
                        }
                        AksiPencarian::Regex => {
                            ruang.pencarian.opsi.regex = !ruang.pencarian.opsi.regex;
                            ruang.perbarui_pencarian(true);
                        }
                    }
                    konteks.notify();
                }),
            )
    }
    pub(super) fn buka_pencarian(&mut self, konteks: &mut Context<Self>) {
        if self.tarikan_panel.is_some() {
            return;
        }
        let ruang = self.ruang_mut();
        if !ruang.mode_grid_aktif() || ruang.keadaan.motor.layar_alternatif_aktif() || ruang.mouse_tui_ditekan.is_some()
        {
            return;
        }
        ruang.keadaan.batalkan_navigasi_perintah();
        ruang.keadaan.seleksi.bersihkan();
        ruang.arah_gulir_seleksi = 0;
        ruang.pencarian.terbuka = true;
        self.menu_split = None;
        konteks.notify();
    }
    pub(super) fn ubah_pencarian(&mut self, konteks: &mut Context<Self>) {
        if self.tarikan_panel.is_some() {
            return;
        }
        if self.ruang().pencarian.terbuka {
            self.ruang_mut().pencarian = PencarianPanel::default();
            konteks.notify();
        } else {
            self.buka_pencarian(konteks);
        }
    }
    pub(super) fn buat_bilah_pencarian(&self, id: IdSesi, konteks: &mut Context<Self>) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_aksen = tema.warna(WARNA_AKSEN);
        let warna_border_kaca = tema.warna(WARNA_BORDER_KACA);
        let warna_kaca_pencarian = tema.kaca(WARNA_KACA_PENCARIAN);
        let ruang = self.manajer.ambil(id).expect("Sesi panel tidak tersedia");
        let jumlah_disk = ruang.pencarian.hasil_arsip.len();
        let jumlah = ruang.pencarian.hasil.jumlah() + jumlah_disk;
        let aktif = ruang
            .pencarian
            .indeks_aktif_arsip
            .map(|indeks| indeks + 1)
            .or_else(|| ruang.pencarian.hasil.nomor_aktif().map(|nomor| nomor + jumlah_disk))
            .unwrap_or(0);
        let lanjutan = ruang.pencarian.lanjutan;
        let cakupan = ruang.pencarian.cakupan;
        let opsi = ruang.pencarian.opsi;
        let regex_tidak_valid = ruang.pencarian.hasil.kesalahan().is_some();
        let bahasa = self.pengaturan.bahasa();
        let disk = bahasa.teks(Kunci::ArsipDisk);
        let status_hasil = if regex_tidak_valid {
            bahasa.teks(Kunci::RegexTidakValid).to_string()
        } else if ruang.pencarian.kesalahan_arsip.is_some() {
            format!("{aktif}/{jumlah} | {}", bahasa.teks(Kunci::ArsipDiskGagal))
        } else if ruang.pencarian.mencari_arsip {
            format!("{aktif}/{jumlah} | {disk} ...")
        } else if ruang.pencarian.hasil_arsip_dibatasi {
            format!("{aktif}/{jumlah} | {disk} {}+", ruang.pencarian.hasil_arsip.len())
        } else if !ruang.pencarian.hasil_arsip.is_empty() {
            format!("{aktif}/{jumlah} | {disk} {}", ruang.pencarian.hasil_arsip.len())
        } else {
            format!("{aktif}/{jumlah}")
        };
        let kata_kosong = ruang.pencarian.kata.is_empty();
        let kata = if kata_kosong { bahasa.teks(Kunci::Cari).to_string() } else { ruang.pencarian.kata.clone() };
        let teks_pencarian = if self.manajer.id_panel_aktif() == Some(id) && ruang.pencarian.input_aktif {
            let kursor = div().w(px(1.0)).h(px(15.0)).flex_shrink_0().bg(rgb(warna_aksen));
            if kata_kosong {
                div().flex().items_center().gap_1().child(kursor)
            } else {
                div().flex().items_center().gap_1().child(kata).child(kursor)
            }
        } else if kata_kosong {
            div().flex().items_center().text_color(rgb(0x8992ab)).child(kata)
        } else {
            div().flex().items_center().child(kata)
        };
        let baris_utama = div()
            .w_full()
            .min_w_0()
            .h(px(TINGGI_BARIS_PENCARIAN))
            .flex()
            .items_center()
            .gap_1()
            .child(Self::buat_tombol_pencarian(
                id,
                if lanjutan { "⌄" } else { ">" },
                AksiPencarian::Lanjutan,
                lanjutan || cakupan != CakupanPencarian::Semua,
                konteks,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .px_2()
                    .py_1()
                    .bg(rgb(WARNA_LATAR))
                    .text_color(rgb(WARNA_TEKS))
                    .cursor(CursorStyle::IBeam)
                    .on_mouse_down(
                        MouseButton::Left,
                        konteks.listener(move |terminal, _, jendela, konteks| {
                            konteks.stop_propagation();
                            if terminal.fokus_panel_pencarian(id, jendela, konteks) {
                                terminal.ruang_mut().pencarian.input_aktif = true;
                                konteks.notify();
                            }
                        }),
                    )
                    .child(teks_pencarian),
            )
            .child(
                div().flex_shrink_0().text_xs().text_color(rgb(warna_aksen)).child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(rgb(if regex_tidak_valid { WARNA_ERROR_PENCARIAN } else { warna_aksen }))
                        .child(status_hasil),
                ),
            )
            .child(Self::buat_tombol_pencarian(id, "↑", AksiPencarian::Sebelumnya, false, konteks))
            .child(Self::buat_tombol_pencarian(id, "↓", AksiPencarian::Berikutnya, false, konteks))
            .child(Self::buat_tombol_pencarian(id, "×", AksiPencarian::Tutup, false, konteks));
        let mut bilah = div()
            .id(format!("bilah-pencarian-{}", id.nilai()))
            .w_full()
            .max_w(px(LEBAR_PENCARIAN_MAKSIMUM))
            .min_w_0()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .p_1()
            .bg(gpui::rgba(warna_kaca_pencarian))
            .border_1()
            .border_color(rgb(warna_border_kaca))
            .child(baris_utama);
        if lanjutan {
            bilah = bilah
                .child(
                    div()
                        .w_full()
                        .h(px(TINGGI_OPSI_PENCARIAN))
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(Self::buat_tombol_pencarian(
                            id,
                            "All",
                            AksiPencarian::Cakupan(CakupanPencarian::Semua),
                            cakupan == CakupanPencarian::Semua,
                            konteks,
                        ))
                        .child(Self::buat_tombol_pencarian(
                            id,
                            "Screen",
                            AksiPencarian::Cakupan(CakupanPencarian::LayarAktif),
                            cakupan == CakupanPencarian::LayarAktif,
                            konteks,
                        ))
                        .child(Self::buat_tombol_pencarian(
                            id,
                            "History",
                            AksiPencarian::Cakupan(CakupanPencarian::Riwayat),
                            cakupan == CakupanPencarian::Riwayat,
                            konteks,
                        )),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(TINGGI_OPSI_PENCARIAN))
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(Self::buat_tombol_pencarian(
                            id,
                            "Aa",
                            AksiPencarian::PekaHuruf,
                            opsi.peka_huruf,
                            konteks,
                        ))
                        .child(Self::buat_tombol_pencarian(id, "ab", AksiPencarian::KataUtuh, opsi.kata_utuh, konteks))
                        .child(Self::buat_tombol_pencarian(id, ".*", AksiPencarian::Regex, opsi.regex, konteks)),
                );
        }
        bilah.on_mouse_down(
            MouseButton::Left,
            konteks.listener(move |terminal, _, jendela, konteks| {
                konteks.stop_propagation();
                if terminal.fokus_panel_pencarian(id, jendela, konteks) {
                    konteks.notify();
                }
            }),
        )
    }
}

#[cfg(test)]
mod pengujian_navigasi_terpadu {
    use super::indeks_navigasi_terpadu;
    #[test]
    fn navigasi_disk_dan_ram_melingkar() {
        assert_eq!(indeks_navigasi_terpadu(2, 3, None, Some(0), true), Some(1));
        assert_eq!(indeks_navigasi_terpadu(2, 3, Some(1), None, false), Some(2));
        assert_eq!(indeks_navigasi_terpadu(2, 3, None, Some(2), false), Some(0));
        assert_eq!(indeks_navigasi_terpadu(2, 3, Some(0), None, true), Some(4));
    }
    #[test]
    fn navigasi_hanya_disk_dan_hanya_ram() {
        assert_eq!(indeks_navigasi_terpadu(3, 0, None, None, false), Some(0));
        assert_eq!(indeks_navigasi_terpadu(3, 0, Some(0), None, true), Some(2));
        assert_eq!(indeks_navigasi_terpadu(0, 2, None, Some(0), false), Some(1));
        assert_eq!(indeks_navigasi_terpadu(0, 2, None, Some(1), false), Some(0));
    }
    #[test]
    fn menolak_indeks_lama_dan_hasil_kosong() {
        assert_eq!(indeks_navigasi_terpadu(0, 0, None, None, false), None);
        assert_eq!(indeks_navigasi_terpadu(2, 0, Some(5), None, false), Some(0));
    }
}
