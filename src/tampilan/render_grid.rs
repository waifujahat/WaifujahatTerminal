/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Terminal grid rendering
 * Purpose: Renders native terminal cells, colors and text selection
 */

use std::{ops::Range, time::Duration};
use gpui::{Context, CursorStyle, MouseButton, Window, div, prelude::*, px, rgb, rgba};
use super::{JendelaTerminal, ruang_sesi::RuangSesi};
use crate::tema::kontras::PaletKontras;
use crate::tema::komponen::{WARNA_EDITOR_TAB, WARNA_SELEKSI_EDITOR_TAB};
use waifujahat_terminal::terminal::intelligence_lanjutan::Kind;
use crate::tema::{WARNA_AKSEN, WARNA_LATAR, WARNA_TEKS};
use waifujahat_terminal::terminal::{HasilEksekusi, HasilPencarian, IdSesi, KeadaanSesi, SiklusPerintah};

const WARNA_SELEKSI: u32 = 0x493663;
const WARNA_PENCARIAN: u32 = 0x65502b;
const WARNA_PENCARIAN_AKTIF: u32 = 0xd49b35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JenisSorotArsip {
    Normal,
    Cocok,
    Aktif,
    Seleksi,
}

fn hasil_pencarian_baris(hasil: &[HasilPencarian], indeks: usize) -> &[HasilPencarian] {
    let awal = hasil.partition_point(|temuan| temuan.baris < indeks);
    let akhir = hasil.partition_point(|temuan| temuan.baris <= indeks);
    &hasil[awal..akhir]
}

fn potongan_sorot_arsip(
    teks: &str,
    hasil: &[HasilPencarian],
    aktif: Option<HasilPencarian>,
    seleksi: Option<(usize, usize)>,
) -> Vec<(String, JenisSorotArsip)> {
    let mut potongan_hasil = Vec::new();
    let mut potongan = String::new();
    let mut sebelumnya = None;
    let mut indeks_hasil = 0;
    for (indeks, karakter) in teks.chars().enumerate() {
        while hasil.get(indeks_hasil).is_some_and(|temuan| temuan.selesai <= indeks) {
            indeks_hasil += 1;
        }
        let cocok = hasil.get(indeks_hasil).is_some_and(|temuan| temuan.mulai <= indeks && indeks < temuan.selesai);
        let cocok_aktif = aktif.is_some_and(|temuan| temuan.mulai <= indeks && indeks < temuan.selesai);
        let terpilih = seleksi.is_some_and(|(mulai, selesai)| mulai <= indeks && indeks < selesai);
        let jenis = if terpilih {
            JenisSorotArsip::Seleksi
        } else if cocok_aktif {
            JenisSorotArsip::Aktif
        } else if cocok {
            JenisSorotArsip::Cocok
        } else {
            JenisSorotArsip::Normal
        };
        if let Some(jenis_sebelumnya) = sebelumnya
            && jenis_sebelumnya != jenis
        {
            potongan_hasil.push((std::mem::take(&mut potongan), jenis_sebelumnya));
        }
        potongan.push(karakter);
        sebelumnya = Some(jenis);
    }
    if let Some(jenis) = sebelumnya {
        potongan_hasil.push((potongan, jenis));
    }
    potongan_hasil
}

fn hasil_dekorasi(siklus: &SiklusPerintah, nomor: u64) -> Option<HasilEksekusi> {
    siklus.riwayat_eksekusi().rev().find(|rekaman| rekaman.nomor == nomor).map(|rekaman| rekaman.hasil)
}

const DURASI_ROTASI_SPINNER: u128 = 850;
const UKURAN_IKON_EKSEKUSI: f32 = 14.0;
const KETEBALAN_IKON_EKSEKUSI: f32 = 1.8;
const RADIUS_IKON_EKSEKUSI: f32 = 5.5;

fn sudut_spinner(waktu: Duration) -> f32 {
    let fase = waktu.as_millis() % DURASI_ROTASI_SPINNER;
    fase as f32 / DURASI_ROTASI_SPINNER as f32 * std::f32::consts::TAU
}

fn titik_lingkaran(pusat: gpui::Point<gpui::Pixels>, radius: f32, sudut: f32) -> gpui::Point<gpui::Pixels> {
    gpui::point(pusat.x + px(radius * sudut.cos()), pusat.y + px(radius * sudut.sin()))
}

fn gambar_lingkaran(pusat: gpui::Point<gpui::Pixels>, radius: f32, warna: gpui::Rgba, jendela: &mut Window) {
    let mut lintasan = gpui::PathBuilder::stroke(px(KETEBALAN_IKON_EKSEKUSI));
    lintasan.move_to(titik_lingkaran(pusat, radius, 0.0));
    for langkah in 1..=64 {
        let sudut = std::f32::consts::TAU * langkah as f32 / 64.0;
        lintasan.line_to(titik_lingkaran(pusat, radius, sudut));
    }
    lintasan.close();
    if let Ok(path) = lintasan.build() {
        jendela.paint_path(path, warna);
    }
}

fn buat_spinner(waktu: Duration) -> impl IntoElement {
    let sudut = sudut_spinner(waktu);
    gpui::canvas(
        |_, _, _| (),
        move |batas, _, jendela, _| {
            let pusat = batas.center();
            gambar_lingkaran(pusat, RADIUS_IKON_EKSEKUSI, gpui::rgba(0xbc9aff26), jendela);
            let mut busur = gpui::PathBuilder::stroke(px(KETEBALAN_IKON_EKSEKUSI));
            busur.move_to(titik_lingkaran(pusat, RADIUS_IKON_EKSEKUSI, sudut));
            for langkah in 1..=48 {
                let fase = langkah as f32 / 48.0;
                let sudut_baru = sudut + std::f32::consts::TAU * 0.75 * fase;
                busur.line_to(titik_lingkaran(pusat, RADIUS_IKON_EKSEKUSI, sudut_baru));
            }
            if let Ok(path) = busur.build() {
                jendela.paint_path(path, rgb(0xbc9aff));
            }
        },
    )
    .w(px(UKURAN_IKON_EKSEKUSI))
    .h(px(UKURAN_IKON_EKSEKUSI))
    .flex_shrink_0()
}

