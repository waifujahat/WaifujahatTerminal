/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / WaifujahatVT session motor
 * Purpose: Provides ANSI parsing, grid access and render-ready cell segments
 */

use std::cell::{Ref, RefCell};
use std::collections::{HashMap, VecDeque};
use super::PerintahModeKitty;
use super::keyboard_kitty::{JenisAksiTombol, sandi_kitty_tombol, sandi_kitty_unicode};
use super::keyboard_win32::RekamanTombolWin32;
use super::mode_win32::ModeInputWin32;
use super::protokol_keyboard::{NegosiasiKitty, ProtokolKeyboard};
use super::seleksi::PosisiSeleksi;
use super::tombol::{PengubahTombol, TombolTerminal};
use std::time::Instant;

const BATAS_PENANDA_EKSEKUSI: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RentangBlokPerintah {
    pub nomor: u64,
    pub awal: i32,
    pub akhir: i32,
}

impl RentangBlokPerintah {
    pub fn rentang_output(&self) -> std::ops::RangeInclusive<i32> {
        self.awal + 1..=self.akhir
    }
    pub fn rentang_terlihat(&self, offset: usize, tinggi: usize) -> Option<std::ops::Range<usize>> {
        if self.awal >= self.akhir || tinggi == 0 {
            return None;
        }
        let offset = i64::try_from(offset).ok()?;
        let tinggi = i64::try_from(tinggi).ok()?;
        let awal = i64::from(self.awal).checked_add(1)?.checked_add(offset)?.max(0);
        let akhir = i64::from(self.akhir).checked_add(offset)?.checked_add(1)?.min(tinggi);
        if awal >= akhir {
            return None;
        }
        Some(usize::try_from(awal).ok()?..usize::try_from(akhir).ok()?)
    }
}

#[derive(Default)]
struct CacheIndeksNavigasi {
    versi: Option<(u64, u64)>,
    indeks: Vec<(u64, usize)>,
    #[cfg(test)]
    jumlah_pembaruan: usize,
}

pub struct MotorTerminalVt {
    motor: super::WaifujahatVT,
    batas_riwayat: usize,
    offset: usize,
    respons: RefCell<VecDeque<VecDeque<Vec<u8>>>>,
    negosiasi_kitty: Option<NegosiasiKitty>,
    generasi_kitty: u64,
    mode_win32: ModeInputWin32,
    generasi_identitas_grid: u64,
    penanda_baris_eksekusi: VecDeque<(u64, super::IdentitasBatasVt)>,
    cache_navigasi_perintah: RefCell<CacheIndeksNavigasi>,
}

