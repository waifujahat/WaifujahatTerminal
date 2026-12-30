/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Window state
 * Purpose: Owns GPUI window state and managed terminal sessions
 */

mod dialog_penutupan;
mod divider_panel;
mod edit_nama_tab;
mod ikon;
mod input_win32;
mod interaksi;
mod interaksi_mouse;
mod keyboard_kitty;
#[cfg(windows)]
mod keyboard_win32;
mod manajemen_sesi;
mod menu_profil;
mod menu_split;
mod menu_pengaturan;
mod pemantauan;
mod pencarian_terminal;
mod pengukuran;
mod render;
mod render_grid;
mod render_panel;
mod ruang_sesi;
mod tab_sesi;
mod workspace;
use std::{cell::RefCell, sync::Arc, time::{Duration, Instant}};
use std::{future::{Future, poll_fn}, pin::{Pin, pin}, task::Poll};
use gpui::{
    Context, FocusHandle, KeyDownEvent, KeyUpEvent, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Subscription, Task,
    Window,
};

use waifujahat_terminal::terminal::{
    IdSesi, IdTab, KepemilikanTombol, ManajerTab, PemantauProsesShell, RekamanTombolWin32, StatusKepemilikanTombol,
    PenerimaSinyalRuntime, PengirimSinyalRuntime, TugasPenyelesaianArsip, kanal_sinyal_runtime,
};

use divider_panel::TarikanPanel;
use ruang_sesi::RuangSesi;
use input_win32::identitas_tombol_win32;
use keyboard_kitty::identitas_tombol_kitty;

#[cfg(windows)]
use keyboard_win32::{PengamatKeyboardWin32, kode_virtual_keyboard};
use edit_nama_tab::EditNamaTab;
use waifujahat_terminal::konfigurasi::{PengaturanTerminal, PenyimpanWorkspace};
use workspace::AutosaveWorkspace;

fn arah_shortcut_navigasi_perintah(
    nama: &str,
    kontrol: bool,
    shift: bool,
    alt: bool,
    platform: bool,
    ditahan: bool,
) -> Option<bool> {
    if !kontrol || !shift || alt || platform || ditahan {
        return None;
    }
    match nama {
        "up" => Some(true),
        "down" => Some(false),
        _ => None,
    }
}

fn ulangi_kitty_native<Id: Copy + Eq>(
    kepemilikan: &KepemilikanTombol<Id>,
    rekaman: Option<RekamanTombolWin32>,
    diulang: bool,
    kitty_aktif: bool,
) -> bool {
    let Some(rekaman) = rekaman else {
        return diulang;
    };
    let identitas = identitas_tombol_kitty("", Some(rekaman));
    if identitas.is_empty() || rekaman.kode_pindai == 0 {
        return diulang;
    }
    match kepemilikan.ambil(&identitas) {
        Some(StatusKepemilikanTombol::Dimiliki(_)) => true,
        Some(_) => diulang,
        None if diulang && kitty_aktif && kepemilikan.ambil(&identitas_tombol_win32(rekaman)).is_none() => {
            let pasangan = RekamanTombolWin32 { status_kontrol: rekaman.status_kontrol ^ 0x0100, ..rekaman };
            !matches!(
                kepemilikan.ambil(&identitas_tombol_kitty("", Some(pasangan))),
                Some(StatusKepemilikanTombol::Dimiliki(_))
            )
        }
        _ => diulang,
    }
}

fn pilih_identitas_kepemilikan<Id: Copy + Eq>(
    kepemilikan: &KepemilikanTombol<Id>,
    nama: &str,
    kode: Option<u16>,
    rekaman: Option<RekamanTombolWin32>,
    penekanan_baru: bool,
) -> Option<String> {
    if let Some(rekaman) = rekaman {
        let kitty = identitas_tombol_kitty(nama, Some(rekaman));
        let win32 = identitas_tombol_win32(rekaman);
        let native_kitty = kitty != nama;
        if native_kitty && kepemilikan.ambil(&kitty).is_some() {
            return Some(kitty);
        }
        if kepemilikan.ambil(&win32).is_some() || (native_kitty && penekanan_baru) {
            return Some(win32);
        }
        if native_kitty && kepemilikan.ada_awalan(&format!("kitty:win32:{}:", rekaman.kode_virtual)) {
            return None;
        }
    } else if let Some(kode) = kode {
        if kepemilikan.ada_awalan(&format!("kitty:win32:{kode}:")) {
            return None;
        }
        if !penekanan_baru
            && let Some(identitas) = kepemilikan.cari_awalan_unik(&format!("win32:{kode}:"))
        {
            return Some(identitas);
        }
    }
    Some(nama.to_owned())
}

pub(crate) struct PengaturanAplikasi(pub(crate) PengaturanTerminal);

impl gpui::Global for PengaturanAplikasi {}

pub(crate) struct WorkspaceAplikasi(pub(crate) RefCell<Option<PenyimpanWorkspace>>);

impl gpui::Global for WorkspaceAplikasi {}

const INTERVAL_AKTIF: Duration = Duration::from_millis(40);
const INTERVAL_IDLE: Duration = Duration::from_millis(250);
const BATAS_AKTIVITAS_SHELL: Duration = Duration::from_secs(2);