fn buat_ikon_berhasil() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |batas, _, jendela, _| {
            let pusat = batas.center();
            let warna = rgb(0x72d4ab);
            gambar_lingkaran(pusat, RADIUS_IKON_EKSEKUSI, warna, jendela);
            let mut centang = gpui::PathBuilder::stroke(px(KETEBALAN_IKON_EKSEKUSI));
            centang.move_to(gpui::point(pusat.x - px(2.8), pusat.y + px(0.3)));
            centang.line_to(gpui::point(pusat.x - px(0.8), pusat.y + px(2.4)));
            centang.line_to(gpui::point(pusat.x + px(3.2), pusat.y - px(2.4)));
            if let Ok(path) = centang.build() {
                jendela.paint_path(path, warna);
            }
        },
    )
    .w(px(UKURAN_IKON_EKSEKUSI))
    .h(px(UKURAN_IKON_EKSEKUSI))
    .flex_shrink_0()
}

fn buat_ikon_gagal() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |batas, _, jendela, _| {
            let pusat = batas.center();
            let warna = rgb(0xf1adad);
            gambar_lingkaran(pusat, RADIUS_IKON_EKSEKUSI, warna, jendela);
            let mut silang = gpui::PathBuilder::stroke(px(KETEBALAN_IKON_EKSEKUSI));
            silang.move_to(gpui::point(pusat.x - px(2.5), pusat.y - px(2.5)));
            silang.line_to(gpui::point(pusat.x + px(2.5), pusat.y + px(2.5)));
            silang.move_to(gpui::point(pusat.x + px(2.5), pusat.y - px(2.5)));
            silang.line_to(gpui::point(pusat.x - px(2.5), pusat.y + px(2.5)));
            if let Ok(path) = silang.build() {
                jendela.paint_path(path, warna);
            }
        },
    )
    .w(px(UKURAN_IKON_EKSEKUSI))
    .h(px(UKURAN_IKON_EKSEKUSI))
    .flex_shrink_0()
}

fn simbol_dekorasi(hasil: HasilEksekusi, _waktu: Duration) -> (&'static str, u32) {
    match hasil {
        HasilEksekusi::Berjalan => ("", 0xbc9aff),
        HasilEksekusi::Berhasil => ("", 0x72d4ab),
        HasilEksekusi::Gagal => ("", 0xf1adad),
        HasilEksekusi::TidakDiketahui => ("?", 0x8992ab),
        HasilEksekusi::Terhenti => ("\u{25a0}", 0x8992ab),
    }
}

const JEDA_TOOLTIP_EKSEKUSI: Duration = Duration::from_millis(350);

fn judul_tooltip_eksekusi(hasil: HasilEksekusi) -> (&'static str, u32) {
    match hasil {
        HasilEksekusi::Berjalan => ("Eksekusi berjalan", 0xbc9aff),
        HasilEksekusi::Berhasil => ("Eksekusi berhasil", 0x72d4ab),
        HasilEksekusi::Gagal => ("Eksekusi gagal", 0xf1adad),
        HasilEksekusi::TidakDiketahui => ("Status tidak diketahui", 0x8992ab),
        HasilEksekusi::Terhenti => ("Eksekusi terhenti", 0x8992ab),
    }
}

fn format_durasi_tooltip(durasi: Option<Duration>) -> String {
    let Some(durasi) = durasi else {
        return "—".to_owned();
    };
    let detik = durasi.as_secs();
    if detik >= 3600 {
        format!("{} jam {} menit {} detik", detik / 3600, (detik % 3600) / 60, detik % 60)
    } else if detik >= 60 {
        format!("{} menit {} detik", detik / 60, detik % 60)
    } else if detik == 0 {
        format!("{} ms", durasi.as_millis())
    } else {
        format!("{:.2} detik", durasi.as_secs_f64())
    }
}

struct TooltipEksekusi {
    terminal: gpui::WeakEntity<JendelaTerminal>,
    id: IdSesi,
    nomor: u64,
}

impl gpui::Render for TooltipEksekusi {
    fn render(&mut self, jendela: &mut Window, konteks: &mut Context<Self>) -> impl IntoElement {
        let informasi = self.terminal.upgrade().and_then(|terminal| {
            let terminal = terminal.read(konteks);
            let ruang = terminal.manajer.ambil(self.id)?;
            if !ruang.mode_grid_aktif() || ruang.keadaan.motor.layar_alternatif_aktif() {
                return None;
            }
            let siklus = &ruang.keadaan.siklus;
            let rekaman = siklus.riwayat_eksekusi().rev().find(|rekaman| rekaman.nomor == self.nomor)?;
            let durasi = if rekaman.hasil == HasilEksekusi::Berjalan {
                match siklus.status() {
                    waifujahat_terminal::terminal::StatusPerintah::Berjalan { mulai, .. } => Some(mulai.elapsed()),
                    _ => None,
                }
            } else {
                rekaman.durasi
            };
            Some((rekaman.hasil, rekaman.kode_keluar, durasi))
        });
        let Some((hasil, kode_keluar, durasi)) = informasi else {
            return div()
                .rounded_md()
                .bg(rgb(0x202536))
                .p_2()
                .text_xs()
                .text_color(rgb(0x8992ab))
                .child("Eksekusi tidak tersedia");
        };
        let (judul, warna) = judul_tooltip_eksekusi(hasil);
        let ikon = match hasil {
            HasilEksekusi::Berjalan => {
                jendela.request_animation_frame();
                buat_spinner(durasi.unwrap_or_default()).into_any_element()
            }
            HasilEksekusi::Berhasil => buat_ikon_berhasil().into_any_element(),
            HasilEksekusi::Gagal => buat_ikon_gagal().into_any_element(),
            _ => {
                let (simbol, warna) = simbol_dekorasi(hasil, Duration::ZERO);
                div()
                    .w(px(UKURAN_IKON_EKSEKUSI))
                    .h(px(UKURAN_IKON_EKSEKUSI))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(rgb(warna))
                    .child(simbol)
                    .into_any_element()
            }
        };
        let kode = kode_keluar.map(|kode| kode.to_string()).unwrap_or_else(|| "—".to_owned());
        div()
            .min_w(px(220.0))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .border_1()
            .border_color(rgb(0x3b4258))
            .bg(rgb(0x202536))
            .text_size(px(12.0))
            .line_height(px(18.0))
            .text_color(rgb(WARNA_TEKS))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(ikon)
                    .child(div().flex_1().text_color(rgb(warna)).child(judul))
                    .child(div().text_color(rgb(0x8992ab)).child(format!("#{}", self.nomor))),
            )
            .child(div().w_full().h(px(1.0)).bg(rgb(0x3b4258)))
            .child(baris_tooltip_eksekusi("Exit code", kode))
            .child(baris_tooltip_eksekusi("Durasi", format_durasi_tooltip(durasi)))
    }
}

