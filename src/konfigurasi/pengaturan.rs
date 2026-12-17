/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / Terminal settings
 * Purpose : Defines, validates and measures terminal preferences
 */

use std::path::PathBuf;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use crate::terminal::{ProfilShell, ProfilSsh};
use super::DaftarProfilSsh;
use crate::lokalisasi::Bahasa;

const BATAS_NAMA_FONT: usize = 128;
const UKURAN_FONT_MINIMUM: f32 = 8.0;
const UKURAN_FONT_MAKSIMUM: f32 = 72.0;
const LEBAR_JENDELA_MINIMUM: u32 = 320;
const LEBAR_JENDELA_MAKSIMUM: u32 = 7680;
const TINGGI_JENDELA_MINIMUM: u32 = 240;
const TINGGI_JENDELA_MAKSIMUM: u32 = 4320;
const BATAS_SCROLLBACK: usize = 100_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PilihanShell {
    #[default]
    #[serde(rename = "auto")]
    Otomatis,
    #[serde(rename = "windows-powershell")]
    WindowsPowerShell,
    #[serde(rename = "powershell-7")]
    PowerShell7,
    #[serde(rename = "cmd")]
    Cmd,
    #[serde(rename = "git-bash")]
    GitBash,
}

impl PilihanShell {
    pub fn profil(self) -> Option<ProfilShell> {
        match self {
            Self::Otomatis => None,
            Self::WindowsPowerShell => Some(ProfilShell::WindowsPowerShell),
            Self::PowerShell7 => Some(ProfilShell::PowerShell7),
            Self::Cmd => Some(ProfilShell::Cmd),
            Self::GitBash => Some(ProfilShell::GitBash),
        }
    }
    pub fn pilih_dengan(self, mut tersedia: impl FnMut(ProfilShell) -> bool) -> Option<ProfilShell> {
        self.profil()
            .filter(|profil| tersedia(*profil))
            .or_else(|| ProfilShell::SEMUA.into_iter().find(|profil| tersedia(*profil)))
    }
    pub fn profil_tersedia(self) -> Option<ProfilShell> {
        self.pilih_dengan(ProfilShell::tersedia)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PengaturanTerminal {
    #[serde(rename = "default_shell")]
    pub shell_default: PilihanShell,
    #[serde(rename = "default_ssh_profile", skip_serializing_if = "Option::is_none")]
    pub ssh_default: Option<String>,
    #[serde(rename = "ssh_auto_connect")]
    pub ssh_auto_connect: bool,
    #[serde(rename = "restore_workspace")]
    pub pulihkan_workspace: bool,
    #[serde(rename = "font_family")]
    pub keluarga_font: String,
    #[serde(rename = "font_size", skip_serializing_if = "Option::is_none")]
    pub ukuran_font: Option<f32>,
    #[serde(rename = "window_width")]
    pub lebar_jendela: u32,
    #[serde(rename = "window_height")]
    pub tinggi_jendela: u32,
    #[serde(rename = "opacity", skip_serializing_if = "Option::is_none")]
    pub opasitas: Option<f32>,
    #[serde(rename = "wallpaper", skip_serializing_if = "Option::is_none")]
    pub gambar_latar: Option<PathBuf>,
    #[serde(rename = "theme_color", skip_serializing_if = "Option::is_none")]
    pub warna_tema: Option<String>,
    #[serde(rename = "language", skip_serializing_if = "Option::is_none")]
    pub bahasa_pilihan: Option<String>,
    #[serde(rename = "scrollback", skip_serializing_if = "Option::is_none")]
    pub batas_riwayat: Option<usize>,
    #[serde(rename = "persistent_scrollback")]
    pub arsip_riwayat_aktif: bool,
    #[serde(rename = "confirmation")]
    pub konfirmasi_aktif: bool,
}

impl Default for PengaturanTerminal {
    fn default() -> Self {
        Self {
            shell_default: PilihanShell::Otomatis,
            keluarga_font: "Consolas".to_owned(),
            ukuran_font: None,
            lebar_jendela: 1120,
            tinggi_jendela: 630,
            opasitas: None,
            gambar_latar: None,
            warna_tema: None,
            bahasa_pilihan: None,
            batas_riwayat: None,
            arsip_riwayat_aktif: false,
            konfirmasi_aktif: true,
            ssh_default: None,
            ssh_auto_connect: false,
            pulihkan_workspace: false,
        }
    }
}

impl From<ProfilShell> for PilihanShell {
    fn from(profil: ProfilShell) -> Self {
        match profil {
            ProfilShell::WindowsPowerShell => Self::WindowsPowerShell,
            ProfilShell::PowerShell7 => Self::PowerShell7,
            ProfilShell::Cmd => Self::Cmd,
            ProfilShell::GitBash => Self::GitBash,
        }
    }
}

impl PengaturanTerminal {
    pub const UKURAN_FONT_DEFAULT: f32 = 14.0;
    pub const TINGGI_BARIS_DEFAULT: f32 = 18.0;
    pub const ALFA_LATAR_DEFAULT: u8 = 0xb3;
    pub fn bahasa(&self) -> Bahasa { self.bahasa_pilihan.as_deref().map(Bahasa::dari_kode_atau_bawaan).unwrap_or_default() }
    pub fn profil_ssh_default<'a>(&self, daftar: &'a DaftarProfilSsh) -> Option<&'a ProfilSsh> {
        daftar.cari(self.ssh_default.as_deref()?)
    }
    pub fn ukuran_font_efektif(&self) -> f32 {
        self.ukuran_font.unwrap_or(Self::UKURAN_FONT_DEFAULT)
    }
    pub fn tinggi_baris(&self) -> f32 {
        (self.ukuran_font_efektif() * Self::TINGGI_BARIS_DEFAULT / Self::UKURAN_FONT_DEFAULT).round()
    }
    pub fn tinggi_kursor(&self) -> f32 {
        (self.tinggi_baris() - 2.0).max(1.0)
    }
    pub fn alfa_latar(&self) -> u8 {
        self.opasitas.map_or(Self::ALFA_LATAR_DEFAULT, |nilai| (nilai * 255.0).round() as u8)
    }
    pub fn ukuran_grid(&self, lebar_panel: f32, tinggi_panel: f32, lebar_karakter: f32) -> Option<(u16, u16)> {
        let tinggi_baris = self.tinggi_baris();
        if ![lebar_panel, tinggi_panel, lebar_karakter, tinggi_baris]
            .into_iter()
            .all(|nilai| nilai.is_finite() && nilai > 0.0)
        {
            return None;
        }
        let kolom = (lebar_panel / lebar_karakter).floor().clamp(20.0, u16::MAX as f32) as u16;
        let baris = (tinggi_panel / tinggi_baris).floor().clamp(3.0, u16::MAX as f32) as u16;
        Some((kolom, baris))
    }
    pub fn posisi_grid(&self, x: f32, y: f32, lebar_karakter: f32) -> Option<(usize, usize)> {
        let tinggi_baris = self.tinggi_baris();
        if !x.is_finite()
            || !y.is_finite()
            || !lebar_karakter.is_finite()
            || !tinggi_baris.is_finite()
            || x < 0.0
            || y < 0.0
            || lebar_karakter <= 0.0
            || tinggi_baris <= 0.0
        {
            return None;
        }
        let kolom = (x / lebar_karakter).floor() as usize;
        let baris = (y / tinggi_baris).floor() as usize;
        Some((kolom, baris))
    }
    pub fn langkah_gulir_grid(&self, jarak: f32) -> isize {
        let tinggi_baris = self.tinggi_baris();
        if !jarak.is_finite() || jarak == 0.0 || !tinggi_baris.is_finite() || tinggi_baris <= 0.0 {
            return 0;
        }
        let jumlah = (jarak / tinggi_baris).round() as isize;
        if jumlah == 0 { jarak.signum() as isize } else { jumlah }
    }
    pub fn uraikan_warna_tema(teks: &str) -> Option<u32> {
        let hex = teks.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        u32::from_str_radix(hex, 16).ok()
    }
    pub fn validasi(&self) -> Result<()> {
        if let Some(warna) = &self.warna_tema {
            ensure!(Self::uraikan_warna_tema(warna).is_some(), "theme_color harus menggunakan format #RRGGBB");
        }
        ensure!(
            !self.ssh_auto_connect || self.ssh_default.is_some(),
            "ssh_auto_connect memerlukan default_ssh_profile"
        );
        if let Some(id) = &self.ssh_default {
            ensure!(
                !id.is_empty()
                    && id.len() <= 64
                    && id.bytes().all(|karakter| {
                        karakter.is_ascii_lowercase() || karakter.is_ascii_digit() || matches!(karakter, b'-' | b'_')
                    }),
                "default_ssh_profile tidak valid"
            );
        }
        ensure!(!self.keluarga_font.trim().is_empty(), "font_family tidak boleh kosong");
        ensure!(self.keluarga_font.chars().count() <= BATAS_NAMA_FONT, "font_family melebihi batas karakter");
        ensure!(!self.keluarga_font.chars().any(char::is_control), "font_family mengandung karakter kontrol");
        if let Some(ukuran) = self.ukuran_font {
            ensure!(
                (UKURAN_FONT_MINIMUM..=UKURAN_FONT_MAKSIMUM).contains(&ukuran),
                "font_size harus berada antara {} dan {}",
                UKURAN_FONT_MINIMUM,
                UKURAN_FONT_MAKSIMUM
            );
        }
        ensure!(
            (LEBAR_JENDELA_MINIMUM..=LEBAR_JENDELA_MAKSIMUM).contains(&self.lebar_jendela),
            "window_width harus berada antara {} dan {}",
            LEBAR_JENDELA_MINIMUM,
            LEBAR_JENDELA_MAKSIMUM
        );
        ensure!(
            (TINGGI_JENDELA_MINIMUM..=TINGGI_JENDELA_MAKSIMUM).contains(&self.tinggi_jendela),
            "window_height harus berada antara {} dan {}",
            TINGGI_JENDELA_MINIMUM,
            TINGGI_JENDELA_MAKSIMUM
        );
        if let Some(opasitas) = self.opasitas {
            ensure!((0.0..=1.0).contains(&opasitas), "opacity harus berada antara 0.0 dan 1.0");
        }
        if let Some(batas) = self.batas_riwayat {
            ensure!(batas <= BATAS_SCROLLBACK, "scrollback melebihi batas {}", BATAS_SCROLLBACK);
        }
        if let Some(gambar) = &self.gambar_latar {
            ensure!(gambar.is_absolute(), "wallpaper harus menggunakan lokasi absolut");
            let format_valid = gambar.extension().and_then(|ekstensi| ekstensi.to_str()).is_some_and(|ekstensi| {
                ["jpg", "jpeg", "png"].iter().any(|format| ekstensi.eq_ignore_ascii_case(format))
            });
            ensure!(format_valid, "wallpaper harus menggunakan format JPG, JPEG atau PNG");
        }
        Ok(())
    }
}

