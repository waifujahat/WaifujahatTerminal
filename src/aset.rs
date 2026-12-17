/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Application / Assets
 * Purpose : Provides embedded and configurable application assets
 */

use std::{borrow::Cow, cell::Cell, fs, io::{Read, Write}, path::{Path, PathBuf}, sync::Arc, time::Duration};
use anyhow::{Context, bail, ensure};
use gpui::{
    App, AssetSource, Global, Image, ImageFormat, RenderImage, Result, SharedString, Window, Context as GpuiContext,
};
use waifujahat_terminal::konfigurasi::{PengaturanTerminal, PenyimpananPengaturan};

const GAMBAR_LATAR: &[u8] = include_bytes!("../assets/images/demo.jpg");
const LATAR_720: &[u8] = include_bytes!("../assets/images/demo-720.jpg");
const LATAR_1080: &[u8] = include_bytes!("../assets/images/demo-1080.jpg");
const LATAR_1440: &[u8] = include_bytes!("../assets/images/demo-1440.jpg");
const BATAS_WALLPAPER: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TingkatLatar {
    Kecil,
    Sedang,
    Besar,
    Asli,
}

impl TingkatLatar {
    fn pilih(lebar: f32, tinggi: f32) -> Option<Self> {
        if !lebar.is_finite() || !tinggi.is_finite() || lebar <= 0.0 || tinggi <= 0.0 {
            return None;
        }
        Some(if lebar <= 1280.0 && tinggi <= 720.0 {
            Self::Kecil
        } else if lebar <= 1920.0 && tinggi <= 1080.0 {
            Self::Sedang
        } else if lebar <= 2560.0 && tinggi <= 1440.0 {
            Self::Besar
        } else {
            Self::Asli
        })
    }
    pub(crate) fn untuk_jendela(jendela: &Window) -> Option<Self> {
        let ukuran = jendela.viewport_size();
        let skala = jendela.scale_factor();
        Self::pilih(f32::from(ukuran.width) * skala, f32::from(ukuran.height) * skala)
    }
    fn data(self) -> &'static [u8] {
        match self {
            Self::Kecil => LATAR_720,
            Self::Sedang => LATAR_1080,
            Self::Besar => LATAR_1440,
            Self::Asli => GAMBAR_LATAR,
        }
    }
}

pub(crate) struct AsetAplikasi;

pub(crate) struct LatarAplikasi {
    gambar: Arc<RenderImage>,
    tingkat: Option<TingkatLatar>,
    memuat: Cell<bool>,
    gagal: Option<TingkatLatar>,
    generasi: u64,
}

impl Global for LatarAplikasi {}

