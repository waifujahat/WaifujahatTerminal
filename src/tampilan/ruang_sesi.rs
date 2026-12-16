/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Session workspace
 * Purpose: Owns terminal session and its presentation state
 */

use std::{sync::{Arc, OnceLock}, time::Instant};
use std::path::{Path, PathBuf};
use gpui::ScrollHandle;
use super::pencarian_terminal::PencarianPanel;
use std::collections::HashMap;
use super::keyboard_kitty::TombolKittyDitekan;
use waifujahat_terminal::konfigurasi::PengendaliViewportArsip;
use waifujahat_terminal::konfigurasi::{PembacaMetadataArsip, PengaturanTerminal, PenyimpananArsip};
use waifujahat_terminal::terminal::PengendaliOutputArsip;
use waifujahat_terminal::terminal::antrean_pesan::AntreanPesanTerminal;
use waifujahat_terminal::terminal::{
    JenisSesiTerminal, KeadaanSesi, PengirimSinyalRuntime, ProfilShell, ProsesTerminal, RekamanTombolWin32,
    SeleksiTerminal, SesiTerminal,
};

#[derive(Default)]
pub(super) struct PenutupanSsh {
    pub(super) kode_keluar: Option<u32>,
    pub(super) pembaca_berakhir: bool,
    pub(super) batas: Option<Instant>,
    pub(super) kesalahan: Option<String>,
}

pub(super) struct RuangSesi {
    pub(super) jenis: JenisSesiTerminal,
    pub(super) penutupan_ssh: PenutupanSsh,
    pub(super) penutupan_tab_diminta: bool,
    pub(super) penutupan_tab_gagal: bool,
    pub(super) keadaan: KeadaanSesi,
    pub(super) sesi: Option<SesiTerminal>,
    pub(super) sinyal_arsip: Arc<OnceLock<PengirimSinyalRuntime>>,
    pub(super) antrean_pesan: AntreanPesanTerminal,
    pub(super) pengendali_arsip: Option<PengendaliOutputArsip>,
    pub(super) pembaca_metadata_arsip: Option<PembacaMetadataArsip>,
    pub(super) pengendali_viewport_arsip: Option<PengendaliViewportArsip>,
    pub(super) identitas_arsip: Option<String>,
    pub(super) identitas_arsip_snapshot: Option<String>,
    pub(super) arsip_sebelumnya: Vec<String>,
    pub(super) riwayat_dipulihkan: Vec<String>,
    pub(super) seleksi_arsip: SeleksiTerminal,
    pub(super) gulir: ScrollHandle,
    pub(super) status: String,
    pub(super) batas_status_salin: Option<Instant>,
    pub(super) arah_gulir_seleksi: i8,
    pub(super) kolom_gulir_seleksi: f32,
    pub(super) mouse_tui_ditekan: Option<(usize, usize)>,
    pub(super) ukuran_pty: (u16, u16),
    pub(super) ukuran_terakhir_diminta: Option<(u16, u16)>,
    pub(super) pencarian: PencarianPanel,
    pub(super) tombol_kitty_ditekan: HashMap<String, TombolKittyDitekan>,
    pub(super) tombol_win32_ditekan: HashMap<String, RekamanTombolWin32>,
    pub(super) shell_turunan: Vec<ProsesTerminal>,
    pub(super) pengaturan: PengaturanTerminal,
    direktori_awal: Option<PathBuf>,
}

fn batalkan_navigasi_viewport(keadaan: &mut KeadaanSesi, kembali_ke_bawah: bool) {
    keadaan.batalkan_navigasi_perintah();
    if kembali_ke_bawah {
        keadaan.viewport_arsip.kembali_ke_bawah();
        keadaan.motor.kembali_ke_bawah();
    }
}