#[cfg(test)]
mod pengujian {
    use super::PengaturanTerminal;
    #[test]
    fn arsip_riwayat_nonaktif_secara_default() {
        let pengaturan = PengaturanTerminal::default();
        assert!(!pengaturan.arsip_riwayat_aktif);
        assert!(!pengaturan.pulihkan_workspace);
    }
    #[test]
    fn konfigurasi_lama_tetap_kompatibel() {
        let isi = r#"
default_shell = "cmd"
scrollback = 100000
"#;
        let pengaturan: PengaturanTerminal = toml::from_str(isi).unwrap();
        assert_eq!(pengaturan.batas_riwayat, Some(100_000));
        assert!(!pengaturan.arsip_riwayat_aktif);
        assert!(!pengaturan.pulihkan_workspace);
        assert!(pengaturan.validasi().is_ok());
    }
    #[test]
    fn pengaturan_arsip_dapat_disimpan_dan_dimuat() {
        let pengaturan = PengaturanTerminal { arsip_riwayat_aktif: true, ..PengaturanTerminal::default() };
        let isi = toml::to_string(&pengaturan).unwrap();
        assert!(isi.contains("persistent_scrollback = true"));
        let hasil: PengaturanTerminal = toml::from_str(&isi).unwrap();
        assert!(hasil.arsip_riwayat_aktif);
        assert_eq!(hasil, pengaturan);
    }
    #[test]
    fn pemulihan_workspace_dapat_diaktifkan() {
        let pengaturan = PengaturanTerminal { pulihkan_workspace: true, ..PengaturanTerminal::default() };
        let isi = toml::to_string(&pengaturan).unwrap();
        assert!(isi.contains("restore_workspace = true"));
        let hasil: PengaturanTerminal = toml::from_str(&isi).unwrap();
        assert!(hasil.pulihkan_workspace);
        assert_eq!(hasil, pengaturan);
    }
    #[test]
    fn pemulihan_workspace_dinonaktifkan_dengan_pengaturan_lama() {
        let pengaturan: PengaturanTerminal = toml::from_str("confirmation = false").unwrap();
        assert!(!pengaturan.pulihkan_workspace);
    }
}

