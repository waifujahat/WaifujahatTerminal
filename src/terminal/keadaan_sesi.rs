/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Session state
 * Purpose : Owns isolated state for local and remote terminal sessions
 */

use std::{cell::RefCell, collections::VecDeque, ops::Range, path::Path};
use super::{IdentitasBatasVt, IdSesi, ProfilShell, SaranDrafIntelligence, ShellIntelligence};
use super::intelligence_runtime::DrafIntelligence;
use super::motor::RentangBlokPerintah;

const BATAS_BLOK_PERINTAH: usize = 128;

use super::{
    LayarTerminal, MotorTerminalVt, ParserIntegrasiShell, PenandaShell, RentangViewportArsip, SeleksiTerminal,
    SiklusPerintah, StatistikArsipSesi, ViewportArsip,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PosisiPenandaShell {
    pub penanda: PenandaShell,
    pub posisi: Option<(usize, usize)>,
}

struct BatasBlokPerintah {
    nomor: u64,
    akhir: IdentitasBatasVt,
}

#[derive(Default)]
struct CacheBlokPerintah {
    versi: Option<(u64, u64)>,
    rentang: Vec<RentangBlokPerintah>,
    #[cfg(test)]
    jumlah_pembaruan: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HasilNavigasiPerintah {
    Target(u64, usize),
    KembaliKeBawah,
    TidakAda,
}

pub struct KeadaanSesi {
    pub layar: LayarTerminal,
    pub motor: MotorTerminalVt,
    pub siklus: SiklusPerintah,
    pub seleksi: SeleksiTerminal,
    pub statistik_arsip: StatistikArsipSesi,
    pub viewport_arsip: ViewportArsip,
    posisi_penanda_terakhir: Vec<PosisiPenandaShell>,
    batas_blok_perintah: VecDeque<BatasBlokPerintah>,
    cache_blok_perintah: RefCell<CacheBlokPerintah>,
    nomor_navigasi_perintah: Option<u64>,
    integrasi_shell: ParserIntegrasiShell,
    integrasi_shell_aktif: bool,
    integrasi_shell_diizinkan: bool,
    draf_intelligence: Option<DrafIntelligence>,
}

impl KeadaanSesi {
    pub fn baru(kolom: usize, baris: usize) -> Self {
        Self::baru_dengan_pengaturan(kolom, baris, true, None)
    }
    pub fn baru_dengan_pengaturan(
        kolom: usize,
        baris: usize,
        konfirmasi_aktif: bool,
        batas_riwayat: Option<usize>,
    ) -> Self {
        Self::coba_baru_dengan_pengaturan(kolom, baris, konfirmasi_aktif, batas_riwayat)
            .expect("Konfigurasi motor VT tidak valid")
    }
    pub fn baru_untuk_ssh(kolom: usize, baris: usize, batas_riwayat: Option<usize>) -> Self {
        Self::coba_baru_untuk_ssh(kolom, baris, batas_riwayat).expect("Konfigurasi motor VT tidak valid")
    }
    pub fn coba_baru_dengan_pengaturan(
        kolom: usize,
        baris: usize,
        konfirmasi_aktif: bool,
        batas_riwayat: Option<usize>,
    ) -> Option<Self> {
        Self::buat(kolom, baris, konfirmasi_aktif, batas_riwayat, true)
    }
    pub fn coba_baru_untuk_ssh(kolom: usize, baris: usize, batas_riwayat: Option<usize>) -> Option<Self> {
        Self::buat(kolom, baris, false, batas_riwayat, false)
    }
    fn buat(
        kolom: usize,
        baris: usize,
        konfirmasi_aktif: bool,
        batas_riwayat: Option<usize>,
        integrasi_shell_diizinkan: bool,
    ) -> Option<Self> {
        let motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(kolom, baris, batas_riwayat)?;
        let mut layar = LayarTerminal::baru();
        layar.ubah_tinggi(baris);
        Some(Self {
            layar,
            motor,
            siklus: SiklusPerintah::baru_dengan_konfirmasi(konfirmasi_aktif),
            seleksi: SeleksiTerminal::baru(),
            statistik_arsip: StatistikArsipSesi::baru(),
            viewport_arsip: ViewportArsip::baru(),
            posisi_penanda_terakhir: Vec::new(),
            batas_blok_perintah: VecDeque::new(),
            cache_blok_perintah: RefCell::default(),
            nomor_navigasi_perintah: None,
            integrasi_shell: ParserIntegrasiShell::baru(),
            integrasi_shell_aktif: false,
            integrasi_shell_diizinkan,
            draf_intelligence: None,
        })
    }
    pub fn catat_arsip_tersimpan(&mut self, jumlah: usize) -> Result<(), &'static str> {
        self.statistik_arsip.konfirmasi_batch(jumlah)
    }
    pub fn sinkronkan_jumlah_baris_arsip(&mut self, jumlah: usize) -> Result<bool, &'static str> {
        let berubah = self.statistik_arsip.sinkronkan_baris_tersedia(jumlah)?;
        if berubah {
            self.viewport_arsip.sinkronkan_batas(jumlah, self.motor.jumlah_baris_riwayat());
        }
        Ok(berubah)
    }
    pub fn rentang_viewport_arsip(&self) -> Option<RentangViewportArsip> {
        let jumlah_arsip = self.statistik_arsip.jumlah_baris_tersedia()?;
        Some(self.viewport_arsip.rentang(jumlah_arsip, self.motor.jumlah_baris_riwayat(), self.motor.ukuran().1))
    }
    pub fn terima(&mut self, keluaran: &[u8]) -> Vec<PenandaShell> {
        if !keluaran.is_empty() { self.batal_draf_intelligence(); }
        self.posisi_penanda_terakhir.clear();
        self.layar.terima(keluaran);
        if !self.integrasi_shell_diizinkan {
            self.motor.terima(keluaran);
            return Vec::new();
        }
        let penanda = self.integrasi_shell.terima_dengan_posisi(keluaran);
        if penanda.is_empty() {
            self.motor.terima(keluaran);
            return Vec::new();
        }
        self.integrasi_shell_aktif = true;
        let mut awal = 0;
        let mut hasil = Vec::with_capacity(penanda.len());
        let mut penyelesaian_diproses = false;
        for (akhir, penanda) in penanda {
            if akhir > awal {
                self.motor.terima(&keluaran[awal..akhir]);
            }
            self.posisi_penanda_terakhir.push(PosisiPenandaShell { penanda, posisi: self.motor.posisi_batas_shell() });
            if !penyelesaian_diproses && matches!(penanda, PenandaShell::PerintahSelesai(_)) {
                penyelesaian_diproses = true;
                self.catat_batas_blok_perintah();
            }
            hasil.push(penanda);
            awal = akhir;
        }
        if awal < keluaran.len() {
            self.motor.terima(&keluaran[awal..]);
        }
        hasil
    }
    pub fn posisi_penanda_terakhir(&self) -> &[PosisiPenandaShell] {
        &self.posisi_penanda_terakhir
    }
    fn catat_batas_blok_perintah(&mut self) {
        if !self.siklus.berjalan() {
            return;
        }
        let nomor = self.siklus.jumlah_eksekusi();
        if self.batas_blok_perintah.iter().any(|batas| batas.nomor == nomor) {
            return;
        }
        let Some(akhir) = self.motor.tangkap_akhir_blok_perintah(nomor) else {
            return;
        };
        if self.batas_blok_perintah.len() == BATAS_BLOK_PERINTAH {
            self.batas_blok_perintah.pop_front();
        }
        self.batas_blok_perintah.push_back(BatasBlokPerintah { nomor, akhir });
        self.cache_blok_perintah.get_mut().versi = None;
    }
    pub fn jumlah_batas_blok_perintah(&self) -> usize {
        self.batas_blok_perintah.len()
    }
    pub fn rentang_blok_perintah(&self, nomor: u64) -> Option<RentangBlokPerintah> {
        let batas = self.batas_blok_perintah.iter().rev().find(|batas| batas.nomor == nomor)?;
        self.motor.petakan_blok_perintah(nomor, &batas.akhir)
    }
    pub fn blok_perintah_terlihat(&self, tinggi: usize) -> Vec<(u64, Range<usize>)> {
        if tinggi == 0 || self.motor.layar_alternatif_aktif() || self.batas_blok_perintah.is_empty() {
            return Vec::new();
        }
        let versi = self.motor.versi_pemetaan_blok();
        let mut cache = self.cache_blok_perintah.borrow_mut();
        if cache.versi != Some(versi) {
            cache.rentang = self
                .motor
                .petakan_blok_perintah_batch(self.batas_blok_perintah.iter().map(|batas| (batas.nomor, &batas.akhir)));
            cache.versi = Some(versi);
            #[cfg(test)]
            {
                cache.jumlah_pembaruan += 1;
            }
        }
        let tinggi = tinggi.min(self.motor.ukuran().1);
        let offset = self.motor.offset_riwayat();
        cache
            .rentang
            .iter()
            .filter_map(|blok| blok.rentang_terlihat(offset, tinggi).map(|rentang| (blok.nomor, rentang)))
            .collect()
    }
    pub fn tujuan_navigasi_perintah(&self) -> Vec<(u64, usize)> {
        if !self.integrasi_shell_diizinkan {
            return Vec::new();
        }
        self.motor
            .indeks_navigasi_perintah()
            .into_iter()
            .filter(|(nomor, _)| self.siklus.riwayat_eksekusi().any(|rekaman| rekaman.nomor == *nomor))
            .collect()
    }
    pub fn nomor_navigasi_aktif(&self) -> Option<u64> { self.nomor_navigasi_perintah }
    pub fn posisi_navigasi_aktif(&self) -> Option<usize> {
        let nomor = self.nomor_navigasi_perintah?;
        if !self.integrasi_shell_diizinkan || !self.siklus.riwayat_eksekusi().any(|rekaman| rekaman.nomor == nomor) {
            return None;
        }
        self.motor.posisi_navigasi_perintah(nomor)
    }
    pub fn baris_navigasi_terlihat(&self, tinggi: usize) -> Option<usize> {
        let tinggi = tinggi.min(self.motor.ukuran().1);
        if tinggi == 0 {
            return None;
        }
        let posisi = self.posisi_navigasi_aktif()?;
        let baris = posisi.checked_sub(self.motor.indeks_awal_tampilan())?;
        if baris >= tinggi {
            return None;
        }
        Some(baris)
    }
    pub fn batalkan_navigasi_perintah(&mut self) {
        self.nomor_navigasi_perintah = None;
    }
    fn tentukan_navigasi_perintah(&mut self, mundur: bool) -> HasilNavigasiPerintah {
        if !self.integrasi_shell_diizinkan
            || self.motor.layar_alternatif_aktif()
            || self.motor.sinkronisasi_output_aktif()
        {
            return HasilNavigasiPerintah::TidakAda;
        }
        if !mundur && self.nomor_navigasi_perintah.is_none() {
            return HasilNavigasiPerintah::TidakAda;
        }
        let tujuan = self.tujuan_navigasi_perintah();
        if tujuan.is_empty() {
            self.batalkan_navigasi_perintah();
            return HasilNavigasiPerintah::TidakAda;
        }
        let indeks = match self.nomor_navigasi_perintah {
            Some(nomor) => {
                let Some(indeks) = tujuan.iter().position(|(id, _)| *id == nomor) else {
                    self.batalkan_navigasi_perintah();
                    return HasilNavigasiPerintah::TidakAda;
                };
                if mundur { indeks.saturating_sub(1) } else { indeks + 1 }
            }
            None => tujuan.len() - 1,
        };
        let Some((nomor, baris)) = tujuan.get(indeks).copied() else {
            self.batalkan_navigasi_perintah();
            return HasilNavigasiPerintah::KembaliKeBawah;
        };
        self.nomor_navigasi_perintah = Some(nomor);
        HasilNavigasiPerintah::Target(nomor, baris)
    }
    pub fn navigasi_perintah_sebelumnya(&mut self) -> Option<(u64, usize)> {
        match self.tentukan_navigasi_perintah(true) {
            HasilNavigasiPerintah::Target(nomor, baris) => Some((nomor, baris)),
            _ => None,
        }
    }
    pub fn navigasi_perintah_berikutnya(&mut self) -> Option<(u64, usize)> {
        match self.tentukan_navigasi_perintah(false) {
            HasilNavigasiPerintah::Target(nomor, baris) => Some((nomor, baris)),
            _ => None,
        }
    }
    pub fn navigasi_perintah_terpadu(&mut self, mundur: bool) -> bool {
        match self.tentukan_navigasi_perintah(mundur) {
            HasilNavigasiPerintah::Target(_, baris) => {
                if !self.motor.tampilkan_baris(baris) {
                    self.batalkan_navigasi_perintah();
                    return false;
                }
                let offset = isize::try_from(self.motor.offset_riwayat()).unwrap_or(isize::MAX);
                let jumlah_riwayat = self.motor.jumlah_baris_riwayat();
                self.viewport_arsip.kembali_ke_bawah();
                self.viewport_arsip.geser(offset, 0, jumlah_riwayat);
                true
            }
            HasilNavigasiPerintah::KembaliKeBawah => {
                self.motor.kembali_ke_bawah();
                self.viewport_arsip.kembali_ke_bawah();
                true
            }
            HasilNavigasiPerintah::TidakAda => false,
        }
    }
    fn draf_intelligence_diizinkan(&self) -> bool {
        self.integrasi_shell_diizinkan && self.siklus.siap() && !self.motor.layar_alternatif_aktif()
            && self.motor.offset_riwayat() == 0 && self.nomor_navigasi_perintah.is_none() && self.seleksi.rentang().is_none()
    }
    pub fn buka_draf_intelligence(&mut self, sesi: IdSesi, profil: ProfilShell) -> bool {
        self.batal_draf_intelligence();
        if !self.draf_intelligence_diizinkan() { return false; }
        let shell = match profil {
            ProfilShell::WindowsPowerShell | ProfilShell::PowerShell7 => ShellIntelligence::PowerShell,
            ProfilShell::Cmd => ShellIntelligence::Cmd,
            ProfilShell::GitBash => ShellIntelligence::Bash,
        };
        self.draf_intelligence = DrafIntelligence::baru(sesi, shell, self.siklus.jumlah_eksekusi());
        self.draf_intelligence.is_some()
    }
    pub fn batal_draf_intelligence(&mut self) { self.draf_intelligence = None; }
    fn draf_intelligence_aktif(&self, sesi: IdSesi) -> bool {
        self.draf_intelligence_diizinkan() && self.draf_intelligence.as_ref()
            .is_some_and(|draf| draf.cocok(sesi, self.siklus.jumlah_eksekusi()))
    }
    pub fn ubah_draf_intelligence(&mut self, sesi: IdSesi, teks: &str, kursor_byte: usize) -> bool {
        if !self.draf_intelligence_aktif(sesi) { return false; }
        let berhasil = self.draf_intelligence.as_mut().is_some_and(|draf| draf.ubah(teks, kursor_byte));
        if !berhasil { self.batal_draf_intelligence(); }
        berhasil
    }
    pub fn teks_draf_intelligence(&self, sesi: IdSesi) -> Option<&str> {
        if !self.draf_intelligence_aktif(sesi) { return None; }
        self.draf_intelligence.as_ref().map(DrafIntelligence::teks)
    }
    pub fn saran_draf_intelligence(&self, sesi: IdSesi) -> Vec<SaranDrafIntelligence> {
        if !self.draf_intelligence_aktif(sesi) { return Vec::new(); }
        self.draf_intelligence.as_ref().map_or_else(Vec::new, DrafIntelligence::saran)
    }
    pub fn terapkan_saran_draf_intelligence(&mut self, sesi: IdSesi, saran: SaranDrafIntelligence) -> bool {
        if !self.draf_intelligence_aktif(sesi) { return false; }
        self.draf_intelligence.as_mut().is_some_and(|draf| draf.terapkan(saran))
    }
    pub fn integrasi_shell_aktif(&self) -> bool { self.integrasi_shell_aktif }
    pub fn direktori_terakhir(&self) -> Option<&Path> {
        self.integrasi_shell.direktori_terakhir()
    }
    pub fn perintah_selesai_dari_prompt(&self) -> bool {
        self.integrasi_shell_diizinkan
            && !self.integrasi_shell_aktif()
            && self.siklus.berjalan()
            && !self.motor.layar_alternatif_aktif()
            && self.prompt_powershell_terlihat()
    }
    fn prompt_powershell_terlihat(&self) -> bool {
        let Some(indeks_baris_awal) = self.siklus.indeks_baris_awal() else {
            return false;
        };
        let baris = self.layar.baris();
        let Some((indeks, teks)) = baris.iter().enumerate().rev().find(|(_, teks)| !teks.trim().is_empty()) else {
            return false;
        };
        let teks = teks.trim();
        indeks > indeks_baris_awal && teks.starts_with("PS ") && teks.ends_with('>')
    }
    pub fn ubah_ukuran(&mut self, kolom: usize, baris: usize) -> bool {
        self.ubah_ukuran_dengan(kolom, baris, || Ok::<(), std::convert::Infallible>(())).unwrap()
    }
    pub fn ubah_ukuran_dengan<E>(
        &mut self,
        kolom: usize,
        baris: usize,
        terapkan_pty: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        let berhasil = self.motor.ubah_ukuran_dengan(kolom, baris, terapkan_pty)?;
        if berhasil {
            self.layar.ubah_tinggi(baris.max(1));
        }
        Ok(berhasil)
    }
    pub fn ubah_ukuran_pty_dengan<E>(
        &mut self,
        kolom: usize,
        baris: usize,
        terapkan_pty: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        let berhasil = self.motor.ubah_ukuran_pty_dengan(kolom, baris, terapkan_pty)?;
        if berhasil {
            self.layar.ubah_tinggi(baris.max(1));
        }
        Ok(berhasil)
    }
}

