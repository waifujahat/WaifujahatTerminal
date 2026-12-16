/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Terminal sizing
 * Purpose : Calculates PTY dimensions from configured font metrics
 */

use gpui::{Font, TextRun, Window, px, white};
use super::ruang_sesi::RuangSesi;

impl RuangSesi {
    pub(super) fn lebar_gutter_eksekusi(&self) -> f32 {
        if self.mode_grid_aktif() { 22.0 } else { 0.0 }
    }
    pub(super) fn lebar_karakter_grid(&self, jendela: &mut Window) -> f32 {
        let contoh = "MMMMMMMMMM";
        let run = TextRun {
            len: contoh.len(),
            font: Font { family: self.pengaturan.keluarga_font.clone().into(), ..Default::default() },
            color: white(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let bentuk =
            jendela.text_system().shape_line(contoh.into(), px(self.pengaturan.ukuran_font_efektif()), &[run], None);
        (f32::from(bentuk.width) / 10.0).round().max(1.0)
    }
    pub(super) fn ukuran_panel(&self, lebar_karakter: f32) -> Option<(u16, u16)> {
        let batas = self.gulir.bounds();
        let lebar = (f32::from(batas.size.width) - self.lebar_gutter_eksekusi()).max(0.0);
        let tinggi = f32::from(batas.size.height);
        self.pengaturan.ukuran_grid(lebar, tinggi, lebar_karakter)
    }
    pub(super) fn sesuaikan_ukuran_panel(&mut self, ukuran: (u16, u16)) -> bool {
        if !self.mutasi_grid_diizinkan() {
            return false;
        }
        let (kolom, baris) = ukuran;
        if self.ukuran_terakhir_diminta == Some(ukuran) {
            return false;
        }
        if self.ukuran_pty != ukuran
            && self.pengendali_arsip.as_ref().is_some_and(|pengendali| pengendali.kesalahan().is_none())
            && !self.keadaan.motor.cadangkan_riwayat_sebelum_resize_vertikal(usize::from(baris))
        {
            let pesan = "Resize tertunda: kapasitas riwayat belum tersedia";
            let berubah = self.status != pesan;
            self.status = pesan.to_owned();
            return berubah;
        }
        if self.ukuran_pty == ukuran {
            self.ukuran_terakhir_diminta = Some(ukuran);
            return false;
        }
        let hasil = if let Some(sesi) = self.sesi.as_ref() {
            self.keadaan
                .ubah_ukuran_pty_dengan(usize::from(kolom), usize::from(baris), || sesi.ubah_ukuran(kolom, baris))
        } else {
            self.keadaan.ubah_ukuran_dengan(usize::from(kolom), usize::from(baris), || Ok(()))
        };
        match hasil {
            Ok(true) => {
                self.ukuran_pty = ukuran;
                self.ukuran_terakhir_diminta = Some(ukuran);
                true
            }
            Ok(false) => {
                let pesan = "Resize ditolak oleh motor VT: ukuran atau riwayat tidak dapat dipertahankan";
                let berubah = self.status != pesan;
                self.status = pesan.to_owned();
                berubah
            }
            Err(kesalahan) => {
                let pesan = format!("Gagal resize ConPTY : {kesalahan}");
                let berubah = self.status != pesan;
                self.status = pesan;
                berubah
            }
        }
    }
}
