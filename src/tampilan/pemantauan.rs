/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Session monitoring
 * Purpose: Polls isolated PTY sessions and processes terminal output
 */

use std::time::{Duration, Instant};
use gpui::{AppContext, Context};
use waifujahat_terminal::konfigurasi::{PerkembanganMetadataArsip, PerkembanganViewportArsip};
use waifujahat_terminal::lokalisasi::{JenisStatusKritis, PesanDialog};
use waifujahat_terminal::terminal::HasilOutputArsip;
use waifujahat_terminal::terminal::{
    PenandaShell, PesanTerminal, ProsesTerminal, SesiTerminal, StatusProsesTerminal, cari_shell_turunan,
};

use super::{JendelaTerminal, ruang_sesi::RuangSesi};

const BATAS_PENUTUPAN_SSH: Duration = Duration::from_secs(5);

impl RuangSesi {
    fn periksa_halaman_arsip(&mut self) -> bool {
        if self.keadaan.motor.layar_alternatif_aktif() {
            return false;
        }
        let Some(identitas) = self.identitas_arsip_snapshot.as_deref() else {
            return false;
        };
        let Some(jumlah_arsip) = self.keadaan.statistik_arsip.jumlah_baris_tersedia() else {
            return false;
        };
        let Some(rentang) = self.keadaan.rentang_viewport_arsip() else {
            return false;
        };
        let generasi = self.keadaan.statistik_arsip.generasi();
        let Some(pengendali) = self.pengendali_viewport_arsip.as_mut() else {
            return false;
        };
        if let Err(kesalahan) = pengendali.atur_tujuan(identitas, generasi, jumlah_arsip, rentang.arsip) {
            let pesan = format!("Viewport arsip tidak valid: {kesalahan:#}");
            if self.status != pesan {
                self.status = pesan;
                return true;
            }
            return false;
        }
        let perkembangan = pengendali.perbarui();
        match perkembangan {
            Ok(PerkembanganViewportArsip::Diterima(_)) => true,
            Ok(PerkembanganViewportArsip::Gagal { pesan, .. }) => {
                if self.status.is_empty() {
                    self.status = format!("Pembacaan halaman arsip gagal: {pesan}");
                    true
                } else {
                    eprintln!("Pembacaan halaman arsip gagal: {pesan}");
                    false
                }
            }
            Ok(_) => false,
            Err(kesalahan) => {
                let pesan = format!("Pembacaan arsip tidak tersedia: {kesalahan:#}");
                if self.status != pesan {
                    self.status = pesan;
                    true
                } else {
                    false
                }
            }
        }
    }
    fn periksa_metadata_arsip(&mut self) -> bool {
        let Some(identitas) = self.identitas_arsip_snapshot.as_deref() else {
            return false;
        };
        let Some(pembaca) = self.pembaca_metadata_arsip.as_mut() else {
            return false;
        };
        let generasi = self.keadaan.statistik_arsip.generasi();
        let tersedia = self.keadaan.statistik_arsip.jumlah_baris_tersedia().is_some();
        let perkembangan = pembaca.langkah(identitas, generasi, tersedia);
        match perkembangan {
            Ok(PerkembanganMetadataArsip::Diterima { generasi: diterima, jumlah }) => {
                if diterima != self.keadaan.statistik_arsip.generasi() {
                    return false;
                }
                match self.keadaan.sinkronkan_jumlah_baris_arsip(jumlah) {
                    Ok(berubah) => berubah,
                    Err(pesan) => {
                        self.status = format!("Gagal menyinkronkan metadata arsip: {pesan}");
                        true
                    }
                }
            }
            Ok(PerkembanganMetadataArsip::Gagal(pesan)) => {
                if self.status.is_empty() {
                    self.status = format!("Gagal membaca metadata arsip: {pesan}");
                    true
                } else {
                    eprintln!("Gagal membaca metadata arsip: {pesan}");
                    false
                }
            }
            Ok(_) => false,
            Err(kesalahan) => {
                self.pembaca_metadata_arsip = None;
                if self.status.is_empty() {
                    self.status = format!("Worker metadata arsip terputus: {kesalahan:#}");
                    true
                } else {
                    eprintln!("Worker metadata arsip terputus: {kesalahan:#}");
                    false
                }
            }
        }
    }
    fn selesaikan_perintah(&mut self, kode_keluar: Option<i32>) {
        if !self.keadaan.siklus.selesai_dengan_kode(Instant::now(), kode_keluar) {
            return;
        }
        let Some(durasi) = self.keadaan.siklus.durasi_terakhir() else {
            return;
        };
        self.status = match self.keadaan.siklus.kode_keluar_terakhir() {
            Some(0) => {
                format!("Berhasil dalam {:.2} detik | Exit code: 0", durasi.as_secs_f64())
            }
            Some(kode) => {
                format!("Gagal dalam {:.2} detik | Exit code: {}", durasi.as_secs_f64(), kode)
            }
            None => {
                format!("Selesai dalam {:.2} detik", durasi.as_secs_f64())
            }
        };
        if let Some(rekaman) = self.keadaan.siklus.eksekusi_terakhir() {
            self.status = format!("#{} | {}", rekaman.nomor, self.status);
        }
    }
    fn perbarui_shell_turunan(&mut self, daftar: &[ProsesTerminal]) {
        if self.profil_lokal().is_none() {
            self.shell_turunan.clear();
            return;
        }
        let id_proses = self.sesi.as_ref().and_then(SesiTerminal::id_proses);
        let mut hasil = id_proses.map(|id| cari_shell_turunan(id, daftar)).unwrap_or_default();
        hasil.sort_unstable_by_key(|proses| proses.id);
        if self.shell_turunan == hasil {
            return;
        }
        self.shell_turunan = hasil;
        if std::env::var_os("WAIFUJAHAT_DEBUG_SHELL").is_some() {
            eprintln!("[Shell Monitor] Parent PID : {id_proses:?}");
            if self.shell_turunan.is_empty() {
                eprintln!("[Shell Monitor] Tidak ada nested shell");
            } else {
                for proses in &self.shell_turunan {
                    eprintln!(
                        "[Shell Monitor] {} | PID : {} | Parent : {}",
                        proses.nama_program, proses.id, proses.id_induk
                    );
                }
            }
        }
    }
    fn kirim_respons_terminal(&mut self) {
        while let Some(respons) = self.keadaan.motor.ambil_respons() {
            if !self.penutupan_tab_diminta && let Some(sesi) = &self.sesi
                && let Err(kesalahan) = sesi.kirim_bytes(&respons)
            {
                self.status = format!("Gagal membalas permintaan terminal: {kesalahan}");
                break;
            }
        }
    }
    fn periksa_penutupan_ssh(&mut self) -> bool {
        if self.profil_lokal().is_some() {
            return false;
        }
        let Some(sesi) = &mut self.sesi else {
            return false;
        };
        let sekarang = Instant::now();
        match sesi.status_proses() {
            Ok(StatusProsesTerminal::Berjalan) => {}
            Ok(StatusProsesTerminal::Berakhir { kode_keluar }) => {
                if self.penutupan_ssh.kode_keluar.is_none() {
                    self.penutupan_ssh.kode_keluar = Some(kode_keluar);
                    self.penutupan_ssh.batas = Some(sekarang + BATAS_PENUTUPAN_SSH);
                    if let Err(kesalahan) = sesi.tutup_pty_setelah_proses_berakhir() {
                        self.penutupan_ssh.kesalahan = Some(format!("{kesalahan:#}"));
                    }
                }
            }
            Err(kesalahan) => {
                self.penutupan_ssh.kesalahan.get_or_insert_with(|| format!("{kesalahan:#}"));
                self.penutupan_ssh.batas.get_or_insert(sekarang + BATAS_PENUTUPAN_SSH);
            }
        }
        let selesai = self.penutupan_ssh.kode_keluar.is_some() && self.penutupan_ssh.pembaca_berakhir;
        let kedaluwarsa = self.penutupan_ssh.batas.is_some_and(|batas| sekarang >= batas);
        if !selesai && !kedaluwarsa {
            return false;
        }
        self.status = match self.penutupan_ssh.kode_keluar {
            Some(0) => "Sesi SSH telah berakhir | Exit code: 0".to_owned(),
            Some(kode) => {
                format!("Sesi SSH telah berakhir | Exit code: {kode}")
            }
            None => "Koneksi SSH terputus | Exit code tidak tersedia".to_owned(),
        };
        if !self.penutupan_ssh.pembaca_berakhir {
            self.status.push_str(" | Pembacaan PTY belum selesai");
        }
        if let Some(kesalahan) = &self.penutupan_ssh.kesalahan {
            self.status.push_str(" | ");
            self.status.push_str(kesalahan);
        }
        self.keadaan.motor.selesai();
        self.sesi = None;
        self.keadaan.siklus.akhiri_sesi();
        self.mouse_tui_ditekan = None;
        self.arah_gulir_seleksi = 0;
        self.batas_status_salin = None;
        true
    }
    fn proses_efek_keluaran(&mut self, layar_alternatif_sebelum: bool, penanda_shell: Vec<PenandaShell>) {
        if layar_alternatif_sebelum != self.keadaan.motor.layar_alternatif_aktif() {
            self.keadaan.seleksi.bersihkan();
            self.arah_gulir_seleksi = 0;
        }
        for penanda in penanda_shell {
            if let PenandaShell::PerintahSelesai(kode_keluar) = penanda {
                self.selesaikan_perintah(kode_keluar);
            }
        }
        if self.keadaan.perintah_selesai_dari_prompt() {
            self.selesaikan_perintah(None);
        }
        self.kirim_respons_terminal();
    }
    pub(super) fn mutasi_grid_diizinkan(&self) -> bool {
        self.pengendali_arsip.as_ref().is_none_or(|pengendali| pengendali.mutasi_grid_diizinkan())
    }
    fn periksa_timeout_grid(&mut self, sekarang: Instant) -> bool {
        if !self.mutasi_grid_diizinkan() {
            return false;
        }
        let layar_alternatif_sebelum = self.keadaan.motor.layar_alternatif_aktif();
        if !self.keadaan.motor.periksa_timeout_sinkronisasi(sekarang) {
            return false;
        }
        if layar_alternatif_sebelum != self.keadaan.motor.layar_alternatif_aktif() {
            self.keadaan.seleksi.bersihkan();
            self.arah_gulir_seleksi = 0;
        }
        self.kirim_respons_terminal();
        true
    }
    pub(super) fn periksa_keluaran(
        &mut self, mode_grid: bool, ukuran_diminta: Option<(u16, u16)>,
    ) -> (bool, bool) {
        let mut ukuran_berubah = ukuran_diminta.is_some_and(|ukuran| self.sesuaikan_ukuran_panel(ukuran));
        let mut berubah = self.periksa_timeout_grid(Instant::now());
        if self.profil_lokal().is_some() && !self.penutupan_tab_diminta
            && let Some(sesi) = self.sesi.as_mut()
        {
            match sesi.status_proses() {
                Ok(StatusProsesTerminal::Berakhir { .. }) => {
                    if let Err(kesalahan) = sesi.tutup_pty_setelah_proses_berakhir() {
                        self.status = format!("Gagal menutup PTY lokal: {kesalahan:#}");
                        berubah = true;
                    }
                }
                Ok(StatusProsesTerminal::Berjalan) => {}
                Err(kesalahan) => {
                    self.status = format!("Gagal memeriksa proses lokal: {kesalahan:#}");
                    berubah = true;
                }
            }
        }
        let mut sisa_putaran = 64;
        let lanjut = loop {
            if sisa_putaran == 0 {
                break true;
            }
            sisa_putaran -= 1;
            if let Some(pengendali) = self.pengendali_arsip.as_mut() {
                let layar_sebelum = self.keadaan.motor.layar_alternatif_aktif();
                match pengendali.langkah(&mut self.keadaan) {
                    Ok(HasilOutputArsip::TidakAda) => {}
                    Ok(HasilOutputArsip::MenungguArsip) => break false,
                    Ok(HasilOutputArsip::ArsipTersimpan(jumlah)) => {
                        if let Err(pesan) = self.keadaan.catat_arsip_tersimpan(jumlah) {
                            self.status = format!("Gagal mencatat statistik arsip: {pesan}");
                        }
                        ukuran_berubah |= ukuran_diminta.is_some_and(|ukuran| self.sesuaikan_ukuran_panel(ukuran));
                        self.periksa_timeout_grid(Instant::now());
                        berubah = true;
                        continue;
                    }
                    Ok(HasilOutputArsip::OutputDiproses { penanda_shell, .. }) => {
                        self.proses_efek_keluaran(layar_sebelum, penanda_shell);
                        berubah = true;
                        continue;
                    }
                    Ok(HasilOutputArsip::Dihentikan(pesan)) => {
                        self.status = format!("Pengarsipan dihentikan: {pesan}");
                        if let Err(kesalahan) = pengendali.aktifkan_mode_langsung() {
                            self.status = format!("Gagal mengaktifkan fallback: {kesalahan}");
                            berubah = true;
                            break false;
                        }
                        berubah = true;
                        continue;
                    }
                    Err(kesalahan) => {
                        self.status = format!("Gagal memproses aliran arsip: {kesalahan:#}");
                        berubah = true;
                        break false;
                    }
                }
            }
            let pesan = self.antrean_pesan.ambil(|| self.sesi.as_ref().and_then(SesiTerminal::try_ambil));
            match pesan {
                Some(PesanTerminal::Keluaran(buffer)) => {
                    if self.penutupan_ssh.batas.is_some() {
                        self.penutupan_ssh.batas = Some(Instant::now() + BATAS_PENUTUPAN_SSH);
                    }
                    if let Some(pengendali) = self.pengendali_arsip.as_mut() {
                        match pengendali.terima_buffer(buffer.clone()) {
                            Ok(true) => continue,
                            Ok(false) => {
                                self.antrean_pesan.tunda_di_depan(PesanTerminal::Keluaran(buffer));
                                break false;
                            }
                            Err(kesalahan) => {
                                self.status = format!("Buffer arsip ditolak, output diproses langsung: {kesalahan:#}");
                            }
                        }
                    }
                    let layar_alternatif_sebelum = self.keadaan.motor.layar_alternatif_aktif();
                    let penanda_shell = self.keadaan.terima(&buffer);
                    self.proses_efek_keluaran(layar_alternatif_sebelum, penanda_shell);
                    berubah = true;
                }
                Some(PesanTerminal::Kesalahan(pesan)) => {
                    if self.profil_lokal().is_none() {
                        self.penutupan_ssh.kesalahan.get_or_insert(pesan);
                        self.penutupan_ssh.batas.get_or_insert(Instant::now() + BATAS_PENUTUPAN_SSH);
                        continue;
                    }
                    self.penutupan_tab_gagal |= self.penutupan_tab_diminta;
                    self.status = format!("Gagal membaca PTY: {pesan}");
                    berubah = true;
                    continue;
                }
                Some(PesanTerminal::Berakhir) => {
                    if self.profil_lokal().is_none() {
                        self.penutupan_ssh.pembaca_berakhir = true;
                        self.penutupan_ssh.batas.get_or_insert(Instant::now() + BATAS_PENUTUPAN_SSH);
                        break false;
                    }
                    if self.penutupan_tab_diminta && let Some(sesi) = self.sesi.as_mut() {
                        match sesi.penutupan_selesai() {
                            Ok(true) => {}
                            Ok(false) => {
                                self.antrean_pesan.tunda_di_depan(PesanTerminal::Berakhir);
                                break false;
                            }
                            Err(kesalahan) => {
                                self.penutupan_tab_gagal = true;
                                self.status = format!("Gagal menyelesaikan penutupan tab: {kesalahan:#}");
                                eprintln!("{}", self.status);
                            }
                        }
                    }
                    if !self.penutupan_tab_gagal && JenisStatusKritis::dari_status(&self.status) != Some(JenisStatusKritis::BacaPty) {
                        self.status = format!("Sesi {} telah berakhir", self.jenis.nama());
                    }
                    self.keadaan.motor.selesai();
                    self.sesi = None;
                    self.keadaan.siklus.akhiri_sesi();
                    berubah = true;
                    break false;
                }
                None => break false,
            }
        };
        if self.periksa_penutupan_ssh() {
            berubah = true;
        }
        if mode_grid && self.keadaan.seleksi.sedang_memilih() && self.arah_gulir_seleksi != 0 {
            let offset_sebelum = self.keadaan.motor.offset_riwayat();
            self.keadaan.motor.geser_riwayat(isize::from(self.arah_gulir_seleksi));
            if self.keadaan.motor.offset_riwayat() != offset_sebelum {
                self.keadaan.batalkan_navigasi_perintah();
                let tinggi = self.keadaan.motor.ukuran().1;
                let indeks_baris = if self.arah_gulir_seleksi > 0 { 0 } else { tinggi.saturating_sub(1) };
                if let Some(posisi) = self.keadaan.motor.posisi_seleksi_grid(indeks_baris, self.kolom_gulir_seleksi) {
                    self.keadaan.seleksi.perbarui(posisi);
                }
                berubah = true;
            }
        }
        if let Some(batas) = self.batas_status_salin
            && Instant::now() >= batas
        {
            self.batas_status_salin = None;
            if matches!(self.status.as_str(), "Copy" | "Paste") {
                self.status.clear();
                berubah = true;
            }
        }
        if berubah && !self.keadaan.seleksi.sedang_memilih() {
            self.gulir.scroll_to_bottom();
        }
        let metadata_berubah = self.periksa_metadata_arsip();
        let offset_berubah = if self.keadaan.statistik_arsip.jumlah_baris_tersedia().is_some()
            && self.keadaan.viewport_arsip.offset() > 0
            && !self.keadaan.motor.layar_alternatif_aktif()
        {
            self.sesuaikan_offset_motor()
        } else {
            false
        };
        let halaman_berubah = self.periksa_halaman_arsip();
        (ukuran_berubah || berubah || metadata_berubah || offset_berubah || halaman_berubah, lanjut)
    }
}