#[cfg(test)]
mod pengujian_output_bertahap {
    use super::*;
    fn buat_keadaan() -> KeadaanSesi {
        KeadaanSesi::baru_dengan_pengaturan(40, 3, false, Some(100))
    }
    #[test]
    fn potongan_output_mempertahankan_tampilan_terminal() {
        let keluaran = "Baris pertama\r\n\
             Terminal 日本語 ✓\r\n\
             \x1b[31mTeks merah\x1b[0m\r\n\
             Baris terakhir\r\n";
        let data = keluaran.as_bytes();
        let mut keadaan_penuh = buat_keadaan();
        keadaan_penuh.terima(data);
        for ukuran_potongan in [1, 2, 3, 7, 64] {
            let mut keadaan_bertahap = buat_keadaan();
            for potongan in data.chunks(ukuran_potongan) {
                keadaan_bertahap.terima(potongan);
            }
            assert_eq!(keadaan_bertahap.motor.semua_baris(), keadaan_penuh.motor.semua_baris());
            assert_eq!(keadaan_bertahap.motor.posisi_kursor(), keadaan_penuh.motor.posisi_kursor());
            assert_eq!(keadaan_bertahap.motor.jumlah_baris_riwayat(), keadaan_penuh.motor.jumlah_baris_riwayat());
        }
    }
    #[test]
    fn potongan_output_mempertahankan_penanda_shell() {
        let data = b"\x1b]133;A\x07\
                     PS E:\\>\x1b]133;B\x07\
                     Get-Date\r\n\
                     \x1b]133;C\x07\
                     Hasil\r\n\
                     \x1b]133;D;0\x07";
        let mut keadaan_penuh = buat_keadaan();
        let penanda_penuh = keadaan_penuh.terima(data);
        assert!(!penanda_penuh.is_empty());
        for ukuran_potongan in [1, 2, 5, 16] {
            let mut keadaan_bertahap = buat_keadaan();
            let mut penanda_bertahap = Vec::new();
            for potongan in data.chunks(ukuran_potongan) {
                penanda_bertahap.extend(keadaan_bertahap.terima(potongan));
            }
            assert_eq!(penanda_bertahap, penanda_penuh);
            assert_eq!(keadaan_bertahap.motor.semua_baris(), keadaan_penuh.motor.semua_baris());
        }
    }
}

