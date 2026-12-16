/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Application / Assets
 * Purpose : Provides embedded and configurable application assets
 */

use std::{borrow::Cow, cell::Cell, fs, io::Read, path::Path, sync::Arc, time::Duration};
use anyhow::{Context, bail, ensure};
use gpui::{
    App, AssetSource, Global, Image, ImageFormat, RenderImage, Result, SharedString, Window, Context as GpuiContext,
};
use waifujahat_terminal::konfigurasi::PengaturanTerminal;

const GAMBAR_LATAR: &[u8] = include_bytes!("../assets/images/demo.jpg");
const LATAR_720: &[u8] = include_bytes!("../assets/images/demo-720.jpg");
const LATAR_1080: &[u8] = include_bytes!("../assets/images/demo-1080.jpg");
const LATAR_1440: &[u8] = include_bytes!("../assets/images/demo-1440.jpg");
const BATAS_WALLPAPER: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TingkatLatar {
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
    fn untuk_jendela(jendela: &Window) -> Option<Self> {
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
}

impl Global for LatarAplikasi {}

impl LatarAplikasi {
    fn muat(aplikasi: &mut App, tingkat: TingkatLatar) -> Result<()> {
        let gambar =
            Image::from_bytes(ImageFormat::Jpeg, tingkat.data().to_vec()).to_image_data(aplikasi.svg_renderer())?;
        aplikasi.set_global(Self { gambar, tingkat: Some(tingkat), memuat: Cell::new(false), gagal: None });
        Ok(())
    }
    pub(crate) fn muat_dengan_pengaturan(
        aplikasi: &mut App, pengaturan: &PengaturanTerminal, jendela: &Window,
    ) -> Result<()> {
        if let Some(jalur) = &pengaturan.gambar_latar {
            match Self::muat_gambar(aplikasi, jalur) {
                Ok(gambar) => {
                    aplikasi.set_global(Self { gambar, tingkat: None, memuat: Cell::new(false), gagal: None });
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
        let renderer = konteks.svg_renderer();
        konteks.spawn_in(jendela, async move |_, konteks| {
            konteks.background_executor().timer(Duration::from_millis(250)).await;
            let Ok(tingkat) = konteks.update(|jendela, aplikasi| {
                let latar = aplikasi.global::<Self>();
                TingkatLatar::untuk_jendela(jendela)
                    .filter(|tingkat| latar.tingkat != Some(*tingkat) && latar.gagal != Some(*tingkat))
            }) else { return; };
            let Some(tingkat) = tingkat else {
                let _ = konteks.update(|_, aplikasi| aplikasi.global::<Self>().memuat.set(false));
                return;
            };
            let hasil = konteks.background_executor().spawn(async move {
                Image::from_bytes(ImageFormat::Jpeg, tingkat.data().to_vec()).to_image_data(renderer)
            }).await;
            let _ = konteks.update(|jendela, aplikasi| {
                let latar = aplikasi.global_mut::<Self>();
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
    fn muat_gambar(aplikasi: &App, jalur: &Path) -> Result<Arc<RenderImage>> {
        let ekstensi =
            jalur.extension().and_then(|ekstensi| ekstensi.to_str()).unwrap_or_default().to_ascii_lowercase();
        let format = match ekstensi.as_str() {
            "jpg" | "jpeg" => ImageFormat::Jpeg,
            "png" => ImageFormat::Png,
            _ => bail!("Format wallpaper tidak didukung"),
        };
        let data = Self::baca_wallpaper(jalur)
            .with_context(|| format!("Gagal membaca wallpaper : {}", jalur.display()))?;
        Image::from_bytes(format, data)
            .to_image_data(aplikasi.svg_renderer())
            .with_context(|| format!("Gagal melakukan decoding wallpaper : {}", jalur.display()))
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
            "images/demo.jpg",
        ];
        let daftar = daftar_aset.into_iter().filter(|nama| nama.starts_with(path)).map(SharedString::from).collect();
        Ok(daftar)
    }
}
