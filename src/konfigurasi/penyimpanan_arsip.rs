/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / History archive storage
 * Purpose: Allocates isolated persistent history directories per session
 */

use std::{env, fmt, fs, io::{ErrorKind, Read, Write}, path::{Path, PathBuf}, sync::{Arc, OnceLock}};
use anyhow::{Context, Result, ensure};
use tempfile::{Builder, NamedTempFile};
use crate::terminal::{ArsipRiwayat, PengarsipSesi, PengendaliAliranArsip, PengendaliArsip, PenulisArsip};
use crate::terminal::PengirimSinyalRuntime;

const NAMA_DIREKTORI: &str = "Waifujahat Terminal";
const NAMA_ARSIP: &str = "scrollback";
const NAMA_INDUK_ARSIP: &str = "parent-archive.id";
const BATAS_METADATA: usize = 65;

#[derive(Clone)]
pub struct PenyimpananArsip {
    akar: PathBuf,
    sinyal: Option<Arc<OnceLock<PengirimSinyalRuntime>>>,
}

impl fmt::Debug for PenyimpananArsip {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PenyimpananArsip").field("akar", &self.akar).finish_non_exhaustive()
    }
}

impl PenyimpananArsip {
    pub fn baru(akar: impl Into<PathBuf>) -> Self {
        Self { akar: akar.into(), sinyal: None }
    }
    pub fn bawaan() -> Result<Self> {
        let direktori = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .context("Variabel lingkungan LOCALAPPDATA tidak tersedia")?;
        ensure!(direktori.is_absolute(), "Direktori LOCALAPPDATA tidak valid");
        Ok(Self::baru(direktori.join(NAMA_DIREKTORI).join(NAMA_ARSIP)))
    }
    pub fn dengan_sinyal(mut self, sinyal: Arc<OnceLock<PengirimSinyalRuntime>>) -> Self {
        self.sinyal = Some(sinyal);
        self
    }
    pub(crate) fn beri_sinyal_runtime(&self) {
        if let Some(pengirim) = self.sinyal.as_ref().and_then(|slot| slot.get()) {
            pengirim.beri_sinyal();
        }
    }
    pub fn akar(&self) -> &Path {
        &self.akar
    }
    pub fn hapus_seluruh_sesi_terkelola(&self) -> Result<usize> {
        let metadata_akar = match fs::symlink_metadata(&self.akar) {
            Ok(metadata) => metadata,
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => return Ok(0),
            Err(kesalahan) => return Err(kesalahan).context("Gagal memeriksa akar arsip"),
        };
        ensure!(
            metadata_akar.is_dir() && !metadata_akar.file_type().is_symlink(),
            "Akar arsip tidak aman untuk dibersihkan"
        );
        let akar_kanonis = self.akar.canonicalize().context("Gagal memvalidasi akar arsip")?;
        let mut daftar = Vec::new();
        for entri in fs::read_dir(&self.akar).context("Gagal membaca direktori arsip")? {
            let entri = entri.context("Gagal membaca entri arsip")?;
            let nama = entri.file_name();
            let nama = nama.to_str().context("Nama entri arsip bukan UTF-8")?;
            if !nama.starts_with("session-") {
                continue;
            }
            ensure!(Self::identitas_valid(nama), "Nama direktori sesi arsip tidak valid");
            let jalur = entri.path();
            let metadata = fs::symlink_metadata(&jalur).context("Gagal memeriksa direktori sesi")?;
            ensure!(
                metadata.is_dir() && !metadata.file_type().is_symlink(),
                "Direktori sesi tidak valid atau symbolic link"
            );
            let kanonis = jalur.canonicalize().context("Gagal memvalidasi direktori sesi")?;
            ensure!(kanonis.parent() == Some(akar_kanonis.as_path()), "Direktori sesi berada di luar akar arsip");
            for berkas in fs::read_dir(&jalur).context("Gagal membaca isi sesi arsip")? {
                let berkas = berkas.context("Gagal membaca entri sesi arsip")?;
                let nama_berkas = berkas.file_name();
                let nama_berkas = nama_berkas.to_str().context("Nama berkas arsip bukan UTF-8")?;
                let log_rotasi = nama_berkas
                    .strip_prefix("scrollback.")
                    .and_then(|nama| nama.strip_suffix(".log"))
                    .is_some_and(|nomor| !nomor.is_empty() && nomor.bytes().all(|digit| digit.is_ascii_digit()));
                ensure!(
                    nama_berkas == "scrollback.log" || nama_berkas == NAMA_INDUK_ARSIP || log_rotasi,
                    "Direktori sesi berisi berkas yang tidak dikelola aplikasi"
                );
                let metadata_berkas =
                    fs::symlink_metadata(berkas.path()).context("Gagal memeriksa berkas dalam sesi")?;
                ensure!(
                    metadata_berkas.is_file() && !metadata_berkas.file_type().is_symlink(),
                    "Berkas sesi tidak reguler atau symbolic link"
                );
            }
            daftar.push(jalur);
        }
        for jalur in &daftar {
            fs::remove_dir_all(jalur).with_context(|| format!("Gagal menghapus riwayat sesi : {}", jalur.display()))?;
        }
        Ok(daftar.len())
    }
    pub fn identitas_valid(identitas: &str) -> bool {
        let Some(akhiran) = identitas.strip_prefix("session-") else {
            return false;
        };
        !akhiran.is_empty() && identitas.len() <= 64 && akhiran.bytes().all(|karakter| karakter.is_ascii_alphanumeric())
    }
    fn baca_referensi_induk(jalur: &Path) -> Result<String> {
        let mut isi = String::new();
        fs::File::open(jalur)
            .context("Gagal membuka referensi induk")?
            .take((BATAS_METADATA + 1) as u64)
            .read_to_string(&mut isi)
            .context("Gagal membaca referensi induk")?;
        ensure!(isi.len() <= BATAS_METADATA, "Referensi induk melebihi batas pembacaan");
        Ok(isi)
    }
    pub fn simpan_induk_arsip(&self, identitas_baru: &str, identitas_lama: &str) -> Result<()> {
        ensure!(
            Self::identitas_valid(identitas_baru) && Self::identitas_valid(identitas_lama),
            "Identitas arsip tidak valid"
        );
        ensure!(identitas_baru != identitas_lama, "Arsip tidak boleh menjadi induknya sendiri");
        let akar = self.akar.canonicalize().context("Direktori penyimpanan arsip tidak tersedia")?;
        let direktori = self.akar.join(identitas_baru);
        let metadata = fs::symlink_metadata(&direktori).context("Direktori arsip baru tidak ditemukan")?;
        ensure!(metadata.is_dir() && !metadata.file_type().is_symlink(), "Direktori arsip baru tidak valid");
        let kanonis = direktori.canonicalize().context("Gagal memvalidasi direktori arsip baru")?;
        ensure!(
            kanonis.parent() == Some(akar.as_path())
                && kanonis.file_name().and_then(|nama| nama.to_str()) == Some(identitas_baru),
            "Direktori arsip berada di luar penyimpanan"
        );
        let tujuan = direktori.join(NAMA_INDUK_ARSIP);
        let isi = format!("{identitas_lama}\n");
        match fs::symlink_metadata(&tujuan) {
            Ok(metadata) => {
                ensure!(metadata.is_file() && !metadata.file_type().is_symlink(), "Berkas referensi induk tidak valid");
                ensure!(metadata.len() <= BATAS_METADATA as u64, "Ukuran referensi induk melebihi batas");
                let tersimpan = Self::baca_referensi_induk(&tujuan)?;
                ensure!(tersimpan == isi, "Referensi induk arsip tidak boleh diganti");
                return Ok(());
            }
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => {}
            Err(kesalahan) => {
                return Err(kesalahan).context("Gagal memeriksa referensi induk");
            }
        }
        let mut sementara = NamedTempFile::new_in(&direktori).context("Gagal membuat referensi induk sementara")?;
        sementara.write_all(isi.as_bytes()).context("Gagal menulis referensi induk")?;
        sementara.as_file().sync_all().context("Gagal menyinkronkan referensi induk sementara")?;
        let berkas =
            sementara.persist_noclobber(&tujuan).context("Gagal menyimpan referensi induk tanpa menimpa berkas")?;
        berkas.sync_all().context("Gagal menyinkronkan referensi induk")?;
        Ok(())
    }
    pub fn baca_rantai_arsip(&self, identitas_terbaru: &str) -> Result<Vec<String>> {
        const BATAS_RANTAI: usize = 64;
        ensure!(Self::identitas_valid(identitas_terbaru), "Identitas arsip tidak valid");
        let akar = self.akar.canonicalize().context("Direktori penyimpanan arsip tidak tersedia")?;
        let mut dikunjungi = std::collections::HashSet::new();
        let mut hasil = Vec::new();
        let mut identitas = identitas_terbaru.to_owned();
        loop {
            ensure!(hasil.len() < BATAS_RANTAI, "Rantai arsip melebihi batas kedalaman");
            ensure!(dikunjungi.insert(identitas.clone()), "Siklus terdeteksi dalam rantai arsip");
            let direktori = self.akar.join(&identitas);
            let metadata_direktori =
                fs::symlink_metadata(&direktori).context("Direktori dalam rantai arsip tidak ditemukan")?;
            ensure!(
                metadata_direktori.is_dir() && !metadata_direktori.file_type().is_symlink(),
                "Direktori rantai arsip tidak valid"
            );
            let kanonis = direktori.canonicalize().context("Gagal memvalidasi direktori rantai arsip")?;
            ensure!(
                kanonis.parent() == Some(akar.as_path())
                    && kanonis.file_name().and_then(|nama| nama.to_str()) == Some(identitas.as_str()),
                "Direktori rantai arsip berada di luar penyimpanan"
            );
            hasil.push(identitas.clone());
            let referensi = kanonis.join(NAMA_INDUK_ARSIP);
            let metadata = match fs::symlink_metadata(&referensi) {
                Ok(metadata) => metadata,
                Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => {
                    break;
                }
                Err(kesalahan) => {
                    return Err(kesalahan).context("Gagal memeriksa referensi induk arsip");
                }
            };
            ensure!(metadata.is_file() && !metadata.file_type().is_symlink(), "Berkas referensi induk tidak valid");
            ensure!(metadata.len() <= BATAS_METADATA as u64, "Referensi induk melebihi batas ukuran");
            let referensi_kanonis = referensi.canonicalize().context("Gagal memvalidasi berkas referensi induk")?;
            ensure!(
                referensi_kanonis.parent() == Some(kanonis.as_path())
                    && referensi_kanonis.file_name().and_then(|nama| nama.to_str()) == Some(NAMA_INDUK_ARSIP),
                "Referensi induk berada di luar direktori arsip"
            );
            let isi = Self::baca_referensi_induk(&referensi)?;
            let induk = isi.strip_suffix('\n').context("Format referensi induk tidak valid")?;
            ensure!(Self::identitas_valid(induk), "Identitas induk arsip tidak valid");
            identitas = induk.to_owned();
        }
        Ok(hasil)
    }
    pub fn baca_baris_terakhir_rantai(&self, identitas_terbaru: &str, batas: usize) -> Result<Vec<String>> {
        const BATAS_BARIS: usize = 10_000;
        ensure!(batas <= BATAS_BARIS, "Batas pembacaan riwayat melebihi 10.000 baris");
        let rantai = self.baca_rantai_arsip(identitas_terbaru)?;
        let mut hasil = Vec::new();
        for identitas in rantai {
            let sisa = batas.saturating_sub(hasil.len());
            if sisa == 0 {
                break;
            }
            let mut sebelumnya = self.baca_baris_terakhir_sesi(&identitas, sisa)?;
            ensure!(sebelumnya.len() <= sisa, "Jumlah baris arsip melebihi batas pembacaan");
            sebelumnya.append(&mut hasil);
            hasil = sebelumnya;
        }
        Ok(hasil)
    }
    pub fn kunjungi_baris_rantai(
        &self,
        identitas_terbaru: &str,
        mut fungsi: impl FnMut(usize, &str) -> Result<bool>,
    ) -> Result<usize> {
        let rantai = self.baca_rantai_arsip(identitas_terbaru)?;
        let mut indeks = 0usize;
        for identitas in rantai.iter().rev() {
            let arsip = ArsipRiwayat::baru(self.akar.join(identitas))?;
            let selesai = arsip.kunjungi_baris(|teks| {
                let lanjut = fungsi(indeks, teks)?;
                indeks = indeks.checked_add(1).context("Jumlah baris arsip pencarian melebihi kapasitas")?;
                Ok(lanjut)
            })?;
            if !selesai {
                break;
            }
        }
        Ok(indeks)
    }
    pub fn jumlah_baris_tersedia_rantai(&self, identitas_terbaru: &str) -> Result<usize> {
        let rantai = self.baca_rantai_arsip(identitas_terbaru)?;
        let mut jumlah = 0usize;
        for identitas in rantai {
            self.baca_baris_terakhir_sesi(&identitas, 0)?;
            let arsip = ArsipRiwayat::baru(self.akar.join(&identitas))?;
            let tersedia = arsip.jumlah_baris_tersedia()?;
            jumlah = jumlah.checked_add(tersedia).context("Jumlah baris rantai arsip melebihi kapasitas")?;
        }
        Ok(jumlah)
    }
    pub fn baca_rentang_terakhir_rantai(
        &self,
        identitas_terbaru: &str,
        lewati_terakhir: usize,
        batas: usize,
    ) -> Result<Vec<String>> {
        let jumlah = lewati_terakhir.checked_add(batas).context("Rentang pembacaan arsip tidak valid")?;
        ensure!(jumlah <= 10_000, "Rentang pembacaan arsip melebihi 10.000 baris");
        let baris = self.baca_baris_terakhir_rantai(identitas_terbaru, jumlah)?;
        let akhir = baris.len().saturating_sub(lewati_terakhir);
        let awal = akhir.saturating_sub(batas);
        Ok(baris.into_iter().skip(awal).take(akhir - awal).collect())
    }
    pub fn baca_rentang_jauh_rantai(
        &self,
        identitas_terbaru: &str,
        lewati_terakhir: usize,
        batas: usize,
    ) -> Result<Vec<String>> {
        ensure!((1..=512).contains(&batas), "Panjang halaman arsip tidak valid");
        let akhir = self
            .jumlah_baris_tersedia_rantai(identitas_terbaru)?
            .checked_sub(lewati_terakhir)
            .context("Offset halaman melewati jumlah baris arsip")?;
        let awal = akhir.checked_sub(batas).context("Halaman melewati awal arsip")?;
        let mut hasil = Vec::with_capacity(batas);
        self.kunjungi_baris_rantai(identitas_terbaru, |indeks, teks| {
            if indeks >= akhir {
                return Ok(false);
            }
            if indeks >= awal {
                hasil.push(teks.to_owned());
            }
            Ok(true)
        })?;
        ensure!(hasil.len() == batas, "Arsip berubah selama pembacaan halaman");
        Ok(hasil)
    }
    pub fn baca_baris_terakhir_sesi(&self, identitas: &str, batas: usize) -> Result<Vec<String>> {
        ensure!(Self::identitas_valid(identitas), "Identitas arsip sesi tidak valid");
        let akar = self.akar.canonicalize().context("Direktori penyimpanan arsip tidak tersedia")?;
        let jalur = self.akar.join(identitas);
        let metadata = fs::symlink_metadata(&jalur).context("Direktori arsip sesi tidak ditemukan")?;
        ensure!(metadata.is_dir() && !metadata.file_type().is_symlink(), "Direktori arsip sesi tidak valid");
        let kanonis = jalur.canonicalize().context("Gagal memvalidasi direktori arsip sesi")?;
        ensure!(
            kanonis.parent() == Some(akar.as_path())
                && kanonis.file_name().and_then(|nama| nama.to_str()) == Some(identitas),
            "Direktori arsip berada di luar penyimpanan"
        );
        ArsipRiwayat::baru(jalur)?.baca_baris_terakhir(batas)
    }
    pub fn buat_pengendali_aliran(
        &self,
        aktif: bool,
        batas_riwayat: Option<usize>,
    ) -> Result<Option<PengendaliAliranArsip>> {
        Ok(self.buat_pengendali_aliran_dengan_id(aktif, batas_riwayat)?.map(|(pengendali, _)| pengendali))
    }
    pub fn buat_pengendali_aliran_dengan_id(
        &self,
        aktif: bool,
        batas_riwayat: Option<usize>,
    ) -> Result<Option<(PengendaliAliranArsip, String)>> {
        if !aktif {
            return Ok(None);
        }
        let kapasitas = batas_riwayat.context("Persistent scrollback memerlukan scrollback numerik")?;
        ensure!(kapasitas >= 4, "Persistent scrollback memerlukan scrollback minimal empat baris");
        let arsip = self.mulai_sesi(true)?.context("Direktori arsip sesi tidak tersedia")?;
        let identitas = arsip
            .direktori()
            .file_name()
            .and_then(|nama| nama.to_str())
            .context("Identitas direktori arsip tidak tersedia")?
            .to_owned();
        ensure!(Self::identitas_valid(&identitas), "Identitas arsip sesi tidak valid");
        let penulis = PenulisArsip::baru_dengan_sinyal(arsip, self.sinyal.clone())?;
        let pengendali = PengendaliArsip::baru(penulis);
        let pengarsip = PengarsipSesi::baru(pengendali);
        let aliran = PengendaliAliranArsip::baru(pengarsip, kapasitas)?;
        Ok(Some((aliran, identitas)))
    }
    pub fn mulai_sesi(&self, aktif: bool) -> Result<Option<ArsipRiwayat>> {
        if !aktif {
            return Ok(None);
        }
        ensure!(self.akar.is_absolute(), "Direktori penyimpanan arsip harus absolut");
        fs::create_dir_all(&self.akar).context("Gagal membuat direktori penyimpanan arsip")?;
        let sementara =
            Builder::new().prefix("session-").tempdir_in(&self.akar).context("Gagal membuat direktori arsip sesi")?;
        let arsip = ArsipRiwayat::baru(sementara.path())?;
        let _jalur_permanen = sementara.keep();
        Ok(Some(arsip))
    }
}