#[cfg(test)]
mod pengujian_statistik_arsip {
    use super::KeadaanSesi;
    #[test]
    fn sesi_lokal_dan_ssh_memulai_statistik_terpisah() {
        let lokal = KeadaanSesi::baru_dengan_pengaturan(40, 5, false, Some(100));
        let ssh = KeadaanSesi::baru_untuk_ssh(40, 5, Some(100));
        assert_eq!(lokal.statistik_arsip.jumlah_baris_sesi_ini(), 0);
        assert_eq!(ssh.statistik_arsip.jumlah_baris_sesi_ini(), 0);
        assert_eq!(lokal.viewport_arsip.offset(), 0);
        assert_eq!(ssh.viewport_arsip.offset(), 0);
    }
    #[test]
    fn konfirmasi_dan_viewport_tidak_bocor_antar_sesi() {
        let mut pertama = KeadaanSesi::baru(40, 5);
        let kedua = KeadaanSesi::baru(40, 5);
        pertama.catat_arsip_tersimpan(4).unwrap();
        pertama.viewport_arsip.geser(3, 4, 10);
        assert_eq!(pertama.statistik_arsip.jumlah_baris_sesi_ini(), 4);
        assert_eq!(pertama.statistik_arsip.generasi(), 1);
        assert_eq!(pertama.viewport_arsip.offset(), 3);
        assert_eq!(kedua.statistik_arsip.jumlah_baris_sesi_ini(), 0);
        assert_eq!(kedua.statistik_arsip.generasi(), 0);
        assert_eq!(kedua.viewport_arsip.offset(), 0);
    }
}

#[cfg(test)]
mod pengujian_metadata_arsip {
    use super::KeadaanSesi;
    #[test]
    fn viewport_menggabungkan_arsip_disk_dan_layar_aktif() {
        let mut keadaan = KeadaanSesi::baru(40, 3);
        assert!(keadaan.rentang_viewport_arsip().is_none());
        assert!(keadaan.sinkronkan_jumlah_baris_arsip(3).unwrap());
        keadaan.viewport_arsip.geser(2, 3, 0);
        let rentang = keadaan.rentang_viewport_arsip().unwrap();
        assert_eq!(rentang.arsip, 1..3);
        assert_eq!(rentang.riwayat, 0..0);
        assert_eq!(rentang.layar, 0..1);
    }
    #[test]
    fn konfirmasi_baru_mewajibkan_sinkronisasi_ulang() {
        let mut keadaan = KeadaanSesi::baru(40, 3);
        keadaan.sinkronkan_jumlah_baris_arsip(5).unwrap();
        assert!(keadaan.rentang_viewport_arsip().is_some());
        keadaan.catat_arsip_tersimpan(2).unwrap();
        assert!(keadaan.rentang_viewport_arsip().is_none());
        assert_eq!(keadaan.statistik_arsip.jumlah_baris_sesi_ini(), 2);
    }
}