fn baris_tooltip_eksekusi(judul: &'static str, nilai: String) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(div().text_color(rgb(0x8992ab)).child(judul))
        .child(div().text_color(rgb(WARNA_TEKS)).child(nilai))
}

fn prompt_powershell_siap(teks: &str, kolom_kursor: usize) -> bool {
    let Some(sisa) = teks.strip_prefix("PS ") else {
        return false;
    };
    let Some((direktori, input)) = sisa.split_once('>') else {
        return false;
    };
    if direktori.trim().is_empty() || !direktori.is_ascii() {
        return false;
    }
    if !input.is_empty() && !input.starts_with(' ') {
        return false;
    }
    let awal_input = "PS ".len() + direktori.len() + 2;
    kolom_kursor >= awal_input
}

fn buat_ikon_prompt_aktif(warna: u32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |batas, _, jendela, _| {
            let pusat = batas.center();
            let mut chevron = gpui::PathBuilder::stroke(px(KETEBALAN_IKON_EKSEKUSI));
            chevron.move_to(gpui::point(pusat.x - px(2.0), pusat.y - px(4.0)));
            chevron.line_to(gpui::point(pusat.x + px(2.0), pusat.y));
            chevron.line_to(gpui::point(pusat.x - px(2.0), pusat.y + px(4.0)));
            if let Ok(path) = chevron.build() {
                jendela.paint_path(path, rgb(warna));
            }
        },
    )
    .w(px(UKURAN_IKON_EKSEKUSI))
    .h(px(UKURAN_IKON_EKSEKUSI))
    .flex_shrink_0()
}

const KETEBALAN_GARIS_BLOK: f32 = 1.5;
const KETEBALAN_HIGHLIGHT_NAVIGASI: f32 = 2.0;
const WARNA_HIGHLIGHT_NAVIGASI: u32 = (WARNA_AKSEN << 8) | 0x1f;

fn baris_highlight_navigasi(keadaan: &KeadaanSesi, tinggi: usize, jumlah_disk: usize) -> Option<usize> {
    let tinggi_ram = tinggi.checked_sub(jumlah_disk)?;
    let baris = keadaan.baris_navigasi_terlihat(tinggi_ram)?;
    let indeks = jumlah_disk.checked_add(baris)?;
    (indeks < tinggi).then_some(indeks)
}

fn buat_indikator_highlight_navigasi(tinggi: f32, warna: u32) -> impl IntoElement {
    div().absolute().left(px(0.0)).top(px(0.0)).w(px(KETEBALAN_HIGHLIGHT_NAVIGASI)).h(px(tinggi)).bg(rgb(warna))
}

fn warna_blok_perintah(hasil: HasilEksekusi) -> Option<u32> {
    match hasil {
        HasilEksekusi::Berhasil => Some(0x72d4ab73),
        HasilEksekusi::Gagal => Some(0xf1adad73),
        HasilEksekusi::TidakDiketahui | HasilEksekusi::Terhenti => Some(0x8992ab73),
        HasilEksekusi::Berjalan => None,
    }
}

fn warna_blok_pada_baris(blok: &[(u64, Range<usize>)], siklus: &SiklusPerintah, baris: usize) -> Option<u32> {
    let mut cocok = blok.iter().filter(|(_, rentang)| rentang.contains(&baris));
    let (nomor, _) = cocok.next()?;
    if cocok.next().is_some() {
        return None;
    }
    warna_blok_perintah(hasil_dekorasi(siklus, *nomor)?)
}

fn buat_garis_blok_perintah(warna: u32, tinggi: f32) -> impl IntoElement {
    div().w(px(KETEBALAN_GARIS_BLOK)).h(px(tinggi)).flex_shrink_0().bg(gpui::rgba(warna))
}