fn batas_pantau(terakhir: Instant, cepat: bool, deadline: Option<Instant>) -> Instant {
    if cepat { return terakhir + INTERVAL_AKTIF; }
    let fallback = terakhir + INTERVAL_IDLE;
    deadline.map_or(fallback, |batas| batas.min(fallback))
}

async fn tunggu_runtime(penerima: &mut PenerimaSinyalRuntime, mut timer: Pin<&mut impl Future<Output = ()>>) -> bool {
    let mut sinyal = pin!(penerima.tunggu());
    poll_fn(|konteks| {
        if timer.as_mut().poll(konteks).is_ready() {
            Poll::Ready(true)
        } else {
            sinyal.as_mut().poll(konteks).map(|()| false)
        }
    }).await
}

pub(crate) struct JendelaTerminal {
    fokus: FocusHandle,
    jendela_penutupan: gpui::AnyWindowHandle,
    manajer: ManajerTab<RuangSesi>,
    kepemilikan_tombol: KepemilikanTombol<IdSesi>,
    lebar_karakter: f32,
    _pengamat_ukuran: Subscription,
    _pengamat_aktivasi: Subscription,
    _tugas_pantau: Task<()>,
    sinyal_runtime: PengirimSinyalRuntime,
    tick_runtime: Instant,
    batas_runtime: Instant,
    menu_split: Option<gpui::Pixels>,
    menu_profil: Option<menu_profil::MenuProfil>,
    menu_pengaturan: bool,
    menu_bahasa: bool,
    wallpaper_memuat: bool,
    wallpaper_pesan: Option<waifujahat_terminal::lokalisasi::Kunci>,
    editor_warna_tema: menu_pengaturan::EditorWarnaTema,
    tarikan_panel: Option<TarikanPanel>,
    #[cfg(windows)]
    pengamat_keyboard_win32: Option<PengamatKeyboardWin32>,
    pemantau_shell: Option<PemantauProsesShell>,
    batas_aktif_shell: Instant,
    tugas_penyelesaian_arsip: Vec<TugasPenyelesaianArsip>,
    penutupan_tab: Option<(IdTab, Instant)>,
    edit_nama_tab: Option<EditNamaTab>,
    dialog_penutupan: bool,
    pesan_penutupan: Option<waifujahat_terminal::lokalisasi::PesanDialog>,
    penutupan_simpan_berjalan: bool,
    awal_penutupan_simpan: Option<Instant>,
    kesalahan_penyelesaian_arsip: Option<String>,
    pengaturan: PengaturanTerminal,
    penyimpan_workspace: Option<Arc<AutosaveWorkspace>>,
    _tugas_workspace: Option<Task<()>>,
}