#[cfg(test)]
mod pengujian_batas_grid {
    use super::*;
    #[test]
    fn batas_penanda_diambil_sebelum_output_berikutnya() {
        let mut keadaan = KeadaanSesi::baru(40, 8);
        let hasil = keadaan.terima(
            b"\x1b]133;A\x07PS C:\\> \
              \x1b]133;B\x07Get-Date\r\n\
              \x1b]133;C\x07hasil\r\n\
              \x1b]133;D;0\x07PS C:\\> ",
        );
        assert_eq!(
            hasil,
            vec![
                PenandaShell::AwalPrompt,
                PenandaShell::AwalInput,
                PenandaShell::AwalKeluaran,
                PenandaShell::PerintahSelesai(Some(0)),
            ]
        );
        assert_eq!(
            keadaan.posisi_penanda_terakhir(),
            &[
                PosisiPenandaShell { penanda: PenandaShell::AwalPrompt, posisi: Some((0, 0)) },
                PosisiPenandaShell { penanda: PenandaShell::AwalInput, posisi: Some((0, 8)) },
                PosisiPenandaShell { penanda: PenandaShell::AwalKeluaran, posisi: Some((1, 0)) },
                PosisiPenandaShell { penanda: PenandaShell::PerintahSelesai(Some(0)), posisi: Some((2, 0)) },
            ]
        );
        assert_eq!(keadaan.motor.posisi_kursor(), (2, 8));
    }
    #[test]
    fn penanda_terfragmentasi_mengambil_posisi_yang_benar() {
        let mut keadaan = KeadaanSesi::baru(40, 8);
        keadaan.terima(b"hasil\r\n\x1b]133;");
        assert!(keadaan.posisi_penanda_terakhir().is_empty());
        keadaan.terima(b"D;7\x07PS C:\\> ");
        assert_eq!(
            keadaan.posisi_penanda_terakhir(),
            &[PosisiPenandaShell { penanda: PenandaShell::PerintahSelesai(Some(7)), posisi: Some((1, 0)) }]
        );
        assert_eq!(keadaan.motor.posisi_kursor(), (1, 8));
    }
    #[test]
    fn batas_tetap_sama_pada_berbagai_ukuran_potongan() {
        let data = b"\x1b]133;A\x07PS C:\\> \
                     \x1b]133;B\x07echo test\r\n\
                     \x1b]133;C\x07test\r\n\
                     \x1b]133;D;0\x07";
        let mut penuh = KeadaanSesi::baru(40, 8);
        penuh.terima(data);
        let batas = penuh.posisi_penanda_terakhir().to_vec();
        for ukuran in [1, 2, 3, 7, 16, 64] {
            let mut bertahap = KeadaanSesi::baru(40, 8);
            let mut hasil = Vec::new();
            for potongan in data.chunks(ukuran) {
                bertahap.terima(potongan);
                hasil.extend_from_slice(bertahap.posisi_penanda_terakhir());
            }
            assert_eq!(hasil, batas);
            assert_eq!(bertahap.motor.semua_baris(), penuh.motor.semua_baris());
        }
    }
    #[test]
    fn sesi_ssh_tidak_mencatat_batas_shell() {
        let mut keadaan = KeadaanSesi::baru_untuk_ssh(40, 8, Some(100));
        let hasil = keadaan.terima(b"\x1b]133;A\x07remote");
        assert!(hasil.is_empty());
        assert!(keadaan.posisi_penanda_terakhir().is_empty());
        assert!(!keadaan.integrasi_shell_aktif());
        assert_eq!(keadaan.motor.baris_layar()[0], "remote");
    }
    #[test]
    fn layar_alternatif_tidak_menghasilkan_koordinat_batas() {
        let mut keadaan = KeadaanSesi::baru(40, 8);
        keadaan.terima(b"\x1b[?1049h\x1b]133;C\x07");
        assert_eq!(
            keadaan.posisi_penanda_terakhir(),
            &[PosisiPenandaShell { penanda: PenandaShell::AwalKeluaran, posisi: None }]
        );
    }
    #[test]
    fn output_biasa_membersihkan_snapshot_penanda_terakhir() {
        let mut keadaan = KeadaanSesi::baru(40, 8);
        keadaan.terima(b"\x1b]133;A\x07");
        assert_eq!(keadaan.posisi_penanda_terakhir().len(), 1);
        keadaan.terima(b"PS C:\\> ");
        assert!(keadaan.posisi_penanda_terakhir().is_empty());
        assert_eq!(keadaan.motor.baris_layar()[0], "PS C:\\>");
    }
    #[test]
    fn synchronized_output_tidak_menghasilkan_batas_palsu() {
        let mut keadaan = KeadaanSesi::baru(40, 8);
        keadaan.terima(b"\x1b[?2026hhasil\r\n\x1b]133;D;0\x07");
        assert_eq!(
            keadaan.posisi_penanda_terakhir(),
            &[PosisiPenandaShell { penanda: PenandaShell::PerintahSelesai(Some(0)), posisi: None }]
        );
        keadaan.terima(b"\x1b[?2026l");
        assert!(keadaan.motor.posisi_batas_shell().is_some());
    }
}