impl MotorTerminalVt {
    pub fn baru(kolom: usize, baris: usize) -> Option<Self> {
        Self::buat(kolom, baris, false, None)
    }
    pub fn baru_dengan_kitty(kolom: usize, baris: usize) -> Option<Self> {
        Self::buat(kolom, baris, true, None)
    }
    pub fn baru_dengan_kitty_csi_u(kolom: usize, baris: usize) -> Option<Self> {
        let mut motor = Self::buat(kolom, baris, false, None)?;
        motor.negosiasi_kitty = Some(NegosiasiKitty::baru_dengan_csi_u());
        Some(motor)
    }
    pub fn baru_dengan_kitty_dan_riwayat(kolom: usize, baris: usize, batas: Option<usize>) -> Option<Self> {
        Self::buat(kolom, baris, true, batas)
    }
    fn buat(kolom: usize, baris: usize, kitty: bool, batas: Option<usize>) -> Option<Self> {
        let mut motor = super::WaifujahatVT::baru(kolom.max(2), baris.max(1))?;
        let batas_riwayat = batas.unwrap_or_else(|| motor.kapasitas_riwayat());
        if !motor.konfigurasi_riwayat_sesi(batas_riwayat) {
            return None;
        }
        Some(Self {
            motor,
            batas_riwayat,
            offset: 0,
            respons: RefCell::new(VecDeque::new()),
            negosiasi_kitty: kitty.then(NegosiasiKitty::baru),
            generasi_kitty: 0,
            mode_win32: ModeInputWin32::baru(),
            generasi_identitas_grid: 0,
            penanda_baris_eksekusi: VecDeque::new(),
            cache_navigasi_perintah: RefCell::default(),
        })
    }
    pub fn generasi_riwayat(&self) -> u64 {
        self.motor.generasi_riwayat()
    }
    pub fn batas_riwayat(&self) -> usize { self.batas_riwayat }
    pub fn cadangkan_riwayat_sebelum_resize_vertikal(&mut self, tinggi: usize) -> bool {
        let tambahan = self.ukuran().1.saturating_sub(tinggi.max(1));
        self.motor.cadangkan_riwayat_sesi(tambahan)
    }
    pub fn cadangkan_riwayat_sebelum_output(&mut self, jumlah: usize) -> bool {
        if !(1..=64).contains(&jumlah) {
            return false;
        }
        jumlah.checked_mul(self.ukuran().1).is_some_and(|n| self.motor.cadangkan_riwayat_sesi(n))
    }
    pub fn generasi_kitty(&self) -> u64 { self.generasi_kitty }
    pub fn generasi_win32(&self) -> u64 {
        self.mode_win32.generasi()
    }
    pub fn win32_aktif(&self) -> bool {
        self.mode_win32.aktif()
    }
    pub fn protokol_keyboard(&self) -> ProtokolKeyboard {
        if self.kitty_aktif() {
            ProtokolKeyboard::Kitty
        } else if self.win32_aktif() {
            ProtokolKeyboard::Win32
        } else {
            ProtokolKeyboard::Xterm
        }
    }
    pub fn sandi_rekaman_win32(&self, rekaman: RekamanTombolWin32) -> Option<Vec<u8>> {
        if self.protokol_keyboard() != ProtokolKeyboard::Win32 {
            return None;
        }
        Some(rekaman.sandi())
    }
    pub fn kursor_aplikasi_aktif(&self) -> bool {
        self.motor.mode().kursor_aplikasi
    }
    pub fn sandi_tombol(&self, tombol: TombolTerminal<'_>) -> Option<Vec<u8>> {
        self.sandi_tombol_dengan_aksi(tombol, JenisAksiTombol::Tekan)
    }
    pub fn sandi_tombol_dengan_aksi(&self, tombol: TombolTerminal<'_>, aksi: JenisAksiTombol) -> Option<Vec<u8>> {
        let disambiguasi = self.kitty_disambiguasi_aktif();
        let laporkan_aksi = self.kitty_pelaporan_aksi_aktif();
        if disambiguasi || (laporkan_aksi && aksi != JenisAksiTombol::Tekan) {
            return sandi_kitty_tombol(tombol, aksi, laporkan_aksi);
        }
        if aksi == JenisAksiTombol::Lepas {
            return None;
        }
        let hasil = tombol.ke_bytes_dengan_kursor_aplikasi(self.kursor_aplikasi_aktif());
        if laporkan_aksi && hasil.is_none() {
            return sandi_kitty_tombol(tombol, aksi, laporkan_aksi);
        }
        hasil
    }
    pub fn sandi_unicode_kitty(
        &self,
        karakter: char,
        pengubah: PengubahTombol,
        aksi: JenisAksiTombol,
    ) -> Option<Vec<u8>> {
        if !self.kitty_aktif() {
            return None;
        }
        let laporkan = self.kitty_pelaporan_aksi_aktif();
        if self.kitty_disambiguasi_aktif() || aksi != JenisAksiTombol::Tekan {
            return sandi_kitty_unicode(karakter, pengubah, aksi, laporkan);
        }
        let kode = match karakter.to_ascii_lowercase() {
            '\x1b' => Some(0x1b),
            huruf @ 'a'..='z' if pengubah.kontrol => Some(huruf.to_ascii_uppercase() as u8 - b'@'),
            ' ' | '@' if pengubah.kontrol => Some(0),
            simbol @ '['..='_' if pengubah.kontrol => Some(simbol as u8 - b'@'),
            '?' if pengubah.kontrol => Some(0x7f),
            _ if pengubah.alt && !pengubah.kontrol && (karakter.is_ascii_graphic() || karakter == ' ') => {
                let karakter = if pengubah.shift {
                    match karakter {
                        '`' => '~',
                        '1' => '!',
                        '2' => '@',
                        '3' => '#',
                        '4' => '$',
                        '5' => '%',
                        '6' => '^',
                        '7' => '&',
                        '8' => '*',
                        '9' => '(',
                        '0' => ')',
                        '-' => '_',
                        '=' => '+',
                        '[' => '{',
                        ']' => '}',
                        '\\' => '|',
                        ';' => ':',
                        '\'' => '"',
                        ',' => '<',
                        '.' => '>',
                        '/' => '?',
                        lainnya => lainnya.to_ascii_uppercase(),
                    }
                } else {
                    karakter
                };
                Some(karakter as u8)
            }
            _ => None,
        };
        if let Some(kode) = kode {
            let mut hasil = Vec::new();
            if pengubah.alt {
                hasil.push(0x1b);
            }
            hasil.push(kode);
            return Some(hasil);
        }
        sandi_kitty_unicode(karakter, pengubah, aksi, laporkan)
    }
    pub fn kitty_disambiguasi_aktif(&self) -> bool {
        self.negosiasi_kitty
            .as_ref()
            .is_some_and(|negosiasi| negosiasi.mode(self.layar_alternatif_aktif()).disambiguasi_aktif())
    }
    pub fn kitty_pelaporan_aksi_aktif(&self) -> bool {
        self.negosiasi_kitty
            .as_ref()
            .is_some_and(|negosiasi| negosiasi.mode(self.layar_alternatif_aktif()).pelaporan_aksi_aktif())
    }
    pub fn flag_kitty(&self) -> u16 {
        self.negosiasi_kitty.as_ref().map_or(0, |negosiasi| negosiasi.mode(self.layar_alternatif_aktif()).flag())
    }
    pub fn kitty_aktif(&self) -> bool {
        self.flag_kitty() != 0
    }
    pub fn sandi_peristiwa_kitty_csi_u(&self, peristiwa: super::PeristiwaKittyCsiU<'_>) -> Option<Vec<u8>> {
        let flag = self.flag_kitty();
        if flag == 0 || char::from_u32(peristiwa.kode).is_none() {
            return None;
        }
        if flag & 8 == 0 {
            if (57441..=57454).contains(&peristiwa.kode) {
                return None;
            }
            if matches!(peristiwa.kode, 9 | 13 | 127) {
                return None;
            }
            if !peristiwa.teks.is_empty() {
                if peristiwa.teks.chars().any(char::is_control) || peristiwa.aksi == JenisAksiTombol::Lepas {
                    return None;
                }
                return Some(peristiwa.teks.as_bytes().to_vec());
            }
            if peristiwa.kode == 0 {
                return None;
            }
        }
        super::sandi_kitty_csi_u_lanjutan(peristiwa, flag)
    }
    fn antrekan_respons(&mut self, data: Vec<u8>) {
        if !data.is_empty() {
            self.antrekan_batch_respons(VecDeque::from([data]));
        }
    }
    fn antrekan_batch_respons(&mut self, data: VecDeque<Vec<u8>>) {
        if data.is_empty() {
            return;
        }
        let antrean = self.respons.get_mut();
        let ukuran = data.iter().map(Vec::len).sum::<usize>();
        if antrean.iter().flatten().map(Vec::len).sum::<usize>() + ukuran <= 8192 && antrean.len() < 256 {
            antrean.push_back(data);
        }
    }
    fn kumpulkan_respons(&mut self) {
        let data = self.motor.ambil_respons_terpisah();
        self.antrekan_batch_respons(data);
    }
    fn sesuaikan_viewport(&mut self, lama: usize, alternatif: bool) {
        if self.layar_alternatif_aktif() != alternatif {
            self.offset = 0;
            if self.negosiasi_kitty.is_some() {
                self.generasi_kitty = self.generasi_kitty.wrapping_add(1);
            }
        } else if self.offset > 0 {
            self.offset = self
                .offset
                .saturating_add(self.jumlah_baris_riwayat().saturating_sub(lama))
                .min(self.jumlah_baris_riwayat());
        }
    }
    pub fn terima(&mut self, data: &[u8]) {
        self.periksa_timeout_sinkronisasi(Instant::now());
        self.mode_win32.terima(data);
        let mut sisa = data;
        while !sisa.is_empty() {
            let (jumlah, perintah) = self.negosiasi_kitty.as_mut().map_or((sisa.len(), None), |n| n.terima(sisa));
            let lama = self.jumlah_baris_riwayat();
            let alternatif = self.layar_alternatif_aktif();
            self.motor.terima(&sisa[..jumlah]);
            self.sesuaikan_viewport(lama, alternatif);
            self.kumpulkan_respons();
            sisa = &sisa[jumlah..];
            if let Some(perintah) = perintah {
                if perintah == PerintahModeKitty::PeralihanLayar {
                    continue;
                }
                if perintah != PerintahModeKitty::Tanya {
                    self.generasi_kitty = self.generasi_kitty.wrapping_add(1);
                }
                let lama = self.jumlah_baris_riwayat();
                let alternatif = self.layar_alternatif_aktif();
                self.motor.akhiri_sinkronisasi();
                self.sesuaikan_viewport(lama, alternatif);
                self.kumpulkan_respons();
                let alternatif = self.layar_alternatif_aktif();
                if let Some(data) = self.negosiasi_kitty.as_mut().and_then(|n| n.proses(perintah, alternatif)) {
                    self.antrekan_respons(data);
                }
            }
        }
    }
    pub fn periksa_timeout_sinkronisasi(&mut self, sekarang: Instant) -> bool {
        let lama = self.jumlah_baris_riwayat();
        let alternatif = self.layar_alternatif_aktif();
        let berubah = self.motor.periksa_timeout_sinkronisasi(sekarang);
        if berubah {
            self.sesuaikan_viewport(lama, alternatif);
            self.kumpulkan_respons();
        }
        berubah
    }
    pub fn selesai(&mut self) {
        let lama = self.jumlah_baris_riwayat();
        let alternatif = self.layar_alternatif_aktif();
        self.motor.selesai();
        self.sesuaikan_viewport(lama, alternatif);
        self.kumpulkan_respons();
    }
    pub fn ambil_respons(&self) -> Option<Vec<u8>> {
        let mut antrean = self.respons.borrow_mut();
        let batch = antrean.front_mut()?;
        let hasil = batch.pop_front();
        if batch.is_empty() {
            antrean.pop_front();
        }
        hasil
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
        let lama = self.jumlah_baris_riwayat();
        let alternatif = self.layar_alternatif_aktif();
        let berhasil = self.motor.ubah_ukuran_dengan(kolom.max(2), baris.max(1), terapkan_pty)?;
        if berhasil {
            self.sesuaikan_viewport(lama, alternatif);
        }
        Ok(berhasil)
    }
    pub fn ubah_ukuran_pty_dengan<E>(
        &mut self,
        kolom: usize,
        baris: usize,
        terapkan_pty: impl FnOnce() -> Result<(), E>,
    ) -> Result<bool, E> {
        let lama = self.jumlah_baris_riwayat();
        let alternatif = self.layar_alternatif_aktif();
        let berhasil = self.motor.ubah_ukuran_pty_dengan(kolom.max(2), baris.max(1), terapkan_pty)?;
        if berhasil {
            self.sesuaikan_viewport(lama, alternatif);
        }
        Ok(berhasil)
    }
    pub fn ukuran(&self) -> (usize, usize) {
        self.motor.ukuran()
    }
    pub fn posisi_kursor(&self) -> (usize, usize) {
        self.motor.posisi_kursor()
    }
    pub fn posisi_batas_shell(&self) -> Option<(usize, usize)> {
        (!self.layar_alternatif_aktif() && !self.sinkronisasi_output_aktif()).then(|| self.posisi_kursor())
    }
    pub fn kursor_terlihat(&self) -> bool {
        self.motor.kursor_terlihat()
    }
    pub fn layar_alternatif_aktif(&self) -> bool {
        self.motor.layar_alternatif_aktif()
    }
    pub fn sinkronisasi_output_aktif(&self) -> bool {
        self.motor.sinkronisasi_aktif()
    }
    pub fn tempel_berbingkai_aktif(&self) -> bool {
        self.motor.mode().tempel_berbingkai
    }
    pub fn pelaporan_mouse_aktif(&self) -> bool {
        self.motor.mode().pelaporan_mouse
    }
    pub fn mouse_sgr_aktif(&self) -> bool {
        self.motor.mode().mouse_sgr
    }
    pub fn pelaporan_drag_mouse_aktif(&self) -> bool {
        self.motor.mode().pelaporan_drag
    }
    pub fn pelaporan_gerakan_mouse_aktif(&self) -> bool {
        self.motor.mode().pelaporan_gerakan
    }
    pub fn jumlah_baris_riwayat(&self) -> usize {
        self.motor.jumlah_baris_riwayat()
    }
    pub fn baris_riwayat(&self, indeks: usize) -> Option<String> {
        self.motor.baris_riwayat(indeks)
    }
    pub fn salin_riwayat_akhir(&self) -> Option<Vec<String>> {
        self.motor.salin_riwayat_akhir()
    }
    pub fn siapkan_batch_arsip(&self, jumlah: usize) -> Vec<String> {
        self.motor.siapkan_batch_arsip(jumlah)
    }
    pub fn konfirmasi_batch_arsip_terverifikasi(&mut self, generasi: u64, baris: &[String]) -> bool {
        let berhasil = self.motor.konfirmasi_batch_arsip_terverifikasi(generasi, baris);
        if berhasil {
            self.motor.pulihkan_batas_riwayat_sesi();
            self.offset = self.offset.min(self.jumlah_baris_riwayat());
        }
        berhasil
    }
    pub fn offset_riwayat(&self) -> usize { self.offset }
    pub fn geser_riwayat(&mut self, jumlah: isize) {
        self.offset = self.offset.saturating_add_signed(jumlah).min(self.jumlah_baris_riwayat());
    }
    pub fn kembali_ke_bawah(&mut self) {
        self.offset = 0;
    }
    pub fn sel(&self, baris: usize, kolom: usize) -> Option<super::SelVt> {
        if baris >= self.ukuran().1 || kolom >= self.ukuran().0 {
            return None;
        }
        let riwayat = self.jumlah_baris_riwayat();
        let indeks = self.indeks_awal_tampilan() + baris;
        if indeks < riwayat { self.motor.sel_riwayat(indeks, kolom) } else { self.motor.sel(indeks - riwayat, kolom) }
    }
    fn teks_grid(&self, baris: usize, tampilan: bool) -> String {
        let mut teks = String::new();
        for x in 0..self.ukuran().0 {
            let sel = if tampilan { self.sel(baris, x) } else { self.motor.sel(baris, x) };
            if let Some(sel) = sel
                && !sel.pengisi_lebar_ganda
            {
                teks.push_str(&sel.teks);
            }
        }
        teks.trim_end_matches(' ').to_owned()
    }
    pub fn baris_layar(&self) -> Vec<String> {
        (0..self.ukuran().1).map(|y| self.teks_grid(y, true)).collect()
    }
    pub fn semua_baris(&self) -> Vec<String> {
        let mut hasil: Vec<_> = (0..self.jumlah_baris_riwayat()).filter_map(|y| self.baris_riwayat(y)).collect();
        hasil.extend((0..self.ukuran().1).map(|y| self.teks_grid(y, false)));
        hasil
    }
    pub fn indeks_awal_tampilan(&self) -> usize {
        self.jumlah_baris_riwayat().saturating_sub(self.offset_riwayat())
    }
    pub fn tampilkan_baris(&mut self, indeks: usize) -> bool {
        let jumlah_riwayat = self.jumlah_baris_riwayat();
        let (_, tinggi) = self.ukuran();
        if indeks >= jumlah_riwayat.saturating_add(tinggi) {
            return false;
        }
        let awal = self.indeks_awal_tampilan();
        let akhir = awal.saturating_add(tinggi);
        let target_awal = if indeks < awal {
            indeks
        } else if indeks >= akhir {
            indeks.saturating_sub(tinggi.saturating_sub(1))
        } else {
            return true;
        };
        let target_offset = jumlah_riwayat.saturating_sub(target_awal);
        let Ok(target) = isize::try_from(target_offset) else {
            return false;
        };
        let Ok(offset) = isize::try_from(self.offset_riwayat()) else {
            return false;
        };
        self.geser_riwayat(target - offset);
        true
    }
    pub fn indeks_karakter_grid(&self, baris: usize, posisi: f32) -> usize {
        let mut indeks = 0;
        for x in 0..self.ukuran().0 {
            let Some(sel) = self.sel(baris, x) else {
                break;
            };
            if sel.pengisi_lebar_ganda {
                continue;
            }
            let lebar = if sel.lebar_ganda { 2.0 } else { 1.0 };
            if posisi < x as f32 + lebar / 2.0 {
                break;
            }
            indeks += sel.teks.chars().count();
        }
        indeks
    }
    pub fn posisi_seleksi_grid(&self, baris: usize, posisi: f32) -> Option<PosisiSeleksi> {
        if baris >= self.ukuran().1 {
            return None;
        }
        let panjang = self.teks_grid(baris, true).chars().count();
        Some(PosisiSeleksi::baru(
            self.indeks_awal_tampilan() + baris,
            self.indeks_karakter_grid(baris, posisi).min(panjang),
        ))
    }
    pub fn buat_identitas_batas_grid(&mut self, baris: usize, kolom: usize) -> Option<super::IdentitasBatasVt> {
        self.posisi_batas_shell()?;
        let identitas = self.motor.buat_identitas_batas_grid(baris, kolom)?;
        self.generasi_identitas_grid = self.generasi_identitas_grid.wrapping_add(1);
        Some(identitas)
    }
    pub fn cari_identitas_batas_grid(&self, batas: &super::IdentitasBatasVt) -> Option<(i32, usize)> {
        self.motor.cari_identitas_batas_grid(batas)
    }
    pub fn posisi_batas_grid_terlihat(&self, batas: &super::IdentitasBatasVt) -> Option<(usize, usize)> {
        let (baris, kolom) = self.cari_identitas_batas_grid(batas)?;
        let baris = usize::try_from(baris.checked_add(i32::try_from(self.offset).ok()?)?).ok()?;
        (baris < self.ukuran().1).then_some((baris, kolom))
    }
    pub fn tandai_baris_eksekusi(&mut self, nomor: u64) -> bool {
        if nomor == 0 || self.offset > 0 {
            return false;
        }
        let Some((mut y, _)) = self.posisi_batas_shell() else {
            return false;
        };
        while y > 0 && self.motor.baris_terbungkus(y - 1) {
            y -= 1;
        }
        let Some(identitas) = (0..self.ukuran().0).find_map(|x| self.buat_identitas_batas_grid(y, x)) else {
            return false;
        };
        if self.penanda_baris_eksekusi.len() == BATAS_PENANDA_EKSEKUSI {
            self.penanda_baris_eksekusi.pop_front();
        }
        self.penanda_baris_eksekusi.push_back((nomor, identitas));
        true
    }
    pub fn versi_pemetaan_blok(&self) -> (u64, u64) {
        (self.generasi_riwayat(), self.generasi_identitas_grid)
    }
    fn hitung_indeks_navigasi_perintah(&self) -> Vec<(u64, usize)> {
        let mut hasil = Vec::new();
        let mut jumlah_nomor = HashMap::new();
        let mut jumlah_baris = HashMap::new();
        let riwayat = self.jumlah_baris_riwayat() as i32;
        for (nomor, identitas) in &self.penanda_baris_eksekusi {
            if let Some((baris, _)) = self.cari_identitas_batas_grid(identitas)
                && let Ok(indeks) = usize::try_from(baris + riwayat)
            {
                hasil.push((*nomor, indeks));
                *jumlah_nomor.entry(*nomor).or_insert(0usize) += 1;
                *jumlah_baris.entry(indeks).or_insert(0usize) += 1;
            }
        }
        hasil.retain(|(n, y)| jumlah_nomor.get(n) == Some(&1) && jumlah_baris.get(y) == Some(&1));
        hasil.sort_unstable_by_key(|(n, y)| (*y, *n));
        hasil
    }
    fn cache_indeks_navigasi(&self) -> Option<Ref<'_, CacheIndeksNavigasi>> {
        if self.layar_alternatif_aktif() || self.sinkronisasi_output_aktif() || self.penanda_baris_eksekusi.is_empty() {
            return None;
        }
        let versi = self.versi_pemetaan_blok();
        {
            let mut cache = self.cache_navigasi_perintah.borrow_mut();
            if cache.versi != Some(versi) {
                cache.indeks = self.hitung_indeks_navigasi_perintah();
                cache.versi = Some(versi);
                #[cfg(test)]
                {
                    cache.jumlah_pembaruan += 1;
                }
            }
        }
        Some(self.cache_navigasi_perintah.borrow())
    }
    pub fn indeks_navigasi_perintah(&self) -> Vec<(u64, usize)> {
        self.cache_indeks_navigasi().map_or_else(Vec::new, |cache| cache.indeks.clone())
    }
    pub fn posisi_navigasi_perintah(&self, nomor: u64) -> Option<usize> {
        if nomor == 0 {
            return None;
        }
        let cache = self.cache_indeks_navigasi()?;
        cache.indeks.iter().find(|(id, _)| *id == nomor).map(|(_, baris)| *baris)
    }
    pub fn penanda_baris_terlihat(&self) -> Vec<(usize, u64)> {
        let awal = self.indeks_awal_tampilan();
        let tinggi = self.ukuran().1;
        self.indeks_navigasi_perintah()
            .into_iter()
            .filter_map(|(n, y)| {
                let y = y.checked_sub(awal)?;
                (y < tinggi).then_some((y, n))
            })
            .collect()
    }
    pub fn petakan_blok_perintah(&self, nomor: u64, akhir: &super::IdentitasBatasVt) -> Option<RentangBlokPerintah> {
        if nomor == 0 {
            return None;
        }
        let mut kandidat = self.penanda_baris_eksekusi.iter().filter(|(n, _)| *n == nomor);
        let (_, identitas) = kandidat.next()?;
        if kandidat.next().is_some() {
            return None;
        }
        let ((awal, _), (akhir, _)) = self.motor.petakan_rentang_grid(identitas, akhir)?;
        if akhir <= awal
            || self.penanda_baris_eksekusi.iter().any(|(n, id)| {
                *n != nomor && self.cari_identitas_batas_grid(id).is_some_and(|(y, _)| y > awal && y <= akhir)
            })
        {
            return None;
        }
        Some(RentangBlokPerintah { nomor, awal, akhir })
    }
    pub fn petakan_blok_perintah_batch<'a>(
        &self,
        batas: impl IntoIterator<Item = (u64, &'a super::IdentitasBatasVt)>,
    ) -> Vec<RentangBlokPerintah> {
        batas.into_iter().filter_map(|(n, akhir)| self.petakan_blok_perintah(n, akhir)).collect()
    }
    pub fn tangkap_akhir_blok_perintah(&mut self, nomor: u64) -> Option<super::IdentitasBatasVt> {
        let (baris, kolom) = self.posisi_batas_shell()?;
        if nomor == 0 || baris == 0 || kolom != 0 {
            return None;
        }
        let (_, identitas) = self.penanda_baris_eksekusi.iter().rev().find(|(n, _)| *n == nomor)?;
        let (awal, _) = self.cari_identitas_batas_grid(identitas)?;
        for y in (baris.saturating_sub(32)..baris).rev() {
            if y as i32 <= awal {
                break;
            }
            for x in 0..self.ukuran().0 {
                if let Some(batas) = self.buat_identitas_batas_grid(y, x) {
                    self.petakan_blok_perintah(nomor, &batas)?;
                    return Some(batas);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod rel002d4_adapter_tests {
    use super::*;
    #[test]
    fn rel002d4_viewport_dan_arsip() {
        let mut m = MotorTerminalVt::baru(8, 2).unwrap();
        m.terima(b"one\r\ntwo\r\nthree");
        assert_eq!(m.semua_baris(), vec!["one", "two", "three"]);
        m.geser_riwayat(1);
        assert_eq!(m.baris_layar(), vec!["one", "two"]);
        assert_eq!(m.ambil_snapshot(0xffffff, 0).baris[0].teks, "one");
        let b = m.siapkan_batch_arsip(1);
        assert!(m.konfirmasi_batch_arsip_terverifikasi(m.generasi_riwayat(), &b));
        assert_eq!(m.offset_riwayat(), 0);
        assert_eq!(m.baris_layar(), vec!["two", "three"]);
    }
    #[test]
    fn rel002d4_snapshot_warna() {
        let mut m = MotorTerminalVt::baru(12, 3).unwrap();
        let data = b"\x1b[31mAB\x1b[0mC\r\nD";
        m.terima(data);
        assert_eq!(m.ambil_snapshot(0xabcdef, 0x102030), super::super::snapshot::uji_snapshot_ascii(12, 3, true));
    }
    #[test]
    fn rel002d4_kitty_win32_dan_respons() {
        let mut m = MotorTerminalVt::baru_dengan_kitty(10, 3).unwrap();
        m.terima(b"\x1b[?9001h");
        assert!(m.win32_aktif());
        m.terima(b"\x1b[>1u\x1b[?u");
        assert!(m.kitty_aktif());
        assert_eq!(m.ambil_respons(), Some(b"\x1b[?1u".to_vec()));
        m.terima(b"\x1b[5n");
        assert_eq!(m.ambil_respons(), Some(b"\x1b[0n".to_vec()));
        assert_eq!(m.ambil_respons(), None);
    }
    #[test]
    fn rel002d4_sinkronisasi_dan_alternatif() {
        let mut m = MotorTerminalVt::baru(8, 2).unwrap();
        m.terima(b"A\x1b[?2026hB");
        assert!(m.sinkronisasi_output_aktif());
        assert_eq!(m.baris_layar()[0], "A");
        m.terima(b"\x1b[?2026l\x1b[?1049hX");
        assert!(m.layar_alternatif_aktif());
        assert_eq!(m.baris_layar()[0], "X");
        m.terima(b"\x1b[?1049l");
        assert_eq!(m.baris_layar()[0], "AB");
    }
    #[test]
    fn rel002d4_blok_perintah() {
        let mut m = MotorTerminalVt::baru(20, 4).unwrap();
        m.terima(b"PS> echo test");
        assert!(m.tandai_baris_eksekusi(1));
        m.terima(b"\r\noutput\r\n");
        let akhir = m.tangkap_akhir_blok_perintah(1).unwrap();
        assert_eq!(m.petakan_blok_perintah(1, &akhir), Some(RentangBlokPerintah { nomor: 1, awal: 0, akhir: 1 }));
        assert_eq!(m.indeks_navigasi_perintah(), vec![(1, 0)]);
        assert_eq!(m.petakan_blok_perintah_batch([(1, &akhir)]).len(), 1);
    }
    #[test]
    fn rel002d4_seleksi_unicode() {
        let mut m = MotorTerminalVt::baru(10, 2).unwrap();
        m.terima("A界e\u{301}".as_bytes());
        assert_eq!(m.baris_layar()[0], "A界e\u{301}");
        assert!(m.sel(0, 1).unwrap().lebar_ganda);
        assert!(m.sel(0, 2).unwrap().pengisi_lebar_ganda);
        assert_eq!(m.indeks_karakter_grid(0, 4.0), 4);
    }
    #[test]
    fn rel002d4_batas_dan_resize() {
        assert!(MotorTerminalVt::baru(513, 2).is_none());
        assert!(MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 2, Some(100_001)).is_none());
        let mut m = MotorTerminalVt::baru(8, 2).unwrap();
        m.terima(b"abc");
        assert!(m.cadangkan_riwayat_sebelum_output(64));
        assert!(!m.cadangkan_riwayat_sebelum_output(65));
        assert!(!m.ubah_ukuran(513, 2));
        assert_eq!(m.ukuran(), (8, 2));
        assert!(m.ubah_ukuran(10, 3));
        assert_eq!(m.ukuran(), (10, 3));
        assert_eq!(m.baris_layar()[0], "abc");
    }
}

#[cfg(test)]
mod rel002e1_session_tests {
    use super::*;
    #[test]
    fn rel002e1_kapasitas_konfigurasi() {
        assert!(MotorTerminalVt::baru_dengan_kitty_dan_riwayat(80, 24, Some(10_000)).is_some());
        assert!(MotorTerminalVt::baru_dengan_kitty_dan_riwayat(80, 24, Some(100_000)).is_none());
        let mut m = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 1, Some(2)).unwrap();
        m.terima(b"A\r\nB\r\nC\r\nD");
        assert_eq!(m.batas_riwayat(), 2);
        assert_eq!(m.siapkan_batch_arsip(64), ["B", "C"]);
    }
    #[test]
    fn rel002e1_reservasi_output_sesi() {
        let mut m = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 1, Some(2)).unwrap();
        m.terima(b"A\r\nB\r\nC");
        assert!(m.cadangkan_riwayat_sebelum_output(64));
        m.terima(b"\r\nD\r\nE\r\nF");
        assert_eq!(m.siapkan_batch_arsip(64), ["A", "B", "C", "D", "E"]);
        assert!(!m.cadangkan_riwayat_sebelum_output(0));
        assert!(!m.cadangkan_riwayat_sebelum_output(65));
    }
    #[test]
    fn rel002e1_resize_dengan_reservasi() {
        let mut m = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 3, Some(1)).unwrap();
        m.terima(b"A\r\nB\r\nC");
        assert!(!m.ubah_ukuran(8, 1));
        assert_eq!(m.ukuran(), (8, 3));
        assert!(m.cadangkan_riwayat_sebelum_resize_vertikal(1));
        assert!(m.ubah_ukuran(8, 1));
        assert_eq!(m.siapkan_batch_arsip(64), ["A", "B"]);
    }
}