impl JendelaTerminal {
    fn hitung_batas_runtime(&mut self) -> Instant {
        let mut cepat = self.penutupan_simpan_berjalan || self.penutupan_tab.is_some()
            || !self.tugas_penyelesaian_arsip.is_empty();
        let mut deadline: Option<Instant> = None;
        let mut shell_aktif = false;
        for (_, ruang) in self.manajer.iter_sesi_mut() {
            cepat |= ruang.keadaan.motor.sinkronisasi_output_aktif() || ruang.keadaan.siklus.berjalan()
                || (ruang.keadaan.seleksi.sedang_memilih() && ruang.arah_gulir_seleksi != 0);
            shell_aktif |= ruang.sesi.is_some() && ruang.profil_lokal().is_some()
                && (Instant::now() < self.batas_aktif_shell || ruang.keadaan.siklus.berjalan()
                    || !ruang.shell_turunan.is_empty());
            let batas_ssh = ruang.sesi.as_ref().and(ruang.penutupan_ssh.batas);
            deadline = deadline.into_iter().chain(ruang.batas_status_salin).chain(batas_ssh).min();
        }
        if let Some(pemantau) = &self.pemantau_shell { pemantau.atur_aktif(shell_aktif); }
        batas_pantau(self.tick_runtime, cepat, deadline)
    }
    fn bangunkan_jadwal_runtime(&mut self) {
        if self.hitung_batas_runtime() < self.batas_runtime { self.sinyal_runtime.beri_sinyal(); }
    }
    pub(crate) fn baru(jendela: &mut Window, konteks: &mut Context<Self>) -> Self {
        let fokus = konteks.focus_handle().tab_stop(true);
        jendela.focus(&fokus, konteks);
        let pengaturan = konteks.try_global::<PengaturanAplikasi>().map(|global| global.0.clone());
        let mut penyimpan = konteks.try_global::<WorkspaceAplikasi>().and_then(|global| global.0.borrow_mut().take());
        let mut hasil_reset = AutosaveWorkspace::selesaikan_reset_tertunda();
        if matches!(&hasil_reset, Ok(true)) {
            match waifujahat_terminal::konfigurasi::PenyimpananRuangKerja::bawaan().and_then(PenyimpanWorkspace::baru) {
                Ok(penyimpan_baru) => penyimpan = Some(penyimpan_baru),
                Err(kesalahan) => {
                    penyimpan = None;
                    hasil_reset = Err(kesalahan);
                }
            }
        }
        if let Err(kesalahan) = &hasil_reset {
            eprintln!("Gagal menyelesaikan reset sesi: {kesalahan:#}");
        }
        let workspace_sebelumnya = if matches!(&hasil_reset, Ok(false)) {
            penyimpan.as_ref().and_then(PenyimpanWorkspace::terakhir)
        } else {
            None
        };
        let (mut manajer, aman_disimpan) = Self::siapkan_manajer(pengaturan.as_ref(), workspace_sebelumnya);
        let penyimpan_workspace = if aman_disimpan && hasil_reset.is_ok() {
            penyimpan.map(AutosaveWorkspace::baru).map(Arc::new)
        } else {
            None
        };
        #[cfg(windows)]
        let pengamat_keyboard_win32 = match PengamatKeyboardWin32::pasang(jendela) {
            Ok(pengamat) => Some(pengamat),
            Err(kesalahan) => {
                if let Some(ruang) = manajer.aktif_mut()
                    && ruang.status.is_empty()
                {
                    ruang.status = format!("Pengamat keyboard Win32 tidak tersedia: {kesalahan}");
                }
                None
            }
        };
        let pengamat_ukuran = konteks.observe_window_bounds(jendela, |terminal, jendela, konteks| {
            terminal.sesuaikan_ukuran(jendela, konteks);
        });
        let pengamat_aktivasi = konteks.observe_window_activation(jendela, |terminal, jendela, konteks| {
            if !jendela.is_window_active() {
                terminal.batalkan_semua_tombol();
                konteks.notify();
            }
        });
        let (sinyal_runtime, mut penerima) = kanal_sinyal_runtime();
        for (_, ruang) in manajer.iter_sesi_mut() {
            ruang.pasang_sinyal_runtime(sinyal_runtime.clone());
        }
        let tick_runtime = Instant::now();
        let batas_runtime = tick_runtime + INTERVAL_AKTIF;
        let tugas_pantau = konteks.spawn(async move |terminal, konteks| {
            let mut batas = batas_runtime;
            loop {
                let durasi = batas.saturating_duration_since(Instant::now());
                let mut timer = pin!(konteks.background_executor().timer(durasi));
                let waktu_habis = tunggu_runtime(&mut penerima, timer.as_mut()).await;
                match terminal.update(konteks, |terminal, konteks| {
                    let berkala = waktu_habis && terminal.tick_runtime.elapsed() >= INTERVAL_AKTIF;
                    if !terminal.periksa_keluaran(konteks, berkala) { return None; }
                    if berkala { terminal.tick_runtime = Instant::now(); }
                    terminal.batas_runtime = terminal.hitung_batas_runtime();
                    Some(terminal.batas_runtime)
                }) {
                    Ok(Some(berikutnya)) => batas = berikutnya,
                    Ok(None) | Err(_) => return,
                }
                if !waktu_habis { konteks.background_executor().timer(Duration::from_millis(1)).await; }
            }
        });
        let tugas_workspace = penyimpan_workspace.as_ref().map(|penyimpan| {
            let penyimpan = Arc::clone(penyimpan);
            konteks.spawn(async move |terminal, konteks| {
                loop {
                    konteks.background_executor().timer(Duration::from_secs(2)).await;
                    let snapshot =
                        match terminal.update(konteks, |terminal, _| Self::snapshot_workspace(&terminal.manajer)) {
                            Ok(snapshot) => snapshot,
                            Err(_) => break,
                        };
                    let penyimpan = Arc::clone(&penyimpan);
                    konteks
                        .background_executor()
                        .spawn(async move {
                            penyimpan.simpan(snapshot, false);
                        })
                        .await;
                }
            })
        });
        let terminal_saat_tutup = konteks.weak_entity();
        jendela.on_window_should_close(konteks, move |_, aplikasi| {
            terminal_saat_tutup
                .update(aplikasi, |terminal, konteks| {
                    terminal.batalkan_semua_tombol();
                    terminal.menu_pengaturan = false;
                    terminal.dialog_penutupan = true;
                    if !terminal.penutupan_simpan_berjalan {
                        terminal.pesan_penutupan = None;
                    }
                    konteks.notify();
                    false
                })
                .unwrap_or(true)
        });
        let pemantau_shell = match PemantauProsesShell::baru(sinyal_runtime.clone()) {
            Ok(pemantau) => Some(pemantau),
            Err(kesalahan) => {
                if std::env::var_os("WAIFUJAHAT_DEBUG_SHELL").is_some() {
                    eprintln!("Gagal membuka pemantau shell : {Error}", Error = kesalahan);
                }
                None
            }
        };
        let mut terminal = Self {
            fokus,
            jendela_penutupan: jendela.window_handle(),
            manajer,
            kepemilikan_tombol: KepemilikanTombol::baru(),
            lebar_karakter: 1.0,
            _pengamat_ukuran: pengamat_ukuran,
            _pengamat_aktivasi: pengamat_aktivasi,
            _tugas_pantau: tugas_pantau,
            sinyal_runtime,
            tick_runtime,
            batas_runtime,
            menu_split: None,
            menu_profil: None,
            menu_pengaturan: false,
            menu_bahasa: false,
            wallpaper_memuat: false,
            wallpaper_pesan: None,
            editor_warna_tema: menu_pengaturan::EditorWarnaTema::default(),
            tarikan_panel: None,
            #[cfg(windows)]
            pengamat_keyboard_win32,
            pemantau_shell,
            batas_aktif_shell: tick_runtime,
            tugas_penyelesaian_arsip: Vec::new(),
            penutupan_tab: None,
            edit_nama_tab: None,
            dialog_penutupan: false,
            pesan_penutupan: None,
            penutupan_simpan_berjalan: false,
            awal_penutupan_simpan: None,
            kesalahan_penyelesaian_arsip: None,
            pengaturan: pengaturan.unwrap_or_default(),
            penyimpan_workspace,
            _tugas_workspace: tugas_workspace,
        };
        terminal.sesuaikan_ukuran(jendela, konteks);
        terminal
    }
    fn ruang(&self) -> &RuangSesi {
        self.manajer.aktif().expect("Sesi aktif tidak tersedia")
    }
    fn ruang_mut(&mut self) -> &mut RuangSesi {
        self.manajer.aktif_mut().expect("Sesi aktif tidak tersedia")
    }
    fn kode_virtual_win32(nama: &str) -> Option<u16> {
        #[cfg(windows)]
        {
            kode_virtual_keyboard(nama)
        }
        #[cfg(not(windows))]
        {
            let _ = nama;
            None
        }
    }
    fn ambil_rekaman_win32(
        &self,
        kode: Option<u16>,
        ditekan: bool,
        diulang: Option<bool>,
    ) -> Option<RekamanTombolWin32> {
        #[cfg(windows)]
        {
            self.pengamat_keyboard_win32.as_ref()?.ambil(kode?, ditekan, diulang)
        }
        #[cfg(not(windows))]
        {
            let _ = (kode, ditekan, diulang);
            None
        }
    }
    fn batalkan_semua_tombol(&mut self) {
        for (_, ruang) in self.manajer.iter_sesi_mut() {
            ruang.lepas_semua_tombol_kitty();
            ruang.lepas_semua_tombol_win32();
        }
        self.kepemilikan_tombol.batalkan_semua();
    }
    pub(super) fn proses_tombol_lepas(
        &mut self,
        kejadian: &KeyUpEvent,
        _jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) {
        if self.dialog_penutupan {
            konteks.stop_propagation();
            return;
        }
        let nama = kejadian.keystroke.key.to_ascii_lowercase();
        let kode = Self::kode_virtual_win32(&kejadian.keystroke.key);
        let rekaman_win32 = self.ambil_rekaman_win32(kode, false, None);
        let Some(identitas) = pilih_identitas_kepemilikan(
            &self.kepemilikan_tombol, &nama, kode, rekaman_win32, false,
        ) else {
            konteks.stop_propagation();
            return;
        };
        let Some(status) = self.kepemilikan_tombol.lepas(&identitas) else {
            return;
        };
        if let StatusKepemilikanTombol::Dimiliki(id) = status
            && let Some(ruang) = self.manajer.ambil_mut(id)
            && !ruang.lepas_tombol_win32(&identitas, rekaman_win32)
        {
            ruang.lepas_tombol_kitty(&identitas, &kejadian.keystroke);
        }
        konteks.stop_propagation();
        konteks.notify();
    }
    pub(super) fn sesuaikan_ukuran(&mut self, jendela: &mut Window, konteks: &mut Context<Self>) {
        self.tarikan_panel = None;
        self.lebar_karakter = self.ruang().lebar_karakter_grid(jendela);
        konteks.notify();
    }
    pub(super) fn mouse_ditekan_panel(
        &mut self,
        id: IdSesi,
        kejadian: &MouseDownEvent,
        jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) {
        if self.tarikan_panel.is_some() {
            return;
        }
        if self.manajer.id_panel_aktif() != Some(id) {
            if self.ruang().mouse_tui_ditekan.is_some() {
                return;
            }
            self.ruang_mut().keadaan.seleksi.selesai();
            self.ruang_mut().arah_gulir_seleksi = 0;
            if !self.manajer.pilih_panel(id) {
                return;
            }
            konteks.notify();
        }
        self.mouse_ditekan(kejadian, jendela, konteks);
    }
    pub(super) fn proses_tombol(&mut self, kejadian: &KeyDownEvent, jendela: &mut Window, konteks: &mut Context<Self>) {
        if (self.dialog_penutupan || self.menu_pengaturan || self.menu_bahasa || self.menu_split.is_some()
            || self.menu_profil.is_some() || self.edit_nama_tab.is_some() || self.tarikan_panel.is_some())
            && let Some(bridge) = self.ruang().sesi.as_ref().and_then(waifujahat_terminal::terminal::SesiTerminal::inline) { bridge.clear(); }
        if self.dialog_penutupan {
            if kejadian.keystroke.key.eq_ignore_ascii_case("escape") {
                self.batalkan_dialog_penutupan(konteks);
            }
            konteks.stop_propagation();
            return;
        }
        let nama = kejadian.keystroke.key.to_ascii_lowercase();
        if nama == "enter" && self.ruang().sesi.is_some() && self.ruang().profil_lokal().is_some() {
            self.batas_aktif_shell = Instant::now() + BATAS_AKTIVITAS_SHELL;
            if let Some(pemantau) = &self.pemantau_shell { pemantau.atur_aktif(true); }
        }
        let kode = Self::kode_virtual_win32(&kejadian.keystroke.key);
        let rekaman_win32 = self.ambil_rekaman_win32(kode, true, Some(kejadian.is_held));
        let diulang = ulangi_kitty_native(
            &self.kepemilikan_tombol,
            rekaman_win32,
            kejadian.is_held,
            self.ruang().keadaan.motor.kitty_aktif(),
        );
        let Some(identitas) = pilih_identitas_kepemilikan(
            &self.kepemilikan_tombol, &nama, kode, rekaman_win32, !diulang,
        ) else {
            konteks.stop_propagation();
            return;
        };
        if diulang {
            if let Some(status) = self.kepemilikan_tombol.ambil(&identitas) {
                if status == StatusKepemilikanTombol::EditorNamaTab {
                    self.tangani_tombol_edit_nama_tab(kejadian, konteks);
                } else if let StatusKepemilikanTombol::Dimiliki(id) = status
                    && let Some(ruang) = self.manajer.ambil_mut(id)
                    && !ruang.ulangi_tombol_win32(&identitas, rekaman_win32)
                {
                    ruang.ulangi_tombol_kitty(&identitas, &kejadian.keystroke);
                }
                konteks.stop_propagation();
                konteks.notify();
                return;
            }
        } else if let Some(StatusKepemilikanTombol::Dimiliki(id)) = self.kepemilikan_tombol.lepas(&identitas)
            && let Some(ruang) = self.manajer.ambil_mut(id)
            && !ruang.lepas_tombol_win32(&identitas, None)
        {
            ruang.tombol_kitty_ditekan.remove(&identitas);
        }
        if self.tarikan_panel.is_some() {
            if kejadian.keystroke.key.eq_ignore_ascii_case("escape") {
                self.akhiri_tarikan_panel(konteks);
            }
            konteks.stop_propagation();
            return;
        }
        if self.menu_pengaturan {
            self.tangani_tombol_pengaturan(kejadian, jendela, konteks);
            konteks.stop_propagation();
            return;
        }
        if self.menu_split.is_some() || self.menu_profil.is_some() {
            if kejadian.keystroke.key.eq_ignore_ascii_case("escape") {
                self.menu_split = None;
                self.menu_profil = None;
                self.menu_pengaturan = false;
                konteks.notify();
            }
            konteks.stop_propagation();
            return;
        }
        if self.tangani_tombol_edit_nama_tab(kejadian, konteks) {
            self.kepemilikan_tombol.tandai_editor_nama_tab(&identitas);
            konteks.stop_propagation();
            return;
        }
        if self.tangani_tombol_sesi(kejadian, jendela, konteks) {
            konteks.stop_propagation();
            return;
        }
        if self.ruang().penutupan_tab_diminta {
            konteks.stop_propagation();
            return;
        }
        if self.tangani_tombol_pencarian(kejadian, konteks) {
            konteks.stop_propagation();
            return;
        }
        let pengubah = &kejadian.keystroke.modifiers;
        let inline_eligible = jendela.is_window_active() && self.fokus.is_focused(jendela) && self.ruang().inline_diizinkan();
        if let Some(bridge) = self.ruang().sesi.as_ref().and_then(waifujahat_terminal::terminal::SesiTerminal::inline) {
            let plain = !pengubah.control && !pengubah.alt && !pengubah.platform && !pengubah.shift;
            if !inline_eligible { bridge.clear(); }
            else if plain && !kejadian.is_held && ((matches!(nama.as_str(), "escape" | "esc") && bridge.dismiss())
                || (matches!(nama.as_str(), "up" | "arrowup") && bridge.move_selection(false))
                || (matches!(nama.as_str(), "down" | "arrowdown") && bridge.move_selection(true))) {
                self.kepemilikan_tombol.tandai_dibatalkan(&identitas);
                konteks.stop_propagation(); konteks.notify(); return;
            } else if plain && nama == "tab" && !kejadian.is_held { bridge.authorize(); }
            else if !pengubah.control && !pengubah.alt && !pengubah.platform
                && kejadian.keystroke.key_char.as_ref().is_some_and(|t| t.len() == 1 && t.as_bytes()[0].is_ascii_graphic() || t == " ") {
                bridge.arm();
            } else { bridge.clear(); }
        }
        if let Some(mundur) = arah_shortcut_navigasi_perintah(
            &nama,
            pengubah.control,
            pengubah.shift,
            pengubah.alt,
            pengubah.platform,
            kejadian.is_held,
        ) && self.ruang().navigasi_perintah_diizinkan()
        {
            self.ruang_mut().jalankan_navigasi_perintah(mundur);
            self.kepemilikan_tombol.tandai_dibatalkan(&identitas);
            konteks.stop_propagation();
            konteks.notify();
            return;
        }
        let identitas_kitty = identitas_tombol_kitty(&nama, rekaman_win32);
        self.ruang_mut().proses_tombol(kejadian, rekaman_win32, &identitas_kitty, diulang, jendela, konteks);
        if let Some(id) = self.manajer.id_panel_aktif() {
            if let Some(rekaman) = rekaman_win32
                && self.ruang().tombol_win32_ditekan.contains_key(&identitas_tombol_win32(rekaman))
            {
                self.kepemilikan_tombol.catat(&identitas_tombol_win32(rekaman), id);
            } else if self.ruang().tombol_kitty_ditekan.contains_key(&identitas_kitty) {
                self.kepemilikan_tombol.catat(&identitas_kitty, id);
            }
        }
    }
    pub(super) fn mouse_ditekan(
        &mut self,
        kejadian: &MouseDownEvent,
        jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) {
        if self.dialog_penutupan {
            return;
        }
        if self.tarikan_panel.is_some() {
            return;
        }
        jendela.focus(&self.fokus, konteks);
        self.ruang_mut().mouse_ditekan(kejadian, jendela, konteks);
    }
    pub(super) fn mouse_digerakkan(
        &mut self,
        kejadian: &MouseMoveEvent,
        jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) {
        if self.dialog_penutupan {
            return;
        }
        if self.tarikan_panel.is_some() {
            return;
        }
        if !self.menu_pengaturan { self.ruang_mut().mouse_digerakkan(kejadian, jendela, konteks); }
    }
    pub(super) fn tangani_lepas_mouse_tui(
        &mut self,
        kejadian: &MouseUpEvent,
        jendela: &mut Window,
        konteks: &mut Context<Self>,
    ) {
        if self.dialog_penutupan {
            return;
        }
        if self.tarikan_panel.is_some() {
            return;
        }
        self.ruang_mut().tangani_lepas_mouse_tui(kejadian, jendela, konteks);
    }
}