impl LatarAplikasi {
    fn muat(aplikasi: &mut App, tingkat: TingkatLatar) -> Result<()> {
        let gambar =
            Image::from_bytes(ImageFormat::Jpeg, tingkat.data().to_vec()).to_image_data(aplikasi.svg_renderer())?;
        aplikasi.set_global(Self { gambar, tingkat: Some(tingkat), memuat: Cell::new(false), gagal: None, generasi: 0 });
        Ok(())
    }
    pub(crate) fn muat_dengan_pengaturan(
        aplikasi: &mut App, pengaturan: &PengaturanTerminal, jendela: &Window,
    ) -> Result<()> {
        if let Some(jalur) = &pengaturan.gambar_latar {
            match Self::muat_gambar(aplikasi, jalur) {
                Ok(gambar) => {
                    aplikasi.set_global(Self { gambar, tingkat: None, memuat: Cell::new(false), gagal: None, generasi: 0 });
                    return Ok(());
                }
                Err(kesalahan) => {
                    eprintln!("Gagal memuat wallpaper : {Error:#}", Error = kesalahan);
                    eprintln!("Menggunakan wallpaper default");
                }
            }
        }
        Self::muat(aplikasi, TingkatLatar::untuk_jendela(jendela).unwrap_or(TingkatLatar::Asli))
    }
    pub(crate) fn sesuaikan<T: 'static>(jendela: &Window, konteks: &GpuiContext<T>) {
        let latar = konteks.global::<Self>();
        let Some(tingkat) = TingkatLatar::untuk_jendela(jendela) else { return; };
        if latar.tingkat.is_none() || latar.tingkat == Some(tingkat) || latar.gagal == Some(tingkat)
            || latar.memuat.get()
        {
            return;
        }
        latar.memuat.set(true);
        let generasi = latar.generasi;
        let renderer = konteks.svg_renderer();
        konteks.spawn_in(jendela, async move |_, konteks| {
            konteks.background_executor().timer(Duration::from_millis(250)).await;
            let Ok(tingkat) = konteks.update(|jendela, aplikasi| {
                let latar = aplikasi.global::<Self>();
                if latar.generasi != generasi || latar.tingkat.is_none() { return None; }
                TingkatLatar::untuk_jendela(jendela)
                    .filter(|tingkat| latar.tingkat != Some(*tingkat) && latar.gagal != Some(*tingkat))
            }) else { return; };
            let Some(tingkat) = tingkat else {
                let _ = konteks.update(|_, aplikasi| {
                    let latar = aplikasi.global::<Self>();
                    if latar.generasi == generasi { latar.memuat.set(false); }
                });
                return;
            };
            let hasil = konteks.background_executor().spawn(async move {
                Image::from_bytes(ImageFormat::Jpeg, tingkat.data().to_vec()).to_image_data(renderer)
            }).await;
            let _ = konteks.update(|jendela, aplikasi| {
                let latar = aplikasi.global_mut::<Self>();
                if latar.generasi != generasi || latar.tingkat.is_none() { return; }
                latar.memuat.set(false);
                if TingkatLatar::untuk_jendela(jendela) == Some(tingkat) {
                    match hasil {
                        Ok(gambar) => {
                            let lama = std::mem::replace(&mut latar.gambar, gambar);
                            latar.tingkat = Some(tingkat);
                            latar.gagal = None;
                            if let Err(kesalahan) = jendela.drop_image(lama) {
                                eprintln!("Gagal melepaskan gambar latar : {kesalahan:#}");
                            }
                        }
                        Err(kesalahan) => {
                            latar.gagal = Some(tingkat);
                            eprintln!("Gagal melakukan decoding gambar latar : {kesalahan:#}");
                        }
                    }
                }
                jendela.refresh();
            });
        }).detach();
    }
    fn baca_wallpaper(jalur: &Path) -> Result<Vec<u8>> {
        let berkas = fs::File::open(jalur)?;
        let metadata = berkas.metadata()?;
        ensure!(metadata.is_file(), "Wallpaper bukan berkas reguler");
        ensure!(metadata.len() <= BATAS_WALLPAPER, "Ukuran wallpaper melebihi batas 32 MiB");
        let mut data = Vec::new();
        berkas.take(BATAS_WALLPAPER + 1).read_to_end(&mut data)?;
        ensure!(data.len() as u64 <= BATAS_WALLPAPER, "Ukuran wallpaper melebihi batas 32 MiB");
        Ok(data)
    }
    fn format_wallpaper(jalur: &Path) -> Result<ImageFormat> {
        match jalur.extension().and_then(|nilai| nilai.to_str()).unwrap_or_default().to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
            "png" => Ok(ImageFormat::Png),
            _ => bail!("Format wallpaper tidak didukung"),
        }
    }
    fn dimensi_jpeg(data: &[u8]) -> Result<(u32, u32)> {
        ensure!(data.starts_with(&[0xff, 0xd8]), "JPEG tidak valid");
        let mut posisi = 2;
        while posisi < data.len() {
            ensure!(data[posisi] == 0xff, "Marker JPEG tidak valid");
            while data.get(posisi) == Some(&0xff) { posisi += 1; }
            let marker = *data.get(posisi).context("Marker JPEG terpotong")?;
            posisi += 1;
            ensure!(!matches!(marker, 0x00 | 0x01 | 0xd0..=0xd9 | 0xda), "Dimensi JPEG tidak ditemukan");
            let panjang = data.get(posisi..posisi + 2).context("Segmen JPEG terpotong")?;
            let panjang = usize::from(u16::from_be_bytes([panjang[0], panjang[1]]));
            ensure!(panjang >= 2 && panjang <= data.len() - posisi, "Segmen JPEG tidak valid");
            if matches!(marker, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
                ensure!(matches!(marker, 0xc0..=0xc2) && panjang >= 8, "Tipe JPEG tidak didukung");
                let tinggi = u16::from_be_bytes([data[posisi + 3], data[posisi + 4]]);
                let lebar = u16::from_be_bytes([data[posisi + 5], data[posisi + 6]]);
                return Ok((u32::from(lebar), u32::from(tinggi)));
            }
            posisi += panjang;
        }
        bail!("Dimensi JPEG tidak ditemukan")
    }
    fn dimensi_png(data: &[u8]) -> Result<(u32, u32)> {
        ensure!(data.len() >= 33 && data.starts_with(b"\x89PNG\r\n\x1a\n")
            && &data[8..16] == b"\0\0\0\x0dIHDR", "PNG tidak valid");
        let lebar = u32::from_be_bytes(data[16..20].try_into()?);
        let tinggi = u32::from_be_bytes(data[20..24].try_into()?);
        let mut posisi = 8;
        while let Some(header) = data.get(posisi..posisi + 8) {
            let panjang = u32::from_be_bytes(header[..4].try_into()?) as usize;
            ensure!(panjang <= data.len() - posisi - 8 && data.len() - posisi - 8 - panjang >= 4, "Chunk PNG terpotong");
            ensure!(!matches!(&header[4..8], b"acTL" | b"fcTL" | b"fdAT"), "PNG animasi tidak didukung");
            posisi += panjang + 12;
            if &header[4..8] == b"IEND" { return Ok((lebar, tinggi)); }
        }
        bail!("PNG tidak lengkap")
    }
    fn validasi_dimensi(format: &ImageFormat, data: &[u8]) -> Result<()> {
        let (lebar, tinggi) = match format {
            ImageFormat::Jpeg => Self::dimensi_jpeg(data)?,
            ImageFormat::Png => Self::dimensi_png(data)?,
            _ => bail!("Format wallpaper tidak didukung"),
        };
        ensure!((1..=8192).contains(&lebar) && (1..=8192).contains(&tinggi)
            && u64::from(lebar) * u64::from(tinggi) <= 16 * 1024 * 1024, "Dimensi wallpaper melebihi batas");
        Ok(())
    }
    fn muat_gambar(aplikasi: &App, jalur: &Path) -> Result<Arc<RenderImage>> {
        let format = Self::format_wallpaper(jalur)?;
        let data = Self::baca_wallpaper(jalur)?;
        Self::validasi_dimensi(&format, &data)?;
        Image::from_bytes(format, data).to_image_data(aplikasi.svg_renderer())
    }
    pub(crate) fn siapkan_perubahan(
        jalur: Option<PathBuf>, tingkat: TingkatLatar, dekode: impl FnOnce(Image) -> Result<Arc<RenderImage>>,
    ) -> Result<(Arc<RenderImage>, Option<TingkatLatar>, Option<PathBuf>)> {
        let penyimpanan = PenyimpananPengaturan::bawaan()?;
        let mut pengaturan = penyimpanan.muat_atau_buat()?;
        if let Some(jalur) = jalur {
            let format = Self::format_wallpaper(&jalur)?;
            let data = Self::baca_wallpaper(&jalur)?;
            Self::validasi_dimensi(&format, &data)?;
            let ekstensi = if matches!(&format, ImageFormat::Png) { ".png" } else { ".jpg" };
            let gambar = dekode(Image::from_bytes(format, data.clone()))?;
            let direktori = penyimpanan.jalur().parent().context("Direktori konfigurasi tidak valid")?.join("wallpapers");
            fs::create_dir_all(&direktori)?;
            let mut sementara = tempfile::Builder::new().prefix("wallpaper-").suffix(ekstensi).tempfile_in(direktori)?;
            sementara.write_all(&data)?;
            sementara.as_file().sync_all()?;
            let (berkas, lokasi) = sementara.keep()?;
            drop(berkas);
            pengaturan.gambar_latar = Some(lokasi.clone());
            if let Err(kesalahan) = penyimpanan.simpan(&pengaturan) {
                let _ = fs::remove_file(&lokasi);
                return Err(kesalahan);
            }
            Ok((gambar, None, Some(lokasi)))
        } else {
            let gambar = dekode(Image::from_bytes(ImageFormat::Jpeg, tingkat.data().to_vec()))?;
            pengaturan.gambar_latar = None;
            pengaturan.warna_tema = None;
            penyimpanan.simpan(&pengaturan)?;
            Ok((gambar, Some(tingkat), None))
        }
    }
    pub(crate) fn terapkan<T: 'static>(
        gambar: Arc<RenderImage>, tingkat: Option<TingkatLatar>, jendela: &mut Window, konteks: &mut GpuiContext<T>,
    ) {
        let latar = konteks.global_mut::<Self>();
        latar.generasi = latar.generasi.wrapping_add(1);
        latar.tingkat = tingkat;
        latar.memuat.set(false);
        latar.gagal = None;
        let lama = std::mem::replace(&mut latar.gambar, gambar);
        if let Err(kesalahan) = jendela.drop_image(lama) { eprintln!("Gagal melepaskan gambar latar : {kesalahan:#}"); }
        jendela.refresh();
    }
    pub(crate) fn gambar(&self) -> Arc<RenderImage> {
        Arc::clone(&self.gambar)
    }
}

