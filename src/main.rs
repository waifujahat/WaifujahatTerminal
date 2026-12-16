/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Application / Bootstrap
 * Purpose : Handles application startup, CLI and native GPUI initialization
 */

mod aset;
mod tampilan;
mod tema;
use std::{cell::RefCell, env};
use anyhow::{Result, bail, ensure};
use gpui::{App, AppContext, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use crate::tampilan::{JendelaTerminal, PengaturanAplikasi, WorkspaceAplikasi};
use waifujahat_terminal::konfigurasi::{
    PengaturanTerminal, PenyimpanWorkspace, PenyimpananPengaturan, PenyimpananRuangKerja,
};

use waifujahat_terminal::terminal::{ProfilShell, deteksi_distribusi_wsl};

fn main() {
    match jalankan_argumen() {
        Ok(true) => return,
        Ok(false) => {}
        Err(kesalahan) => {
            eprintln!("Gagal menjalankan perintah : {Error:#}", Error = kesalahan);
            std::process::exit(1);
        }
    }
    let pengaturan = muat_pengaturan();
    let workspace = if pengaturan.pulihkan_workspace { muat_workspace() } else { None };
    gpui_platform::application().with_assets(aset::AsetAplikasi).run(move |aplikasi: &mut App| {
        let pengaturan_jendela = WindowOptions {
            window_bounds: Some(WindowBounds::centered(
                size(px(pengaturan.lebar_jendela as f32), px(pengaturan.tinggi_jendela as f32)),
                aplikasi,
            )),
            titlebar: Some(TitlebarOptions { title: Some("Waifujahat Terminal".into()), ..Default::default() }),
            is_resizable: true,
            ..Default::default()
        };
        if let Some(penyimpan) = workspace {
            aplikasi.set_global(WorkspaceAplikasi(RefCell::new(Some(penyimpan))));
        }
        aplikasi
            .open_window(pengaturan_jendela, move |jendela, konteks| {
                aset::LatarAplikasi::muat_dengan_pengaturan(konteks, &pengaturan, jendela)
                    .expect("Gagal memuat gambar latar");
                konteks.set_global(PengaturanAplikasi(pengaturan));
                konteks.new(|konteks| JendelaTerminal::baru(jendela, konteks))
            })
            .expect("Gagal membuka Waifujahat Terminal");
    });
}

fn muat_pengaturan() -> PengaturanTerminal {
    let hasil = PenyimpananPengaturan::bawaan().and_then(|penyimpanan| penyimpanan.muat_atau_buat());
    match hasil {
        Ok(pengaturan) => pengaturan,
        Err(kesalahan) => {
            eprintln!("Gagal memuat konfigurasi : {Error:#}", Error = kesalahan);
            eprintln!("Menggunakan konfigurasi default");
            PengaturanTerminal::default()
        }
    }
}

fn muat_workspace() -> Option<PenyimpanWorkspace> {
    let hasil = PenyimpananRuangKerja::bawaan().and_then(PenyimpanWorkspace::baru);
    match hasil {
        Ok(penyimpan) => Some(penyimpan),
        Err(kesalahan) => {
            eprintln!("Gagal memuat workspace : {kesalahan:#}");
            eprintln!("Workspace autosave dinonaktifkan");
            None
        }
    }
}

pub(crate) fn jalankan_argumen() -> Result<bool> {
    let mut argumen = env::args_os().skip(1);
    let Some(perintah) = argumen.next() else {
        return Ok(false);
    };
    ensure!(argumen.next().is_none(), "Terlalu banyak argumen");
    match perintah.to_str() {
        Some("--help" | "-h") => tampilkan_bantuan(),
        Some("--list-shells") => tampilkan_profil_shell(),
        Some("--settings-path") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            println!("{}", penyimpanan.jalur().display());
        }
        Some("--init-settings") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            penyimpanan.muat_atau_buat()?;
            println!("Konfigurasi tersedia : {}", penyimpanan.jalur().display());
        }
        Some("--show-settings") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            let pengaturan = penyimpanan.muat()?;
            print!("{}", toml::to_string_pretty(&pengaturan)?);
        }
        Some("--validate-settings") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            penyimpanan.muat()?;
            println!("Konfigurasi valid : {}", penyimpanan.jalur().display());
        }
        _ => {
            bail!("Argumen tidak dikenal : {}", perintah.to_string_lossy());
        }
    }
    Ok(true)
}

fn tampilkan_bantuan() {
    println!("Waifujahat Terminal");
    println!();
    println!("Usage : waifujahat-terminal [option]");
    println!();
    println!("Options");
    println!("  --help                Show available commands");
    println!("  --list-shells         List available shell profiles");
    println!("  --settings-path       Show configuration file path");
    println!("  --init-settings       Initialize default settings");
    println!("  --show-settings       Display terminal settings");
    println!("  --validate-settings   Validate terminal settings");
}

fn muat_pengaturan_shell() -> PengaturanTerminal {
    let hasil = PenyimpananPengaturan::bawaan().and_then(|penyimpanan| {
        if penyimpanan.jalur().try_exists()? { penyimpanan.muat() } else { Ok(PengaturanTerminal::default()) }
    });
    match hasil {
        Ok(pengaturan) => pengaturan,
        Err(kesalahan) => {
            eprintln!("Gagal memuat konfigurasi : {Error:#}", Error = kesalahan);
            eprintln!("Menggunakan konfigurasi default");
            PengaturanTerminal::default()
        }
    }
}

fn tampilkan_profil_shell() {
    let pengaturan = muat_pengaturan_shell();
    let daftar = ProfilShell::deteksi_tersedia();
    let profil_default =
        pengaturan.shell_default.pilih_dengan(|profil| daftar.iter().any(|(tersedia, _)| *tersedia == profil));
    println!("Waifujahat Terminal");
    println!();
    println!("Available shell profiles");
    println!();
    for (profil, lokasi) in &daftar {
        let penanda = if Some(*profil) == profil_default { " [Default]" } else { "" };
        println!("{}{}", profil.nama(), penanda);
        println!("  Path : {}", lokasi.display());
    }
    if daftar.is_empty() {
        println!("Tidak ada shell yang tersedia");
    }
    println!();
    println!("WSL distributions");
    println!();
    match deteksi_distribusi_wsl() {
        Ok(distribusi) if distribusi.is_empty() => {
            println!("Tidak ada distribusi WSL");
        }
        Ok(distribusi) => {
            for nama in distribusi {
                println!("  {nama}");
            }
        }
        Err(kesalahan) => {
            eprintln!("Gagal mendeteksi WSL : {kesalahan}");
        }
    }
}
