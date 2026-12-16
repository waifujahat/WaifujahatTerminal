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
    pub fn validasi(&self) -> Result<()> {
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
