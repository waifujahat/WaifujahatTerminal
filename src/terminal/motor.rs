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