impl RuangSesi {
    fn jumlah_baris_disk_dekorasi(&self, tinggi: usize) -> usize {
        if self.sedang_melihat_arsip_disk() {
            self.keadaan.rentang_viewport_arsip().map_or(0, |rentang| rentang.arsip.len().min(tinggi))
        } else {
            0
        }
    }
    pub(super) fn dekorasi_berjalan_terlihat(&self) -> bool {
        if !self.keadaan.siklus.berjalan() {
            return false;
        }
        let tinggi = self.keadaan.motor.ukuran().1;
        let jumlah_disk = self.jumlah_baris_disk_dekorasi(tinggi);
        self.keadaan.motor.penanda_baris_terlihat().into_iter().any(|(baris, nomor)| {
            baris < tinggi.saturating_sub(jumlah_disk)
                && hasil_dekorasi(&self.keadaan.siklus, nomor) == Some(HasilEksekusi::Berjalan)
        })
    }
    pub(super) fn mode_grid_aktif(&self) -> bool {
        match std::env::var("WAIFUJAHAT_RENDER_GRID") {
            Ok(nilai) => nilai == "1",
            Err(_) => true,
        }
    }
    pub(super) fn baris_seleksi(&self) -> Vec<String> {
        if !self.mode_grid_aktif() {
            return self.baris_terminal();
        }
        self.keadaan.motor.semua_baris()
    }
    pub(super) fn buat_keluaran_grid(
        &self,
        id: IdSesi,
        panel_aktif: bool,
        jendela: &mut Window,
        konteks: &mut Context<JendelaTerminal>,
    ) -> impl IntoElement {
        let tema = crate::tema::PaletTema::dari_konteks(konteks);
        let warna_aksen = tema.warna(WARNA_AKSEN);
        let warna_seleksi = tema.warna(WARNA_SELEKSI);
        let warna_highlight_navigasi = tema.kaca(WARNA_HIGHLIGHT_NAVIGASI);
        let lebar_karakter = self.lebar_karakter_grid(jendela);
        let tinggi_baris = self.pengaturan.tinggi_baris();
        let mut palet = PaletKontras::baru(self.pengaturan.alfa_latar());
        let snapshot = self.keadaan.motor.ambil_snapshot(WARNA_TEKS, WARNA_LATAR);
        let (baris_kursor, kolom_kursor) = snapshot.posisi_kursor;
        let kursor_terlihat = snapshot.kursor_terlihat;
        let jumlah_kolom = snapshot.kolom;
        let indeks_awal_tampilan = self.keadaan.motor.indeks_awal_tampilan();
        let sedang_melihat_riwayat =
            self.keadaan.motor.offset_riwayat() > 0 || self.keadaan.viewport_arsip.offset() > 0;
        let rentang_disk = if self.sedang_melihat_arsip_disk() {
            self.keadaan.rentang_viewport_arsip().map_or(0..0, |rentang| rentang.arsip)
        } else {
            0..0
        };
        let jumlah_baris_disk = rentang_disk.len().min(snapshot.tinggi);
        let tinggi_tampilan = snapshot.tinggi;
        let mut baris_motor = snapshot.baris.into_iter();
        let penanda = self.keadaan.motor.penanda_baris_terlihat();
        let blok = self.keadaan.blok_perintah_terlihat(tinggi_tampilan.saturating_sub(jumlah_baris_disk));
        let highlight_navigasi = baris_highlight_navigasi(&self.keadaan, tinggi_tampilan, jumlah_baris_disk);
        let waktu_animasi = self
            .keadaan
            .siklus
            .eksekusi_terakhir()
            .and_then(|rekaman| rekaman.mulai.elapsed().ok())
            .unwrap_or_default();
        let lebar_gutter = self.lebar_gutter_eksekusi();
        let mut keluaran = div()
            .id(format!("keluaran-grid-{}", id.nilai()))
            .relative()
            .w_full()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .track_scroll(&self.gulir)
            .font_family(self.pengaturan.keluarga_font.clone())
            .text_size(px(self.pengaturan.ukuran_font_efektif()))
            .line_height(px(tinggi_baris))
            .cursor(CursorStyle::IBeam)
            .on_scroll(konteks.listener(move |terminal, kejadian: &gpui::ScrollEvent, jendela, konteks| {
                let delta = kejadian.delta.pixel_delta(px(tinggi_baris));
                let jarak = f32::from(delta.y);
                if let Some(ruang) = terminal.manajer.ambil_mut(id) {
                    let jumlah = ruang.pengaturan.langkah_gulir_grid(jarak);
                    if jumlah == 0 {
                        return;
                    }
                    ruang.geser_riwayat_terpadu(jumlah);
                    ruang.arah_gulir_seleksi = 0;
                    if ruang.keadaan.seleksi.sedang_memilih()
                        && let Some(posisi) = ruang.posisi_dari_mouse(kejadian.position, jendela)
                    {
                        ruang.keadaan.seleksi.perbarui(posisi);
                    }
                }
                konteks.stop_propagation();
                konteks.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                konteks.listener(move |terminal, kejadian, jendela, konteks| {
                    terminal.mouse_ditekan_panel(id, kejadian, jendela, konteks);
                    konteks.stop_propagation();
                }),
            );
        for indeks in 0..tinggi_tampilan {
            if indeks < jumlah_baris_disk {
                let indeks_arsip = rentang_disk.start + indeks;
                let baris_cache =
                    self.pengendali_viewport_arsip.as_ref().and_then(|pengendali| pengendali.baca_baris(indeks_arsip));
                let teks = baris_cache
                    .map(str::to_owned)
                    .unwrap_or_else(|| if indeks != 0 { String::new() } else { "Memuat riwayat...".to_owned() });
                let mut elemen = div()
                    .id(format!("baris-grid-{indeks}"))
                    .w_full()
                    .h(px(tinggi_baris))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .text_color(rgb(WARNA_TEKS))
                    .child(div().w(px(lebar_gutter)).flex_shrink_0());
                let hasil_baris = if self.pencarian.terbuka && baris_cache.is_some() {
                    hasil_pencarian_baris(&self.pencarian.hasil_arsip, indeks_arsip)
                } else {
                    &[]
                };
                let hasil_aktif = self
                    .pencarian
                    .indeks_aktif_arsip
                    .and_then(|nomor| self.pencarian.hasil_arsip.get(nomor))
                    .copied()
                    .filter(|hasil| hasil.baris == indeks_arsip);
                let seleksi = self.seleksi_arsip.potongan_baris(indeks_arsip, &teks);
                if hasil_baris.is_empty() && seleksi.is_none() {
                    elemen = elemen.child(teks);
                } else {
                    for (teks, jenis) in potongan_sorot_arsip(&teks, hasil_baris, hasil_aktif, seleksi) {
                        let (warna_teks, warna_latar) = match jenis {
                            JenisSorotArsip::Normal => (WARNA_TEKS, None),
                            JenisSorotArsip::Cocok => (WARNA_TEKS, Some(WARNA_PENCARIAN)),
                            JenisSorotArsip::Aktif => (0x101010, Some(WARNA_PENCARIAN_AKTIF)),
                            JenisSorotArsip::Seleksi => (WARNA_TEKS, Some(warna_seleksi)),
                        };
                        let mut elemen_teks = div().whitespace_nowrap().text_color(rgb(warna_teks)).child(teks);
                        if let Some(warna) = warna_latar {
                            elemen_teks = elemen_teks.bg(rgb(warna));
                        }
                        elemen = elemen.child(elemen_teks);
                    }
                }
                keluaran = keluaran.child(elemen);
                continue;
            }
            let Some(baris) = baris_motor.next() else {
                break;
            };
            let indeks_motor = indeks - jumlah_baris_disk;
            let navigasi_aktif = highlight_navigasi == Some(indeks);
            let kursor_aktif =
                panel_aktif && !sedang_melihat_riwayat && kursor_terlihat && indeks_motor == baris_kursor;
            let indeks_seleksi = indeks_awal_tampilan + indeks_motor;
            let hasil_pencarian = self.pencarian.hasil.hasil_baris(indeks_seleksi);
            let hasil_aktif =
                if self.pencarian.indeks_aktif_arsip.is_none() { self.pencarian.hasil.aktif() } else { None }
                    .filter(|hasil| hasil.baris == indeks_seleksi);
            let rentang = self.keadaan.seleksi.potongan_baris(indeks_seleksi, &baris.teks);
            let mut elemen_baris = div()
                .id(format!("baris-grid-{indeks}"))
                .w_full()
                .h(px(tinggi_baris))
                .flex_shrink_0()
                .flex()
                .items_center()
                .whitespace_nowrap();
            if navigasi_aktif {
                elemen_baris = elemen_baris.bg(gpui::rgba(warna_highlight_navigasi));
            }
            let mut gutter =
                div().w(px(lebar_gutter)).h(px(tinggi_baris)).flex_shrink_0().flex().items_center().justify_center();
            if navigasi_aktif {
                gutter = gutter.relative().child(buat_indikator_highlight_navigasi(tinggi_baris, warna_aksen));
            }
            if let Some((_, nomor)) = penanda.iter().find(|(baris, _)| *baris == indeks_motor)
                && let Some(hasil) = hasil_dekorasi(&self.keadaan.siklus, *nomor)
            {
                if hasil == HasilEksekusi::Berjalan {
                    jendela.request_animation_frame();
                    gutter = gutter.child(buat_spinner(waktu_animasi));
                } else if hasil == HasilEksekusi::Berhasil {
                    gutter = gutter.child(buat_ikon_berhasil());
                } else if hasil == HasilEksekusi::Gagal {
                    gutter = gutter.child(buat_ikon_gagal());
                } else {
                    let (simbol, warna) = simbol_dekorasi(hasil, waktu_animasi);
                    gutter = gutter.text_color(rgb(warna)).child(simbol);
                }
                let nomor = *nomor;
                let terminal = konteks.weak_entity();
                elemen_baris = elemen_baris.child(
                    gutter
                        .id(format!("eksekusi-{}-{nomor}", id.nilai()))
                        .tooltip(move |_, aplikasi| {
                            let terminal = terminal.clone();
                            gpui::AppContext::new(aplikasi, |_| TooltipEksekusi { terminal, id, nomor }).into()
                        })
                        .tooltip_show_delay(JEDA_TOOLTIP_EKSEKUSI),
                );
            } else {
                let prompt_aktif = kursor_aktif
                    && self.sesi.is_some()
                    && self.mendukung_integrasi_shell()
                    && self.keadaan.integrasi_shell_aktif()
                    && self.keadaan.siklus.siap()
                    && !self.keadaan.motor.layar_alternatif_aktif()
                    && !penanda.iter().any(|(baris, _)| *baris == indeks_motor)
                    && prompt_powershell_siap(&baris.teks, kolom_kursor);
                if prompt_aktif {
                    gutter = gutter.child(buat_ikon_prompt_aktif(warna_aksen));
                } else if !penanda.iter().any(|(baris, _)| *baris == indeks_motor)
                    && let Some(warna) = warna_blok_pada_baris(&blok, &self.keadaan.siklus, indeks_motor)
                {
                    gutter = gutter.child(buat_garis_blok_perintah(warna, tinggi_baris));
                }
                elemen_baris = elemen_baris.child(gutter);
            }
            let batas_kursor = if kursor_aktif { kolom_kursor.saturating_add(1) } else { 0 };
            let batas = baris
                .sel
                .iter()
                .rposition(|sel| !sel.latar_default || (sel.teks != " " && !sel.pengisi_lebar_ganda))
                .map_or(0, |indeks| indeks + 1)
                .max(batas_kursor)
                .min(jumlah_kolom);
            let mut indeks_karakter = 0;
            for (kolom, sel) in baris.sel.into_iter().take(batas).enumerate() {
                if sel.pengisi_lebar_ganda {
                    continue;
                }
                let akhir_karakter = indeks_karakter + sel.teks.chars().count();
                let terpilih =
                    rentang.is_some_and(|(mulai, selesai)| indeks_karakter < selesai && akhir_karakter > mulai);
                let indeks_hasil = hasil_pencarian.partition_point(|hasil| hasil.selesai <= indeks_karakter);
                let cocok = hasil_pencarian.get(indeks_hasil).is_some_and(|hasil| hasil.mulai < akhir_karakter);
                let cocok_aktif =
                    hasil_aktif.is_some_and(|hasil| indeks_karakter < hasil.selesai && akhir_karakter > hasil.mulai);
                indeks_karakter = akhir_karakter;
                let lebar_sel = if sel.lebar_ganda { lebar_karakter * 2.0 } else { lebar_karakter };
                let (warna_teks, warna_latar) = if terpilih {
                    (sel.warna_teks, Some(warna_seleksi))
                } else if cocok_aktif {
                    (0x101010, Some(WARNA_PENCARIAN_AKTIF))
                } else if cocok {
                    (sel.warna_teks, Some(WARNA_PENCARIAN))
                } else if !sel.latar_default {
                    (sel.warna_teks, Some(sel.warna_latar))
                } else {
                    (sel.warna_teks, None)
                };
                let gaya = palet.gaya(&sel.teks, warna_teks, warna_latar, sel.tersembunyi);
                let mut elemen_sel = div()
                    .w(px(lebar_sel))
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_color(rgb(gaya.warna_teks.unwrap_or(WARNA_TEKS)));
                if let Some(latar) = gaya.warna_latar {
                    elemen_sel = elemen_sel.bg(rgb(latar));
                }
                let teks = if gaya.warna_teks.is_none() { " ".to_owned() } else { sel.teks };
                let mut elemen_sel = elemen_sel.child(teks);
                if kursor_aktif && kolom == kolom_kursor {
                    elemen_sel = elemen_sel.relative().child(
                        div()
                            .absolute()
                            .left(px(0.0))
                            .top(px(1.0))
                            .w(px(2.0))
                            .h(px(self.pengaturan.tinggi_kursor()))
                            .bg(rgb(warna_aksen)),
                    );
                }
                elemen_baris = elemen_baris.child(elemen_sel);
            }
            keluaran = keluaran.child(elemen_baris);
        }
        if let Some(bridge) = self.sesi.as_ref().and_then(waifujahat_terminal::terminal::SesiTerminal::inline) {
            let eligible = panel_aktif && jendela.is_window_active() && self.inline_diizinkan() && !sedang_melihat_riwayat;
            let visible = kursor_terlihat && baris_kursor < tinggi_tampilan
                && kolom_kursor < jumlah_kolom && jumlah_kolom >= 24 && tinggi_tampilan >= 4;
            if !eligible { bridge.clear(); }
            else if !visible { bridge.suspend_presentation(); }
            else if let Some(view) = bridge.present() {
                let x = lebar_gutter + kolom_kursor as f32 * lebar_karakter;
                let y = baris_kursor as f32 * tinggi_baris;
                let available = jumlah_kolom as f32 * lebar_karakter;
                let width = available.min(440.0);
                let left = x.min((lebar_gutter + available - width).max(lebar_gutter));
                let row_height = 22.0f32;
                let viewport = tinggi_tampilan as f32 * tinggi_baris;
                let below = (viewport - y - tinggi_baris).max(0.0);
                let above = y;
                let use_below = below >= above;
                let space = if use_below { below } else { above };
                let capacity = ((space - 32.0) / row_height).floor().max(0.0) as usize;
                let count = view.offers.len().min(capacity).min(8);
                if count == 0 { bridge.suspend_presentation(); }
                else {
                    if let Some(offer) = view.offers.get(view.selected)
                        && offer.kind == Kind::Prediction
                        && let Some(suffix) = offer.text.strip_prefix(&view.text)
                        && !suffix.contains('\n') && suffix.len() <= jumlah_kolom - kolom_kursor
                    {
                        keluaran = keluaran.child(div().absolute().left(px(x)).top(px(y))
                            .text_color(rgba((warna_aksen << 8) | 0x8c)).child(suffix.to_owned()));
                    }
                    let first = view.selected.saturating_sub(count - 1);
                    let height = count as f32 * row_height + 30.0;
                    let top = if use_below { y + tinggi_baris } else { (y - height).max(0.0) };
                    let mut popup = div().absolute().left(px(left)).top(px(top)).w(px(width))
                        .flex().flex_col().p_1().rounded_md().border_1().border_color(rgb(warna_aksen))
                        .bg(rgb(tema.warna(WARNA_EDITOR_TAB))).text_xs();
                    popup = popup.child(div().h(px(row_height)).whitespace_nowrap().overflow_hidden()
                        .text_color(rgb(warna_aksen)).child("Suggest from waifujahat"));
                    for (index, offer) in view.offers.iter().enumerate().skip(first).take(count) {
                        let label = match offer.kind {
                            Kind::Prediction => "Prediction", Kind::Correction => "Correction",
                            Kind::Multiline => "Multiline", Kind::Warning => "Warning",
                        };
                        let message = if offer.kind == Kind::Warning { inline_warning(&offer.text).to_owned() }
                            else { offer.text.replace('\n', " ↵ ") };
                        let mut row = div().h(px(row_height)).flex().items_center().gap_2().px_1();
                        if index == view.selected { row = row.bg(rgb(tema.warna(WARNA_SELEKSI_EDITOR_TAB))); }
                        popup = popup.child(row.child(div().w(px(81.0)).flex_shrink_0().text_color(rgb(warna_aksen)).child(label))
                            .child(div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().child(message)));
                    }
                    keluaran = keluaran.child(popup);
                }
            }
        }
        keluaran
    }
}

fn inline_warning(code: &str) -> &str {
    match code {
        "DiLuarRepositoriGit" => "Git repository not detected",
        "ManifestCargoTidakAda" => "Cargo.toml not detected",
        "PesanCommitBelumAda" => "Commit message is missing",
        "NamaBranchBelumAda" => "Branch name is missing",
        "NamaExampleBelumAda" => "Example name is missing",
        "NamaPaketBelumAda" => "Package name is missing",
        "TargetBelumAda" => "Target is missing",
        "DotNetConfigurationMissing" | "CMakeConfigurationMissing" => "Configuration is missing",
        "DotNetTestFilterMissing" => "Test filter is missing",
        "DotNetFrameworkMissing" => "Target framework is missing",
        "CMakeBuildDirectoryMissing" | "CTestDirectoryMissing" => "Build directory is missing",
        "CMakePresetMissing" => "Preset name is missing",
        "CMakeSourceMissing" => "Source directory is missing",
        "RustcDiagnosticCodeMissing" => "Diagnostic code is missing",
        "CargoDepthMissing" | "GitCountMissing" => "Numeric argument is missing",
        "FilePathMissing" => "File path is missing",
        _ => code,
    }
}

#[cfg(test)]
mod pengujian_sorot_arsip {
    use super::{JenisSorotArsip as Jenis, hasil_pencarian_baris, potongan_sorot_arsip};
    use waifujahat_terminal::terminal::HasilPencarian;
    fn temuan(baris: usize, mulai: usize, selesai: usize) -> HasilPencarian {
        HasilPencarian { baris, mulai, selesai }
    }
    #[test]
    fn unicode_dihitung_per_karakter_bukan_bita() {
        let hasil = [temuan(1, 1, 4), temuan(1, 5, 8)];
        assert_eq!(
            potongan_sorot_arsip("A日本語BABC", &hasil, Some(hasil[1]), None),
            vec![
                ("A".into(), Jenis::Normal),
                ("日本語".into(), Jenis::Cocok),
                ("B".into(), Jenis::Normal),
                ("ABC".into(), Jenis::Aktif),
            ]
        );
    }
    #[test]
    fn seleksi_memiliki_prioritas_di_atas_hasil_aktif() {
        let hasil = [temuan(10, 2, 8)];
        assert_eq!(
            potongan_sorot_arsip("abTARGETcd", &hasil, Some(hasil[0]), Some((4, 6))),
            vec![
                ("ab".into(), Jenis::Normal),
                ("TA".into(), Jenis::Aktif),
                ("RG".into(), Jenis::Seleksi),
                ("ET".into(), Jenis::Aktif),
                ("cd".into(), Jenis::Normal),
            ]
        );
    }
    #[test]
    fn hasil_yang_berdekatan_dapat_disorot_tanpa_mengubah_teks() {
        let hasil = [temuan(3, 0, 2), temuan(3, 2, 4)];
        let bagian = potongan_sorot_arsip("AAAA", &hasil, Some(hasil[1]), None);
        assert_eq!(bagian, vec![("AA".into(), Jenis::Cocok), ("AA".into(), Jenis::Aktif)]);
        assert_eq!(bagian.iter().map(|(teks, _)| teks.as_str()).collect::<String>(), "AAAA");
    }
    #[test]
    fn hasil_tidak_aktif_tidak_dianggap_aktif() {
        let hasil = [temuan(40, 2, 5)];
        assert_eq!(
            potongan_sorot_arsip("00ABC00", &hasil, None, None),
            vec![("00".into(), Jenis::Normal), ("ABC".into(), Jenis::Cocok), ("00".into(), Jenis::Normal),]
        );
    }
    #[test]
    fn pencarian_baris_jauh_tidak_mencampur_sesi_lain() {
        let hasil = [temuan(1, 0, 2), temuan(10_050, 2, 5), temuan(10_050, 8, 12), temuan(10_051, 0, 1)];
        assert_eq!(hasil_pencarian_baris(&hasil, 10_050), &hasil[1..3]);
        assert!(hasil_pencarian_baris(&hasil, 50).is_empty());
    }
    #[test]
    fn teks_kosong_dan_tanpa_kecocokan_tetap_aman() {
        assert!(potongan_sorot_arsip("", &[], None, None).is_empty());
        assert_eq!(potongan_sorot_arsip("terminal", &[], None, None), vec![("terminal".into(), Jenis::Normal)]);
    }
}

#[cfg(test)]
mod pengujian_dekorasi_grid {
    use super::{hasil_dekorasi, simbol_dekorasi, sudut_spinner};
    use std::time::{Duration, Instant};
    use waifujahat_terminal::terminal::{HasilEksekusi, SiklusPerintah};
    #[test]
    fn dekorasi_mengikuti_nomor_bukan_eksekusi_terakhir() {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        let waktu = Instant::now();
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai_dengan_kode(waktu, Some(0)));
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai_dengan_kode(waktu, Some(1)));
        assert_eq!(hasil_dekorasi(&siklus, 1), Some(HasilEksekusi::Berhasil));
        assert_eq!(hasil_dekorasi(&siklus, 2), Some(HasilEksekusi::Gagal));
        assert_eq!(hasil_dekorasi(&siklus, 3), None);
    }
    #[test]
    fn spinner_berubah_dan_mengulang_fase() {
        let awal = sudut_spinner(Duration::ZERO);
        let berikutnya = sudut_spinner(Duration::from_millis(120));
        let satu_rotasi = sudut_spinner(Duration::from_millis(850));
        assert_ne!(awal, berikutnya);
        assert_eq!(awal, satu_rotasi);
        assert!(berikutnya > 0.0);
        assert!(berikutnya < std::f32::consts::TAU);
    }
    #[test]
    fn status_final_tidak_beranimasi() {
        for hasil in
            [HasilEksekusi::Berhasil, HasilEksekusi::Gagal, HasilEksekusi::TidakDiketahui, HasilEksekusi::Terhenti]
        {
            assert_eq!(simbol_dekorasi(hasil, Duration::ZERO), simbol_dekorasi(hasil, Duration::from_secs(1)));
        }
    }
}