#[cfg(test)]
mod pengujian_asosiasi_blok_perintah {
    use std::time::Instant;
    use super::*;
    fn mulai_perintah(keadaan: &mut KeadaanSesi) -> u64 {
        keadaan.terima(b"\x1b]133;A\x07PS C:\\> Get-Date");
        assert!(keadaan.siklus.mulai(0, Instant::now()));
        let nomor = keadaan.siklus.jumlah_eksekusi();
        assert!(keadaan.motor.tandai_baris_eksekusi(nomor));
        nomor
    }
    #[test]
    fn osc_d_mencatat_batas_sebelum_prompt_baru() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(
            b"\r\noutput pertama\r\noutput kedua\r\n\
              \x1b]133;D;0\x07\x1b]133;A\x07PS C:\\> ",
        );
        let blok = keadaan.rentang_blok_perintah(nomor).unwrap();
        assert_eq!(blok.awal, 0);
        assert_eq!(blok.akhir, 2);
        assert_eq!(blok.rentang_output(), 1..=2);
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 1);
    }
    #[test]
    fn baris_kosong_sebelum_prompt_tidak_menjadi_batas_akhir() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(
            b"\r\noutput\r\n\r\n\
              \x1b]133;D;0\x07\x1b]133;A\x07PS C:\\> ",
        );
        let blok = keadaan.rentang_blok_perintah(nomor).unwrap();
        assert_eq!(blok.akhir, 1);
    }
    #[test]
    fn perintah_tanpa_output_tidak_mencatat_blok() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(
            b"\r\n\x1b]133;D;0\x07\
              \x1b]133;A\x07PS C:\\> ",
        );
        assert!(keadaan.rentang_blok_perintah(nomor).is_none());
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 0);
    }
    #[test]
    fn penyelesaian_tanpa_eksekusi_aktif_diabaikan() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        keadaan.terima(b"output\r\n\x1b]133;D;0\x07");
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 0);
    }
    #[test]
    fn penanda_d_terfragmentasi_tetap_mencatat_blok() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(b"\r\noutput\r\n\x1b]133;");
        keadaan.terima(b"D;7");
        keadaan.terima(b"\x07PS C:\\> ");
        let blok = keadaan.rentang_blok_perintah(nomor).unwrap();
        assert_eq!(blok.rentang_output(), 1..=1);
    }
    #[test]
    fn beberapa_penanda_d_dalam_satu_potongan_tidak_menimpa_batas() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(
            b"\r\noutput\r\n\x1b]133;D;0\x07\
              teks tambahan\r\n\x1b]133;D;0\x07",
        );
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 1);
        let blok = keadaan.rentang_blok_perintah(nomor).unwrap();
        assert_eq!(blok.akhir, 1);
    }
    #[test]
    fn penyelesaian_pertama_tanpa_output_tidak_diganti_penanda_berikutnya() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(
            b"\r\n\x1b]133;D;0\x07\
              teks tambahan\r\n\x1b]133;D;0\x07",
        );
        assert!(keadaan.rentang_blok_perintah(nomor).is_none());
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 0);
    }
    #[test]
    fn batas_dengan_kursor_di_tengah_baris_ditolak() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(b"\r\noutput\x1b]133;D;0\x07");
        assert!(keadaan.rentang_blok_perintah(nomor).is_none());
    }
    #[test]
    fn batas_pada_layar_alternatif_ditolak() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(b"\x1b[?1049houtput\r\n\x1b]133;D;0\x07");
        assert!(keadaan.rentang_blok_perintah(nomor).is_none());
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 0);
    }
    #[test]
    fn synchronized_output_tidak_membuat_batas_palsu() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(b"\x1b[?2026h\r\noutput\r\n\x1b]133;D;0\x07");
        assert!(keadaan.rentang_blok_perintah(nomor).is_none());
        keadaan.terima(b"\x1b[?2026l");
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 0);
    }
    #[test]
    fn batas_otomatis_mengikuti_scroll_grid() {
        let mut keadaan = KeadaanSesi::baru(60, 4);
        let nomor = mulai_perintah(&mut keadaan);
        keadaan.terima(b"\r\noutput\r\n\x1b]133;D;0\x07");
        assert!(keadaan.siklus.selesai_dengan_kode(Instant::now(), Some(0),));
        keadaan.terima(b"A\r\nB\r\nC");
        let blok = keadaan.rentang_blok_perintah(nomor).unwrap();
        assert_eq!(blok.akhir - blok.awal, 1);
        assert!(blok.awal < 0);
    }
    #[test]
    fn metadata_blok_terisolasi_antar_sesi() {
        let mut pertama = KeadaanSesi::baru(60, 10);
        let kedua = KeadaanSesi::baru(60, 10);
        let nomor = mulai_perintah(&mut pertama);
        pertama.terima(b"\r\noutput\r\n\x1b]133;D;0\x07");
        assert!(pertama.rentang_blok_perintah(nomor).is_some());
        assert!(kedua.rentang_blok_perintah(nomor).is_none());
        assert_eq!(kedua.jumlah_batas_blok_perintah(), 0);
    }
}

#[cfg(test)]
mod pengujian_cache_blok_perintah {
    use std::time::Instant;
    use super::*;
    fn tambah_blok(keadaan: &mut KeadaanSesi) -> u64 {
        keadaan.terima(b"\x1b]133;A\x07PS C:\\> echo test");
        assert!(keadaan.siklus.mulai(0, Instant::now()));
        let nomor = keadaan.siklus.jumlah_eksekusi();
        assert!(keadaan.motor.tandai_baris_eksekusi(nomor));
        keadaan.terima(b"\r\noutput\r\n\x1b]133;D;0\x07");
        assert!(keadaan.siklus.selesai_dengan_kode(Instant::now(), Some(0),));
        nomor
    }
    fn jumlah_pembaruan(keadaan: &KeadaanSesi) -> usize {
        keadaan.cache_blok_perintah.borrow().jumlah_pembaruan
    }
    #[test]
    fn cache_digunakan_ulang_tanpa_perubahan_grid() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        let nomor = tambah_blok(&mut keadaan);
        for _ in 0..20 {
            assert_eq!(keadaan.blok_perintah_terlihat(8), vec![(nomor, 1..2)]);
        }
        assert_eq!(jumlah_pembaruan(&keadaan), 1);
    }
    #[test]
    fn output_baru_membatalkan_cache() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        tambah_blok(&mut keadaan);
        keadaan.blok_perintah_terlihat(8);
        assert_eq!(jumlah_pembaruan(&keadaan), 1);
        keadaan.terima(b"output tambahan");
        keadaan.blok_perintah_terlihat(8);
        assert_eq!(jumlah_pembaruan(&keadaan), 2);
    }
    #[test]
    fn scroll_viewport_tidak_memindai_ulang_grid() {
        let mut keadaan = KeadaanSesi::baru(60, 4);
        let nomor = tambah_blok(&mut keadaan);
        keadaan.terima(b"A\r\nB\r\nC");
        keadaan.blok_perintah_terlihat(4);
        let sebelum = jumlah_pembaruan(&keadaan);
        keadaan.motor.geser_riwayat(2);
        assert_eq!(keadaan.blok_perintah_terlihat(4), vec![(nomor, 1..2)]);
        assert_eq!(jumlah_pembaruan(&keadaan), sebelum);
    }
    #[test]
    fn penambahan_blok_membatalkan_cache() {
        let mut keadaan = KeadaanSesi::baru(60, 10);
        let pertama = tambah_blok(&mut keadaan);
        assert_eq!(keadaan.blok_perintah_terlihat(10), vec![(pertama, 1..2)]);
        let kedua = tambah_blok(&mut keadaan);
        assert_eq!(keadaan.blok_perintah_terlihat(10), vec![(pertama, 1..2), (kedua, 3..4)]);
        assert_eq!(jumlah_pembaruan(&keadaan), 2);
    }
    #[test]
    fn resize_membatalkan_cache() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        tambah_blok(&mut keadaan);
        keadaan.blok_perintah_terlihat(8);
        keadaan.ubah_ukuran(50, 8);
        keadaan.blok_perintah_terlihat(8);
        assert_eq!(jumlah_pembaruan(&keadaan), 2);
    }
    #[test]
    fn penghapusan_grid_tidak_mempertahankan_rentang_lama() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        tambah_blok(&mut keadaan);
        assert_eq!(keadaan.blok_perintah_terlihat(8).len(), 1);
        keadaan.terima(b"\x1b[2J\x1b[3J");
        assert!(keadaan.blok_perintah_terlihat(8).is_empty());
        assert_eq!(jumlah_pembaruan(&keadaan), 2);
    }
    #[test]
    fn alternate_screen_tidak_menggunakan_cache_utama() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        let nomor = tambah_blok(&mut keadaan);
        keadaan.blok_perintah_terlihat(8);
        keadaan.terima(b"\x1b[?1049h");
        assert!(keadaan.blok_perintah_terlihat(8).is_empty());
        assert_eq!(jumlah_pembaruan(&keadaan), 1);
        keadaan.terima(b"\x1b[?1049l");
        assert_eq!(keadaan.blok_perintah_terlihat(8), vec![(nomor, 1..2)]);
        assert_eq!(jumlah_pembaruan(&keadaan), 2);
    }
    #[test]
    fn tinggi_viewport_dapat_berubah_tanpa_pembaruan_cache() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        let nomor = tambah_blok(&mut keadaan);
        assert_eq!(keadaan.blok_perintah_terlihat(8), vec![(nomor, 1..2)]);
        assert!(keadaan.blok_perintah_terlihat(1).is_empty());
        assert!(keadaan.blok_perintah_terlihat(0).is_empty());
        assert_eq!(keadaan.blok_perintah_terlihat(2), vec![(nomor, 1..2)]);
        assert_eq!(jumlah_pembaruan(&keadaan), 1);
    }
    #[test]
    fn cache_tidak_bocor_antar_sesi() {
        let mut pertama = KeadaanSesi::baru(60, 8);
        let kedua = KeadaanSesi::baru(60, 8);
        tambah_blok(&mut pertama);
        assert_eq!(pertama.blok_perintah_terlihat(8).len(), 1);
        assert!(kedua.blok_perintah_terlihat(8).is_empty());
        assert_eq!(jumlah_pembaruan(&pertama), 1);
        assert_eq!(jumlah_pembaruan(&kedua), 0);
    }
    #[test]
    fn sesi_tanpa_blok_tidak_membuat_cache() {
        let mut keadaan = KeadaanSesi::baru(60, 8);
        keadaan.terima(b"output biasa\r\n");
        assert!(keadaan.blok_perintah_terlihat(8).is_empty());
        assert_eq!(jumlah_pembaruan(&keadaan), 0);
    }
}

