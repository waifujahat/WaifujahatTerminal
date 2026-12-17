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

use waifujahat_terminal::lokalisasi::{Bahasa, Kunci};
use waifujahat_terminal::terminal::{ProfilShell, deteksi_distribusi_wsl};

fn main() {
    let bahasa_cli = if env::args_os().nth(1).is_some() { muat_bahasa_cli() } else { Bahasa::default() };
    match jalankan_argumen(bahasa_cli) {
        Ok(true) => return,
        Ok(false) => {}
        Err(kesalahan) => {
            eprintln!("{}: {kesalahan:#}", bahasa_cli.teks(Kunci::GagalJalankanPerintah));
            std::process::exit(1);
        }
    }
    let pengaturan = muat_pengaturan();
    let workspace = if pengaturan.pulihkan_workspace { muat_workspace(pengaturan.bahasa()) } else { None };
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
            eprintln!("{}: {kesalahan:#}", Bahasa::default().teks(Kunci::GagalMuatKonfigurasi));
            eprintln!("{}", Bahasa::default().teks(Kunci::GunakanKonfigurasiBawaan));
            PengaturanTerminal::default()
        }
    }
}

fn muat_workspace(bahasa: Bahasa) -> Option<PenyimpanWorkspace> {
    let hasil = PenyimpananRuangKerja::bawaan().and_then(PenyimpanWorkspace::baru);
    match hasil {
        Ok(penyimpan) => Some(penyimpan),
        Err(kesalahan) => {
            eprintln!("{}: {kesalahan:#}", bahasa.teks(Kunci::GagalMuatWorkspace));
            eprintln!("{}", bahasa.teks(Kunci::AutosaveNonaktif));
            None
        }
    }
}

fn muat_bahasa_cli() -> Bahasa {
    PenyimpananPengaturan::bawaan().and_then(|penyimpanan| penyimpanan.muat())
        .map(|pengaturan| pengaturan.bahasa()).unwrap_or_default()
}

pub(crate) fn jalankan_argumen(bahasa: Bahasa) -> Result<bool> {
    let mut argumen = env::args_os().skip(1);
    let Some(perintah) = argumen.next() else {
        return Ok(false);
    };
    ensure!(argumen.next().is_none(), "{}", bahasa.teks(Kunci::ArgumenBerlebih));
    match perintah.to_str() {
        Some("--help" | "-h") => print!("{}", teks_bantuan(bahasa)),
        Some("--list-shells") => tampilkan_profil_shell(bahasa),
        Some("--settings-path") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            println!("{}", penyimpanan.jalur().display());
        }
        Some("--init-settings") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            penyimpanan.muat_atau_buat()?;
            println!("{}: {}", bahasa.teks(Kunci::KonfigurasiTersedia), penyimpanan.jalur().display());
        }
        Some("--show-settings") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            let pengaturan = penyimpanan.muat()?;
            print!("{}", toml::to_string_pretty(&pengaturan)?);
        }
        Some("--validate-settings") => {
            let penyimpanan = PenyimpananPengaturan::bawaan()?;
            penyimpanan.muat()?;
            println!("{}: {}", bahasa.teks(Kunci::KonfigurasiValid), penyimpanan.jalur().display());
        }
        _ => {
            bail!("{}: {}", bahasa.teks(Kunci::ArgumenTidakDikenal), perintah.to_string_lossy());
        }
    }
    Ok(true)
}

fn teks_bantuan(bahasa: Bahasa) -> String {
    let mut teks = format!("Waifujahat Terminal\n\n{}: waifujahat-terminal [option]\n\n{}\n",
        bahasa.teks(Kunci::Penggunaan), bahasa.teks(Kunci::Opsi));
    for (opsi, kunci) in [
        ("--help", Kunci::Bantuan), ("--list-shells", Kunci::DaftarShell),
        ("--settings-path", Kunci::JalurKonfigurasi), ("--init-settings", Kunci::InisialisasiKonfigurasi),
        ("--show-settings", Kunci::TampilkanKonfigurasi), ("--validate-settings", Kunci::ValidasiKonfigurasi),
    ] {
        teks.push_str(&format!("  {opsi:22}{}\n", bahasa.teks(kunci)));
    }
    teks
}