#[cfg(test)]
mod pengujian_tooltip_eksekusi {
    use super::{format_durasi_tooltip, judul_tooltip_eksekusi};
    use std::time::Duration;
    use waifujahat_terminal::terminal::HasilEksekusi;
    #[test]
    fn durasi_tidak_tersedia_tidak_dianggap_nol() {
        assert_eq!(format_durasi_tooltip(None), "—");
    }
    #[test]
    fn durasi_singkat_ditampilkan_dalam_milidetik() {
        assert_eq!(format_durasi_tooltip(Some(Duration::from_millis(125))), "125 ms");
    }
    #[test]
    fn durasi_normal_ditampilkan_dalam_detik() {
        assert_eq!(format_durasi_tooltip(Some(Duration::from_millis(1420))), "1.42 detik");
    }
    #[test]
    fn durasi_panjang_ditampilkan_secara_ringkas() {
        assert_eq!(format_durasi_tooltip(Some(Duration::from_secs(125))), "2 menit 5 detik");
        assert_eq!(format_durasi_tooltip(Some(Duration::from_secs(3665))), "1 jam 1 menit 5 detik");
    }
    #[test]
    fn warna_tooltip_sesuai_ikon_eksekusi() {
        assert_eq!(judul_tooltip_eksekusi(HasilEksekusi::Berhasil).1, 0x72d4ab);
        assert_eq!(judul_tooltip_eksekusi(HasilEksekusi::Gagal).1, 0xf1adad);
        assert_eq!(judul_tooltip_eksekusi(HasilEksekusi::Berjalan).1, 0xbc9aff);
    }
    #[test]
    fn status_tidak_diketahui_dan_terhenti_tetap_netral() {
        assert_eq!(judul_tooltip_eksekusi(HasilEksekusi::TidakDiketahui), ("Status tidak diketahui", 0x8992ab));
        assert_eq!(judul_tooltip_eksekusi(HasilEksekusi::Terhenti), ("Eksekusi terhenti", 0x8992ab));
    }
}