#[cfg(test)]
mod pengujian_tema {
    use super::PengaturanTerminal;
    #[test]
    fn warna_tema_menerima_hex_enam_digit() {
        for (teks, rgb) in [("#000000", 0), ("#ffffff", 0xffffff), ("#Bc9aFf", 0xbc9aff)] {
            assert_eq!(PengaturanTerminal::uraikan_warna_tema(teks), Some(rgb));
        }
        for teks in ["", "ABCDEF", "#abc", "#12345678", "#00GGFF", " #123456", "#123456 ", "#１２３"] {
            assert_eq!(PengaturanTerminal::uraikan_warna_tema(teks), None);
        }
    }
    #[test]
    fn warna_tema_kompatibel_dan_terpersistensi() {
        let lama: PengaturanTerminal = toml::from_str("confirmation = false").unwrap();
        assert_eq!(lama.warna_tema, None);
        assert!(!toml::to_string(&lama).unwrap().contains("theme_color"));
        let baru = PengaturanTerminal { warna_tema: Some("#00D9FF".into()), ..lama.clone() };
        baru.validasi().unwrap();
        let hasil: PengaturanTerminal = toml::from_str(&toml::to_string(&baru).unwrap()).unwrap();
        assert_eq!(hasil, baru);
        assert!(PengaturanTerminal { warna_tema: Some("#bad".into()), ..lama }.validasi().is_err());
    }
}