#[cfg(test)]
mod pengujian_state_navigasi_perintah {
    use std::time::Instant;
    use super::*;
    fn tambah_perintah(keadaan: &mut KeadaanSesi) -> u64 {
        keadaan.terima(b"PS C:> echo test");
        let waktu = Instant::now();
        assert!(keadaan.siklus.mulai(0, waktu));
        let nomor = keadaan.siklus.jumlah_eksekusi();
        assert!(keadaan.motor.tandai_baris_eksekusi(nomor));
        keadaan.terima(b"\r\noutput\r\n");
        assert!(keadaan.siklus.selesai_dengan_kode(waktu, Some(0),));
        nomor
    }
    fn buat_keadaan() -> KeadaanSesi {
        let mut keadaan = KeadaanSesi::baru(60, 12);
        for _ in 0..3 {
            tambah_perintah(&mut keadaan);
        }
        keadaan
    }
    #[test]
    fn previous_pertama_memilih_perintah_terakhir() {
        let mut keadaan = buat_keadaan();
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), Some((3, 4)));
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
    }
    #[test]
    fn previous_berulang_mengikuti_urutan_grid() {
        let mut keadaan = buat_keadaan();
        for target in [(3, 4), (2, 2), (1, 0)] {
            assert_eq!(keadaan.navigasi_perintah_sebelumnya(), Some(target));
        }
    }
    #[test]
    fn previous_tidak_melewati_perintah_tertua() {
        let mut keadaan = buat_keadaan();
        for _ in 0..10 {
            keadaan.navigasi_perintah_sebelumnya();
        }
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(1));
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), Some((1, 0)));
    }
    #[test]
    fn next_mengikuti_perintah_yang_lebih_baru() {
        let mut keadaan = buat_keadaan();
        for _ in 0..3 {
            keadaan.navigasi_perintah_sebelumnya();
        }
        assert_eq!(keadaan.navigasi_perintah_berikutnya(), Some((2, 2)));
        assert_eq!(keadaan.navigasi_perintah_berikutnya(), Some((3, 4)));
    }
    #[test]
    fn next_pada_perintah_terakhir_menghapus_target() {
        let mut keadaan = buat_keadaan();
        keadaan.navigasi_perintah_sebelumnya();
        assert_eq!(keadaan.navigasi_perintah_berikutnya(), None);
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
    }
    #[test]
    fn next_tanpa_target_tidak_memilih_perintah() {
        let mut keadaan = buat_keadaan();
        assert_eq!(keadaan.navigasi_perintah_berikutnya(), None);
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
    }
    #[test]
    fn sesi_kosong_tidak_memiliki_target_navigasi() {
        let mut keadaan = KeadaanSesi::baru(60, 12);
        assert!(keadaan.tujuan_navigasi_perintah().is_empty());
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), None);
        assert_eq!(keadaan.navigasi_perintah_berikutnya(), None);
    }
    #[test]
    fn pembatalan_menghapus_target_navigasi() {
        let mut keadaan = buat_keadaan();
        keadaan.navigasi_perintah_sebelumnya();
        keadaan.batalkan_navigasi_perintah();
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
        assert_eq!(keadaan.posisi_navigasi_aktif(), None);
    }
    #[test]
    fn target_yang_terhapus_tidak_diganti_secara_otomatis() {
        let mut keadaan = buat_keadaan();
        keadaan.navigasi_perintah_sebelumnya();
        keadaan.terima(b"\x1b[2J\x1b[3J");
        assert_eq!(keadaan.posisi_navigasi_aktif(), None);
        tambah_perintah(&mut keadaan);
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), None);
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
        assert_eq!(keadaan.navigasi_perintah_sebelumnya().map(|(nomor, _)| nomor), Some(4));
    }
    #[test]
    fn target_mengikuti_posisi_grid_terbaru() {
        let mut keadaan = buat_keadaan();
        keadaan.navigasi_perintah_sebelumnya();
        assert_eq!(keadaan.posisi_navigasi_aktif(), Some(4));
        keadaan.terima(b"A\r\nB\r\nC\r\nD\r\nE\r\nF\r\nG\r\nH");
        let posisi =
            keadaan.tujuan_navigasi_perintah().into_iter().find(|(nomor, _)| *nomor == 3).map(|(_, baris)| baris);
        assert_eq!(keadaan.posisi_navigasi_aktif(), posisi);
        assert!(posisi.is_some());
    }
    #[test]
    fn penanda_tanpa_rekaman_lifecycle_ditolak() {
        let mut keadaan = KeadaanSesi::baru(60, 12);
        keadaan.terima(b"PS C:> echo test");
        assert!(keadaan.motor.tandai_baris_eksekusi(99));
        assert_eq!(keadaan.motor.indeks_navigasi_perintah(), vec![(99, 0)]);
        assert!(keadaan.tujuan_navigasi_perintah().is_empty());
    }
    #[test]
    fn perintah_tanpa_output_tetap_menjadi_target() {
        let mut keadaan = KeadaanSesi::baru(60, 12);
        keadaan.terima(b"PS C:> Start-Sleep 5");
        let waktu = Instant::now();
        assert!(keadaan.siklus.mulai(0, waktu));
        assert!(keadaan.motor.tandai_baris_eksekusi(1));
        keadaan.terima(b"\r\n");
        assert!(keadaan.siklus.selesai_dengan_kode(waktu, Some(0),));
        assert_eq!(keadaan.jumlah_batas_blok_perintah(), 0);
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), Some((1, 0)));
    }
    #[test]
    fn alternate_screen_tidak_mengubah_target_utama() {
        let mut keadaan = buat_keadaan();
        keadaan.navigasi_perintah_sebelumnya();
        keadaan.terima(b"\x1b[?1049h");
        assert!(keadaan.tujuan_navigasi_perintah().is_empty());
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), None);
        assert_eq!(keadaan.navigasi_perintah_berikutnya(), None);
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
        keadaan.terima(b"\x1b[?1049l");
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), Some((2, 2)));
    }
    #[test]
    fn sesi_ssh_tidak_mengaktifkan_navigasi() {
        let mut keadaan = KeadaanSesi::baru_untuk_ssh(60, 12, None);
        tambah_perintah(&mut keadaan);
        assert!(keadaan.tujuan_navigasi_perintah().is_empty());
        assert_eq!(keadaan.navigasi_perintah_sebelumnya(), None);
    }
    #[test]
    fn state_navigasi_terisolasi_antar_sesi() {
        let mut pertama = buat_keadaan();
        let mut kedua = buat_keadaan();
        pertama.navigasi_perintah_sebelumnya();
        pertama.navigasi_perintah_sebelumnya();
        assert_eq!(pertama.nomor_navigasi_aktif(), Some(2));
        assert_eq!(kedua.nomor_navigasi_aktif(), None);
        kedua.navigasi_perintah_sebelumnya();
        assert_eq!(pertama.nomor_navigasi_aktif(), Some(2));
        assert_eq!(kedua.nomor_navigasi_aktif(), Some(3));
    }
    #[test]
    fn navigasi_state_tidak_mengubah_grid_atau_viewport() {
        let mut keadaan = buat_keadaan();
        let teks = keadaan.motor.semua_baris();
        let generasi = keadaan.motor.generasi_riwayat();
        let kursor = keadaan.motor.posisi_kursor();
        let offset = keadaan.motor.offset_riwayat();
        keadaan.navigasi_perintah_sebelumnya();
        keadaan.navigasi_perintah_sebelumnya();
        keadaan.navigasi_perintah_berikutnya();
        assert_eq!(keadaan.motor.semua_baris(), teks);
        assert_eq!(keadaan.motor.generasi_riwayat(), generasi);
        assert_eq!(keadaan.motor.posisi_kursor(), kursor);
        assert_eq!(keadaan.motor.offset_riwayat(), offset);
    }
}