impl RuangSesi {
    pub(super) fn baru() -> Self {
        let profil = ProfilShell::default_tersedia().unwrap_or_default();
        Self::baru_dengan_profil(profil)
    }
    pub(super) fn pasang_sinyal_runtime(&self, pengirim: PengirimSinyalRuntime) {
        if self.sinyal_arsip.set(pengirim.clone()).is_ok() {
            pengirim.beri_sinyal();
        }
        if let Some(sesi) = &self.sesi {
            sesi.pasang_sinyal_runtime(pengirim);
        }
    }
    pub(super) fn profil_lokal(&self) -> Option<ProfilShell> {
        match &self.jenis {
            JenisSesiTerminal::Lokal(profil) => Some(*profil),
            JenisSesiTerminal::Ssh(_) => None,
        }
    }
    pub(super) fn mendukung_integrasi_shell(&self) -> bool {
        self.profil_lokal().is_some_and(ProfilShell::mendukung_integrasi_shell)
    }
    pub(super) fn baru_dengan_profil(profil: ProfilShell) -> Self {
        Self::baru_dengan_pengaturan(profil, &PengaturanTerminal::default())
    }
    pub(super) fn baru_dengan_pengaturan(profil: ProfilShell, pengaturan: &PengaturanTerminal) -> Self {
        Self::baru_dengan_direktori(profil, pengaturan, None)
    }
    pub(super) fn baru_dengan_direktori(
        profil: ProfilShell,
        pengaturan: &PengaturanTerminal,
        direktori: Option<&Path>,
    ) -> Self {
        Self::baru_dengan_jenis(JenisSesiTerminal::Lokal(profil), pengaturan, direktori)
    }
    pub(super) fn baru_dengan_jenis(
        jenis: JenisSesiTerminal,
        pengaturan: &PengaturanTerminal,
        direktori: Option<&Path>,
    ) -> Self {
        let hasil = if waifujahat_terminal::terminal::MotorTerminalVt::baru_dengan_kitty_dan_riwayat(
            80,
            24,
            pengaturan.batas_riwayat,
        )
        .is_none()
        {
            Err(anyhow::anyhow!("Konfigurasi scrollback tidak dapat dipenuhi oleh motor VT"))
        } else {
            match &jenis {
                JenisSesiTerminal::Lokal(profil) => SesiTerminal::baru_dengan_direktori(*profil, direktori),
                JenisSesiTerminal::Ssh(profil) => SesiTerminal::baru_dengan_ssh(profil),
            }
        };
        Self::dari_hasil_sesi(jenis, pengaturan, hasil)
    }
    pub(super) fn baru_dengan_jenis_dan_arsip(
        jenis: JenisSesiTerminal,
        pengaturan: &PengaturanTerminal,
        direktori: Option<&Path>,
        identitas_lama: Option<&str>,
    ) -> anyhow::Result<Self> {
        if let Some(identitas) = identitas_lama {
            anyhow::ensure!(PenyimpananArsip::identitas_valid(identitas), "Identitas arsip pemulihan tidak valid");
        }
        let mut ruang = Self::baru_dengan_jenis(jenis, pengaturan, direktori);
        if let Some(identitas_lama) = identitas_lama {
            ruang.identitas_arsip_snapshot = Some(identitas_lama.to_owned());
            if let Some(identitas_baru) = ruang.identitas_arsip.clone() {
                match PenyimpananArsip::bawaan()
                    .and_then(|penyimpanan| penyimpanan.simpan_induk_arsip(&identitas_baru, identitas_lama))
                {
                    Ok(()) => {
                        ruang.identitas_arsip_snapshot = Some(identitas_baru);
                    }
                    Err(kesalahan) => {
                        eprintln!("Gagal menghubungkan arsip sesi. Referensi lama dipertahankan: {kesalahan:#}");
                    }
                }
            }
        }
        ruang.arsip_sebelumnya = identitas_lama.map(str::to_owned).into_iter().collect();
        const BATAS_BARIS_PEMULIHAN: usize = 256;
        ruang.riwayat_dipulihkan = identitas_lama.map_or_else(Vec::new, |identitas| {
            match PenyimpananArsip::bawaan()
                .and_then(|penyimpanan| penyimpanan.baca_baris_terakhir_rantai(identitas, BATAS_BARIS_PEMULIHAN))
            {
                Ok(baris) => baris,
                Err(kesalahan) => {
                    eprintln!("Gagal membaca riwayat sebelumnya: {kesalahan:#}");
                    Vec::new()
                }
            }
        });
        debug_assert!(ruang.riwayat_dipulihkan.len() <= BATAS_BARIS_PEMULIHAN);
        debug_assert!(ruang.arsip_sebelumnya.iter().all(|identitas| PenyimpananArsip::identitas_valid(identitas)));
        debug_assert!(!ruang.identitas_arsip.as_ref().is_some_and(|baru| ruang.arsip_sebelumnya.contains(baru)));
        Ok(ruang)
    }
    pub(super) fn dari_hasil_sesi(
        jenis: JenisSesiTerminal,
        pengaturan: &PengaturanTerminal,
        hasil: anyhow::Result<SesiTerminal>,
    ) -> Self {
        let keadaan = match &jenis {
            JenisSesiTerminal::Lokal(_) => {
                KeadaanSesi::coba_baru_dengan_pengaturan(80, 24, pengaturan.konfirmasi_aktif, pengaturan.batas_riwayat)
            }
            JenisSesiTerminal::Ssh(_) => KeadaanSesi::coba_baru_untuk_ssh(80, 24, pengaturan.batas_riwayat),
        };
        let (mut keadaan, hasil) = match keadaan {
            Some(keadaan) => (keadaan, hasil),
            None => {
                drop(hasil);
                let kosong = match &jenis {
                    JenisSesiTerminal::Lokal(_) => {
                        KeadaanSesi::baru_dengan_pengaturan(80, 24, pengaturan.konfirmasi_aktif, Some(0))
                    }
                    JenisSesiTerminal::Ssh(_) => KeadaanSesi::baru_untuk_ssh(80, 24, Some(0)),
                };
                (kosong, Err(anyhow::anyhow!("Konfigurasi scrollback tidak dapat dipenuhi oleh motor VT")))
            }
        };
        let (sesi, mut status) = match hasil {
            Ok(sesi) => (Some(sesi), String::new()),
            Err(kesalahan) => {
                keadaan.siklus.akhiri_sesi();
                (None, format!("Gagal membuka {} : {kesalahan}", jenis.nama()))
            }
        };
        let direktori_awal = sesi.as_ref().and_then(SesiTerminal::direktori_awal).map(Path::to_path_buf);
        let sinyal_arsip = Arc::new(OnceLock::new());
        let (pengendali_arsip, identitas_arsip) = if sesi.is_some() && pengaturan.arsip_riwayat_aktif {
            match PenyimpananArsip::bawaan()
                .map(|penyimpanan| penyimpanan.dengan_sinyal(Arc::clone(&sinyal_arsip)))
                .and_then(|penyimpanan| penyimpanan.buat_pengendali_aliran_dengan_id(true, pengaturan.batas_riwayat))
            {
                Ok(Some((pengendali, identitas))) => (Some(pengendali), Some(identitas)),
                Ok(None) => (None, None),
                Err(kesalahan) => {
                    status = format!("Persistent scrollback tidak aktif: {kesalahan:#}");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };
        let pembaca_metadata_arsip = if identitas_arsip.is_some() {
            match PenyimpananArsip::bawaan()
                .map(|penyimpanan| penyimpanan.dengan_sinyal(Arc::clone(&sinyal_arsip)))
                .and_then(PembacaMetadataArsip::baru)
            {
                Ok(pembaca) => Some(pembaca),
                Err(kesalahan) => {
                    if status.is_empty() {
                        status = format!("Metadata arsip tidak tersedia: {kesalahan:#}");
                    }
                    None
                }
            }
        } else {
            None
        };
        let pengendali_viewport_arsip = if identitas_arsip.is_some() {
            match PenyimpananArsip::bawaan()
                .map(|penyimpanan| penyimpanan.dengan_sinyal(Arc::clone(&sinyal_arsip)))
                .and_then(PengendaliViewportArsip::baru)
            {
                Ok(pengendali) => Some(pengendali),
                Err(kesalahan) => {
                    if status.is_empty() {
                        status = format!("Pembaca halaman arsip tidak tersedia: {kesalahan:#}");
                    }
                    None
                }
            }
        } else {
            None
        };
        Self {
            direktori_awal,
            pengaturan: pengaturan.clone(),
            jenis,
            penutupan_ssh: PenutupanSsh::default(),
            penutupan_tab_diminta: false,
            penutupan_tab_gagal: false,
            keadaan,
            sesi,
            sinyal_arsip,
            antrean_pesan: AntreanPesanTerminal::default(),
            pengendali_arsip,
            pembaca_metadata_arsip,
            pengendali_viewport_arsip,
            identitas_arsip_snapshot: identitas_arsip.clone(),
            identitas_arsip,
            arsip_sebelumnya: Vec::new(),
            riwayat_dipulihkan: Vec::new(),
            seleksi_arsip: SeleksiTerminal::baru(),
            gulir: ScrollHandle::new(),
            status,
            batas_status_salin: None,
            arah_gulir_seleksi: 0,
            kolom_gulir_seleksi: 0.0,
            mouse_tui_ditekan: None,
            ukuran_pty: (80, 24),
            ukuran_terakhir_diminta: None,
            pencarian: PencarianPanel::default(),
            tombol_kitty_ditekan: HashMap::new(),
            tombol_win32_ditekan: HashMap::new(),
            shell_turunan: Vec::new(),
        }
    }
    pub(super) fn sedang_melihat_arsip_disk(&self) -> bool {
        !self.keadaan.motor.layar_alternatif_aktif()
            && self.pengendali_viewport_arsip.is_some()
            && self.keadaan.statistik_arsip.jumlah_baris_tersedia().is_some_and(|jumlah| {
                jumlah > 0 && self.keadaan.viewport_arsip.offset() > self.keadaan.motor.jumlah_baris_riwayat()
            })
    }
    pub(super) fn sesuaikan_offset_motor(&mut self) -> bool {
        let target = self.keadaan.viewport_arsip.offset().min(self.keadaan.motor.jumlah_baris_riwayat());
        let sekarang = self.keadaan.motor.offset_riwayat();
        if target == sekarang {
            return false;
        }
        let target = isize::try_from(target).unwrap_or(isize::MAX);
        let sekarang = isize::try_from(sekarang).unwrap_or(isize::MAX);
        self.keadaan.motor.geser_riwayat(target - sekarang);
        true
    }
    pub(super) fn navigasi_perintah_diizinkan(&self) -> bool {
        self.mendukung_integrasi_shell()
            && self.sesi.is_some()
            && self.keadaan.integrasi_shell_aktif()
            && self.keadaan.siklus.siap()
            && self.shell_turunan.is_empty()
            && self.mode_grid_aktif()
            && !self.pencarian.terbuka
            && !self.keadaan.motor.layar_alternatif_aktif()
            && !self.keadaan.motor.sinkronisasi_output_aktif()
            && !self.keadaan.motor.kitty_aktif()
            && !self.keadaan.motor.pelaporan_mouse_aktif()
            && self.mouse_tui_ditekan.is_none()
            && self.arah_gulir_seleksi == 0
    }
    pub(super) fn jalankan_navigasi_perintah(&mut self, mundur: bool) -> bool {
        if !self.navigasi_perintah_diizinkan() {
            return false;
        }
        if !self.keadaan.navigasi_perintah_terpadu(mundur) {
            return false;
        }
        self.keadaan.seleksi.bersihkan();
        self.seleksi_arsip.bersihkan();
        self.arah_gulir_seleksi = 0;
        true
    }
    pub(super) fn geser_riwayat_terpadu(&mut self, jumlah: isize) {
        if jumlah == 0 {
            return;
        }
        batalkan_navigasi_viewport(&mut self.keadaan, false);
        self.seleksi_arsip.bersihkan();
        if self.keadaan.motor.layar_alternatif_aktif() {
            self.keadaan.viewport_arsip.kembali_ke_bawah();
            self.keadaan.motor.geser_riwayat(jumlah);
            return;
        }
        let jumlah_riwayat = self.keadaan.motor.jumlah_baris_riwayat();
        let jumlah_arsip = if self.pengendali_viewport_arsip.is_some() {
            self.keadaan.statistik_arsip.jumlah_baris_tersedia().unwrap_or(0)
        } else {
            0
        };
        if self.keadaan.viewport_arsip.offset() <= jumlah_riwayat
            && self.keadaan.viewport_arsip.offset() != self.keadaan.motor.offset_riwayat()
        {
            self.keadaan.viewport_arsip.kembali_ke_bawah();
            let offset = isize::try_from(self.keadaan.motor.offset_riwayat()).unwrap_or(isize::MAX);
            self.keadaan.viewport_arsip.geser(offset, jumlah_arsip, jumlah_riwayat);
        }
        self.keadaan.viewport_arsip.geser(jumlah, jumlah_arsip, jumlah_riwayat);
        self.sesuaikan_offset_motor();
        if self.sedang_melihat_arsip_disk() {
            self.keadaan.seleksi.bersihkan();
            self.arah_gulir_seleksi = 0;
        }
    }
    pub(super) fn kembali_ke_bawah_terpadu(&mut self) {
        self.seleksi_arsip.bersihkan();
        batalkan_navigasi_viewport(&mut self.keadaan, true);
    }
    pub(super) fn ada_output_arsip_tertunda(&mut self) -> bool {
        debug_assert!(self.pengendali_arsip.is_none() || self.identitas_arsip.is_some());
        self.pengendali_arsip.is_some()
    }
    pub(super) fn direktori_workspace(&self) -> Option<&Path> {
        self.profil_lokal()?;
        self.keadaan.direktori_terakhir().or(self.direktori_awal.as_deref())
    }
}