#[cfg(test)]
mod pengujian_shortcut_navigasi_perintah {
    use super::*;
    #[test]
    fn ctrl_shift_up_memilih_previous() {
        assert_eq!(arah_shortcut_navigasi_perintah("up", true, true, false, false, false,), Some(true));
    }
    #[test]
    fn ctrl_shift_down_memilih_next() {
        assert_eq!(arah_shortcut_navigasi_perintah("down", true, true, false, false, false,), Some(false));
    }
    #[test]
    fn tombol_panah_biasa_bukan_shortcut_navigasi() {
        for nama in ["up", "down"] {
            assert_eq!(arah_shortcut_navigasi_perintah(nama, false, false, false, false, false,), None);
        }
    }
    #[test]
    fn ctrl_tanpa_shift_tidak_diambil_alih() {
        assert_eq!(arah_shortcut_navigasi_perintah("up", true, false, false, false, false,), None);
    }
    #[test]
    fn shift_tanpa_ctrl_tidak_diambil_alih() {
        assert_eq!(arah_shortcut_navigasi_perintah("down", false, true, false, false, false,), None);
    }
    #[test]
    fn kombinasi_alt_tidak_diambil_alih() {
        assert_eq!(arah_shortcut_navigasi_perintah("up", true, true, true, false, false,), None);
    }
    #[test]
    fn kombinasi_platform_tidak_diambil_alih() {
        assert_eq!(arah_shortcut_navigasi_perintah("down", true, true, false, true, false,), None);
    }
    #[test]
    fn tombol_lain_tidak_dianggap_navigasi() {
        for nama in ["left", "right", "enter", "escape", "f8", "f"] {
            assert_eq!(arah_shortcut_navigasi_perintah(nama, true, true, false, false, false,), None);
        }
    }
    #[test]
    fn repeat_tidak_memulai_navigasi_baru() {
        for nama in ["up", "down"] {
            assert_eq!(arah_shortcut_navigasi_perintah(nama, true, true, false, false, true,), None);
        }
    }
    #[test]
    fn kepemilikan_shortcut_tidak_memiliki_tujuan_pty() {
        let mut kepemilikan = KepemilikanTombol::<u64>::baru();
        kepemilikan.tandai_dibatalkan("up");
        assert_eq!(kepemilikan.ambil("up"), Some(StatusKepemilikanTombol::Dibatalkan));
    }
    #[test]
    fn pelepasan_shortcut_menghapus_kepemilikan() {
        let mut kepemilikan = KepemilikanTombol::<u64>::baru();
        kepemilikan.tandai_dibatalkan("down");
        assert_eq!(kepemilikan.lepas("down"), Some(StatusKepemilikanTombol::Dibatalkan));
        assert_eq!(kepemilikan.ambil("down"), None);
    }
    #[test]
    fn shortcut_berbeda_memiliki_kepemilikan_terpisah() {
        let mut kepemilikan = KepemilikanTombol::<u64>::baru();
        kepemilikan.tandai_dibatalkan("up");
        kepemilikan.tandai_dibatalkan("down");
        kepemilikan.lepas("up");
        assert_eq!(kepemilikan.ambil("up"), None);
        assert_eq!(kepemilikan.ambil("down"), Some(StatusKepemilikanTombol::Dibatalkan));
    }
    #[test]
    fn perpindahan_sesi_tidak_mengubah_shortcut_menjadi_input_pty() {
        let mut kepemilikan = KepemilikanTombol::<u64>::baru();
        kepemilikan.tandai_dibatalkan("up");
        kepemilikan.catat("a", 1);
        kepemilikan.batalkan_pemilik(1);
        assert_eq!(kepemilikan.ambil("up"), Some(StatusKepemilikanTombol::Dibatalkan));
        assert_eq!(kepemilikan.ambil("a"), Some(StatusKepemilikanTombol::Dibatalkan));
    }
    #[test]
    fn penekanan_baru_dapat_memiliki_tujuan_pty() {
        let mut kepemilikan = KepemilikanTombol::<u64>::baru();
        kepemilikan.tandai_dibatalkan("up");
        kepemilikan.lepas("up");
        kepemilikan.catat("up", 2);
        assert_eq!(kepemilikan.ambil("up"), Some(StatusKepemilikanTombol::Dimiliki(2)));
    }
}