impl AssetSource for AsetAplikasi {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let data: Option<&'static [u8]> = match path {
            "icons/search.svg" => Some(include_bytes!("../assets/icons/search.svg")),
            "icons/edit.svg" => Some(include_bytes!("../assets/icons/edit.svg")),
            "icons/lucide/search.svg" => Some(include_bytes!("../assets/icons/lucide/search.svg")),
            "icons/lucide/pencil.svg" => Some(include_bytes!("../assets/icons/lucide/pencil.svg")),
            "icons/lucide/plus.svg" => Some(include_bytes!("../assets/icons/lucide/plus.svg")),
            "icons/lucide/x.svg" => Some(include_bytes!("../assets/icons/lucide/x.svg")),
            "icons/lucide/chevron-down.svg" => Some(include_bytes!("../assets/icons/lucide/chevron-down.svg")),
            "icons/lucide/chevron-left.svg" => Some(include_bytes!("../assets/icons/lucide/chevron-left.svg")),
            "icons/lucide/chevron-right.svg" => Some(include_bytes!("../assets/icons/lucide/chevron-right.svg")),
            "icons/lucide/panels-top-left.svg" => Some(include_bytes!("../assets/icons/lucide/panels-top-left.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/icons/settings.svg")),
            "images/demo.jpg" => Some(GAMBAR_LATAR),
            _ => None,
        };
        Ok(data.map(Cow::Borrowed))
    }
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let daftar_aset = [
            "icons/search.svg",
            "icons/edit.svg",
            "icons/lucide/search.svg",
            "icons/lucide/pencil.svg",
            "icons/lucide/plus.svg",
            "icons/lucide/x.svg",
            "icons/lucide/chevron-down.svg",
            "icons/lucide/chevron-left.svg",
            "icons/lucide/chevron-right.svg",
            "icons/lucide/panels-top-left.svg",
            "icons/settings.svg",
            "images/demo.jpg",
        ];
        let daftar = daftar_aset.into_iter().filter(|nama| nama.starts_with(path)).map(SharedString::from).collect();
        Ok(daftar)
    }
}