fn muat_pengaturan_shell(bahasa: Bahasa) -> PengaturanTerminal {
    let hasil = PenyimpananPengaturan::bawaan().and_then(|penyimpanan| {
        if penyimpanan.jalur().try_exists()? { penyimpanan.muat() } else { Ok(PengaturanTerminal::default()) }
    });
    match hasil {
        Ok(pengaturan) => pengaturan,
        Err(kesalahan) => {
            eprintln!("{}: {kesalahan:#}", bahasa.teks(Kunci::GagalMuatKonfigurasi));
            eprintln!("{}", bahasa.teks(Kunci::GunakanKonfigurasiBawaan));
            PengaturanTerminal::default()
        }
    }
}

fn tampilkan_profil_shell(bahasa: Bahasa) {
    let pengaturan = muat_pengaturan_shell(bahasa);
    let daftar = ProfilShell::deteksi_tersedia();
    let profil_default =
        pengaturan.shell_default.pilih_dengan(|profil| daftar.iter().any(|(tersedia, _)| *tersedia == profil));
    println!("Waifujahat Terminal");
    println!();
    println!("{}", bahasa.teks(Kunci::ProfilShellTersedia));
    println!();
    for (profil, lokasi) in &daftar {
        let penanda = if Some(*profil) == profil_default { " [Default]" } else { "" };
        println!("{}{}", profil.nama(), penanda);
        println!("  {}: {}", bahasa.teks(Kunci::Jalur), lokasi.display());
    }
    if daftar.is_empty() {
        println!("{}", bahasa.teks(Kunci::ShellTidakTersedia));
    }
    println!();
    println!("{}", bahasa.teks(Kunci::DistribusiWsl));
    println!();
    match deteksi_distribusi_wsl() {
        Ok(distribusi) if distribusi.is_empty() => {
            println!("{}", bahasa.teks(Kunci::WslTidakTersedia));
        }
        Ok(distribusi) => {
            for nama in distribusi {
                println!("  {nama}");
            }
        }
        Err(kesalahan) => {
            eprintln!("{}: {kesalahan}", bahasa.teks(Kunci::GagalDeteksiWsl));
        }
    }
}

#[cfg(test)]
mod pengujian_cli_lokalisasi {
    use super::*;
    #[test]
    fn bantuan_mempertahankan_sintaks_dan_mengikuti_bahasa() {
        for bahasa in Bahasa::SEMUA {
            let bantuan = teks_bantuan(bahasa);
            assert!(bantuan.starts_with("Waifujahat Terminal\n\n"));
            assert!(bantuan.contains("waifujahat-terminal [option]"));
            let opsi: Vec<_> = bantuan.lines().filter_map(|baris| baris.trim_start().strip_prefix("--"))
                .map(|baris| baris.split_whitespace().next().unwrap()).collect();
            assert_eq!(opsi, ["help", "list-shells", "settings-path", "init-settings", "show-settings", "validate-settings"]);
            for kunci in [Kunci::Penggunaan, Kunci::Opsi, Kunci::Bantuan, Kunci::DaftarShell, Kunci::JalurKonfigurasi,
                Kunci::InisialisasiKonfigurasi, Kunci::TampilkanKonfigurasi, Kunci::ValidasiKonfigurasi] {
                assert!(bantuan.contains(bahasa.teks(kunci)));
            }
        }
        assert!(teks_bantuan(Bahasa::Jepang).contains("使用方法"));
        assert!(teks_bantuan(Bahasa::Indonesia).contains("Penggunaan"));
        assert!(teks_bantuan(Bahasa::Inggris).contains("Usage"));
    }
}