#[cfg(test)]
impl MotorTerminalVt {
    fn konfirmasi_batch_arsip(&mut self, jumlah: usize) -> bool {
        let mut batch = self.siapkan_batch_arsip(jumlah);
        batch.resize(jumlah, String::new());
        self.konfirmasi_batch_arsip_terverifikasi(self.generasi_riwayat(), &batch)
    }
    fn cadangkan_riwayat_dengan_batas(&mut self, jumlah: usize, batas: usize) -> bool {
        if !(1..=64).contains(&jumlah) {
            return false;
        }
        self.motor.uji_cadangkan_riwayat(jumlah * self.ukuran().1, batas)
    }
}

#[cfg(test)]
mod pengujian_arsip {
    use super::*;
    fn motor_dengan_riwayat() -> MotorTerminalVt {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(6)).unwrap();
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
        motor
    }
    #[test]
    fn snapshot_akhir_tidak_menghapus_riwayat() {
        let motor = motor_dengan_riwayat();
        let sebelum = motor.semua_baris();
        let generasi = motor.generasi_riwayat();
        assert_eq!(motor.salin_riwayat_akhir().unwrap(), vec!["one", "two", "three", "four"]);
        assert_eq!(motor.semua_baris(), sebelum);
        assert_eq!(motor.generasi_riwayat(), generasi);
    }
    #[test]
    fn snapshot_akhir_menolak_layar_alternatif() {
        let mut motor = motor_dengan_riwayat();
        motor.terima(b"\x1b[?1049h");
        assert!(motor.layar_alternatif_aktif());
        assert!(motor.salin_riwayat_akhir().is_none());
    }
    #[test]
    fn snapshot_akhir_mendukung_lebih_dari_64_baris() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(100)).unwrap();
        let mut keluaran = Vec::new();
        for indeks in 0..70 {
            keluaran.extend_from_slice(format!("line-{indeks:02}\r\n").as_bytes());
        }
        motor.terima(&keluaran);
        let snapshot = motor.salin_riwayat_akhir().unwrap();
        assert_eq!(snapshot.len(), 68);
        assert_eq!(snapshot.first().map(String::as_str), Some("line-00"));
        assert_eq!(snapshot.last().map(String::as_str), Some("line-67"));
        assert_eq!(motor.siapkan_batch_arsip(64), snapshot[..64].to_vec());
    }
    #[test]
    fn menyiapkan_batch_tanpa_menghapus_riwayat() {
        let motor = motor_dengan_riwayat();
        let jumlah_sebelum = motor.jumlah_baris_riwayat();
        let batch = motor.siapkan_batch_arsip(2);
        assert_eq!(batch, vec!["one", "two"]);
        assert_eq!(motor.jumlah_baris_riwayat(), jumlah_sebelum);
    }
    #[test]
    fn konfirmasi_membuang_baris_tertua() {
        let mut motor = motor_dengan_riwayat();
        let batch = motor.siapkan_batch_arsip(2);
        assert_eq!(batch, vec!["one", "two"]);
        assert!(motor.konfirmasi_batch_arsip(batch.len()));
        assert_eq!(motor.siapkan_batch_arsip(2), vec!["three", "four"]);
        motor.terima(b"seven\r\neight\r\n");
        assert_eq!(motor.siapkan_batch_arsip(2), vec!["three", "four"]);
    }
    #[test]
    fn menolak_konfirmasi_tidak_valid() {
        let mut motor = motor_dengan_riwayat();
        let jumlah_sebelum = motor.jumlah_baris_riwayat();
        assert!(!motor.konfirmasi_batch_arsip(0));
        assert!(!motor.konfirmasi_batch_arsip(65));
        assert!(!motor.konfirmasi_batch_arsip(jumlah_sebelum + 1));
        assert_eq!(motor.jumlah_baris_riwayat(), jumlah_sebelum);
    }
    #[test]
    fn tidak_mengarsipkan_layar_alternatif() {
        let mut motor = motor_dengan_riwayat();
        motor.terima(b"\x1b[?1049h");
        assert!(motor.layar_alternatif_aktif());
        assert!(motor.siapkan_batch_arsip(2).is_empty());
        assert!(!motor.konfirmasi_batch_arsip(2));
    }
    #[test]
    fn konfirmasi_snapshot_yang_belum_berubah() {
        let mut motor = motor_dengan_riwayat();
        let generasi = motor.generasi_riwayat();
        let batch = motor.siapkan_batch_arsip(2);
        assert_eq!(batch, vec!["one", "two"]);
        assert!(motor.konfirmasi_batch_arsip_terverifikasi(generasi, &batch));
        assert_eq!(motor.siapkan_batch_arsip(2), vec!["three", "four"]);
    }
    #[test]
    fn menolak_snapshot_setelah_output_baru() {
        let mut motor = motor_dengan_riwayat();
        let generasi = motor.generasi_riwayat();
        let batch = motor.siapkan_batch_arsip(2);
        motor.terima(b"seven\r\n");
        let jumlah_sebelum = motor.jumlah_baris_riwayat();
        assert!(!motor.konfirmasi_batch_arsip_terverifikasi(generasi, &batch));
        assert_eq!(motor.jumlah_baris_riwayat(), jumlah_sebelum);
    }
    #[test]
    fn menolak_snapshot_dengan_isi_berbeda() {
        let mut motor = motor_dengan_riwayat();
        let generasi = motor.generasi_riwayat();
        let jumlah_sebelum = motor.jumlah_baris_riwayat();
        let batch = vec!["baris tidak sesuai".to_owned(), "two".to_owned()];
        assert!(!motor.konfirmasi_batch_arsip_terverifikasi(generasi, &batch));
        assert_eq!(motor.jumlah_baris_riwayat(), jumlah_sebelum);
    }
    #[test]
    fn reservasi_mencegah_overflow_soft_wrapping() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 3, Some(6)).unwrap();
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
        assert_eq!(motor.jumlah_baris_riwayat(), 3);
        assert_eq!(motor.siapkan_batch_arsip(1), vec!["one"]);
        assert!(motor.cadangkan_riwayat_sebelum_output(64));
        motor.terima(&[b'X'; 64]);
        assert_eq!(motor.siapkan_batch_arsip(1), vec!["one"]);
        assert!(motor.jumlah_baris_riwayat() > 6);
        assert_eq!(motor.batas_riwayat(), 6);
        assert!(!motor.cadangkan_riwayat_sebelum_output(0));
        assert!(!motor.cadangkan_riwayat_sebelum_output(65));
    }
    #[test]
    fn konfirmasi_reservasi_tidak_menghapus_baris_tambahan() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 3, Some(6)).unwrap();
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
        assert!(motor.cadangkan_riwayat_sebelum_output(64));
        motor.terima(&[b'X'; 64]);
        let jumlah_sebelum = motor.jumlah_baris_riwayat();
        let semua_sebelum = motor.siapkan_batch_arsip(64);
        assert!(jumlah_sebelum > motor.batas_riwayat());
        let batch = motor.siapkan_batch_arsip(2);
        let generasi = motor.generasi_riwayat();
        assert_eq!(batch, vec!["one", "two"]);
        assert!(motor.konfirmasi_batch_arsip_terverifikasi(generasi, &batch,));
        let jumlah_sesudah = motor.jumlah_baris_riwayat();
        assert_eq!(jumlah_sesudah, jumlah_sebelum - 2);
        let baris_diharapkan: Vec<String> = semua_sebelum.into_iter().skip(2).collect();
        assert_eq!(motor.siapkan_batch_arsip(64), baris_diharapkan);
        assert_eq!(motor.siapkan_batch_arsip(1), vec!["three"]);
    }
    #[test]
    fn reservasi_dalam_batas_tambahan_berhasil() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 3, Some(6)).unwrap();
        let generasi_sebelum = motor.generasi_riwayat();
        assert!(motor.cadangkan_riwayat_dengan_batas(2, 8));
        assert_eq!(motor.generasi_riwayat(), generasi_sebelum);
        motor.terima(b"one\r\ntwo\r\nthree\r\n");
        assert!(motor.cadangkan_riwayat_dengan_batas(1, 8));
    }
    #[test]
    fn menolak_reservasi_melebihi_kapasitas_maksimum() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 3, Some(6)).unwrap();
        assert!(motor.motor.uji_cadangkan_riwayat(14, 8));
        let keluaran = vec![b'X'; 8 * 30];
        motor.terima(&keluaran);
        assert_eq!(motor.jumlah_baris_riwayat(), 14);
        let generasi_sebelum = motor.generasi_riwayat();
        let batch_sebelum = motor.siapkan_batch_arsip(2);
        assert!(!motor.cadangkan_riwayat_dengan_batas(1, 8));
        assert_eq!(motor.jumlah_baris_riwayat(), 14);
        assert_eq!(motor.siapkan_batch_arsip(2), batch_sebelum);
        assert_eq!(motor.generasi_riwayat(), generasi_sebelum);
    }
    #[test]
    fn ansi_ed3_menghapus_riwayat_dari_grid() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(16)).unwrap();
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
        assert_eq!(motor.siapkan_batch_arsip(1), vec!["one"]);
        assert!(motor.jumlah_baris_riwayat() > 0);
        motor.terima(b"\x1b[3J");
        assert_eq!(motor.jumlah_baris_riwayat(), 0);
        assert!(motor.siapkan_batch_arsip(2).is_empty());
    }
    #[test]
    fn resize_membatalkan_konfirmasi_snapshot_lama() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(16)).unwrap();
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
        let batch = motor.siapkan_batch_arsip(2);
        let generasi = motor.generasi_riwayat();
        assert_eq!(batch, vec!["one", "two"]);
        assert!(motor.ubah_ukuran(20, 4));
        assert_ne!(motor.generasi_riwayat(), generasi);
        assert!(!motor.konfirmasi_batch_arsip_terverifikasi(generasi, &batch,));
    }
    #[test]
    fn ansi_ed3_terpotong_tetap_menghapus_riwayat() {
        let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(16)).unwrap();
        motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
        assert!(motor.jumlah_baris_riwayat() > 0);
        motor.terima(b"\x1b[");
        assert!(motor.jumlah_baris_riwayat() > 0);
        motor.terima(b"3");
        assert!(motor.jumlah_baris_riwayat() > 0);
        motor.terima(b"J");
        assert_eq!(motor.jumlah_baris_riwayat(), 0);
        assert!(motor.siapkan_batch_arsip(2).is_empty());
    }
}