#[cfg(test)]
mod pengujian_prompt_aktif {
    use super::prompt_powershell_siap;
    #[test]
    fn prompt_kosong_dikenali() {
        let prompt = r"PS C:\Users\User>";
        assert!(prompt_powershell_siap(prompt, prompt.len() + 1));
    }
    #[test]
    fn prompt_tetap_dikenali_saat_mengetik() {
        let prompt = r"PS C:\Users\User> Get-Date";
        assert!(prompt_powershell_siap(prompt, prompt.len()));
    }
    #[test]
    fn keluaran_biasa_bukan_prompt() {
        assert!(!prompt_powershell_siap("Finished dev profile", 20));
        assert!(!prompt_powershell_siap("running 30 tests", 16));
        assert!(!prompt_powershell_siap("PS output biasa", 15));
    }
    #[test]
    fn prompt_tidak_lengkap_ditolak() {
        assert!(!prompt_powershell_siap(r"PS C:\Users\User", 16));
        assert!(!prompt_powershell_siap("PS >", 5));
        assert!(!prompt_powershell_siap("PS C:>invalid", 13));
    }
    #[test]
    fn kursor_sebelum_area_input_ditolak() {
        let prompt = r"PS C:\Users\User>";
        assert!(!prompt_powershell_siap(prompt, 0));
        assert!(!prompt_powershell_siap(prompt, prompt.len()));
    }
}

