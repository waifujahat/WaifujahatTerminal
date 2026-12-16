/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Exit dialog
 * Purpose: Selects whether to preserve or discard the current session
 */

use gpui::{Context, CursorStyle, IntoElement, MouseButton, Window, div, prelude::*, px, rgb, rgba};
use super::{JendelaTerminal, workspace::AutosaveWorkspace};

#[derive(Clone, Copy)]
enum PilihanPenutupan {
    Simpan,
    JanganSimpan,
    Batal,
}

impl JendelaTerminal {
    pub(super) fn batalkan_dialog_penutupan(&mut self, konteks: &mut Context<Self>) {
        if self.penutupan_simpan_berjalan {
            return;
        }
        self.dialog_penutupan = false;
        self.pesan_penutupan = None;
        konteks.notify();
    }
    fn jalankan_pilihan_penutupan(
        &mut self,
        pilihan: PilihanPenutupan,
        jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) {
        if self.penutupan_simpan_berjalan {
            return;
        }
        match pilihan {
            PilihanPenutupan::Batal => {
                self.batalkan_dialog_penutupan(konteks);
            }
            PilihanPenutupan::Simpan => {
                if self.penutupan_tab.is_some() {
                    self.pesan_penutupan = Some("Tunggu penutupan tab selesai sebelum menyimpan workspace".into());
                    konteks.notify();
                    return;
                }
                let sesi_sibuk = self.manajer.iter_sesi_mut().any(|(_, ruang)| {
                    ruang.sesi.is_some()
                        && (ruang.keadaan.siklus.berjalan()
                            || ruang.keadaan.motor.layar_alternatif_aktif()
                            || ruang.mouse_tui_ditekan.is_some())
                });
                if sesi_sibuk {
                    self.pesan_penutupan = Some(
                        "Masih ada perintah atau aplikasi interaktif yang berjalan. Selesaikan dahulu sebelum menyimpan."
                            .to_owned(),
                    );
                    konteks.notify();
                    return;
                }
                if self.penyimpan_workspace.is_none() {
                    self.pesan_penutupan = Some("Penyimpan workspace tidak tersedia".to_owned());
                    konteks.notify();
                    return;
                }
                if let Some(kesalahan) = &self.kesalahan_penyelesaian_arsip {
                    self.pesan_penutupan =
                        Some(format!("Finalisasi arsip pernah gagal: {kesalahan}. Arsip tidak akan diabaikan."));
                    konteks.notify();
                    return;
                }
                for (_, ruang) in self.manajer.iter_sesi_mut() {
                    if let Some(sesi) = ruang.sesi.as_ref()
                        && let Err(kesalahan) = sesi.kirim("exit\r")
                    {
                        self.pesan_penutupan = Some(format!("Gagal meminta sesi keluar: {kesalahan:#}"));
                        konteks.notify();
                        return;
                    }
                }
                self.penutupan_simpan_berjalan = true;
                self.awal_penutupan_simpan = Some(std::time::Instant::now());
                self.pesan_penutupan =
                    Some("Menunggu shell keluar dan menyelesaikan arsip sebelum menutup jendela".to_owned());
                konteks.notify();
            }
            PilihanPenutupan::JanganSimpan => {
                let hasil = match &self.penyimpan_workspace {
                    Some(penyimpan) => penyimpan.tandai_reset(),
                    None => AutosaveWorkspace::tandai_reset_tanpa_penyimpan(),
                };
                match hasil {
                    Ok(()) => {
                        self.penyimpan_workspace = None;
                        jendela.remove_window();
                    }
                    Err(kesalahan) => {
                        self.pesan_penutupan = Some(format!("Gagal menjadwalkan reset sesi: {kesalahan:#}"));
                        konteks.notify();
                    }
                }
            }
        }
    }
    fn buat_tombol_penutupan(
        &self,
        identitas: &'static str,
        judul: &'static str,
        pilihan: PilihanPenutupan,
        warna: u32,
        konteks: &mut Context<Self>,
    ) -> impl IntoElement {
        let (lebar, warna_hover): (f32, u32) = match pilihan {
            PilihanPenutupan::Simpan => (88.0, 0x62477b),
            PilihanPenutupan::JanganSimpan => (144.0, 0x414b65),
            PilihanPenutupan::Batal => (82.0, 0x303649),
        };
        div()
            .id(identitas)
            .w(px(lebar))
            .flex()
            .items_center()
            .justify_center()
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgba(0x9885bd55))
            .bg(rgba((warna << 8) | 0xe8))
            .text_sm()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .cursor(CursorStyle::PointingHand)
            .hover(move |gaya| gaya.bg(rgba((warna_hover << 8) | 0xed)))
            .child(judul)
            .on_mouse_down(
                MouseButton::Left,
                konteks.listener(move |terminal, _, jendela, konteks| {
                    terminal.jalankan_pilihan_penutupan(pilihan, jendela, konteks);
                    konteks.stop_propagation();
                }),
            )
    }
    pub(super) fn buat_dialog_penutupan(&self, konteks: &mut Context<Self>) -> impl IntoElement {
        let mut dialog = div()
            .id("dialog-penutupan")
            .w(px(400.0))
            .flex()
            .flex_col()
            .p_4()
            .gap_3()
            .rounded_lg()
            .border_1()
            .border_color(rgba(0xbca0ff55))
            .bg(rgba(0x191e30d8))
            .text_color(rgb(0xe7eaf4))
            .child(div().text_lg().font_weight(gpui::FontWeight::BOLD).child("Tutup terminal?"))
            .child(div().text_sm().text_color(rgb(0xaeb7cf)).child("Simpan sesi sebelum keluar?"))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .gap_2()
                    .child(self.buat_tombol_penutupan(
                        "pilihan-batal",
                        "Batal",
                        PilihanPenutupan::Batal,
                        0x202536,
                        konteks,
                    ))
                    .child(self.buat_tombol_penutupan(
                        "pilihan-tanpa-simpan",
                        "Jangan Simpan",
                        PilihanPenutupan::JanganSimpan,
                        0x303649,
                        konteks,
                    ))
                    .child(self.buat_tombol_penutupan(
                        "pilihan-simpan",
                        "Simpan",
                        PilihanPenutupan::Simpan,
                        0x493663,
                        konteks,
                    )),
            );
        if let Some(pesan) = &self.pesan_penutupan {
            let warna = if self.penutupan_simpan_berjalan { 0xb9c4db } else { 0xf1adad };
            dialog = dialog.child(div().text_xs().text_color(rgb(warna)).child(pesan.clone()));
        }
        div()
            .id("dialog-penutupan-overlay")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x090d1a99))
            .on_mouse_down(
                MouseButton::Left,
                konteks.listener(|_, _, _, konteks| {
                    konteks.stop_propagation();
                }),
            )
            .child(dialog)
    }
}