#[cfg(test)]
mod pengujian_bahasa {
    use super::{Bahasa, PengaturanTerminal};
    use crate::konfigurasi::PenyimpananPengaturan;
    #[test]
    fn bahasa_konfigurasi_lama_dan_fallback() {
        let lama: PengaturanTerminal = toml::from_str("confirmation = false").unwrap();
        assert_eq!(lama.bahasa(), Bahasa::Inggris);
        assert!(!toml::to_string(&lama).unwrap().contains("language"));
        let asing: PengaturanTerminal = toml::from_str("language = \"xx-XX\"").unwrap();
        assert_eq!(asing.bahasa(), Bahasa::Inggris);
        assert!(asing.validasi().is_ok());
    }
    #[test]
    fn bahasa_penyimpanan_mempertahankan_tampilan() {
        let direktori = tempfile::tempdir().unwrap();
        let penyimpan = PenyimpananPengaturan::baru(direktori.path().join("settings.toml"));
        let mut pengaturan = PengaturanTerminal { warna_tema: Some("#00D9FF".into()), konfirmasi_aktif: false, ..Default::default() };
        for bahasa in Bahasa::SEMUA {
            pengaturan.bahasa_pilihan = Some(bahasa.kode().into());
            penyimpan.simpan(&pengaturan).unwrap();
            let hasil = penyimpan.muat().unwrap();
            assert_eq!(hasil.bahasa(), bahasa);
            assert_eq!(hasil, pengaturan);
        }
    }
}