#[cfg(test)]
mod pengujian_navigasi_viewport_terpadu {
    use std::time::Instant;
    use super::*;
    fn buat_keadaan(tinggi: usize) -> KeadaanSesi {
        let mut keadaan = KeadaanSesi::baru(60, tinggi);
        for _ in 0..3 {
            keadaan.terima(b"PS C:> echo test");
            let waktu = Instant::now();
            assert!(keadaan.siklus.mulai(0, waktu));
            let nomor = keadaan.siklus.jumlah_eksekusi();
            assert!(keadaan.motor.tandai_baris_eksekusi(nomor));
            keadaan.terima(b"\r\noutput\r\n");
            assert!(keadaan.siklus.selesai_dengan_kode(waktu, Some(0),));
        }
        keadaan
    }
    fn target_terlihat(keadaan: &KeadaanSesi) -> bool {
        let Some(baris) = keadaan.posisi_navigasi_aktif() else {
            return false;
        };
        let awal = keadaan.motor.indeks_awal_tampilan();
        let akhir = awal.saturating_add(keadaan.motor.ukuran().1);
        (awal..akhir).contains(&baris)
    }
    #[test]
    fn previous_menampilkan_perintah_di_riwayat_ram() {
        let mut keadaan = buat_keadaan(3);
        assert!(keadaan.motor.jumlah_baris_riwayat() > 0);
        for nomor in [3, 2, 1] {
            assert!(keadaan.navigasi_perintah_terpadu(true));
            assert_eq!(keadaan.nomor_navigasi_aktif(), Some(nomor));
            assert!(target_terlihat(&keadaan));
        }
        assert!(keadaan.motor.offset_riwayat() > 0);
        assert_eq!(keadaan.viewport_arsip.offset(), keadaan.motor.offset_riwayat());
    }
    #[test]
    fn next_menampilkan_perintah_lebih_baru() {
        let mut keadaan = buat_keadaan(3);
        for _ in 0..3 {
            assert!(keadaan.navigasi_perintah_terpadu(true));
        }
        for nomor in [2, 3] {
            assert!(keadaan.navigasi_perintah_terpadu(false));
            assert_eq!(keadaan.nomor_navigasi_aktif(), Some(nomor));
            assert!(target_terlihat(&keadaan));
        }
    }
    #[test]
    fn next_terakhir_mengembalikan_kedua_viewport_ke_bawah() {
        let mut keadaan = buat_keadaan(3);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        keadaan.motor.geser_riwayat(1);
        assert!(keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
        assert_eq!(keadaan.motor.offset_riwayat(), 0);
        assert_eq!(keadaan.viewport_arsip.offset(), 0);
    }
    #[test]
    fn target_yang_sudah_terlihat_tidak_menggeser_motor() {
        let mut keadaan = buat_keadaan(12);
        let offset = keadaan.motor.offset_riwayat();
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.motor.offset_riwayat(), offset);
        assert!(target_terlihat(&keadaan));
    }
    #[test]
    fn navigasi_dari_disk_mengembalikan_viewport_ke_ram() {
        let mut keadaan = buat_keadaan(3);
        let jumlah_ram = keadaan.motor.jumlah_baris_riwayat();
        keadaan.sinkronkan_jumlah_baris_arsip(100).unwrap();
        keadaan.viewport_arsip.geser(100, 100, jumlah_ram);
        keadaan.motor.geser_riwayat(isize::MAX);
        assert!(keadaan.viewport_arsip.membutuhkan_arsip(100, jumlah_ram,));
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert!(!keadaan.viewport_arsip.membutuhkan_arsip(100, jumlah_ram,));
        assert_eq!(keadaan.viewport_arsip.offset(), keadaan.motor.offset_riwayat());
        assert!(target_terlihat(&keadaan));
        assert_eq!(keadaan.statistik_arsip.jumlah_baris_tersedia(), Some(100));
    }
    #[test]
    fn next_tanpa_target_tidak_memindahkan_viewport() {
        let mut keadaan = buat_keadaan(3);
        keadaan.motor.geser_riwayat(1);
        keadaan.viewport_arsip.geser(1, 0, keadaan.motor.jumlah_baris_riwayat());
        let offset_motor = keadaan.motor.offset_riwayat();
        let offset_arsip = keadaan.viewport_arsip.offset();
        assert!(!keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.motor.offset_riwayat(), offset_motor);
        assert_eq!(keadaan.viewport_arsip.offset(), offset_arsip);
    }
    #[test]
    fn sinkronisasi_buffer_kosong_mempertahankan_target() {
        let mut keadaan = buat_keadaan(3);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        let nomor = keadaan.nomor_navigasi_aktif();
        let offset = keadaan.motor.offset_riwayat();
        keadaan.terima(b"\x1b[?2026h");
        assert!(!keadaan.navigasi_perintah_terpadu(true));
        assert!(!keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.nomor_navigasi_aktif(), nomor);
        assert_eq!(keadaan.motor.offset_riwayat(), offset);
        keadaan.terima(b"\x1b[?2026l");
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(2));
        assert!(target_terlihat(&keadaan));
    }
    #[test]
    fn sinkronisasi_buffer_terisi_mempertahankan_target() {
        let mut keadaan = buat_keadaan(3);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        keadaan.terima(b"\x1b[?2026h");
        keadaan.terima(b"output tertunda");
        assert!(!keadaan.navigasi_perintah_terpadu(true));
        assert!(!keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
        keadaan.terima(b"\x1b[?2026l");
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(2));
    }
    #[test]
    fn target_hilang_tidak_dianggap_perintah_kembali_ke_bawah() {
        let mut keadaan = buat_keadaan(3);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        keadaan.terima(b"\x1b[2J\x1b[3J");
        keadaan.sinkronkan_jumlah_baris_arsip(100).unwrap();
        keadaan.viewport_arsip.geser(10, 100, keadaan.motor.jumlah_baris_riwayat());
        let offset = keadaan.viewport_arsip.offset();
        assert!(!keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.nomor_navigasi_aktif(), None);
        assert_eq!(keadaan.viewport_arsip.offset(), offset);
    }
    #[test]
    fn alternate_screen_tidak_mengambil_alih_viewport() {
        let mut keadaan = buat_keadaan(3);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        keadaan.terima(b"\x1b[?1049h");
        let offset = keadaan.motor.offset_riwayat();
        assert!(!keadaan.navigasi_perintah_terpadu(true));
        assert!(!keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
        assert_eq!(keadaan.motor.offset_riwayat(), offset);
        keadaan.terima(b"\x1b[?1049l");
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(2));
    }
    #[test]
    fn navigasi_tidak_mengubah_isi_grid_kursor_atau_generasi() {
        let mut keadaan = buat_keadaan(3);
        let teks = keadaan.motor.semua_baris();
        let generasi = keadaan.motor.generasi_riwayat();
        let versi = keadaan.motor.versi_pemetaan_blok();
        let kursor = keadaan.motor.posisi_kursor();
        for _ in 0..3 {
            assert!(keadaan.navigasi_perintah_terpadu(true));
        }
        for _ in 0..3 {
            assert!(keadaan.navigasi_perintah_terpadu(false));
        }
        assert_eq!(keadaan.motor.semua_baris(), teks);
        assert_eq!(keadaan.motor.generasi_riwayat(), generasi);
        assert_eq!(keadaan.motor.versi_pemetaan_blok(), versi);
        assert_eq!(keadaan.motor.posisi_kursor(), kursor);
    }
    #[test]
    fn viewport_navigasi_terisolasi_antar_sesi() {
        let mut pertama = buat_keadaan(3);
        let kedua = buat_keadaan(3);
        let offset_kedua = kedua.motor.offset_riwayat();
        for _ in 0..3 {
            assert!(pertama.navigasi_perintah_terpadu(true));
        }
        assert_eq!(pertama.nomor_navigasi_aktif(), Some(1));
        assert!(pertama.motor.offset_riwayat() > 0);
        assert_eq!(kedua.nomor_navigasi_aktif(), None);
        assert_eq!(kedua.motor.offset_riwayat(), offset_kedua);
        assert_eq!(kedua.viewport_arsip.offset(), 0);
    }
}