#[cfg(test)]
mod pengujian_kepemilikan_kitty_native {
    use super::*;
    use std::num::NonZeroU16;
    fn rekaman(diperluas: bool) -> RekamanTombolWin32 {
        RekamanTombolWin32 {
            kode_virtual: 0x26, kode_pindai: 0x48, unicode: 0, ditekan: true,
            status_kontrol: if diperluas { 0x100 } else { 0 }, jumlah_pengulangan: NonZeroU16::MIN,
        }
    }
    #[test]
    fn panah_dan_keypad_memiliki_identitas_berbeda() {
        assert_eq!(identitas_tombol_kitty("up", Some(rekaman(true))), "kitty:win32:38:72:256");
        assert_eq!(identitas_tombol_kitty("up", Some(rekaman(false))), "kitty:win32:38:72:0");
    }
    #[test]
    fn dua_tombol_fisik_memiliki_sesi_terpisah() {
        let mut p = KepemilikanTombol::baru();
        p.catat("kitty:win32:38:72:256", 1);
        p.catat("kitty:win32:38:72:0", 2);
        for (diperluas, id) in [(true, 1), (false, 2)] {
            let rute = pilih_identitas_kepemilikan(&p, "up", Some(0x26), Some(rekaman(diperluas)), false).unwrap();
            assert_eq!(p.ambil(&rute), Some(StatusKepemilikanTombol::Dimiliki(id)));
            assert_eq!(p.lepas(&rute), Some(StatusKepemilikanTombol::Dimiliki(id)));
        }
    }
    #[test]
    fn tanpa_metadata_tidak_menebak_pemilik_kitty() {
        let mut p = KepemilikanTombol::baru();
        p.catat("kitty:win32:38:72:256", 1);
        p.catat("up", 2);
        assert_eq!(pilih_identitas_kepemilikan(&p, "up", Some(0x26), None, false), None);
        p.catat("kitty:win32:38:72:0", 3);
        assert_eq!(pilih_identitas_kepemilikan(&p, "up", Some(0x26), None, false), None);
    }
    #[test]
    fn repeat_fisik_lain_tidak_mengambil_pemilik_kitty() {
        let mut p = KepemilikanTombol::baru();
        p.catat("kitty:win32:38:72:256", 1);
        p.catat("up", 2);
        assert_eq!(pilih_identitas_kepemilikan(&p, "up", Some(0x26), Some(rekaman(false)), false), None);
        assert_eq!(pilih_identitas_kepemilikan(&p, "up", Some(0x26), Some(rekaman(false)), true).as_deref(),
            Some("win32:38:72:0"));
    }
    #[test]
    fn win32_dan_fallback_tetap_terpisah() {
        let mut p = KepemilikanTombol::baru();
        p.catat("win32:38:72:256", 1);
        assert_eq!(pilih_identitas_kepemilikan(&p, "up", Some(0x26), None, false).as_deref(),
            Some("win32:38:72:256"));
        assert_eq!(pilih_identitas_kepemilikan(&p, "a", None, None, true).as_deref(), Some("a"));
    }
    #[test]
    fn shortcut_fisik_dibatalkan_tanpa_mengambil_pemilik_lain() {
        let mut p = KepemilikanTombol::baru();
        p.catat("kitty:win32:38:72:256", 1);
        p.tandai_dibatalkan("win32:38:72:0");
        let rute = pilih_identitas_kepemilikan(&p, "up", Some(0x26), Some(rekaman(false)), false).unwrap();
        assert_eq!(p.lepas(&rute), Some(StatusKepemilikanTombol::Dibatalkan));
        assert_eq!(p.ambil("kitty:win32:38:72:256"), Some(StatusKepemilikanTombol::Dimiliki(1)));
    }
    #[test]
    fn penekanan_keypad_baru_saat_virtual_key_sudah_ditahan() {
        let mut p = KepemilikanTombol::baru();
        p.catat("kitty:win32:38:72:256", 1);
        assert!(!ulangi_kitty_native(&p, Some(rekaman(false)), true, true));
        assert!(ulangi_kitty_native(&p, Some(rekaman(false)), true, false));
        p.catat("kitty:win32:38:72:0", 2);
        assert!(ulangi_kitty_native(&p, Some(rekaman(false)), true, true));
    }
    #[test]
    fn repeat_native_dan_status_batal_tetap_terpisah() {
        let mut p = KepemilikanTombol::baru();
        assert!(ulangi_kitty_native(&p, Some(rekaman(false)), true, true));
        p.catat("kitty:win32:38:72:256", 1);
        assert!(ulangi_kitty_native(&p, Some(rekaman(true)), false, true));
        p.tandai_dibatalkan("kitty:win32:38:72:256");
        assert!(!ulangi_kitty_native(&p, Some(rekaman(true)), false, true));
        assert!(ulangi_kitty_native(&p, Some(rekaman(false)), true, true));
        assert!(ulangi_kitty_native(&p, None, true, true));
    }
    #[test]
    fn kode_keypad_dan_sandi_kitty_flags_tiga() {
        use waifujahat_terminal::terminal::{JenisAksiTombol, PengubahTombol, sandi_kitty_unicode};
        assert_eq!(rekaman(true).kode_keypad_navigasi_kitty(), None);
        for (vk, expected) in [(0x25, 57417), (0x27, 57418), (0x26, 57419), (0x28, 57420),
            (0x21, 57421), (0x22, 57422), (0x24, 57423), (0x23, 57424), (0x2D, 57425), (0x2E, 57426)]
        {
            let tombol = RekamanTombolWin32 { kode_virtual: vk, ..rekaman(false) };
            assert_eq!(tombol.kode_keypad_navigasi_kitty(), char::from_u32(expected));
        }
        let keypad = rekaman(false).kode_keypad_navigasi_kitty().unwrap();
        for (aksi, expected) in [
            (JenisAksiTombol::Tekan, "\x1b[57419u"),
            (JenisAksiTombol::Ulang, "\x1b[57419;1:2u"),
            (JenisAksiTombol::Lepas, "\x1b[57419;1:3u"),
        ] {
            assert_eq!(sandi_kitty_unicode(keypad, PengubahTombol::default(), aksi, true).as_deref(), Some(expected.as_bytes()));
        }
    }
}