#[cfg(test)]
mod pengujian_renderer_blok_perintah {
    use std::time::Instant;
    use super::*;
    fn buat_siklus() -> SiklusPerintah {
        let mut siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        let waktu = Instant::now();
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai_dengan_kode(waktu, Some(0)));
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai_dengan_kode(waktu, Some(7)));
        assert!(siklus.mulai(0, waktu));
        assert!(siklus.selesai(waktu));
        assert!(siklus.mulai(0, waktu));
        siklus
    }
    #[test]
    fn warna_blok_berhasil_sesuai_palet() {
        assert_eq!(warna_blok_perintah(HasilEksekusi::Berhasil), Some(0x72d4ab73));
    }
    #[test]
    fn warna_blok_gagal_sesuai_palet() {
        assert_eq!(warna_blok_perintah(HasilEksekusi::Gagal), Some(0xf1adad73));
    }
    #[test]
    fn status_tidak_diketahui_dan_terhenti_memakai_warna_netral() {
        for hasil in [HasilEksekusi::TidakDiketahui, HasilEksekusi::Terhenti] {
            assert_eq!(warna_blok_perintah(hasil), Some(0x8992ab73));
        }
    }
    #[test]
    fn eksekusi_berjalan_belum_menggambar_garis() {
        assert_eq!(warna_blok_perintah(HasilEksekusi::Berjalan), None);
    }
    #[test]
    fn garis_hanya_muncul_di_dalam_rentang_output() {
        let siklus = buat_siklus();
        let blok = [(1, 1..4)];
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 0), None);
        for baris in 1..4 {
            assert_eq!(warna_blok_pada_baris(&blok, &siklus, baris), Some(0x72d4ab73));
        }
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 4), None);
    }
    #[test]
    fn warna_mengikuti_nomor_eksekusi_masing_masing() {
        let siklus = buat_siklus();
        let blok = [(1, 1..3), (2, 4..6), (3, 7..9), (4, 10..12)];
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 1), Some(0x72d4ab73));
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 5), Some(0xf1adad73));
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 8), Some(0x8992ab73));
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 11), None);
    }
    #[test]
    fn rentang_yang_bertumpang_tindih_tidak_digambar() {
        let siklus = buat_siklus();
        let blok = [(1, 1..4), (2, 3..6)];
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 3), None);
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 2), Some(0x72d4ab73));
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 4), Some(0xf1adad73));
    }
    #[test]
    fn rekaman_eksekusi_yang_tidak_tersedia_tidak_digambar() {
        let siklus = buat_siklus();
        let blok = [(99, 1..4)];
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 2), None);
    }
    #[test]
    fn viewport_tanpa_blok_tidak_menggambar_garis() {
        let siklus = buat_siklus();
        assert_eq!(warna_blok_pada_baris(&[], &siklus, 0), None);
    }
    #[test]
    fn garis_mendukung_blok_yang_terpotong_viewport() {
        let siklus = buat_siklus();
        let blok = [(1, 0..3)];
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 0), Some(0x72d4ab73));
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 2), Some(0x72d4ab73));
        assert_eq!(warna_blok_pada_baris(&blok, &siklus, 3), None);
    }
}