#[cfg(test)]
mod pengujian_penanda_baris_eksekusi {
    use super::*;
    #[test]
    fn penanda_mengikuti_baris_prompt_tanpa_mengubah_teks() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"PS C:> echo ok");
        let sebelum = motor.baris_layar();
        assert!(motor.tandai_baris_eksekusi(1));
        assert_eq!(motor.baris_layar(), sebelum);
        assert_eq!(motor.penanda_baris_terlihat(), vec![(0, 1)]);
    }
    #[test]
    fn perintah_identik_memiliki_identitas_baris_berbeda() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"PS C:> echo ok");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nPS C:> echo ok");
        assert!(motor.tandai_baris_eksekusi(2));
        assert_eq!(motor.penanda_baris_terlihat(), vec![(0, 1), (1, 2)]);
    }
    #[test]
    fn prompt_terbungkus_ditandai_di_baris_pertama() {
        let mut motor = MotorTerminalVt::baru(12, 5).unwrap();
        motor.terima(b"PS C:> echo panjang sekali");
        assert!(motor.posisi_kursor().0 > 0);
        assert!(motor.tandai_baris_eksekusi(7));
        assert_eq!(motor.penanda_baris_terlihat(), vec![(0, 7)]);
    }
    #[test]
    fn penanda_riwayat_mengikuti_gulir() {
        let mut motor = MotorTerminalVt::baru(40, 4).unwrap();
        motor.terima(b"PS C:> echo ok");
        assert!(motor.tandai_baris_eksekusi(9));
        motor.terima(b"\r\nA\r\nB\r\nC\r\nD");
        assert!(motor.jumlah_baris_riwayat() > 0);
        motor.geser_riwayat(10);
        assert!(motor.penanda_baris_terlihat().contains(&(0, 9)));
    }
    #[test]
    fn layar_alternatif_tidak_memakai_penanda_prompt_utama() {
        let mut motor = MotorTerminalVt::baru(40, 4).unwrap();
        motor.terima(b"PS C:> echo ok");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\x1b[?1049h");
        assert!(motor.layar_alternatif_aktif());
        assert!(!motor.tandai_baris_eksekusi(2));
        assert!(motor.penanda_baris_terlihat().is_empty());
    }
}

