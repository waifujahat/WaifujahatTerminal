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

#[cfg(test)]
mod pengujian {
    use super::*;
    #[test]
    fn pengendali_nonaktif_tidak_membuat_direktori() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("scrollback");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        let hasil = penyimpanan.buat_pengendali_aliran(false, None).unwrap();
        assert!(hasil.is_none());
        assert!(!akar.exists());
    }
    #[test]
    fn pengendali_menolak_kapasitas_tidak_valid() {
        for kapasitas in [None, Some(0), Some(3)] {
            let sementara = tempfile::tempdir().unwrap();
            let akar = sementara.path().join("scrollback");
            let penyimpanan = PenyimpananArsip::baru(&akar);
            assert!(penyimpanan.buat_pengendali_aliran(true, kapasitas).is_err());
            assert!(!akar.exists());
        }
    }
    #[test]
    fn membaca_arsip_sesi_yang_sudah_tersimpan() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let identitas = arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        arsip.simpan_baris("Baris pertama").unwrap();
        arsip.simpan_baris("Baris kedua").unwrap();
        arsip.sinkronkan().unwrap();
        drop(arsip);
        let hasil = penyimpanan.baca_baris_terakhir_sesi(&identitas, 10).unwrap();
        assert_eq!(hasil, vec!["Baris pertama", "Baris kedua"]);
    }
    #[test]
    fn menolak_identitas_arsip_berbahaya() {
        for identitas in ["", "..", "session-", "../session-123", "session-../../lain", "session-A_B", "session-!"] {
            assert!(!PenyimpananArsip::identitas_valid(identitas));
        }
        assert!(PenyimpananArsip::identitas_valid("session-AbCd1234"));
    }
    #[test]
    fn pembacaan_arsip_tidak_membuat_direktori_hilang() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("scrollback");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        let hasil = penyimpanan.baca_baris_terakhir_sesi("session-TidakAda123", 10);
        assert!(hasil.is_err());
        assert!(!akar.exists());
    }
    #[test]
    fn pembacaan_arsip_memisahkan_riwayat_dua_sesi() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let pertama = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let kedua = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id_pertama = pertama.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        let id_kedua = kedua.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        pertama.simpan_baris("PowerShell").unwrap();
        kedua.simpan_baris("SSH").unwrap();
        assert_eq!(penyimpanan.baca_baris_terakhir_sesi(&id_pertama, 10).unwrap(), vec!["PowerShell"]);
        assert_eq!(penyimpanan.baca_baris_terakhir_sesi(&id_kedua, 10).unwrap(), vec!["SSH"]);
    }
    #[test]
    fn identitas_arsip_sesuai_dengan_direktori_sesi() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let (pengendali, identitas) = penyimpanan.buat_pengendali_aliran_dengan_id(true, Some(6)).unwrap().unwrap();
        assert!(identitas.starts_with("session-"));
        let direktori = penyimpanan.akar().join(&identitas);
        assert!(direktori.is_dir());
        assert_eq!(direktori.parent(), Some(penyimpanan.akar()));
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn pengendali_valid_membuat_direktori_sesi() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("scrollback");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        let pengendali = penyimpanan.buat_pengendali_aliran(true, Some(6)).unwrap().unwrap();
        assert!(akar.is_dir());
        let direktori: Vec<_> = fs::read_dir(&akar).unwrap().map(|hasil| hasil.unwrap().path()).collect();
        assert_eq!(direktori.len(), 1);
        assert!(direktori[0].is_dir());
        assert_eq!(pengendali.sisa_buffer(), 0);
        pengendali.selesaikan().unwrap();
    }
    #[test]
    fn tidak_membuat_direktori_ketika_nonaktif() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("scrollback");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        assert!(penyimpanan.mulai_sesi(false).unwrap().is_none());
        assert!(!akar.exists());
    }
    #[test]
    fn setiap_sesi_mempunyai_direktori_sendiri() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let pertama = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let kedua = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        assert_ne!(pertama.direktori(), kedua.direktori());
        pertama.simpan_baris("PowerShell").unwrap();
        kedua.simpan_baris("SSH").unwrap();
        assert_eq!(pertama.baca_baris_terakhir(1).unwrap(), vec!["PowerShell"]);
        assert_eq!(kedua.baca_baris_terakhir(1).unwrap(), vec!["SSH"]);
    }
    #[test]
    fn direktori_arsip_tetap_ada_setelah_sesi_dilepaskan() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let jalur = arsip.direktori().to_path_buf();
        arsip.simpan_baris("Riwayat tersimpan").unwrap();
        drop(arsip);
        assert!(jalur.join("scrollback.log").exists());
    }
    #[test]
    fn menolak_direktori_relatif() {
        let penyimpanan = PenyimpananArsip::baru(PathBuf::from("scrollback"));
        assert!(penyimpanan.mulai_sesi(true).is_err());
    }
}