#[cfg(test)]
mod pengujian_batas_wallpaper {
    use super::*;

    #[test]
    fn tingkat_latar_memenuhi_viewport_fisik() {
        use TingkatLatar::*;
        for (lebar, tinggi, hasil) in [
            (1120.0, 630.0, Kecil), (1280.0, 720.0, Kecil), (1281.0, 720.0, Sedang),
            (1120.0, 721.0, Sedang), (1920.0, 1080.0, Sedang), (1921.0, 1080.0, Besar),
            (2560.0, 1440.0, Besar), (3840.0, 2160.0, Asli), (4801.0, 2700.0, Asli),
        ] {
            assert_eq!(TingkatLatar::pilih(lebar, tinggi), Some(hasil));
        }
        assert_eq!(TingkatLatar::pilih(1120.0 * 1.5, 630.0 * 1.5), Some(Sedang));
    }
    #[test]
    fn tingkat_latar_mengabaikan_viewport_tidak_valid() {
        for (lebar, tinggi) in [
            (0.0, 720.0), (1280.0, 0.0), (-1.0, 720.0), (f32::NAN, 720.0), (1280.0, f32::INFINITY),
        ] {
            assert_eq!(TingkatLatar::pilih(lebar, tinggi), None);
        }
    }
    #[test]
    fn menerima_wallpaper_tepat_batas() {
        let sementara = tempfile::NamedTempFile::new().unwrap();
        sementara.as_file().set_len(BATAS_WALLPAPER).unwrap();
        let data = LatarAplikasi::baca_wallpaper(sementara.path()).unwrap();
        assert_eq!(data.len() as u64, BATAS_WALLPAPER);
    }
    #[test]
    fn menolak_wallpaper_melebihi_batas() {
        let sementara = tempfile::NamedTempFile::new().unwrap();
        sementara.as_file().set_len(BATAS_WALLPAPER + 1).unwrap();
        let kesalahan = LatarAplikasi::baca_wallpaper(sementara.path()).unwrap_err();
        assert!(kesalahan.to_string().contains("melebihi batas"));
        assert_eq!(sementara.as_file().metadata().unwrap().len(), BATAS_WALLPAPER + 1);
    }
}