#[cfg(test)]
mod pengujian_identitas_batas_grid {
    use super::*;
    #[test]
    fn identitas_tidak_mengubah_teks_grid() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"output");
        let sebelum = motor.semua_baris();
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        assert_eq!(motor.cari_identitas_batas_grid(&batas), Some((0, 0)));
        assert_eq!(motor.semua_baris(), sebelum);
    }
    #[test]
    fn identitas_mengikuti_baris_ke_riwayat() {
        let mut motor = MotorTerminalVt::baru(40, 3).unwrap();
        motor.terima(b"output");
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        motor.terima(b"\r\nA\r\nB\r\nC");
        assert_eq!(motor.cari_identitas_batas_grid(&batas), Some((-1, 0)));
        assert_eq!(motor.posisi_batas_grid_terlihat(&batas), None);
        motor.geser_riwayat(1);
        assert_eq!(motor.posisi_batas_grid_terlihat(&batas), Some((0, 0)));
    }
    #[test]
    fn sel_kosong_tidak_mendapat_identitas_batas() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        assert!(motor.buat_identitas_batas_grid(0, 0).is_none());
    }
    #[test]
    fn koordinat_di_luar_grid_ditolak() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        assert!(motor.buat_identitas_batas_grid(5, 0).is_none());
        assert!(motor.buat_identitas_batas_grid(0, 40).is_none());
    }
    #[test]
    fn identitas_batas_tidak_merusak_penanda_eksekusi() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"PS C:> Get-Date");
        assert!(motor.tandai_baris_eksekusi(1));
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        assert_eq!(motor.penanda_baris_terlihat(), vec![(0, 1)]);
        assert_eq!(motor.cari_identitas_batas_grid(&batas), Some((0, 0)));
    }
    #[test]
    fn dua_baris_identik_memiliki_identitas_berbeda() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"output\r\noutput");
        let pertama = motor.buat_identitas_batas_grid(0, 0).unwrap();
        let kedua = motor.buat_identitas_batas_grid(1, 0).unwrap();
        assert!(pertama != kedua);
        assert_eq!(motor.cari_identitas_batas_grid(&pertama), Some((0, 0)));
        assert_eq!(motor.cari_identitas_batas_grid(&kedua), Some((1, 0)));
    }
    #[test]
    fn penghapusan_layar_mempertahankan_identitas_di_riwayat() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"output");
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        motor.terima(b"\x1b[2J");
        assert_eq!(motor.cari_identitas_batas_grid(&batas), Some((-1, 0)));
        assert_eq!(motor.posisi_batas_grid_terlihat(&batas), None);
        motor.geser_riwayat(1);
        assert_eq!(motor.posisi_batas_grid_terlihat(&batas), Some((0, 0)));
    }
    #[test]
    fn penghapusan_riwayat_menghilangkan_identitas_batas() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"output");
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        motor.terima(b"\x1b[2J");
        assert!(motor.cari_identitas_batas_grid(&batas).is_some());
        motor.terima(b"\x1b[3J");
        assert_eq!(motor.jumlah_baris_riwayat(), 0);
        assert_eq!(motor.cari_identitas_batas_grid(&batas), None);
        assert_eq!(motor.posisi_batas_grid_terlihat(&batas), None);
    }
    #[test]
    fn layar_alternatif_menyembunyikan_identitas_batas() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"output");
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        motor.terima(b"\x1b[?1049h");
        assert!(motor.buat_identitas_batas_grid(0, 0).is_none());
        assert!(motor.cari_identitas_batas_grid(&batas).is_none());
        motor.terima(b"\x1b[?1049l");
        assert_eq!(motor.cari_identitas_batas_grid(&batas), Some((0, 0)));
    }
    #[test]
    fn identitas_ambigu_ditolak() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"AB");
        let batas = motor.buat_identitas_batas_grid(0, 0).unwrap();
        motor.motor.uji_identitas_sel(0, 1, Some(batas));
        assert_eq!(motor.cari_identitas_batas_grid(&batas), None);
    }
    #[test]
    fn identitas_tidak_bocor_antar_motor() {
        let mut pertama = MotorTerminalVt::baru(40, 5).unwrap();
        let mut kedua = MotorTerminalVt::baru(40, 5).unwrap();
        pertama.terima(b"output");
        kedua.terima(b"output");
        let batas = pertama.buat_identitas_batas_grid(0, 0).unwrap();
        assert_eq!(kedua.cari_identitas_batas_grid(&batas), None);
    }
}