#[cfg(test)]
mod pengujian_rentang_terakhir {
    use super::PenyimpananArsip;
    use crate::terminal::ArsipRiwayat;
    fn identitas(arsip: &ArsipRiwayat) -> String {
        arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned()
    }
    #[test]
    fn membaca_halaman_berdasarkan_offset_dari_akhir() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        for indeks in 0..8 {
            arsip.simpan_baris(&format!("baris-{indeks}")).unwrap();
        }
        assert_eq!(penyimpanan.baca_rentang_terakhir_rantai(&id, 0, 3).unwrap(), ["baris-5", "baris-6", "baris-7"]);
        assert_eq!(penyimpanan.baca_rentang_terakhir_rantai(&id, 2, 3).unwrap(), ["baris-3", "baris-4", "baris-5"]);
        assert_eq!(penyimpanan.baca_rentang_terakhir_rantai(&id, 7, 3).unwrap(), ["baris-0"]);
        assert!(penyimpanan.baca_rentang_terakhir_rantai(&id, 8, 3).unwrap().is_empty());
    }
    #[test]
    fn membaca_halaman_melintasi_rantai_arsip() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let lama = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        lama.simpan_baris("awal-0").unwrap();
        lama.simpan_baris("awal-1").unwrap();
        let baru = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        baru.simpan_baris("baru-0").unwrap();
        baru.simpan_baris("baru-1").unwrap();
        let id_lama = identitas(&lama);
        let id_baru = identitas(&baru);
        penyimpanan.simpan_induk_arsip(&id_baru, &id_lama).unwrap();
        assert_eq!(penyimpanan.baca_rentang_terakhir_rantai(&id_baru, 1, 2).unwrap(), ["awal-1", "baru-0"]);
    }
    #[test]
    fn membaca_halaman_jauh_tanpa_memuat_seluruh_arsip() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        let isi: String = (0..10_050).map(|indeks| format!("baris-{indeks:05}\n")).collect();
        std::fs::write(arsip.direktori().join("scrollback.log"), isi).unwrap();
        assert_eq!(penyimpanan.baca_rentang_jauh_rantai(&id, 10_048, 2).unwrap(), ["baris-00000", "baris-00001"]);
        assert_eq!(penyimpanan.baca_rentang_jauh_rantai(&id, 0, 2).unwrap(), ["baris-10048", "baris-10049"]);
        assert!(penyimpanan.baca_rentang_jauh_rantai(&id, 10_049, 2).is_err());
        assert!(penyimpanan.baca_rentang_jauh_rantai(&id, usize::MAX, 1).is_err());
        assert!(penyimpanan.baca_rentang_jauh_rantai(&id, 0, 0).is_err());
        assert!(penyimpanan.baca_rentang_jauh_rantai(&id, 0, 513).is_err());
    }
    #[test]
    fn halaman_jauh_melintasi_rantai_sesi() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let lama = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let baru = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id_lama = identitas(&lama);
        let id_baru = identitas(&baru);
        let isi: String = (0..10_005).map(|indeks| format!("lama-{indeks:05}\n")).collect();
        std::fs::write(lama.direktori().join("scrollback.log"), isi).unwrap();
        baru.simpan_baris("baru-0").unwrap();
        baru.simpan_baris("baru-1").unwrap();
        penyimpanan.simpan_induk_arsip(&id_baru, &id_lama).unwrap();
        assert_eq!(
            penyimpanan.baca_rentang_jauh_rantai(&id_baru, 2, 3).unwrap(),
            ["lama-10002", "lama-10003", "lama-10004"]
        );
        assert_eq!(penyimpanan.baca_rentang_jauh_rantai(&id_baru, 10_005, 2).unwrap(), ["lama-00000", "lama-00001"]);
    }
    #[test]
    fn menolak_rentang_melebihi_batas() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        assert!(penyimpanan.baca_rentang_terakhir_rantai("session-Sah123", 9_999, 2).is_err());
        assert!(penyimpanan.baca_rentang_terakhir_rantai("session-Sah123", usize::MAX, 2).is_err());
        assert!(penyimpanan.baca_rentang_terakhir_rantai("session-Sah123", 0, 10_001).is_err());
    }
}