impl JendelaTerminal {
    pub(super) fn periksa_keluaran(&mut self, konteks: &mut Context<Self>, berkala: bool) -> bool {
        let panel_terlihat = self.manajer.tab_aktif().map(|susunan| susunan.daftar_id()).unwrap_or_default();
        let lebar_karakter = self.lebar_karakter;
        let mut berubah = false;
        let mut lanjut = false;
        let potret_shell = match self.pemantau_shell.as_ref().and_then(|pemantau| pemantau.ambil()) {
            Some(Ok(daftar)) => Some(daftar),
            Some(Err(kesalahan)) => {
                if std::env::var_os("WAIFUJAHAT_DEBUG_SHELL").is_some() {
                    eprintln!("Gagal memantau proses shell : {kesalahan}");
                }
                None
            }
            None => None,
        };
        for (id, ruang) in self.manajer.iter_sesi_mut() {
            let ukuran_diminta = if panel_terlihat.contains(&id) { ruang.ukuran_panel(lebar_karakter) } else { None };
            let mode_grid = ruang.mode_grid_aktif();
            let generasi_kitty_sebelum = ruang.keadaan.motor.generasi_kitty();
            let generasi_win32_sebelum = ruang.keadaan.motor.generasi_win32();
            let protokol_sebelum = ruang.keadaan.motor.protokol_keyboard();
            let (keluaran_berubah, lanjut_sesi) = ruang.periksa_keluaran(mode_grid && berkala, ukuran_diminta);
            lanjut |= lanjut_sesi;
            if keluaran_berubah && ruang.sesi.is_some() && ruang.profil_lokal().is_some() {
                self.batas_aktif_shell = Instant::now() + super::BATAS_AKTIVITAS_SHELL;
            }
            let hasil_arsip_berubah = ruang.periksa_pencarian_arsip();
            if let Some(daftar) = &potret_shell {
                ruang.perbarui_shell_turunan(daftar);
            }
            let protokol_berubah = protokol_sebelum != ruang.keadaan.motor.protokol_keyboard();
            let kitty_dibatalkan = ruang.sesi.is_none()
                || protokol_berubah
                || generasi_kitty_sebelum != ruang.keadaan.motor.generasi_kitty();
            let win32_dibatalkan = ruang.sesi.is_none()
                || protokol_berubah
                || generasi_win32_sebelum != ruang.keadaan.motor.generasi_win32();
            let mut batalkan_pemilik = false;
            if kitty_dibatalkan && !ruang.tombol_kitty_ditekan.is_empty() {
                ruang.tombol_kitty_ditekan.clear();
                batalkan_pemilik = true;
            }
            if win32_dibatalkan && !ruang.tombol_win32_ditekan.is_empty() {
                ruang.tombol_win32_ditekan.clear();
                batalkan_pemilik = true;
            }
            if batalkan_pemilik {
                self.kepemilikan_tombol.batalkan_pemilik(id);
            }
            if berkala && panel_terlihat.contains(&id) && mode_grid && ruang.dekorasi_berjalan_terlihat() {
                berubah = true;
            }
            if keluaran_berubah || hasil_arsip_berubah {
                ruang.perbarui_pencarian(false);
                berubah = true;
            }
        }
        let mut pengendali_selesai = Vec::new();
        for (_, ruang) in self.manajer.iter_sesi_mut() {
            let siap = ruang.sesi.is_none()
                && !ruang.keadaan.motor.sinkronisasi_output_aktif()
                && !ruang.antrean_pesan.ada_tertunda()
                && ruang.pengendali_arsip.as_ref().is_some_and(|pengendali| !pengendali.ada_pekerjaan_tertunda());
            if siap {
                let snapshot = if ruang.profil_lokal().is_some() || ruang.penutupan_ssh.pembaca_berakhir {
                    ruang.keadaan.motor.salin_riwayat_akhir()
                } else {
                    ruang.status.push_str(" | Arsip akhir dilewati: EOF PTY belum diterima");
                    None
                };
                if ruang.penutupan_tab_diminta && snapshot.is_none() {
                    if !ruang.penutupan_tab_gagal {
                        ruang.penutupan_tab_gagal = true;
                        ruang.status = "Snapshot akhir tidak tersedia; tab dipertahankan".into();
                        berubah = true;
                    }
                    continue;
                }
                if let Some(pengendali) = ruang.pengendali_arsip.take() {
                    pengendali_selesai.push((pengendali, snapshot));
                }
            }
        }
        for (pengendali, snapshot) in pengendali_selesai {
            self.jadwalkan_penyelesaian_arsip(pengendali, snapshot);
            berubah = true;
        }
        let mut kesalahan_penyelesaian_arsip = Vec::new();
        self.tugas_penyelesaian_arsip.retain_mut(|tugas| match tugas.periksa() {
            None => true,
            Some(Ok(())) => false,
            Some(Err(kesalahan)) => {
                kesalahan_penyelesaian_arsip.push(kesalahan);
                false
            }
        });
        let peringatan_arsip = self.tugas_penyelesaian_arsip.iter().find_map(|tugas| tugas.peringatan());
        let tugas_arsip_berjalan = !self.tugas_penyelesaian_arsip.is_empty();
        if let Some(ruang) = self.manajer.aktif_mut() {
            match peringatan_arsip {
                Some(pesan) if ruang.status != pesan => {
                    ruang.status = pesan;
                    berubah = true;
                }
                None if JenisStatusKritis::dari_status(&ruang.status).is_some_and(JenisStatusKritis::peringatan_arsip) =>
                {
                    ruang.status = if tugas_arsip_berjalan {
                        "Finalisasi arsip sedang berlangsung".to_owned()
                    } else {
                        "Finalisasi arsip selesai".to_owned()
                    };
                    berubah = true;
                }
                _ => {}
            }
        }
        for kesalahan in kesalahan_penyelesaian_arsip {
            if self.kesalahan_penyelesaian_arsip.is_none() {
                self.kesalahan_penyelesaian_arsip = Some(format!("{kesalahan:#}"));
            }
            eprintln!("Gagal menyelesaikan arsip: {kesalahan:#}");
            if let Some(ruang) = self.manajer.aktif_mut() {
                ruang.status = format!("Gagal menyelesaikan arsip: {kesalahan:#}");
                berubah = true;
            }
        }
        if let Some((id, awal)) = self.penutupan_tab {
            let daftar_id = self.manajer.ambil_tab(id).map(|susunan| susunan.daftar_id()).unwrap_or_default();
            let ada_arsip = daftar_id.iter().copied().any(|id_sesi| {
                self.manajer.ambil(id_sesi).is_some_and(|ruang| ruang.identitas_arsip.is_some())
            });
            let gagal = (ada_arsip && self.kesalahan_penyelesaian_arsip.is_some()) || daftar_id.iter().copied().any(|id_sesi| {
                self.manajer.ambil(id_sesi).is_none_or(|ruang| ruang.penutupan_tab_gagal)
            });
            let selesai = !daftar_id.is_empty() && (!ada_arsip || self.tugas_penyelesaian_arsip.is_empty())
                && daftar_id.iter().copied().all(|id_sesi| self.manajer.ambil(id_sesi).is_some_and(|ruang| {
                    ruang.sesi.is_none() && ruang.pengendali_arsip.is_none() && !ruang.antrean_pesan.ada_tertunda()
                }));
            if gagal {
                self.penutupan_tab = None;
                self.ruang_mut().status = "Penutupan tab gagal; tab dipertahankan".into();
                berubah = true;
            } else if selesai && self.manajer.jumlah_tab() > 1 && self.tarikan_panel.is_none() {
                self.penutupan_tab = None;
                for id_sesi in daftar_id {
                    self.kepemilikan_tombol.batalkan_pemilik(id_sesi);
                }
                drop(self.manajer.tutup_tab(id));
                berubah = true;
            } else if awal.elapsed() >= Duration::from_secs(20) {
                self.penutupan_tab = None;
                self.ruang_mut().status = "Penutupan tab belum selesai; coba lagi setelah arsip selesai".into();
                berubah = true;
            }
        }
        if self.penutupan_simpan_berjalan {
            let selesai = self.manajer.iter_sesi_mut().all(|(_, ruang)| {
                ruang.sesi.is_none() && ruang.pengendali_arsip.is_none() && !ruang.antrean_pesan.ada_tertunda()
            }) && self.tugas_penyelesaian_arsip.is_empty();
            if let Some(pesan) = self.kesalahan_penyelesaian_arsip.as_deref() {
                self.penutupan_simpan_berjalan = false;
                self.awal_penutupan_simpan = None;
                self.pesan_penutupan = Some(PesanDialog::FinalisasiGagal(pesan.to_owned()));
                berubah = true;
            } else if selesai {
                match self.simpan_workspace_akhir() {
                    Ok(()) => {
                        self.penutupan_simpan_berjalan = false;
                        self.awal_penutupan_simpan = None;
                        let jendela = self.jendela_penutupan;
                        if let Err(kesalahan) = konteks.update_window(jendela, |_, jendela, _| jendela.remove_window())
                        {
                            self.pesan_penutupan =
                                Some(PesanDialog::JendelaGagalTutup(format!("{kesalahan:#}")));
                            berubah = true;
                        }
                    }
                    Err(kesalahan) => {
                        self.penutupan_simpan_berjalan = false;
                        self.awal_penutupan_simpan = None;
                        self.pesan_penutupan = Some(PesanDialog::SimpanAkhirGagal(format!("{kesalahan:#}")));
                        berubah = true;
                    }
                }
            } else if self.awal_penutupan_simpan.is_some_and(|awal| awal.elapsed() >= Duration::from_secs(20)) {
                self.penutupan_simpan_berjalan = false;
                self.awal_penutupan_simpan = None;
                self.pesan_penutupan =
                    Some(PesanDialog::Timeout);
                berubah = true;
            }
        }
        for (_, ruang) in self.manajer.iter_sesi_mut() {
            if let Some(bridge) = ruang.sesi.as_ref().and_then(waifujahat_terminal::terminal::SesiTerminal::inline) {
                if !ruang.inline_diizinkan() { bridge.clear(); }
                berubah |= bridge.changed();
            }
        }
        if lanjut {
            self.sinyal_runtime.beri_sinyal();
        }
        if berubah {
            konteks.notify();
        }
        true
    }
}