#[cfg(test)]
mod pengujian_rentang_blok_perintah {
    use super::*;
    fn buat_blok() -> (MotorTerminalVt, super::super::IdentitasBatasVt) {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\noutput pertama\r\noutput kedua");
        let akhir = motor.buat_identitas_batas_grid(2, 0).unwrap();
        (motor, akhir)
    }
    #[test]
    fn rentang_menghubungkan_prompt_dan_output() {
        let (motor, akhir) = buat_blok();
        let blok = motor.petakan_blok_perintah(1, &akhir).unwrap();
        assert_eq!(blok.nomor, 1);
        assert_eq!(blok.awal, 0);
        assert_eq!(blok.akhir, 2);
        assert_eq!(blok.rentang_output(), 1..=2);
    }
    #[test]
    fn prompt_tidak_dianggap_baris_output() {
        let (motor, akhir) = buat_blok();
        let blok = motor.petakan_blok_perintah(1, &akhir).unwrap();
        assert_eq!(blok.rentang_terlihat(0, 5), Some(1..3));
    }
    #[test]
    fn pemetaan_mengikuti_pergeseran_grid() {
        let (mut motor, akhir) = buat_blok();
        motor.terima(b"\r\nA\r\nB\r\nC");
        let blok = motor.petakan_blok_perintah(1, &akhir).unwrap();
        assert_eq!(blok.awal, -1);
        assert_eq!(blok.akhir, 1);
        assert_eq!(blok.rentang_terlihat(0, 5), Some(0..2));
        motor.geser_riwayat(1);
        assert_eq!(blok.rentang_terlihat(motor.offset_riwayat(), 5), Some(1..3));
    }
    #[test]
    fn blok_di_luar_viewport_tidak_ditampilkan() {
        let blok = RentangBlokPerintah { nomor: 1, awal: -10, akhir: -5 };
        assert_eq!(blok.rentang_terlihat(0, 4), None);
    }
    #[test]
    fn viewport_memotong_bagian_bawah_blok() {
        let blok = RentangBlokPerintah { nomor: 1, awal: 0, akhir: 8 };
        assert_eq!(blok.rentang_terlihat(0, 4), Some(1..4));
    }
    #[test]
    fn nomor_eksekusi_tidak_dikenal_ditolak() {
        let (motor, akhir) = buat_blok();
        assert!(motor.petakan_blok_perintah(0, &akhir).is_none());
        assert!(motor.petakan_blok_perintah(2, &akhir).is_none());
    }
    #[test]
    fn perintah_tanpa_baris_output_tidak_membuat_blok() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"PS C:> exit");
        assert!(motor.tandai_baris_eksekusi(1));
        let akhir = motor.buat_identitas_batas_grid(0, 0).unwrap();
        assert!(motor.petakan_blok_perintah(1, &akhir).is_none());
    }
    #[test]
    fn blok_tidak_boleh_mencakup_prompt_eksekusi_lain() {
        let (mut motor, _) = buat_blok();
        motor.terima(b"\r\nPS C:> echo lain");
        assert!(motor.tandai_baris_eksekusi(2));
        motor.terima(b"\r\noutput lain");
        let akhir = motor.buat_identitas_batas_grid(4, 0).unwrap();
        assert!(motor.petakan_blok_perintah(1, &akhir).is_none());
        assert!(motor.petakan_blok_perintah(2, &akhir).is_some());
    }
    #[test]
    fn batas_akhir_dari_motor_lain_ditolak() {
        let (motor, _) = buat_blok();
        let (_, akhir_lain) = buat_blok();
        assert!(motor.petakan_blok_perintah(1, &akhir_lain).is_none());
    }
    #[test]
    fn layar_alternatif_tidak_menampilkan_blok() {
        let (mut motor, akhir) = buat_blok();
        motor.terima(b"\x1b[?1049h");
        assert!(motor.petakan_blok_perintah(1, &akhir).is_none());
        motor.terima(b"\x1b[?1049l");
        assert!(motor.petakan_blok_perintah(1, &akhir).is_some());
    }
    #[test]
    fn batas_akhir_yang_terhapus_tidak_membuat_blok() {
        let (mut motor, akhir) = buat_blok();
        motor.terima(b"\x1b[2J\x1b[3J");
        assert!(motor.petakan_blok_perintah(1, &akhir).is_none());
    }
    #[test]
    fn viewport_kosong_dan_rentang_terbalik_ditolak() {
        let blok = RentangBlokPerintah { nomor: 1, awal: 4, akhir: 2 };
        assert_eq!(blok.rentang_terlihat(0, 5), None);
        let blok = RentangBlokPerintah { nomor: 1, awal: 0, akhir: 2 };
        assert_eq!(blok.rentang_terlihat(0, 0), None);
    }
}

