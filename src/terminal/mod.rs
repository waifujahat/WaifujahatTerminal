/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Public API
 * Purpose: Exposes reusable terminal components
 */

mod archive_controller;
mod archive_session;
mod archive_writer;
mod arsip_riwayat;
#[cfg(windows)]
pub mod backend {
    pub mod conpty;
    pub mod peristiwa;
}
mod buffer_keluaran;
mod cache_viewport_arsip;
mod distribusi_wsl;
mod integrasi_shell;
mod intelligence;
mod intelligence_runtime;
mod command_discovery;
mod cmdlet_discovery;
mod project_cmake;
mod project_discovery;
mod project_dotnet;
mod project_git;
mod project_json;
mod project_node;
mod project_python;
mod project_tasks;
pub mod intelligence_lanjutan;
mod inline_bridge;
mod keadaan_sesi;
mod kepemilikan_tombol;
mod keyboard_kitty;
mod keyboard_win32;
mod layar;
mod manajer_sesi;
mod manajer_tab;
mod masukan;
mod mode_win32;
mod motor;
mod mouse;
mod parser_kitty;
pub mod parser_vt;
mod pencarian;
mod pencarian_arsip;
mod pengendali_aliran_arsip;
mod perintah;
mod profil_shell;
mod proses_shell;
mod protokol_keyboard;
mod seleksi;
mod seleksi_arsip;
mod sesi;
mod sinyal_runtime;
mod snapshot;
mod ssh;
mod statistik_arsip_sesi;
mod susunan_panel;
mod tombol;
mod viewport_arsip;
pub use archive_controller::{HasilArsip, PengendaliArsip};
pub use archive_session::{HasilArsipSesi, MotorArsip, PengarsipSesi};
pub use archive_writer::PenulisArsip;
pub use arsip_riwayat::ArsipRiwayat;
pub use buffer_keluaran::BufferKeluaran;
pub use cache_viewport_arsip::{CacheViewportArsip, PermintaanHalamanArsip};
pub use distribusi_wsl::{deteksi_distribusi_wsl, urai_distribusi_wsl};
pub use integrasi_shell::{ParserIntegrasiShell, PenandaShell};
pub use intelligence::{
    FaktaLingkunganIntelligence, JenisEdgeIntelligence, KonteksEdgeIntelligence, KonteksIntelligence, KonteksProyekIntelligence,
    ModeInputIntelligence, RiwayatKatalogIntelligence, SaranEdgeIntelligence, SaranIntelligence, ShellIntelligence,
    SaranKoreksiIntelligence, SaranMultibarisIntelligence, SnapshotIntelligence, SuntinganKoreksiIntelligence, WaifujahatIntelligence,
};
pub use inline_bridge::{InlineBridge, InlineView};
pub use intelligence_runtime::{JenisSaranDrafIntelligence, SaranDrafIntelligence};
pub use keadaan_sesi::KeadaanSesi;
pub use kepemilikan_tombol::{KepemilikanTombol, StatusKepemilikanTombol};
pub use keyboard_kitty::{
    JenisAksiTombol, PeristiwaKittyCsiU, sandi_kitty_csi_u_lanjutan, sandi_kitty_khusus, sandi_kitty_tombol,
    sandi_kitty_unicode,
};
pub use keyboard_win32::{MetadataKittyWin32, MetadataTombolWin32, RekamanTombolWin32};
pub use layar::LayarTerminal;
pub use manajer_sesi::{IdSesi, ManajerSesi};
pub use manajer_tab::{BATAS_NAMA_TAB, IdTab, ManajerTab};
pub use masukan::{MasukanTerminal, RiwayatPerintah, sandi_tempel};
pub use mode_win32::ModeInputWin32;
pub use motor::MotorTerminalVt;
pub use mouse::{AksiMouse, PengubahMouse, TombolMouse, sandi_mouse_sgr};
pub use parser_kitty::{ParserModeKitty, PerintahModeKitty};
pub use parser_vt::{IdentitasBatasVt, ModeVt, SelVt, WaifujahatVT, WarnaVt};
pub use pencarian::{CakupanPencarian, HasilPencarian, OpsiPencarian, PencarianTerminal};
pub use pencarian_arsip::{HasilPencarianArsip, PembacaPencarianArsip};
pub use pengendali_aliran_arsip::{HasilLangkahAliran, PengendaliAliranArsip, TugasPenyelesaianArsip};
pub use perintah::{AksiPengajuan, HasilEksekusi, SiklusPerintah, StatusPerintah};
pub use profil_shell::ProfilShell;
pub use proses_shell::{PemantauProsesShell, ProsesTerminal, cari_shell_turunan};
pub use protokol_keyboard::{ModeKeyboardKitty, PengaturanModeKitty, ProtokolKeyboard};
pub use seleksi::{PosisiSeleksi, SeleksiTerminal};
pub use seleksi_arsip::teks_seleksi_arsip;
pub use sesi::{
    JenisSesiTerminal, PesanTerminal, SesiTerminal, StatusProsesTerminal, WaifujahatPtyCommand, WaifujahatSession,
};
pub use sinyal_runtime::{PengirimSinyalRuntime, PenerimaSinyalRuntime, TungguSinyalRuntime, kanal_sinyal_runtime};
pub use snapshot::{BarisSnapshot, PotonganWarna, SelSnapshot, SnapshotTerminal};
pub use ssh::{ClientSsh, ProfilSsh};
pub use statistik_arsip_sesi::StatistikArsipSesi;
pub use susunan_panel::{ArahPanel, CabangPanel, SimpulPanel, SusunanPanel};
pub use tombol::{PengubahTombol, TombolKhusus, TombolTerminal};
pub use viewport_arsip::{RentangViewportArsip, ViewportArsip};

#[cfg(test)]
mod pengujian_aliran_arsip;
pub mod antrean_pesan;
pub use pengendali_aliran_arsip::{HasilLangkahAliran as HasilOutputArsip, PengendaliAliranArsip as PengendaliOutputArsip};