#[cfg(test)]
mod pengujian_archive_mutation_barrier {
    use std::{path::Path, thread};
    use super::*;
    use waifujahat_terminal::konfigurasi::PengaturanTerminal;
    use waifujahat_terminal::terminal::{
        ArsipRiwayat, JenisSesiTerminal, KeadaanSesi, PengarsipSesi, PengendaliArsip, PengendaliOutputArsip,
        PenulisArsip, ProfilShell,
    };
    fn buat_ruang_tanpa_pty() -> RuangSesi {
        let mut ruang = RuangSesi::dari_hasil_sesi(
            JenisSesiTerminal::Lokal(ProfilShell::default()),
            &PengaturanTerminal::default(),
            Err(anyhow::anyhow!("Sesi pengujian tanpa PTY")),
        );
        ruang.keadaan = KeadaanSesi::baru_dengan_pengaturan(40, 3, false, Some(6));
        ruang.ukuran_pty = (40, 3);
        ruang.ukuran_terakhir_diminta = None;
        ruang
    }
    #[test]
    fn antrean_melebihi_anggaran_dilanjutkan_tanpa_output_baru() {
        let mut ruang = buat_ruang_tanpa_pty();
        for _ in 0..64 {
            ruang.antrean_pesan.tunda(PesanTerminal::Keluaran(b"\rA".to_vec()));
        }
        ruang.antrean_pesan.tunda(PesanTerminal::Keluaran(b"\rB".to_vec()));
        assert_eq!(ruang.periksa_keluaran(false, None), (true, true));
        assert!(ruang.antrean_pesan.ada_tertunda());
        assert!(ruang.keadaan.motor.semua_baris().iter().any(|baris| baris.starts_with('A')));
        assert_eq!(ruang.periksa_keluaran(false, None), (true, false));
        assert!(!ruang.antrean_pesan.ada_tertunda());
        assert!(ruang.keadaan.motor.semua_baris().iter().any(|baris| baris.starts_with('B')));
    }
    #[test]
    fn antrean_kosong_sebelum_anggaran_habis_tidak_melanjutkan() {
        let mut ruang = buat_ruang_tanpa_pty();
        for _ in 0..63 {
            ruang.antrean_pesan.tunda(PesanTerminal::Keluaran(b"\rA".to_vec()));
        }
        assert_eq!(ruang.periksa_keluaran(false, None), (true, false));
        assert!(!ruang.antrean_pesan.ada_tertunda());
        assert_eq!(ruang.periksa_keluaran(false, None), (false, false));
    }
    #[test]
    fn anggaran_tepat_habis_hanya_memerlukan_satu_putaran_kosong() {
        let mut ruang = buat_ruang_tanpa_pty();
        for _ in 0..64 {
            ruang.antrean_pesan.tunda(PesanTerminal::Keluaran(b"\rA".to_vec()));
        }
        assert_eq!(ruang.periksa_keluaran(false, None), (true, true));
        assert!(!ruang.antrean_pesan.ada_tertunda());
        assert_eq!(ruang.periksa_keluaran(false, None), (false, false));
    }
    fn buat_ruang(direktori: &Path) -> RuangSesi {
        let mut ruang = buat_ruang_tanpa_pty();
        let arsip = ArsipRiwayat::baru(direktori).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let pengarsip = PengarsipSesi::baru(PengendaliArsip::baru(penulis));
        ruang.pengendali_arsip = Some(PengendaliOutputArsip::baru(pengarsip, 6).unwrap());
        ruang.keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        assert_eq!(ruang.keadaan.motor.jumlah_baris_riwayat(), 4);
        ruang
    }
    fn mulai_batch(ruang: &mut RuangSesi) {
        let pengendali = ruang.pengendali_arsip.as_mut().unwrap();
        assert_eq!(pengendali.langkah(&mut ruang.keadaan).unwrap(), HasilOutputArsip::MenungguArsip,);
        assert!(!ruang.mutasi_grid_diizinkan());
    }
    fn tunggu_konfirmasi(ruang: &mut RuangSesi) -> HasilOutputArsip {
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            assert!(Instant::now() < batas, "Acknowledgment arsip tidak diterima",);
            let hasil = ruang.pengendali_arsip.as_mut().unwrap().langkah(&mut ruang.keadaan).unwrap();
            if hasil != HasilOutputArsip::MenungguArsip {
                return hasil;
            }
            thread::sleep(Duration::from_millis(1));
        }
    }
    #[test]
    fn resize_tertunda_tidak_mengubah_grid_atau_ukuran_pty() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang(direktori.path());
        mulai_batch(&mut ruang);
        let generasi = ruang.keadaan.motor.generasi_riwayat();
        let sebelum = ruang.keadaan.motor.semua_baris();
        for ukuran in [(20, 3), (30, 4), (50, 5)] {
            assert!(!ruang.sesuaikan_ukuran_panel(ukuran));
        }
        assert_eq!(ruang.keadaan.motor.ukuran(), (40, 3));
        assert_eq!(ruang.ukuran_pty, (40, 3));
        assert_eq!(ruang.ukuran_terakhir_diminta, None);
        assert_eq!(ruang.keadaan.motor.generasi_riwayat(), generasi);
        assert_eq!(ruang.keadaan.motor.semua_baris(), sebelum);
        assert_eq!(tunggu_konfirmasi(&mut ruang), HasilOutputArsip::ArsipTersimpan(2),);
        assert!(ruang.mutasi_grid_diizinkan());
        assert!(ruang.sesuaikan_ukuran_panel((50, 5)));
        assert_eq!(ruang.keadaan.motor.ukuran(), (50, 5));
        assert_eq!(ruang.ukuran_pty, (50, 5));
        assert_eq!(ruang.ukuran_terakhir_diminta, Some((50, 5)));
        ruang.pengendali_arsip.take().unwrap().selesaikan().unwrap();
    }
    #[test]
    fn polling_menerapkan_resize_terbaru_tanpa_duplikasi_riwayat() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang(direktori.path());
        assert!(ruang.keadaan.motor.cadangkan_riwayat_sebelum_output(64));
        ruang.keadaan.terima(b"seven\r\neight\r\n");
        assert_eq!(ruang.keadaan.motor.jumlah_baris_riwayat(), 6);
        let pengendali = ruang.pengendali_arsip.as_mut().unwrap();
        assert!(pengendali.terima_buffer(b"nine\r\n".to_vec()).unwrap());
        mulai_batch(&mut ruang);
        assert!(!ruang.sesuaikan_ukuran_panel((20, 3)));
        assert!(!ruang.sesuaikan_ukuran_panel((25, 3)));
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            assert!(Instant::now() < batas, "Polling arsip melewati batas pengujian",);
            ruang.periksa_keluaran(true, Some((30, 3)));
            let pengendali = ruang.pengendali_arsip.as_ref().unwrap();
            assert!(pengendali.kesalahan().is_none(), "Archive mutation barrier gagal: {:?}", pengendali.kesalahan(),);
            if !pengendali.ada_pekerjaan_tertunda() {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(ruang.keadaan.motor.ukuran(), (30, 3));
        assert_eq!(ruang.ukuran_pty, (30, 3));
        assert_eq!(ruang.ukuran_terakhir_diminta, Some((30, 3)),);
        ruang.pengendali_arsip.take().unwrap().selesaikan().unwrap();
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let mut seluruh = arsip.baca_baris_terakhir(100).unwrap();
        seluruh.extend(ruang.keadaan.motor.semua_baris());
        while seluruh.last().is_some_and(String::is_empty) {
            seluruh.pop();
        }
        assert_eq!(seluruh, vec!["one", "two", "three", "four", "five", "six", "seven", "eight", "nine",],);
    }
    #[test]
    fn timeout_sinkronisasi_menunggu_acknowledgment_arsip() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang(direktori.path());
        ruang.keadaan.terima(b"\x1b[?2026h");
        ruang.keadaan.terima(b"output tertunda");
        assert!(ruang.keadaan.motor.sinkronisasi_output_aktif());
        mulai_batch(&mut ruang);
        let generasi = ruang.keadaan.motor.generasi_riwayat();
        let sebelum = ruang.keadaan.motor.semua_baris();
        let sekarang = Instant::now() + Duration::from_secs(10);
        assert!(!ruang.periksa_timeout_grid(sekarang));
        assert_eq!(ruang.keadaan.motor.generasi_riwayat(), generasi);
        assert_eq!(ruang.keadaan.motor.semua_baris(), sebelum);
        assert!(ruang.keadaan.motor.sinkronisasi_output_aktif());
        assert_eq!(tunggu_konfirmasi(&mut ruang), HasilOutputArsip::ArsipTersimpan(2),);
        assert!(ruang.periksa_timeout_grid(sekarang));
        assert!(!ruang.keadaan.motor.sinkronisasi_output_aktif());
        assert!(ruang.keadaan.motor.semua_baris().iter().any(|baris| baris.contains("output tertunda")),);
        ruang.pengendali_arsip.take().unwrap().selesaikan().unwrap();
    }
    #[test]
    fn barrier_terisolasi_antar_sesi_dan_tidak_mengunci_fallback() {
        let direktori = tempfile::tempdir().unwrap();
        let mut pertama = buat_ruang(direktori.path());
        let mut kedua = buat_ruang_tanpa_pty();
        mulai_batch(&mut pertama);
        assert!(!pertama.mutasi_grid_diizinkan());
        assert!(kedua.mutasi_grid_diizinkan());
        assert!(kedua.sesuaikan_ukuran_panel((30, 3)));
        assert!(!pertama.sesuaikan_ukuran_panel((30, 3)));
        pertama.keadaan = KeadaanSesi::baru_dengan_pengaturan(40, 3, false, Some(8));
        let pengendali = pertama.pengendali_arsip.as_mut().unwrap();
        assert!(matches!(pengendali.langkah(&mut pertama.keadaan).unwrap(), HasilOutputArsip::Dihentikan(_),));
        assert!(pengendali.kesalahan().is_some());
        assert!(!pengendali.mutasi_grid_diizinkan());
        pengendali.aktifkan_mode_langsung().unwrap();
        assert!(pertama.mutasi_grid_diizinkan());
        assert!(pertama.sesuaikan_ukuran_panel((35, 3)));
        assert_eq!(pertama.keadaan.motor.ukuran(), (35, 3));
        assert_eq!(kedua.keadaan.motor.ukuran(), (30, 3));
        pertama.pengendali_arsip.take().unwrap().selesaikan().unwrap();
    }
    fn alirkan_output_dan_resize(ruang: &mut RuangSesi, data: &[u8], ukuran: (u16, u16)) {
        assert!(ruang.pengendali_arsip.as_mut().unwrap().terima_buffer(data.to_vec()).unwrap());
        let batas = Instant::now() + Duration::from_secs(10);
        loop {
            assert!(Instant::now() < batas, "Aliran arsip melewati batas pengujian",);
            ruang.periksa_keluaran(true, Some(ukuran));
            let pengendali = ruang.pengendali_arsip.as_ref().unwrap();
            assert!(pengendali.kesalahan().is_none(), "Konflik pengarsipan: {:?}", pengendali.kesalahan(),);
            if !pengendali.ada_pekerjaan_tertunda() {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(ruang.keadaan.motor.ukuran(), (usize::from(ukuran.0), usize::from(ukuran.1)),);
        assert_eq!(ruang.ukuran_pty, ukuran);
    }
    fn riwayat_awal_integritas() -> Vec<String> {
        ["one", "two", "three", "four", "five", "six"].into_iter().map(str::to_owned).collect()
    }
    fn baca_riwayat_terpadu(ruang: &RuangSesi, direktori: &Path) -> Vec<String> {
        let arsip = ArsipRiwayat::baru(direktori).unwrap();
        let mut seluruh = arsip.baca_baris_terakhir(256).unwrap();
        seluruh.extend(ruang.keadaan.motor.semua_baris());
        while seluruh.last().is_some_and(String::is_empty) {
            seluruh.pop();
        }
        seluruh
    }
    #[test]
    fn integritas_setelah_resize_berulang() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang(direktori.path());
        let mut diharapkan = riwayat_awal_integritas();
        mulai_batch(&mut ruang);
        for nomor in 0..40 {
            let teks = format!("integritas-{nomor:03}");
            let data = format!("{teks}\r\n");
            let kolom = match nomor % 4 {
                0 => 24,
                1 => 48,
                2 => 32,
                _ => 60,
            };
            alirkan_output_dan_resize(&mut ruang, data.as_bytes(), (kolom, 3));
            diharapkan.push(teks);
            assert_eq!(
                baca_riwayat_terpadu(&ruang, direktori.path(),),
                diharapkan,
                "Riwayat berbeda pada siklus {nomor}",
            );
        }
        ruang.pengendali_arsip.take().unwrap().selesaikan().unwrap();
        assert_eq!(baca_riwayat_terpadu(&ruang, direktori.path()), diharapkan,);
    }
    #[test]
    fn integritas_mempertahankan_baris_identik() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang(direktori.path());
        let mut diharapkan = riwayat_awal_integritas();
        mulai_batch(&mut ruang);
        for nomor in 0..16 {
            let kolom = if nomor % 2 == 0 { 30 } else { 50 };
            alirkan_output_dan_resize(&mut ruang, b"baris identik\r\n", (kolom, 3));
            diharapkan.push("baris identik".to_owned());
        }
        alirkan_output_dan_resize(&mut ruang, b"baris terakhir\r\n", (40, 3));
        diharapkan.push("baris terakhir".to_owned());
        ruang.pengendali_arsip.take().unwrap().selesaikan().unwrap();
        let seluruh = baca_riwayat_terpadu(&ruang, direktori.path());
        assert_eq!(seluruh, diharapkan);
        assert_eq!(seluruh.iter().filter(|baris| baris.as_str() == "baris identik").count(), 16,);
    }
    #[test]
    fn integritas_snapshot_akhir_setelah_resize() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang(direktori.path());
        let mut diharapkan = riwayat_awal_integritas();
        mulai_batch(&mut ruang);
        for nomor in 0..20 {
            let teks = format!("snapshot-{nomor:03}");
            let data = format!("{teks}\r\n");
            let kolom = if nomor % 2 == 0 { 25 } else { 55 };
            alirkan_output_dan_resize(&mut ruang, data.as_bytes(), (kolom, 3));
            diharapkan.push(teks);
        }
        assert_eq!(baca_riwayat_terpadu(&ruang, direktori.path()), diharapkan,);
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let disk_sebelum = arsip.baca_baris_terakhir(256).unwrap();
        let snapshot = ruang.keadaan.motor.salin_riwayat_akhir().unwrap();
        assert!(!disk_sebelum.is_empty());
        assert!(!snapshot.is_empty());
        let batas = disk_sebelum.len() + snapshot.len();
        assert!(batas <= diharapkan.len());
        assert_eq!(disk_sebelum.as_slice(), &diharapkan[..disk_sebelum.len()],);
        assert_eq!(snapshot.as_slice(), &diharapkan[disk_sebelum.len()..batas],);
        let grid_sebelum = ruang.keadaan.motor.semua_baris();
        ruang
            .pengendali_arsip
            .take()
            .unwrap()
            .mulai_penyelesaian_dengan_snapshot(Some(snapshot))
            .unwrap()
            .tunggu()
            .unwrap();
        let disk_sesudah = arsip.baca_baris_terakhir(256).unwrap();
        assert_eq!(disk_sesudah.as_slice(), &diharapkan[..batas],);
        assert_eq!(ruang.keadaan.motor.semua_baris(), grid_sebelum,);
        let mut direkonstruksi = disk_sesudah;
        direkonstruksi.extend(grid_sebelum.into_iter().skip(ruang.keadaan.motor.jumlah_baris_riwayat()));
        while direkonstruksi.last().is_some_and(String::is_empty) {
            direkonstruksi.pop();
        }
        assert_eq!(direkonstruksi, diharapkan);
    }
    #[test]
    fn integritas_resize_vertikal_kapasitas_riwayat() {
        let direktori = tempfile::tempdir().unwrap();
        let mut ruang = buat_ruang_tanpa_pty();
        ruang.keadaan = KeadaanSesi::baru_dengan_pengaturan(80, 24, false, Some(64));
        ruang.ukuran_pty = (80, 24);
        ruang.ukuran_terakhir_diminta = None;
        let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
        let penulis = PenulisArsip::baru(arsip).unwrap();
        let pengarsip = PengarsipSesi::baru(PengendaliArsip::baru(penulis));
        ruang.pengendali_arsip = Some(PengendaliOutputArsip::baru(pengarsip, 64).unwrap());
        let mut diharapkan: Vec<String> = (1..=83).map(|nomor| format!("RESIZE-{nomor:04}")).collect();
        let data = format!("{}\r\n", diharapkan.join("\r\n"));
        ruang.keadaan.terima(data.as_bytes());
        assert_eq!(ruang.keadaan.motor.jumlah_baris_riwayat(), 60,);
        assert_eq!(baca_riwayat_terpadu(&ruang, direktori.path()), diharapkan,);
        assert!(ruang.sesuaikan_ukuran_panel((80, 8)));
        assert_eq!(ruang.keadaan.motor.ukuran(), (80, 8));
        assert_eq!(ruang.keadaan.motor.jumlah_baris_riwayat(), 76,);
        assert_eq!(
            baca_riwayat_terpadu(&ruang, direktori.path()),
            diharapkan,
            "Resize tidak boleh membuang riwayat sebelum pengarsipan",
        );
        alirkan_output_dan_resize(&mut ruang, b"RESIZE-0084\r\n", (80, 8));
        diharapkan.push("RESIZE-0084".to_owned());
        ruang.pengendali_arsip.take().unwrap().selesaikan().unwrap();
        assert_eq!(baca_riwayat_terpadu(&ruang, direktori.path()), diharapkan,);
    }
}