#[cfg(test)]
mod pengujian_pemetaan_batch {
    use super::*;
    fn buat_dua_blok() -> (MotorTerminalVt, super::super::IdentitasBatasVt, super::super::IdentitasBatasVt) {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo pertama");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\noutput pertama");
        let pertama = motor.buat_identitas_batas_grid(1, 0).unwrap();
        motor.terima(b"\r\nPS C:> echo kedua");
        assert!(motor.tandai_baris_eksekusi(2));
        motor.terima(b"\r\noutput kedua");
        let kedua = motor.buat_identitas_batas_grid(3, 0).unwrap();
        (motor, pertama, kedua)
    }
    #[test]
    fn batch_sama_dengan_pemetaan_individual() {
        let (motor, pertama, kedua) = buat_dua_blok();
        let hasil = motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua)]);
        assert_eq!(
            hasil,
            vec![motor.petakan_blok_perintah(1, &pertama).unwrap(), motor.petakan_blok_perintah(2, &kedua).unwrap(),]
        );
    }
    #[test]
    fn batch_menolak_rentang_yang_melintasi_prompt_lain() {
        let (motor, _, kedua) = buat_dua_blok();
        let hasil = motor.petakan_blok_perintah_batch([(1, &kedua), (2, &kedua)]);
        assert_eq!(hasil, vec![motor.petakan_blok_perintah(2, &kedua).unwrap()]);
    }
    #[test]
    fn batch_menolak_identitas_akhir_ambigu() {
        let (mut motor, pertama, kedua) = buat_dua_blok();
        motor.motor.uji_identitas_sel(1, 1, Some(pertama));
        let hasil = motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua)]);
        assert_eq!(hasil.len(), 1);
        assert_eq!(hasil[0].nomor, 2);
    }
    #[test]
    fn batch_menolak_identitas_awal_ambigu() {
        let (mut motor, pertama, kedua) = buat_dua_blok();
        let identitas = motor.penanda_baris_eksekusi[0].1;
        motor.motor.uji_identitas_sel(0, 1, Some(identitas));
        let hasil = motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua)]);
        assert_eq!(hasil.len(), 1);
        assert_eq!(hasil[0].nomor, 2);
    }
    #[test]
    fn batch_tidak_mencampur_identitas_antar_motor() {
        let (motor, pertama, _) = buat_dua_blok();
        let (_, _, kedua_lain) = buat_dua_blok();
        let hasil = motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua_lain)]);
        assert_eq!(hasil.len(), 1);
        assert_eq!(hasil[0].nomor, 1);
    }
    #[test]
    fn batch_tetap_sesuai_setelah_scroll_grid() {
        let (mut motor, pertama, kedua) = buat_dua_blok();
        motor.terima(b"\r\nA\r\nB\r\nC\r\nD\r\nE");
        let hasil = motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua)]);
        assert_eq!(
            hasil,
            vec![motor.petakan_blok_perintah(1, &pertama).unwrap(), motor.petakan_blok_perintah(2, &kedua).unwrap(),]
        );
        assert!(hasil[0].awal < 0);
    }
    #[test]
    fn batch_menolak_layar_alternatif() {
        let (mut motor, pertama, kedua) = buat_dua_blok();
        motor.terima(b"\x1b[?1049h");
        assert!(motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua),]).is_empty());
        motor.terima(b"\x1b[?1049l");
        assert_eq!(motor.petakan_blok_perintah_batch([(1, &pertama), (2, &kedua),]).len(), 2);
    }
    #[test]
    fn versi_identitas_terpisah_dari_generasi_arsip() {
        let mut motor = MotorTerminalVt::baru(40, 5).unwrap();
        motor.terima(b"PS C:> echo test");
        let arsip = motor.generasi_riwayat();
        let versi = motor.versi_pemetaan_blok();
        assert!(motor.tandai_baris_eksekusi(1));
        assert_ne!(motor.versi_pemetaan_blok(), versi);
        assert_eq!(motor.generasi_riwayat(), arsip);
        let versi = motor.versi_pemetaan_blok();
        assert!(motor.buat_identitas_batas_grid(0, 1).is_some());
        assert_ne!(motor.versi_pemetaan_blok(), versi);
        assert_eq!(motor.generasi_riwayat(), arsip);
    }
}