#[cfg(test)]
mod pengujian_renderer_highlight_navigasi {
    use std::time::Instant;
    use super::*;
    fn buat_keadaan(tinggi: usize) -> KeadaanSesi {
        let mut keadaan = KeadaanSesi::baru(60, tinggi);
        for _ in 0..3 {
            keadaan.terima(b"PS C:> echo test");
            let waktu = Instant::now();
            assert!(keadaan.siklus.mulai(0, waktu));
            let nomor = keadaan.siklus.jumlah_eksekusi();
            assert!(keadaan.motor.tandai_baris_eksekusi(nomor));
            keadaan.terima(b"\r\noutput\r\n");
            assert!(keadaan.siklus.selesai_dengan_kode(waktu, Some(0),));
        }
        keadaan
    }
    #[test]
    fn renderer_tanpa_target_tidak_memiliki_highlight() {
        let keadaan = buat_keadaan(12);
        assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), None);
    }
    #[test]
    fn renderer_mengikuti_previous_dan_next() {
        let mut keadaan = buat_keadaan(12);
        for baris in [4, 2, 0] {
            assert!(keadaan.navigasi_perintah_terpadu(true));
            assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), Some(baris));
        }
        for baris in [2, 4] {
            assert!(keadaan.navigasi_perintah_terpadu(false));
            assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), Some(baris));
        }
        assert!(keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), None);
    }
    #[test]
    fn renderer_menambahkan_offset_baris_disk() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        for jumlah_disk in 0..=7 {
            assert_eq!(baris_highlight_navigasi(&keadaan, 12, jumlah_disk,), Some(jumlah_disk + 4));
        }
    }
    #[test]
    fn renderer_memotong_target_di_luar_area_ram() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(baris_highlight_navigasi(&keadaan, 6, 2), None);
        assert_eq!(baris_highlight_navigasi(&keadaan, 7, 2), Some(6));
    }
    #[test]
    fn renderer_tidak_menyorot_viewport_disk_penuh() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(baris_highlight_navigasi(&keadaan, 12, 12), None);
    }
    #[test]
    fn renderer_menolak_dimensi_viewport_tidak_valid() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        for (tinggi, jumlah_disk) in [(0, 0), (0, 1), (4, 5), (12, usize::MAX)] {
            assert_eq!(baris_highlight_navigasi(&keadaan, tinggi, jumlah_disk,), None);
        }
    }
    #[test]
    fn renderer_mengikuti_posisi_scrollback_ram() {
        let mut keadaan = buat_keadaan(3);
        for _ in 0..3 {
            assert!(keadaan.navigasi_perintah_terpadu(true));
        }
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(1));
        assert!(keadaan.motor.offset_riwayat() > 0);
        assert_eq!(baris_highlight_navigasi(&keadaan, 3, 0), Some(0));
        keadaan.motor.kembali_ke_bawah();
        assert_eq!(baris_highlight_navigasi(&keadaan, 3, 0), None);
    }
    #[test]
    fn renderer_menghilangkan_highlight_setelah_pembatalan() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), Some(4));
        keadaan.batalkan_navigasi_perintah();
        assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), None);
    }
    #[test]
    fn renderer_menyembunyikan_highlight_pada_mode_khusus() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        for (masuk, keluar) in [
            (b"\x1b[?1049h".as_slice(), b"\x1b[?1049l".as_slice()),
            (b"\x1b[?2026h".as_slice(), b"\x1b[?2026l".as_slice()),
        ] {
            keadaan.terima(masuk);
            assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), None);
            assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
            keadaan.terima(keluar);
            assert_eq!(baris_highlight_navigasi(&keadaan, 12, 0), Some(4));
        }
    }
    #[test]
    fn renderer_highlight_terisolasi_antar_sesi() {
        let mut pertama = buat_keadaan(12);
        let mut kedua = buat_keadaan(12);
        assert!(pertama.navigasi_perintah_terpadu(true));
        assert!(pertama.navigasi_perintah_terpadu(true));
        assert_eq!(baris_highlight_navigasi(&pertama, 12, 0), Some(2));
        assert_eq!(baris_highlight_navigasi(&kedua, 12, 0), None);
        assert!(kedua.navigasi_perintah_terpadu(true));
        assert_eq!(baris_highlight_navigasi(&pertama, 12, 0), Some(2));
        assert_eq!(baris_highlight_navigasi(&kedua, 12, 0), Some(4));
    }
}