#[cfg(test)]
mod pengujian_jumlah_rantai {
    use super::PenyimpananArsip;
    fn identitas(arsip: &crate::terminal::ArsipRiwayat) -> String {
        arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned()
    }
    #[test]
    fn menghitung_sesi_dan_seluruh_induk_arsip() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let lama = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        lama.simpan_baris("lama-0").unwrap();
        lama.simpan_baris("lama-1").unwrap();
        let baru = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        baru.simpan_baris("baru-0").unwrap();
        baru.simpan_baris("baru-1").unwrap();
        let id_lama = identitas(&lama);
        let id_baru = identitas(&baru);
        penyimpanan.simpan_induk_arsip(&id_baru, &id_lama).unwrap();
        assert_eq!(penyimpanan.jumlah_baris_tersedia_rantai(&id_lama).unwrap(), 2);
        assert_eq!(penyimpanan.jumlah_baris_tersedia_rantai(&id_baru).unwrap(), 4);
    }
    #[test]
    fn pembaca_referensi_membatasi_ukuran_dan_mempertahankan_data() {
        let sementara = tempfile::tempdir().unwrap();
        let jalur = sementara.path().join("parent-archive.id");
        let isi = format!("session-{}\n", "x".repeat(56));
        std::fs::write(&jalur, &isi).unwrap();
        assert_eq!(PenyimpananArsip::baca_referensi_induk(&jalur).unwrap(), isi);
        let berlebih = format!("{isi}X");
        std::fs::write(&jalur, &berlebih).unwrap();
        assert!(PenyimpananArsip::baca_referensi_induk(&jalur).is_err());
        assert_eq!(std::fs::read_to_string(&jalur).unwrap(), berlebih);
    }
    #[test]
    fn identitas_tidak_valid_tidak_membuat_direktori() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("arsip");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        assert!(penyimpanan.jumlah_baris_tersedia_rantai("../rahasia").is_err());
        assert!(!akar.exists());
    }
}

#[cfg(test)]
mod pengujian_reset_arsip {
    use std::fs;
    use super::PenyimpananArsip;
    #[test]
    fn membersihkan_sesi_tanpa_menghapus_berkas_lain() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("arsip");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let sesi = arsip.direktori().to_path_buf();
        arsip.simpan_baris("baris-rahasiaku").unwrap();
        drop(arsip);
        fs::write(akar.join("catatan.txt"), "tetap").unwrap();
        assert_eq!(penyimpanan.hapus_seluruh_sesi_terkelola().unwrap(), 1);
        assert!(!sesi.exists());
        assert!(akar.join("catatan.txt").exists());
        assert_eq!(penyimpanan.hapus_seluruh_sesi_terkelola().unwrap(), 0);
    }
    #[test]
    fn reset_arsip_belum_dibuat_tidak_membuat_direktori() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("belum-ada");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        assert_eq!(penyimpanan.hapus_seluruh_sesi_terkelola().unwrap(), 0);
        assert!(!akar.exists());
    }
    #[test]
    fn validasi_gagal_tidak_menghapus_sesi_lain() {
        let sementara = tempfile::tempdir().unwrap();
        let akar = sementara.path().join("arsip");
        let penyimpanan = PenyimpananArsip::baru(&akar);
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let sesi = arsip.direktori().to_path_buf();
        arsip.simpan_baris("penting").unwrap();
        drop(arsip);
        fs::create_dir(akar.join("session-TIDAK_VALID")).unwrap();
        assert!(penyimpanan.hapus_seluruh_sesi_terkelola().is_err());
        assert!(sesi.exists());
    }
}

#[cfg(test)]
mod pengujian_sinyal_arsip {
    use super::*;
    use crate::konfigurasi::{PembacaMetadataArsip, PembacaViewportArsip, PerkembanganMetadataArsip};
    use crate::terminal::{OpsiPencarian, PembacaPencarianArsip, PenerimaSinyalRuntime, kanal_sinyal_runtime};
    use std::{future::Future, pin::Pin, sync::mpsc, task::{Context, Poll, Wake, Waker}, time::Duration};

