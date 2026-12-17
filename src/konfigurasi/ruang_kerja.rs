/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / Workspace model
 * Purpose : Defines serializable workspace state and structural validation
 */

use std::path::PathBuf;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use crate::terminal::{ArahPanel, BATAS_NAMA_TAB, ProfilSsh, SusunanPanel};
use super::{PenyimpananArsip, PilihanShell};

const VERSI_RUANG_KERJA: u32 = 1;
pub(super) const BATAS_JUMLAH_TAB: usize = 64;
pub(super) const BATAS_JUMLAH_PANEL: usize = 256;
pub(super) const BATAS_KEDALAMAN_PANEL: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuangKerja {
    #[serde(rename = "version")]
    pub versi: u32,
    #[serde(rename = "active_tab")]
    pub tab_aktif: usize,
    #[serde(rename = "tabs")]
    pub tab: Vec<TabRuangKerja>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabRuangKerja {
    #[serde(rename = "name")]
    pub nama: String,
    #[serde(rename = "active_panel")]
    pub panel_aktif: usize,
    #[serde(rename = "layout")]
    pub susunan: PanelRuangKerja,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum PanelRuangKerja {
    #[serde(rename = "session")]
    Tunggal {
        shell: PilihanShell,
        #[serde(rename = "working_directory", default, skip_serializing_if = "Option::is_none")]
        direktori: Option<PathBuf>,
        #[serde(rename = "archive_id", default, skip_serializing_if = "Option::is_none")]
        identitas_arsip: Option<String>,
    },
    #[serde(rename = "ssh")]
    Ssh {
        #[serde(rename = "profile_id")]
        id_profil: String,
        #[serde(rename = "archive_id", default, skip_serializing_if = "Option::is_none")]
        identitas_arsip: Option<String>,
    },
    #[serde(rename = "split")]
    Terbagi {
        #[serde(rename = "direction")]
        arah: ArahPanel,
        #[serde(rename = "ratio")]
        rasio: u16,
        #[serde(rename = "first")]
        pertama: Box<PanelRuangKerja>,
        #[serde(rename = "second")]
        kedua: Box<PanelRuangKerja>,
    },
}

impl RuangKerja {
    pub const VERSI: u32 = VERSI_RUANG_KERJA;
    pub fn memiliki_ssh(&self) -> bool {
        self.tab.iter().any(|tab| tab.susunan.memiliki_ssh())
    }
    pub fn validasi(&self) -> Result<()> {
        ensure!(self.versi == Self::VERSI, "Versi workspace tidak didukung");
        ensure!(!self.tab.is_empty(), "Workspace tidak boleh kosong");
        ensure!(self.tab.len() <= BATAS_JUMLAH_TAB, "Jumlah tab workspace melebihi batas");
        ensure!(self.tab_aktif < self.tab.len(), "Indeks tab aktif tidak valid");
        let mut jumlah_panel = 0;
        for tab in &self.tab {
            tab.validasi(&mut jumlah_panel)?;
        }
        Ok(())
    }
}

impl TabRuangKerja {
    fn validasi(&self, jumlah_panel: &mut usize) -> Result<()> {
        let nama = self.nama.trim();
        ensure!(!nama.is_empty(), "Nama tab tidak boleh kosong");
        ensure!(self.nama == nama, "Nama tab workspace tidak valid");
        ensure!(nama.chars().count() <= BATAS_NAMA_TAB, "Nama tab melebihi batas panjang");
        ensure!(!nama.chars().any(char::is_control), "Nama tab mengandung karakter kontrol");
        let jumlah_sebelumnya = *jumlah_panel;
        self.susunan.validasi(0, jumlah_panel)?;
        let jumlah_panel_tab = *jumlah_panel - jumlah_sebelumnya;
        ensure!(self.panel_aktif < jumlah_panel_tab, "Indeks panel aktif tidak valid");
        Ok(())
    }
}

impl PanelRuangKerja {
    fn validasi_identitas_arsip(identitas: &Option<String>) -> Result<()> {
        if let Some(identitas) = identitas {
            ensure!(PenyimpananArsip::identitas_valid(identitas), "Identitas arsip workspace tidak valid");
        }
        Ok(())
    }
    fn memiliki_ssh(&self) -> bool {
        match self {
            Self::Tunggal { .. } => false,
            Self::Ssh { .. } => true,
            Self::Terbagi { pertama, kedua, .. } => pertama.memiliki_ssh() || kedua.memiliki_ssh(),
        }
    }
    fn validasi(&self, kedalaman: usize, jumlah_panel: &mut usize) -> Result<()> {
        ensure!(kedalaman <= BATAS_KEDALAMAN_PANEL, "Kedalaman split panel melebihi batas");
        match self {
            Self::Tunggal { shell, direktori, identitas_arsip } => {
                Self::validasi_identitas_arsip(identitas_arsip)?;
                ensure!(shell.profil().is_some(), "Profil shell workspace tidak valid");
                if let Some(direktori) = direktori {
                    ensure!(direktori.is_absolute(), "Working directory harus menggunakan jalur absolut");
                }
                *jumlah_panel += 1;
                ensure!(*jumlah_panel <= BATAS_JUMLAH_PANEL, "Jumlah panel workspace melebihi batas");
            }
            Self::Ssh { id_profil, identitas_arsip } => {
                Self::validasi_identitas_arsip(identitas_arsip)?;
                ensure!(ProfilSsh::id_valid(id_profil), "Identitas profil SSH workspace tidak valid");
                *jumlah_panel += 1;
                ensure!(*jumlah_panel <= BATAS_JUMLAH_PANEL, "Jumlah panel workspace melebihi batas");
            }
            Self::Terbagi { rasio, pertama, kedua, .. } => {
                ensure!(SusunanPanel::rasio_valid(*rasio), "Rasio split panel tidak valid");
                pertama.validasi(kedalaman + 1, jumlah_panel)?;
                kedua.validasi(kedalaman + 1, jumlah_panel)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod pengujian_arsip_workspace {
    use super::*;
    use crate::terminal::ProfilShell;
    fn buat_workspace(identitas: Option<&str>) -> RuangKerja {
        RuangKerja {
            versi: RuangKerja::VERSI,
            tab_aktif: 0,
            tab: vec![TabRuangKerja {
                nama: "Terminal".to_owned(),
                panel_aktif: 0,
                susunan: PanelRuangKerja::Tunggal {
                    shell: ProfilShell::default_tersedia().unwrap_or_default().into(),
                    direktori: None,
                    identitas_arsip: identitas.map(str::to_owned),
                },
            }],
        }
    }
    #[test]
    fn workspace_lama_tanpa_identitas_arsip_tetap_terbaca() {
        let workspace = buat_workspace(None);
        let isi = toml::to_string_pretty(&workspace).unwrap();
        assert!(!isi.contains("archive_id"));
        let dipulihkan: RuangKerja = toml::from_str(&isi).unwrap();
        dipulihkan.validasi().unwrap();
        assert_eq!(dipulihkan, workspace);
    }
    #[test]
    fn identitas_arsip_tersimpan_dalam_workspace() {
        let workspace = buat_workspace(Some("session-AbCd1234"));
        workspace.validasi().unwrap();
        let isi = toml::to_string_pretty(&workspace).unwrap();
        assert!(isi.contains("archive_id"));
        let dipulihkan: RuangKerja = toml::from_str(&isi).unwrap();
        assert_eq!(dipulihkan, workspace);
    }
    #[test]
    fn menolak_identitas_arsip_workspace_berbahaya() {
        let workspace = buat_workspace(Some("../session-Lain"));
        assert!(workspace.validasi().is_err());
    }
}