#[cfg(test)]
mod pengujian_indeks_navigasi_perintah {
    use super::*;
    #[test]
    fn sesi_tanpa_eksekusi_memiliki_indeks_kosong() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"output biasa\r\nPS C:> ");
        assert!(motor.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn indeks_diurutkan_berdasarkan_posisi_grid() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo pertama");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\npertama\r\nPS C:> echo kedua");
        assert!(motor.tandai_baris_eksekusi(2));
        motor.terima(b"\r\nkedua\r\nPS C:> echo ketiga");
        assert!(motor.tandai_baris_eksekusi(3));
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0), (2, 2), (3, 4)]);
    }
    #[test]
    fn perintah_identik_tetap_memiliki_tujuan_berbeda() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\ntest\r\nPS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(2));
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0), (2, 2)]);
    }
    #[test]
    fn perintah_tanpa_output_dapat_dinavigasi() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> Start-Sleep 5");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nPS C:> ");
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
    }
    #[test]
    fn perintah_di_riwayat_ram_tetap_dapat_dinavigasi() {
        let mut motor = MotorTerminalVt::baru(40, 3).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nA\r\nB\r\nC\r\nD");
        assert!(motor.jumlah_baris_riwayat() > 0);
        let hasil = motor.indeks_navigasi_perintah();
        assert_eq!(hasil, vec![(1, 0)]);
        motor.geser_riwayat(2);
        assert_eq!(motor.indeks_navigasi_perintah(), hasil);
    }
    #[test]
    fn identitas_yang_ambigu_tidak_menjadi_tujuan() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        let identitas = motor.penanda_baris_eksekusi[0].1;
        motor.motor.uji_identitas_sel(0, 1, Some(identitas));
        assert!(motor.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn identitas_yang_hilang_tidak_menjadi_tujuan() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.motor.uji_identitas_sel(0, 0, None);
        assert!(motor.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn alternate_screen_menonaktifkan_indeks() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\x1b[?1049h");
        assert!(motor.indeks_navigasi_perintah().is_empty());
        motor.terima(b"\x1b[?1049l");
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
    }
    #[test]
    fn synchronized_output_dengan_buffer_menonaktifkan_indeks() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
        motor.terima(b"\x1b[?2026h");
        assert!(motor.motor.uji_batas_sinkronisasi().is_some());
        motor.terima(b"\r\noutput tertunda");
        assert!(motor.motor.uji_jumlah_aksi_sinkronisasi() > 0);
        assert!(motor.indeks_navigasi_perintah().is_empty());
        motor.terima(b"\x1b[?2026l");
        assert!(motor.motor.uji_batas_sinkronisasi().is_none());
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
        assert_eq!(motor.baris_layar()[1], "output tertunda");
    }
    #[test]
    fn synchronized_output_menonaktifkan_indeks_sementara() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\x1b[?2026h");
        assert!(motor.indeks_navigasi_perintah().is_empty());
        motor.terima(b"\x1b[?2026l");
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
    }
    #[test]
    fn penghapusan_scrollback_menghapus_tujuan_lama() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\x1b[2J\x1b[3J");
        assert!(motor.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn indeks_terisolasi_antar_motor() {
        let mut pertama = MotorTerminalVt::baru(40, 8).unwrap();
        let kedua = MotorTerminalVt::baru(40, 8).unwrap();
        pertama.terima(b"PS C:> echo test");
        assert!(pertama.tandai_baris_eksekusi(1));
        assert_eq!(pertama.indeks_navigasi_perintah(), vec![(1, 0)]);
        assert!(kedua.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn indeks_tidak_melebihi_batas_penanda_eksekusi() {
        let mut motor = MotorTerminalVt::baru(40, 140).unwrap();
        for nomor in 1..=129u64 {
            motor.terima(b"PS C:> echo test");
            assert!(motor.tandai_baris_eksekusi(nomor));
            motor.terima(b"\r\n");
        }
        let hasil = motor.indeks_navigasi_perintah();
        assert_eq!(hasil.len(), BATAS_PENANDA_EKSEKUSI);
        assert_eq!(hasil.first(), Some(&(2, 1)));
        assert_eq!(hasil.last(), Some(&(129, 128)));
    }
    #[test]
    fn nomor_eksekusi_duplikat_ditolak() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo pertama");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nPS C:> echo kedua");
        assert!(motor.tandai_baris_eksekusi(1));
        assert!(motor.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn beberapa_identitas_pada_baris_yang_sama_ditolak() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo pertama");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nPS C:> echo kedua");
        assert!(motor.tandai_baris_eksekusi(2));
        let identitas = motor.penanda_baris_eksekusi[1].1;
        motor.motor.uji_identitas_sel(1, 0, None);
        motor.motor.uji_identitas_sel(0, 1, Some(identitas));
        assert!(motor.indeks_navigasi_perintah().is_empty());
    }
    #[test]
    fn indeks_tidak_mengubah_grid_dan_generasi_arsip() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        let teks = motor.semua_baris();
        let generasi = motor.generasi_riwayat();
        let versi = motor.versi_pemetaan_blok();
        let kursor = motor.posisi_kursor();
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
        assert_eq!(motor.semua_baris(), teks);
        assert_eq!(motor.generasi_riwayat(), generasi);
        assert_eq!(motor.versi_pemetaan_blok(), versi);
        assert_eq!(motor.posisi_kursor(), kursor);
    }
}

#[cfg(test)]
mod pengujian_guard_sinkronisasi_navigasi {
    use super::*;
    #[test]
    fn guard_mendeteksi_sinkronisasi_sebelum_buffer_terisi() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        assert!(!motor.sinkronisasi_output_aktif());
        motor.terima(b"\x1b[?2026h");
        assert!(motor.sinkronisasi_output_aktif());
        assert_eq!(motor.motor.uji_jumlah_aksi_sinkronisasi(), 0);
        assert!(motor.posisi_batas_shell().is_none());
        motor.terima(b"\x1b[?2026l");
        assert!(!motor.sinkronisasi_output_aktif());
        assert!(motor.posisi_batas_shell().is_some());
    }
    #[test]
    fn guard_dipulihkan_setelah_timeout_sinkronisasi() {
        let mut motor = MotorTerminalVt::baru(40, 8).unwrap();
        motor.terima(b"\x1b[?2026h");
        motor.terima(b"output");
        assert!(motor.sinkronisasi_output_aktif());
        let batas = motor.motor.uji_batas_sinkronisasi().unwrap();
        assert!(motor.periksa_timeout_sinkronisasi(batas));
        assert!(!motor.sinkronisasi_output_aktif());
        assert!(motor.posisi_batas_shell().is_some());
        assert_eq!(motor.baris_layar()[0], "output");
    }
}

#[cfg(test)]
mod pengujian_cache_indeks_navigasi {
    use super::*;
    fn buat_motor() -> MotorTerminalVt {
        let mut motor = MotorTerminalVt::baru(60, 8).unwrap();
        motor.terima(b"PS C:> echo pertama");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\noutput\r\nPS C:> echo kedua");
        assert!(motor.tandai_baris_eksekusi(2));
        motor.terima(b"\r\noutput\r\n");
        motor
    }
    fn jumlah_pembaruan(motor: &MotorTerminalVt) -> usize {
        motor.cache_navigasi_perintah.borrow().jumlah_pembaruan
    }
    #[test]
    fn motor_tanpa_penanda_tidak_membangun_cache() {
        let motor = MotorTerminalVt::baru(60, 8).unwrap();
        assert!(motor.indeks_navigasi_perintah().is_empty());
        assert_eq!(motor.posisi_navigasi_perintah(1), None);
        assert_eq!(jumlah_pembaruan(&motor), 0);
    }
    #[test]
    fn permintaan_berulang_menggunakan_cache_yang_sama() {
        let motor = buat_motor();
        for _ in 0..20 {
            assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0), (2, 2)]);
            assert_eq!(motor.posisi_navigasi_perintah(1), Some(0));
            assert_eq!(motor.posisi_navigasi_perintah(2), Some(2));
            assert_eq!(motor.posisi_navigasi_perintah(99), None);
        }
        assert_eq!(jumlah_pembaruan(&motor), 1);
    }
    #[test]
    fn scroll_viewport_tidak_membangun_ulang_cache() {
        let mut motor = buat_motor();
        motor.terima(b"A\r\nB\r\nC\r\nD\r\nE");
        let sebelum = motor.indeks_navigasi_perintah();
        assert!(motor.jumlah_baris_riwayat() > 0);
        motor.geser_riwayat(1);
        assert_eq!(motor.indeks_navigasi_perintah(), sebelum);
        assert_eq!(jumlah_pembaruan(&motor), 1);
        motor.kembali_ke_bawah();
        assert_eq!(motor.indeks_navigasi_perintah(), sebelum);
        assert_eq!(jumlah_pembaruan(&motor), 1);
    }
    #[test]
    fn output_baru_memperbarui_cache() {
        let mut motor = buat_motor();
        motor.indeks_navigasi_perintah();
        motor.terima(b"output tambahan");
        assert_eq!(motor.indeks_navigasi_perintah(), motor.hitung_indeks_navigasi_perintah());
        assert_eq!(jumlah_pembaruan(&motor), 2);
    }
    #[test]
    fn resize_memvalidasi_ulang_identitas_grid() {
        let mut motor = buat_motor();
        motor.indeks_navigasi_perintah();
        assert!(motor.ubah_ukuran(40, 8));
        assert_eq!(motor.indeks_navigasi_perintah(), motor.hitung_indeks_navigasi_perintah());
        assert_eq!(jumlah_pembaruan(&motor), 2);
    }
    #[test]
    fn penanda_baru_memperbarui_cache_tanpa_output() {
        let mut motor = MotorTerminalVt::baru(60, 8).unwrap();
        motor.terima(b"PS C:> echo pertama");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nPS C:> echo kedua");
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0)]);
        let generasi = motor.generasi_riwayat();
        assert!(motor.tandai_baris_eksekusi(2));
        assert_eq!(motor.generasi_riwayat(), generasi);
        assert_eq!(motor.indeks_navigasi_perintah(), vec![(1, 0), (2, 1)]);
        assert_eq!(jumlah_pembaruan(&motor), 2);
    }
    #[test]
    fn pengarsipan_menghapus_target_yang_keluar_dari_ram() {
        let mut motor = MotorTerminalVt::baru(60, 3).unwrap();
        motor.terima(b"PS C:> echo test");
        assert!(motor.tandai_baris_eksekusi(1));
        motor.terima(b"\r\nA\r\nB\r\nC\r\nD");
        assert_eq!(motor.posisi_navigasi_perintah(1), Some(0));
        let batch = motor.siapkan_batch_arsip(1);
        let generasi = motor.generasi_riwayat();
        assert_eq!(batch, vec!["PS C:> echo test"]);
        assert!(motor.konfirmasi_batch_arsip_terverifikasi(generasi, &batch,));
        assert_eq!(motor.posisi_navigasi_perintah(1), None);
        assert!(motor.indeks_navigasi_perintah().is_empty());
        assert_eq!(jumlah_pembaruan(&motor), 2);
    }
    #[test]
    fn alternate_screen_tidak_menggunakan_cache_utama() {
        let mut motor = buat_motor();
        let sebelum = motor.indeks_navigasi_perintah();
        motor.terima(b"\x1b[?1049h");
        assert!(motor.indeks_navigasi_perintah().is_empty());
        assert_eq!(motor.posisi_navigasi_perintah(1), None);
        assert_eq!(jumlah_pembaruan(&motor), 1);
        motor.terima(b"\x1b[?1049l");
        assert_eq!(motor.indeks_navigasi_perintah(), sebelum);
        assert_eq!(jumlah_pembaruan(&motor), 2);
    }
    #[test]
    fn synchronized_output_menangguhkan_cache() {
        let mut motor = buat_motor();
        assert_eq!(motor.posisi_navigasi_perintah(1), Some(0));
        motor.terima(b"\x1b[?2026h");
        assert_eq!(motor.posisi_navigasi_perintah(1), None);
        assert!(motor.indeks_navigasi_perintah().is_empty());
        assert_eq!(jumlah_pembaruan(&motor), 1);
        motor.terima(b"output tertunda");
        assert_eq!(motor.posisi_navigasi_perintah(1), None);
        assert_eq!(jumlah_pembaruan(&motor), 1);
        motor.terima(b"\x1b[?2026l");
        assert_eq!(motor.posisi_navigasi_perintah(1), Some(0));
        assert_eq!(jumlah_pembaruan(&motor), 2);
    }
    #[test]
    fn cache_terisolasi_antar_motor() {
        let pertama = buat_motor();
        let kedua = buat_motor();
        pertama.indeks_navigasi_perintah();
        assert_eq!(jumlah_pembaruan(&pertama), 1);
        assert_eq!(jumlah_pembaruan(&kedua), 0);
        assert_eq!(kedua.posisi_navigasi_perintah(2), Some(2));
        assert_eq!(jumlah_pembaruan(&pertama), 1);
        assert_eq!(jumlah_pembaruan(&kedua), 1);
    }
}

#[cfg(test)]
mod rel004b4_clear_tests {
    use super::*;
    #[test]
    fn ed2_riwayat_sesi_tidak_menggandakan_layar_kosong() {
        let mut motor = MotorTerminalVt::baru(8, 3).unwrap();
        motor.terima(b"A\r\nB\x1b[2J");
        assert_eq!(motor.salin_riwayat_akhir().unwrap(), ["A", "B"]);
        assert_eq!(motor.baris_layar(), ["", "", ""]);
        motor.terima(b"\x1b[2J");
        assert_eq!(motor.salin_riwayat_akhir().unwrap(), ["A", "B"]);
        motor.terima(b"\x1b[?1049hX\x1b[2J\x1b[?1049l");
        assert_eq!(motor.salin_riwayat_akhir().unwrap(), ["A", "B"]);
        motor.terima(b"\x1b[3J");
        assert_eq!(motor.jumlah_baris_riwayat(), 0);
    }
}