#[cfg(test)]
mod pengujian_runtime_consumer {
    use super::*;
    use std::{future::{pending, ready}, task::{Context as KonteksFuture, Waker}};

    #[test]
    fn jadwal_aktif_mempertahankan_interval() {
        let awal = Instant::now();
        assert_eq!(batas_pantau(awal, true, Some(awal)), awal + INTERVAL_AKTIF);
    }
    #[test]
    fn jadwal_idle_memperpanjang_fallback() {
        let awal = Instant::now();
        assert_eq!(batas_pantau(awal, false, None), awal + INTERVAL_IDLE);
        assert_eq!(batas_pantau(awal, false, Some(awal + Duration::from_secs(1))), awal + INTERVAL_IDLE);
    }
    #[test]
    fn jadwal_idle_memilih_deadline_terdekat() {
        let awal = Instant::now();
        let deadline = awal + Duration::from_millis(80);
        assert_eq!(batas_pantau(awal, false, Some(deadline)), deadline);
        assert_eq!(batas_pantau(awal, false, Some(awal)), awal);
    }
    #[test]
    fn perubahan_aktif_memajukan_batas_tanpa_mereset_tick() {
        let awal = Instant::now();
        let idle = batas_pantau(awal, false, None);
        let aktif = batas_pantau(awal, true, None);
        assert!(aktif < idle);
        assert_eq!(batas_pantau(awal, true, None), aktif);
    }
    #[test]
    fn sinyal_mendahului_timer() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let mut timer = pin!(pending::<()>());
        let mut konteks = KonteksFuture::from_waker(Waker::noop());
        let mut tunggu = pin!(tunggu_runtime(&mut penerima, timer.as_mut()));
        assert_eq!(tunggu.as_mut().poll(&mut konteks), Poll::Pending);
        pengirim.beri_sinyal();
        assert_eq!(tunggu.as_mut().poll(&mut konteks), Poll::Ready(false));
    }
    #[test]
    fn timer_prioritas_tanpa_membuang_sinyal() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        pengirim.beri_sinyal();
        let mut konteks = KonteksFuture::from_waker(Waker::noop());
        {
            let mut timer = pin!(ready(()));
            let mut tunggu = pin!(tunggu_runtime(&mut penerima, timer.as_mut()));
            assert_eq!(tunggu.as_mut().poll(&mut konteks), Poll::Ready(true));
        }
        let mut timer = pin!(pending::<()>());
        let mut tunggu = pin!(tunggu_runtime(&mut penerima, timer.as_mut()));
        assert_eq!(tunggu.as_mut().poll(&mut konteks), Poll::Ready(false));
    }
    #[test]
    fn pembatalan_tunggu_mempertahankan_notifikasi() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let mut timer = pin!(pending::<()>());
        let mut konteks = KonteksFuture::from_waker(Waker::noop());
        {
            let mut tunggu = pin!(tunggu_runtime(&mut penerima, timer.as_mut()));
            assert_eq!(tunggu.as_mut().poll(&mut konteks), Poll::Pending);
            pengirim.beri_sinyal();
        }
        let mut tunggu = pin!(tunggu_runtime(&mut penerima, timer.as_mut()));
        assert_eq!(tunggu.as_mut().poll(&mut konteks), Poll::Ready(false));
    }
}
