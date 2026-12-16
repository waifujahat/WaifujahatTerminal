/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / SSH storage
 * Purpose : Manages, validates and persists SSH connection profiles safely
 */

use std::{collections::HashSet, fs::{self, File}, io::{ErrorKind, Read, Write}, path::{Path, PathBuf}};
use anyhow::{Context, Result, ensure};
use tempfile::NamedTempFile;
use serde::{Deserialize, Serialize};
use crate::terminal::ProfilSsh;
use super::PenyimpananPengaturan;

const NAMA_BERKAS: &str = "ssh.toml";
const BATAS_UKURAN: u64 = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct PenyimpananSsh {
    jalur: PathBuf,
}

impl PenyimpananSsh {
    pub fn baru(jalur: impl Into<PathBuf>) -> Self {
        Self { jalur: jalur.into() }
    }
    pub fn bawaan() -> Result<Self> {
        let pengaturan = PenyimpananPengaturan::bawaan()?;
        Ok(Self::baru(pengaturan.jalur().with_file_name(NAMA_BERKAS)))
    }
    pub fn jalur(&self) -> &Path { &self.jalur }
    pub fn muat(&self) -> Result<Option<DaftarProfilSsh>> {
        let berkas = match File::open(&self.jalur) {
            Ok(berkas) => berkas,
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => {
                return Ok(None);
            }
            Err(kesalahan) => {
                return Err(kesalahan)
                    .with_context(|| format!("Gagal membuka konfigurasi SSH : {}", self.jalur.display()));
            }
        };
        let mut data = Vec::new();
        berkas.take(BATAS_UKURAN + 1).read_to_end(&mut data).context("Gagal membaca konfigurasi SSH")?;
        ensure!(data.len() as u64 <= BATAS_UKURAN, "Ukuran konfigurasi SSH melebihi batas");
        let isi = std::str::from_utf8(&data).context("Encoding konfigurasi SSH tidak valid")?;
        let isi = isi.strip_prefix('\u{feff}').unwrap_or(isi);
        let daftar: DaftarProfilSsh = toml::from_str(isi).context("Format konfigurasi SSH tidak valid")?;
        daftar.validasi()?;
        Ok(Some(daftar))
    }
    pub fn simpan(&self, daftar: &DaftarProfilSsh) -> Result<()> {
        daftar.validasi()?;
        let isi = toml::to_string_pretty(daftar).context("Gagal melakukan serialisasi profil SSH")?;
        ensure!(isi.len() as u64 <= BATAS_UKURAN, "Ukuran konfigurasi SSH melebihi batas");
        let tersedia = self.muat()?.is_some();
        let direktori =
            self.jalur.parent().filter(|jalur| !jalur.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(direktori).context("Gagal membuat direktori konfigurasi SSH")?;
        let mut sementara = NamedTempFile::new_in(direktori).context("Gagal membuat berkas sementara SSH")?;
        sementara.write_all(isi.as_bytes()).context("Gagal menulis konfigurasi SSH")?;
        sementara.as_file().sync_all().context("Gagal menyinkronkan konfigurasi SSH")?;
        let hasil = if tersedia { sementara.persist(&self.jalur) } else { sementara.persist_noclobber(&self.jalur) };
        hasil.with_context(|| format!("Gagal menyimpan konfigurasi SSH : {}", self.jalur.display()))?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DaftarProfilSsh {
    #[serde(rename = "version")]
    pub versi: u32,
    #[serde(rename = "profiles", default)]
    pub profil: Vec<ProfilSsh>,
}

impl Default for DaftarProfilSsh {
    fn default() -> Self {
        Self { versi: Self::VERSI, profil: Vec::new() }
    }
}

impl DaftarProfilSsh {
    pub const VERSI: u32 = 1;
    pub const BATAS_PROFIL: usize = 128;
    pub fn validasi(&self) -> Result<()> {
        ensure!(self.versi == Self::VERSI, "Versi konfigurasi SSH tidak didukung");
        ensure!(self.profil.len() <= Self::BATAS_PROFIL, "Jumlah profil SSH melebihi batas");
        let mut identitas = HashSet::new();
        for (indeks, profil) in self.profil.iter().enumerate() {
            profil.validasi().with_context(|| format!("Profil SSH ke-{} tidak valid", indeks + 1))?;
            ensure!(identitas.insert(profil.id.as_str()), "Identitas profil SSH duplikat : {}", profil.id);
        }
        Ok(())
    }
    pub fn cari(&self, id: &str) -> Option<&ProfilSsh> { self.profil.iter().find(|profil| profil.id == id) }
}