#[cfg(test)]
mod pengujian_pemetaan_highlight_navigasi {
    use std::time::Instant;
    use super::*;
    fn buat_keadaan(tinggi: usize) -> KeadaanSesi {
        let mut keadaan = KeadaanSesi::baru(60, tinggi);
        for _ in 0..3 {
            keadaan.terima(b"PS C:> echo test");
            let waktu = Instant::now();
            assert!(keadaan.siklus.mulai(0, waktu));
            let nomor = keadaan.siklus.jumlah_eksekusi();
            assert!(keadaan.motor.tandai_baris_eksekusi(nomor));
            keadaan.terima(b"\r\noutput\r\n");
            assert!(keadaan.siklus.selesai_dengan_kode(waktu, Some(0),));
        }
        keadaan
    }
    #[test]
    fn tanpa_target_tidak_ada_highlight() {
        let keadaan = buat_keadaan(12);
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
    }
    #[test]
    fn highlight_mengikuti_previous_dan_next() {
        let mut keadaan = buat_keadaan(12);
        for baris in [4, 2, 0] {
            assert!(keadaan.navigasi_perintah_terpadu(true));
            assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(baris));
        }
        for baris in [2, 4] {
            assert!(keadaan.navigasi_perintah_terpadu(false));
            assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(baris));
        }
        assert!(keadaan.navigasi_perintah_terpadu(false));
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
    }
    #[test]
    fn highlight_dibatasi_tinggi_viewport_ram() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.baris_navigasi_terlihat(0), None);
        assert_eq!(keadaan.baris_navigasi_terlihat(4), None);
        assert_eq!(keadaan.baris_navigasi_terlihat(5), Some(4));
        assert_eq!(keadaan.baris_navigasi_terlihat(usize::MAX), Some(4));
    }
    #[test]
    fn highlight_riwayat_menggunakan_koordinat_viewport() {
        let mut keadaan = buat_keadaan(3);
        for _ in 0..3 {
            assert!(keadaan.navigasi_perintah_terpadu(true));
        }
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(1));
        assert_eq!(keadaan.posisi_navigasi_aktif(), Some(0));
        assert_eq!(keadaan.baris_navigasi_terlihat(3), Some(0));
        keadaan.motor.kembali_ke_bawah();
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(1));
        assert_eq!(keadaan.baris_navigasi_terlihat(3), None);
    }
    #[test]
    fn pembatalan_navigasi_menghilangkan_highlight() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(4));
        keadaan.batalkan_navigasi_perintah();
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
    }
    #[test]
    fn identitas_yang_terhapus_tidak_memakai_posisi_lama() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(4));
        keadaan.terima(b"\x1b[2J\x1b[3J");
        assert_eq!(keadaan.posisi_navigasi_aktif(), None);
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
    }
    #[test]
    fn lifecycle_yang_hilang_membatalkan_pemetaan_highlight() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(4));
        let versi = keadaan.motor.versi_pemetaan_blok();
        keadaan.siklus = SiklusPerintah::baru_dengan_konfirmasi(false);
        assert_eq!(keadaan.motor.versi_pemetaan_blok(), versi);
        assert_eq!(keadaan.motor.posisi_navigasi_perintah(3), Some(4));
        assert_eq!(keadaan.posisi_navigasi_aktif(), None);
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
    }
    #[test]
    fn alternate_screen_menyembunyikan_highlight_sementara() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        keadaan.terima(b"\x1b[?1049h");
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
        keadaan.terima(b"\x1b[?1049l");
        assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(4));
    }
    #[test]
    fn synchronized_output_menyembunyikan_highlight_sementara() {
        let mut keadaan = buat_keadaan(12);
        assert!(keadaan.navigasi_perintah_terpadu(true));
        keadaan.terima(b"\x1b[?2026h");
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
        assert_eq!(keadaan.nomor_navigasi_aktif(), Some(3));
        keadaan.terima(b"output tertunda");
        assert_eq!(keadaan.baris_navigasi_terlihat(12), None);
        keadaan.terima(b"\x1b[?2026l");
        assert_eq!(keadaan.baris_navigasi_terlihat(12), Some(4));
    }
    #[test]
    fn highlight_terisolasi_antar_sesi() {
        let mut pertama = buat_keadaan(12);
        let mut kedua = buat_keadaan(12);
        assert!(pertama.navigasi_perintah_terpadu(true));
        assert!(pertama.navigasi_perintah_terpadu(true));
        assert_eq!(pertama.baris_navigasi_terlihat(12), Some(2));
        assert_eq!(kedua.baris_navigasi_terlihat(12), None);
        assert!(kedua.navigasi_perintah_terpadu(true));
        assert_eq!(pertama.baris_navigasi_terlihat(12), Some(2));
        assert_eq!(kedua.baris_navigasi_terlihat(12), Some(4));
        pertama.batalkan_navigasi_perintah();
        assert_eq!(pertama.baris_navigasi_terlihat(12), None);
        assert_eq!(kedua.baris_navigasi_terlihat(12), Some(4));
    }
}

#[cfg(test)]
mod rel002e2_session_tests {
    use super::*;
    #[test]
    fn rel002e2_sesi_lokal_dan_ssh_original() {
        let mut lokal = KeadaanSesi::coba_baru_dengan_pengaturan(80, 24, false, Some(10)).unwrap();
        let mut ssh = KeadaanSesi::coba_baru_untuk_ssh(80, 24, Some(10)).unwrap();
        let _: &MotorTerminalVt = &lokal.motor;
        let _: &MotorTerminalVt = &ssh.motor;
        lokal.terima(b"Lokal\x1b[6n");
        ssh.terima(b"SSH\x1b[6n");
        assert_eq!(lokal.motor.ambil_respons().as_deref(), Some(b"\x1b[1;6R".as_slice()));
        assert_eq!(ssh.motor.ambil_respons().as_deref(), Some(b"\x1b[1;4R".as_slice()));
        assert_eq!(lokal.motor.baris_layar()[0], "Lokal");
        assert_eq!(ssh.motor.baris_layar()[0], "SSH");
        assert!(KeadaanSesi::coba_baru_untuk_ssh(80, 24, Some(100_000)).is_none());
    }
}