#[cfg(test)]
mod pengujian_wallpaper {
    use super::*;
    fn png(lebar: u32, tinggi: u32) -> Vec<u8> {
        let mut data = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        data.extend(lebar.to_be_bytes());
        data.extend(tinggi.to_be_bytes());
        data.extend([8, 2, 0, 0, 0, 0, 0, 0, 0]);
        data.extend(b"\0\0\0\0IEND\0\0\0\0");
        data
    }
    #[test]
    fn wallpaper_dimensi_png_terbatas() {
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, &png(3840, 2160)).is_ok());
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, &png(8192, 8192)).is_err());
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, &png(0, 1)).is_err());
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, &png(8193, 1)).is_err());
    }
    #[test]
    fn wallpaper_png_rusak_dan_animasi_ditolak() {
        let mut data = png(10, 10);
        data[37..41].copy_from_slice(b"acTL");
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, &data).is_err());
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, &data[..20]).is_err());
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Png, b"not png").is_err());
    }
    #[test]
    fn wallpaper_jpeg_dimensi_dan_header() {
        let mut data = vec![0xff, 0xd8, 0xff, 0xc0, 0, 8, 8, 0, 10, 0, 20, 1];
        assert_eq!(LatarAplikasi::dimensi_jpeg(&data).unwrap(), (20, 10));
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Jpeg, &data).is_ok());
        data[9] = 0xff;
        assert!(LatarAplikasi::validasi_dimensi(&ImageFormat::Jpeg, &data).is_err());
        assert!(LatarAplikasi::dimensi_jpeg(&data[..6]).is_err());
    }
}
