/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Interaction
 * Purpose: Handles keyboard, mouse, clipboard and PTY input
 */

use std::time::{Duration, Instant};
use gpui::{
    ClipboardItem, Context, Font, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, TextRun,
    Window, px, white,
};

use waifujahat_terminal::terminal::{
    AksiPengajuan, PengubahTombol, PosisiSeleksi, RekamanTombolWin32, SeleksiTerminal, TombolKhusus, TombolTerminal,
    sandi_tempel, teks_seleksi_arsip,
};

use super::{JendelaTerminal, ruang_sesi::RuangSesi};

pub(super) fn petakan_tombol_khusus(nama: &str) -> Option<TombolKhusus> {
    let tombol = match nama {
        "up" | "arrowup" => TombolKhusus::Atas,
        "down" | "arrowdown" => TombolKhusus::Bawah,
        "left" | "arrowleft" => TombolKhusus::Kiri,
        "right" | "arrowright" => TombolKhusus::Kanan,
        "home" => TombolKhusus::Awal,
        "end" => TombolKhusus::Akhir,
        "insert" => TombolKhusus::Sisipkan,
        "delete" => TombolKhusus::HapusSesudah,
        "pageup" | "page-up" | "page_up" => TombolKhusus::HalamanAtas,
        "pagedown" | "page-down" | "page_down" => TombolKhusus::HalamanBawah,
        _ => {
            let nomor = nama.strip_prefix('f')?.parse::<u8>().ok()?;
            if !(1..=12).contains(&nomor) {
                return None;
            }
            TombolKhusus::Fungsi(nomor)
        }
    };
    Some(tombol)
}