    struct Pembangun(mpsc::Sender<()>);
    impl Wake for Pembangun {
        fn wake(self: Arc<Self>) { let _ = self.0.send(()); }
    }
    fn tunggu_sinyal(penerima: &mut PenerimaSinyalRuntime) {
        let (pengirim, bangun) = mpsc::channel();
        let waker = Waker::from(Arc::new(Pembangun(pengirim)));
        let mut konteks = Context::from_waker(&waker);
        let mut tunggu = penerima.tunggu();
        if Pin::new(&mut tunggu).poll(&mut konteks).is_pending() {
            bangun.recv_timeout(Duration::from_secs(5)).expect("Worker tidak membangunkan consumer");
            assert_eq!(Pin::new(&mut tunggu).poll(&mut konteks), Poll::Ready(()));
        }
    }
    fn siapkan() -> (tempfile::TempDir, PenyimpananArsip, String, PenerimaSinyalRuntime) {
        let sementara = tempfile::tempdir().unwrap();
        let (pengirim, penerima) = kanal_sinyal_runtime();
        let penyimpanan = PenyimpananArsip::baru(sementara.path()).dengan_sinyal(Arc::new(OnceLock::from(pengirim)));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        arsip.simpan_baris("target").unwrap();
        arsip.sinkronkan().unwrap();
        let id = arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        (sementara, penyimpanan, id, penerima)
    }
    #[test]
    fn penulis_membangunkan_setelah_konfirmasi_sukses() {
        let (_sementara, penyimpanan, id, mut penerima) = siapkan();
        let arsip = ArsipRiwayat::baru(penyimpanan.akar().join(id)).unwrap();
        let penulis = PenulisArsip::baru_dengan_sinyal(arsip, penyimpanan.sinyal.clone()).unwrap();
        let hasil = penulis.kirim_batch_dengan_konfirmasi(vec!["tambahan".to_owned()]).unwrap();
        tunggu_sinyal(&mut penerima);
        assert_eq!(hasil.try_recv().unwrap(), Ok(()));
        penulis.selesaikan().unwrap();
    }
    #[test]
    fn penulis_membangunkan_setelah_konfirmasi_gagal() {
        let (_sementara, penyimpanan, id, mut penerima) = siapkan();
        let arsip = ArsipRiwayat::baru(penyimpanan.akar().join(id)).unwrap();
        let penulis = PenulisArsip::baru_dengan_sinyal(arsip, penyimpanan.sinyal.clone()).unwrap();
        let hasil = penulis.kirim_batch_dengan_konfirmasi(vec!["tidak\nvalid".to_owned()]).unwrap();
        tunggu_sinyal(&mut penerima);
        assert!(hasil.try_recv().unwrap().is_err());
        assert!(penulis.ambil_kesalahan().is_some());
        assert!(penulis.selesaikan().is_err());
    }
    #[test]
    fn viewport_membangunkan_setelah_halaman_tersedia() {
        let (_sementara, penyimpanan, id, mut penerima) = siapkan();
        let mut pembaca = PembacaViewportArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta(1, &id, 1).unwrap());
        tunggu_sinyal(&mut penerima);
        let hasil = pembaca.periksa().unwrap().unwrap();
        assert_eq!(hasil.nomor, 1);
        assert_eq!(hasil.baris.unwrap(), vec!["target".to_owned()]);
    }
    #[test]
    fn metadata_membangunkan_setelah_jumlah_tersedia() {
        let (_sementara, penyimpanan, id, mut penerima) = siapkan();
        let mut pembaca = PembacaMetadataArsip::baru(penyimpanan).unwrap();
        assert!(matches!(pembaca.langkah(&id, 1, false).unwrap(), PerkembanganMetadataArsip::Diajukan(_)));
        tunggu_sinyal(&mut penerima);
        assert_eq!(
            pembaca.langkah(&id, 1, false).unwrap(),
            PerkembanganMetadataArsip::Diterima { generasi: 1, jumlah: 1 }
        );
    }
    #[test]
    fn pencarian_membangunkan_setelah_hasil_tersedia() {
        let (_sementara, penyimpanan, id, mut penerima) = siapkan();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        let nomor = pembaca.minta(&id, "target", OpsiPencarian::default()).unwrap();
        tunggu_sinyal(&mut penerima);
        let hasil = pembaca.periksa().unwrap().unwrap();
        assert_eq!(hasil.nomor, nomor);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.hasil.len(), 1);
    }
}
