/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Session state
 * Purpose : Owns isolated state for local and remote terminal sessions
 */

use std::{cell::RefCell, collections::VecDeque, ops::Range, path::Path};
use super::IdentitasBatasVt;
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