impl RuangSesi {
    pub(super) fn posisi_dari_mouse(&self, posisi: Point<Pixels>, jendela: &mut Window) -> Option<PosisiSeleksi> {
        let mode_grid = self.mode_grid_aktif();
        let jumlah_baris_disk = if mode_grid && self.sedang_melihat_arsip_disk() {
            self.keadaan
                .rentang_viewport_arsip()
                .map_or(0, |rentang| rentang.arsip.len().min(self.keadaan.motor.ukuran().1))
        } else {
            0
        };
        let baris = if mode_grid { Vec::new() } else { self.baris_seleksi() };
        let jumlah_terlihat = if mode_grid { self.keadaan.motor.ukuran().1 } else { baris.len() };
        if jumlah_terlihat == 0 {
            return None;
        }
        let offset = self.gulir.offset();
        let mut indeks_baris = 0;
        for indeks in 0..jumlah_terlihat {
            let Some(batas) = self.gulir.bounds_for_item(indeks) else {
                continue;
            };
            let atas = batas.top() + offset.y;
            let bawah = batas.bottom() + offset.y;
            if posisi.y < atas {
                break;
            }
            indeks_baris = indeks;
            if posisi.y <= bawah {
                break;
            }
        }
        let batas = self.gulir.bounds_for_item(indeks_baris)?;
        let posisi_x = posisi.x - (batas.left() + offset.x) - px(self.lebar_gutter_eksekusi());
        if mode_grid {
            let lebar = self.lebar_karakter_grid(jendela);
            return self
                .keadaan
                .motor
                .posisi_seleksi_grid(indeks_baris.checked_sub(jumlah_baris_disk)?, f32::from(posisi_x) / lebar);
        }
        let teks = baris.get(indeks_baris)?;
        if teks.is_empty() {
            return Some(PosisiSeleksi::baru(indeks_baris, 0));
        }
        let font = Font { family: self.pengaturan.keluarga_font.clone().into(), ..Default::default() };
        let run = TextRun {
            len: teks.len(),
            font,
            color: white(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let bentuk = jendela.text_system().shape_line(
            teks.clone().into(),
            px(self.pengaturan.ukuran_font_efektif()),
            &[run],
            None,
        );
        let indeks_byte = bentuk.closest_index_for_x(posisi_x).min(teks.len());
        let kolom = teks.char_indices().take_while(|(indeks, _)| *indeks < indeks_byte).count();
        Some(PosisiSeleksi::baru(indeks_baris, kolom))
    }
    pub(super) fn posisi_arsip_dari_mouse(&self, posisi: Point<Pixels>, jendela: &mut Window) -> Option<PosisiSeleksi> {
        if !self.mode_grid_aktif() || !self.sedang_melihat_arsip_disk() {
            return None;
        }
        let rentang = self.keadaan.rentang_viewport_arsip()?.arsip;
        let tinggi = rentang.len().min(self.keadaan.motor.ukuran().1);
        let offset = self.gulir.offset();
        for indeks in 0..tinggi {
            let batas = self.gulir.bounds_for_item(indeks)?;
            let atas = batas.top() + offset.y;
            let bawah = batas.bottom() + offset.y;
            if posisi.y < atas || posisi.y > bawah {
                continue;
            }
            let indeks_arsip = rentang.start.checked_add(indeks)?;
            let teks = self.pengendali_viewport_arsip.as_ref()?.baca_baris(indeks_arsip)?;
            if teks.is_empty() {
                return Some(PosisiSeleksi::baru(indeks_arsip, 0));
            }
            let posisi_x = posisi.x - (batas.left() + offset.x) - px(self.lebar_gutter_eksekusi());
            let font = Font { family: self.pengaturan.keluarga_font.clone().into(), ..Default::default() };
            let run = TextRun {
                len: teks.len(),
                font,
                color: white(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let bentuk = jendela.text_system().shape_line(
                teks.to_owned().into(),
                px(self.pengaturan.ukuran_font_efektif()),
                &[run],
                None,
            );
            let indeks_byte = bentuk.closest_index_for_x(posisi_x).min(teks.len());
            let kolom = teks.char_indices().take_while(|(awal, _)| *awal < indeks_byte).count();
            return Some(PosisiSeleksi::baru(indeks_arsip, kolom));
        }
        None
    }
    fn teks_arsip_terpilih(&self) -> Option<String> {
        let pengendali = self.pengendali_viewport_arsip.as_ref()?;
        teks_seleksi_arsip(&self.seleksi_arsip, |indeks| pengendali.baca_baris(indeks).map(str::to_owned))
    }
    pub(super) fn mouse_ditekan(
        &mut self,
        kejadian: &MouseDownEvent,
        jendela: &mut Window,
        konteks: &mut Context<JendelaTerminal>,
    ) {
        self.arah_gulir_seleksi = 0;
        if self.tangani_tekan_mouse_tui(kejadian, jendela, konteks) {
            return;
        }
        if let Some(posisi) = self.posisi_arsip_dari_mouse(kejadian.position, jendela) {
            self.keadaan.seleksi.bersihkan();
            let teks = self
                .pengendali_viewport_arsip
                .as_ref()
                .and_then(|pengendali| pengendali.baca_baris(posisi.baris))
                .unwrap_or("")
                .to_owned();
            match kejadian.click_count {
                3.. => {
                    self.seleksi_arsip.mulai(PosisiSeleksi::baru(posisi.baris, 0));
                    self.seleksi_arsip.perbarui(PosisiSeleksi::baru(posisi.baris, teks.chars().count()));
                    self.seleksi_arsip.selesai();
                }
                2 => {
                    let mut sementara = SeleksiTerminal::baru();
                    sementara.pilih_kata(&[teks], PosisiSeleksi::baru(0, posisi.kolom));
                    self.seleksi_arsip.bersihkan();
                    if let Some((awal, akhir)) = sementara.rentang() {
                        self.seleksi_arsip.mulai(PosisiSeleksi::baru(posisi.baris, awal.kolom));
                        self.seleksi_arsip.perbarui(PosisiSeleksi::baru(posisi.baris, akhir.kolom));
                        self.seleksi_arsip.selesai();
                    }
                }
                _ => self.seleksi_arsip.mulai(posisi),
            }
            konteks.notify();
            return;
        }
        self.seleksi_arsip.bersihkan();
        let Some(posisi) = self.posisi_dari_mouse(kejadian.position, jendela) else {
            self.keadaan.seleksi.bersihkan();
            konteks.notify();
            return;
        };
        match kejadian.click_count {
            3.. => {
                let baris = self.baris_seleksi();
                self.keadaan.seleksi.pilih_baris(&baris, posisi.baris);
            }
            2 => {
                let baris = self.baris_seleksi();
                self.keadaan.seleksi.pilih_kata(&baris, posisi);
            }
            _ => {
                self.keadaan.seleksi.mulai(posisi);
            }
        }
        konteks.notify();
    }
    pub(super) fn mouse_digerakkan(
        &mut self,
        kejadian: &MouseMoveEvent,
        jendela: &mut Window,
        konteks: &mut Context<JendelaTerminal>,
    ) {
        if self.mouse_tui_ditekan.is_some() {
            return;
        }
        if self.seleksi_arsip.sedang_memilih() {
            if kejadian.pressed_button != Some(MouseButton::Left) {
                self.seleksi_arsip.selesai();
                return;
            }
            if let Some(posisi) = self.posisi_arsip_dari_mouse(kejadian.position, jendela) {
                self.seleksi_arsip.perbarui(posisi);
                konteks.notify();
            }
            return;
        }
        if !self.keadaan.seleksi.sedang_memilih() {
            self.arah_gulir_seleksi = 0;
            return;
        }
        if kejadian.pressed_button != Some(MouseButton::Left) {
            self.arah_gulir_seleksi = 0;
            self.keadaan.seleksi.selesai();
            return;
        }
        if self.mode_grid_aktif() {
            let offset = self.gulir.offset();
            let tinggi = self.keadaan.motor.ukuran().1;
            let batas_pertama = self.gulir.bounds_for_item(0);
            let batas_atas = batas_pertama.as_ref().map(|batas| batas.top() + offset.y);
            let batas_bawah =
                self.gulir.bounds_for_item(tinggi.saturating_sub(1)).map(|batas| batas.bottom() + offset.y);
            self.arah_gulir_seleksi = match (batas_atas, batas_bawah) {
                (Some(atas), _) if kejadian.position.y < atas => {
                    langkah_gulir_seleksi(f32::from(atas - kejadian.position.y))
                }
                (_, Some(bawah)) if kejadian.position.y > bawah => {
                    -langkah_gulir_seleksi(f32::from(kejadian.position.y - bawah))
                }
                _ => 0,
            };
            if let Some(batas) = batas_pertama {
                let posisi_x = kejadian.position.x - (batas.left() + offset.x) - px(self.lebar_gutter_eksekusi());
                self.kolom_gulir_seleksi = f32::from(posisi_x) / self.lebar_karakter_grid(jendela);
            }
        } else {
            self.arah_gulir_seleksi = 0;
        }
        if let Some(posisi) = self.posisi_dari_mouse(kejadian.position, jendela) {
            self.keadaan.seleksi.perbarui(posisi);
            konteks.notify();
        }
    }
    fn salin_seleksi(&mut self, konteks: &mut Context<JendelaTerminal>) {
        let teks = if self.seleksi_arsip.rentang().is_some() {
            match self.teks_arsip_terpilih() {
                Some(teks) => teks,
                None => {
                    self.status = "Seleksi arsip tidak tersedia di cache".into();
                    konteks.notify();
                    return;
                }
            }
        } else {
            let baris = self.baris_seleksi();
            let Some(teks) = self.keadaan.seleksi.teks_terpilih(&baris) else {
                return;
            };
            teks
        };
        konteks.write_to_clipboard(ClipboardItem::new_string(teks));
        self.status = "Copy".into();
        self.batas_status_salin = Some(Instant::now() + Duration::from_secs(3));
        konteks.notify();
    }
    fn tempel_clipboard(&mut self, konteks: &mut Context<JendelaTerminal>) {
        let Some(teks) = konteks.read_from_clipboard().and_then(|isi| isi.text()) else {
            return;
        };
        if teks.is_empty() {
            return;
        }
        if self.mode_grid_aktif() && self.keadaan.nomor_navigasi_aktif().is_none() {
            self.keadaan.motor.kembali_ke_bawah();
        }
        let Some(sesi) = &self.sesi else {
            self.status = "Sesi terminal tidak tersedia".into();
            konteks.notify();
            return;
        };
        let berbingkai = self.keadaan.motor.tempel_berbingkai_aktif();
        let data = sandi_tempel(&teks, berbingkai);
        if let Err(kesalahan) = sesi.kirim_bytes(&data) {
            self.status = format!("Gagal menempel teks: {kesalahan}");
            konteks.notify();
            return;
        }
        self.batalkan_navigasi_karena_input();
        self.status = "Paste".into();
        self.batas_status_salin = Some(Instant::now() + Duration::from_secs(3));
        self.kembali_ke_bawah_terpadu();
        self.gulir.scroll_to_bottom();
        konteks.notify();
    }
    fn kirim_perintah_shell(&mut self) {
        if !self.keadaan.siklus.siap() {
            return;
        }
        let Some(sesi) = &self.sesi else {
            self.status = "Sesi terminal tidak tersedia".into();
            return;
        };
        let indeks_baris = self.keadaan.layar.baris().iter().rposition(|baris| !baris.trim().is_empty()).unwrap_or(0);
        let Some(bytes) = self.keadaan.motor.sandi_tombol(TombolTerminal::Enter) else {
            return;
        };
        if let Err(kesalahan) = sesi.kirim_bytes(&bytes) {
            self.status = format!("Gagal mengirim Enter: {kesalahan}");
            return;
        }
        self.batalkan_navigasi_karena_input();
        if self.keadaan.siklus.mulai(indeks_baris, Instant::now()) {
            self.keadaan.motor.tandai_baris_eksekusi(self.keadaan.siklus.jumlah_eksekusi());
        }
        self.keadaan.seleksi.bersihkan();
        self.status.clear();
    }
    pub(super) fn batalkan_navigasi_karena_input(&mut self) {
        if self.keadaan.nomor_navigasi_aktif().is_none() {
            return;
        }
        self.kembali_ke_bawah_terpadu();
        self.keadaan.seleksi.bersihkan();
        self.arah_gulir_seleksi = 0;
        self.gulir.scroll_to_bottom();
    }
    fn gulir_input_biasa_ke_bawah(&mut self) {
        if self.keadaan.nomor_navigasi_aktif().is_none() {
            self.kembali_ke_bawah_terpadu();
            self.gulir.scroll_to_bottom();
        }
    }
    fn kirim_input_langsung(&mut self, tombol: TombolTerminal<'_>) {
        let Some(sesi) = &self.sesi else {
            self.status = "Sesi terminal tidak tersedia".into();
            return;
        };
        let Some(bytes) = self.keadaan.motor.sandi_tombol(tombol) else {
            return;
        };
        if let Err(kesalahan) = sesi.kirim_bytes(&bytes) {
            self.status = format!("Gagal mengirim input: {kesalahan}");
            return;
        }
        if !bytes.is_empty() {
            self.batalkan_navigasi_karena_input();
        }
    }
    pub(super) fn pindah_kursor_mouse(&mut self, posisi: PosisiSeleksi) {
        if !self.mendukung_integrasi_shell()
            || !self.mode_grid_aktif()
            || self.keadaan.siklus.berjalan()
            || self.keadaan.siklus.menunggu_konfirmasi()
            || self.keadaan.motor.layar_alternatif_aktif()
            || self.keadaan.motor.offset_riwayat() > 0
        {
            return;
        }
        let (baris_kursor, kolom_kursor) = self.keadaan.motor.posisi_kursor();
        let indeks_baris = self.keadaan.motor.jumlah_baris_riwayat() + baris_kursor;
        if posisi.baris != indeks_baris {
            return;
        }
        let baris = self.keadaan.motor.semua_baris();
        let Some(teks) = baris.get(indeks_baris) else {
            return;
        };
        if !teks.starts_with("PS ")
            || !teks.is_ascii()
            || teks.len() >= self.keadaan.motor.ukuran().0
            || kolom_kursor > teks.len()
            || baris[indeks_baris + 1..].iter().any(|teks| !teks.trim().is_empty())
        {
            return;
        }
        let Some(awal_input) = teks.find("> ").map(|indeks| indeks + 2) else {
            return;
        };
        if posisi.kolom < awal_input || posisi.kolom > teks.len() || kolom_kursor < awal_input {
            return;
        }
        let (tombol, jumlah) = if posisi.kolom < kolom_kursor {
            (TombolTerminal::Kiri, kolom_kursor - posisi.kolom)
        } else {
            (TombolTerminal::Kanan, posisi.kolom - kolom_kursor)
        };
        if jumlah == 0 {
            return;
        }
        let data: Vec<u8> = std::iter::repeat_n(tombol, jumlah)
            .filter_map(|tombol| self.keadaan.motor.sandi_tombol(tombol))
            .flatten()
            .collect();
        let Some(sesi) = &self.sesi else {
            return;
        };
        if let Err(kesalahan) = sesi.kirim_bytes(&data) {
            self.status = format!("Gagal memindahkan kursor: {kesalahan}");
        } else if !data.is_empty() {
            self.batalkan_navigasi_karena_input();
        }
    }
    fn rentang_seleksi_input(&self) -> Option<(usize, usize)> {
        if !self.mode_grid_aktif()
            || self.keadaan.siklus.berjalan()
            || self.keadaan.motor.layar_alternatif_aktif()
            || self.keadaan.motor.offset_riwayat() > 0
            || self.sesi.is_none()
        {
            return None;
        }
        let (awal, akhir) = self.keadaan.seleksi.rentang()?;
        let (baris_kursor, kolom_kursor) = self.keadaan.motor.posisi_kursor();
        let indeks_baris = self.keadaan.motor.jumlah_baris_riwayat() + baris_kursor;
        if awal.baris != indeks_baris || akhir.baris != indeks_baris {
            return None;
        }
        let baris = self.keadaan.motor.semua_baris();
        let teks = baris.get(indeks_baris)?;
        if !teks.starts_with("PS ")
            || !teks.is_ascii()
            || teks.len() >= self.keadaan.motor.ukuran().0
            || kolom_kursor > teks.len()
            || baris[indeks_baris + 1..].iter().any(|teks| !teks.trim().is_empty())
        {
            return None;
        }
        let awal_input = teks.find("> ")? + 2;
        if kolom_kursor < awal_input || awal.kolom < awal_input || akhir.kolom > teks.len() || awal.kolom >= akhir.kolom
        {
            return None;
        }
        Some((awal.kolom - awal_input, akhir.kolom - awal.kolom))
    }
    fn hapus_seleksi_input(&mut self, tombol: TombolTerminal<'_>) -> bool {
        if !self.mendukung_integrasi_shell() || self.keadaan.seleksi.rentang().is_none() {
            return false;
        }
        let Some((mulai, panjang)) = self.rentang_seleksi_input() else {
            self.status = "Seleksi bukan bagian dari perintah aktif".into();
            return true;
        };
        let data: Vec<u8> = std::iter::once(TombolTerminal::Awal)
            .chain(std::iter::repeat_n(TombolTerminal::Kanan, mulai))
            .chain(std::iter::repeat_n(TombolTerminal::PilihKanan, panjang))
            .chain(std::iter::once(tombol))
            .filter_map(|tombol| self.keadaan.motor.sandi_tombol(tombol))
            .flatten()
            .collect();
        let Some(sesi) = &self.sesi else {
            self.status = "Sesi terminal tidak tersedia".into();
            return true;
        };
        if let Err(kesalahan) = sesi.kirim_bytes(&data) {
            self.status = format!("Gagal menghapus seleksi: {kesalahan}");
            return true;
        }
        if !data.is_empty() {
            self.batalkan_navigasi_karena_input();
        }
        self.keadaan.seleksi.bersihkan();
        self.status.clear();
        true
    }
    fn ajukan_perintah_shell(&mut self) {
        match self.keadaan.siklus.ajukan() {
            AksiPengajuan::Konfirmasi => {
                self.batalkan_navigasi_karena_input();
                self.status.clear();
            }
            AksiPengajuan::Jalankan => {
                self.kirim_perintah_shell();
            }
            AksiPengajuan::Abaikan => {}
        }
    }
    pub(super) fn proses_tombol(
        &mut self,
        kejadian: &KeyDownEvent,
        rekaman_win32: Option<RekamanTombolWin32>,
        identitas_kitty: &str,
        diulang: bool,
        _jendela: &mut Window,
        konteks: &mut Context<JendelaTerminal>,
    ) {
        let tombol = &kejadian.keystroke;
        let nama_tombol = tombol.key.to_ascii_lowercase();
        let shell_siap = self.mendukung_integrasi_shell()
            && self.sesi.is_some()
            && (self.keadaan.siklus.siap() || self.keadaan.siklus.menunggu_konfirmasi())
            && !self.keadaan.motor.layar_alternatif_aktif();
        if shell_siap
            && nama_tombol == "f8"
            && !tombol.modifiers.control
            && !tombol.modifiers.platform
            && !tombol.modifiers.alt
            && !tombol.modifiers.shift
        {
            self.keadaan.siklus.ubah_konfirmasi();
            self.status = if self.keadaan.siklus.konfirmasi_aktif() {
                "Konfirmasi menjalankan perintah diaktifkan"
            } else {
                "Konfirmasi menjalankan perintah dinonaktifkan"
            }
            .into();
            konteks.notify();
            return;
        }
        if self.keadaan.siklus.menunggu_konfirmasi() {
            let tanpa_pengubah = !tombol.modifiers.control && !tombol.modifiers.platform && !tombol.modifiers.alt;
            if tanpa_pengubah {
                match nama_tombol.as_str() {
                    "y" => {
                        self.keadaan.siklus.selesaikan_konfirmasi();
                        self.kirim_perintah_shell();
                        self.gulir_input_biasa_ke_bawah();
                        konteks.notify();
                        return;
                    }
                    "n" | "escape" | "esc" => {
                        self.keadaan.siklus.selesaikan_konfirmasi();
                        self.kirim_input_langsung(TombolTerminal::Kontrol('c'));
                        self.status = "Perintah tidak dijalankan".into();
                        konteks.notify();
                        return;
                    }
                    "enter" => return,
                    _ => {}
                }
            }
            self.keadaan.siklus.selesaikan_konfirmasi();
            self.status.clear();
        }
        if self.mode_grid_aktif()
            && tombol.modifiers.shift
            && !tombol.modifiers.control
            && !tombol.modifiers.platform
            && !tombol.modifiers.alt
        {
            let tinggi = self.keadaan.motor.ukuran().1;
            let jumlah_baris = tinggi.saturating_sub(1).max(1);
            let langkah = isize::try_from(jumlah_baris).unwrap_or(isize::MAX);
            let perpindahan = match nama_tombol.as_str() {
                "pageup" | "page-up" | "page_up" => langkah,
                "pagedown" | "page-down" | "page_down" => -langkah,
                _ => 0,
            };
            if perpindahan != 0 {
                self.geser_riwayat_terpadu(perpindahan);
                self.keadaan.seleksi.bersihkan();
                konteks.notify();
                return;
            }
        }
        if self.keadaan.motor.kitty_aktif() {
            if kejadian.prefer_character_input
                && let Some(teks) = tombol.key_char.as_deref()
                && !teks.chars().any(char::is_control)
            {
                self.kirim_input_langsung(TombolTerminal::Teks(teks));
                konteks.notify();
                return;
            }
            let shortcut_internal = tombol.modifiers.control
                && !tombol.modifiers.alt
                && (nama_tombol == "v"
                    || (nama_tombol == "c"
                        && (self.keadaan.seleksi.rentang().is_some() || self.seleksi_arsip.rentang().is_some()))
                    || (shell_siap && matches!(nama_tombol.as_str(), "m" | "j")));
            if !shortcut_internal && self.kirim_tombol_kitty(kejadian, rekaman_win32, identitas_kitty, diulang) {
                self.gulir_input_biasa_ke_bawah();
                konteks.notify();
                return;
            }
        }
        if !tombol.modifiers.platform
            && let Some(tombol_khusus) = petakan_tombol_khusus(&nama_tombol)
        {
            if tombol_khusus == TombolKhusus::HapusSesudah
                && !tombol.modifiers.control
                && !tombol.modifiers.alt
                && self.hapus_seleksi_input(TombolTerminal::HapusSesudah)
            {
                konteks.notify();
                return;
            }
            if self.mode_grid_aktif()
                && self.keadaan.nomor_navigasi_aktif().is_none()
                && (self.keadaan.motor.offset_riwayat() > 0 || self.keadaan.viewport_arsip.offset() > 0)
            {
                self.kembali_ke_bawah_terpadu();
                self.keadaan.seleksi.bersihkan();
            }
            if !kejadian.is_held
                && let Some(rekaman) = rekaman_win32
                && self.tekan_tombol_win32(rekaman)
            {
                self.gulir_input_biasa_ke_bawah();
                konteks.stop_propagation();
                konteks.notify();
                return;
            }
            let pengubah = PengubahTombol {
                shift: tombol.modifiers.shift,
                alt: tombol.modifiers.alt,
                kontrol: tombol.modifiers.control,
            };
            self.kirim_input_langsung(TombolTerminal::Khusus(tombol_khusus, pengubah));
            self.gulir_input_biasa_ke_bawah();
            konteks.notify();
            return;
        }
        let shortcut_kontrol_internal =
            matches!(nama_tombol.as_str(), "c" | "v") || (shell_siap && matches!(nama_tombol.as_str(), "m" | "j"));
        if tombol.modifiers.control
            && !tombol.modifiers.alt
            && !tombol.modifiers.platform
            && !shortcut_kontrol_internal
            && !kejadian.is_held
            && let Some(rekaman) = rekaman_win32
            && matches!(rekaman.kode_virtual, 0x41..=0x5A)
            && rekaman.unicode == rekaman.kode_virtual - 0x40
            && rekaman.status_kontrol & 0x000C != 0
            && self.tekan_tombol_win32(rekaman)
        {
            self.gulir_input_biasa_ke_bawah();
            konteks.stop_propagation();
            konteks.notify();
            return;
        }
        if tombol.modifiers.control || tombol.modifiers.platform {
            match nama_tombol.as_str() {
                "c" => {
                    let ada_seleksi = self.seleksi_arsip.rentang().is_some()
                        || self
                            .keadaan
                            .seleksi
                            .teks_terpilih(&self.baris_seleksi())
                            .is_some_and(|teks| !teks.is_empty());
                    if ada_seleksi {
                        self.salin_seleksi(konteks);
                    } else {
                        self.kirim_input_langsung(TombolTerminal::Kontrol('c'));
                    }
                }
                "v" => {
                    self.tempel_clipboard(konteks);
                }
                "a" => {
                    self.kirim_input_langsung(TombolTerminal::Kontrol('a'));
                }
                "m" | "j" if shell_siap => {
                    self.ajukan_perintah_shell();
                }
                _ if tombol.modifiers.control && !tombol.modifiers.alt => {
                    let mut karakter = tombol.key.chars();
                    if let Some(huruf) = karakter.next()
                        && karakter.next().is_none()
                        && huruf.is_ascii_alphabetic()
                    {
                        self.kirim_input_langsung(TombolTerminal::Kontrol(huruf));
                    }
                }
                _ => {}
            }
            konteks.notify();
            return;
        }
        if tombol.modifiers.alt {
            if !tombol.modifiers.control
                && !tombol.modifiers.platform
                && !kejadian.is_held
                && let Some(rekaman) = rekaman_win32
                && matches!(rekaman.kode_virtual, 0x41..=0x5A)
                && matches!(rekaman.unicode, 0x41..=0x5A | 0x61..=0x7A)
                && rekaman.status_kontrol & 0x0003 != 0
                && rekaman.status_kontrol & 0x000C == 0
                && self.tekan_tombol_win32(rekaman)
            {
                self.gulir_input_biasa_ke_bawah();
                konteks.stop_propagation();
                konteks.notify();
            }
            return;
        }
        if nama_tombol == "backspace" && self.hapus_seleksi_input(TombolTerminal::HapusSebelum) {
            konteks.notify();
            return;
        }
        if self.mode_grid_aktif()
            && self.keadaan.nomor_navigasi_aktif().is_none()
            && (self.keadaan.motor.offset_riwayat() > 0 || self.keadaan.viewport_arsip.offset() > 0)
        {
            self.kembali_ke_bawah_terpadu();
            self.keadaan.seleksi.bersihkan();
        }
        let masukan_win32 = rekaman_win32.filter(|rekaman| match nama_tombol.as_str() {
            "enter" | "return" => !shell_siap && rekaman.kode_virtual == 0x0D,
            "tab" | "backtab" => rekaman.kode_virtual == 0x09,
            "backspace" => rekaman.kode_virtual == 0x08,
            "escape" | "esc" => rekaman.kode_virtual == 0x1B,
            _ => {
                matches!(rekaman.unicode, 0x20..=0x7E)
                    && tombol.key_char.as_deref().is_none_or(|teks| teks.as_bytes() == [rekaman.unicode as u8])
            }
        });
        if !kejadian.is_held
            && let Some(rekaman) = masukan_win32
            && self.tekan_tombol_win32(rekaman)
        {
            self.gulir_input_biasa_ke_bawah();
            konteks.stop_propagation();
            konteks.notify();
            return;
        }
        match nama_tombol.as_str() {
            "escape" | "esc" => {
                self.kirim_input_langsung(TombolTerminal::Escape);
            }
            "enter" if shell_siap => {
                self.ajukan_perintah_shell();
            }
            "enter" => {
                self.kirim_input_langsung(TombolTerminal::Enter);
            }
            "tab" | "backtab" => {
                let tombol_tab = if tombol.modifiers.shift || nama_tombol == "backtab" {
                    TombolTerminal::TabMundur
                } else {
                    TombolTerminal::Tab
                };
                self.kirim_input_langsung(tombol_tab);
            }
            "backspace" => {
                self.kirim_input_langsung(TombolTerminal::HapusSebelum);
            }
            "delete" => {
                self.kirim_input_langsung(TombolTerminal::HapusSesudah);
            }
            "up" | "arrowup" => {
                self.kirim_input_langsung(TombolTerminal::Atas);
            }
            "down" | "arrowdown" => {
                self.kirim_input_langsung(TombolTerminal::Bawah);
            }
            "left" | "arrowleft" => {
                let tombol_terminal =
                    if tombol.modifiers.shift { TombolTerminal::PilihKiri } else { TombolTerminal::Kiri };
                self.kirim_input_langsung(tombol_terminal);
            }
            "right" | "arrowright" => {
                let tombol_terminal =
                    if tombol.modifiers.shift { TombolTerminal::PilihKanan } else { TombolTerminal::Kanan };
                self.kirim_input_langsung(tombol_terminal);
            }
            "home" => {
                self.kirim_input_langsung(TombolTerminal::Awal);
            }
            "end" => {
                self.kirim_input_langsung(TombolTerminal::Akhir);
            }
            _ => {
                if let Some(teks) = tombol.key_char.as_deref()
                    && !teks.chars().any(char::is_control)
                {
                    self.kirim_input_langsung(TombolTerminal::Teks(teks));
                }
            }
        }
        self.gulir_input_biasa_ke_bawah();
        konteks.notify();
    }
}

fn langkah_gulir_seleksi(jarak: f32) -> i8 {
    if jarak <= 0.0 {
        0
    } else if jarak <= 8.0 {
        1
    } else if jarak <= 16.0 {
        3
    } else if jarak <= 24.0 {
        6
    } else {
        12
    }
}

#[cfg(all(test, feature = "local-tests"))]
#[rustfmt::skip]
#[path = "../../tests/unit/regresi_gulir_seleksi.rs"]
mod regresi_gulir_seleksi;

#[cfg(all(test, windows, feature = "local-tests"))]
#[rustfmt::skip]
#[path = "../../tests/unit/regresi_pemulihan_workspace.rs"]
mod regresi_pemulihan_workspace;

#[cfg(all(test, windows, feature = "local-tests"))]
#[rustfmt::skip]
#[path = "../../tests/unit/regresi_lifecycle_ssh.rs"]
mod regresi_lifecycle_ssh;
