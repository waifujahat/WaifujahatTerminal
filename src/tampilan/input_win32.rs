/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Win32 input
 * Purpose: Routes native keyboard records to their owning terminal session
 */

use waifujahat_terminal::terminal::{ProtokolKeyboard, RekamanTombolWin32};
use super::ruang_sesi::RuangSesi;
use std::num::NonZeroU16;

pub(super) fn identitas_tombol_win32(rekaman: RekamanTombolWin32) -> String {
    format!("win32:{}:{}:{}", rekaman.kode_virtual, rekaman.kode_pindai, rekaman.status_kontrol & 0x0100)
}

fn identitas_sama(awal: &RekamanTombolWin32, akhir: &RekamanTombolWin32) -> bool {
    awal.kode_virtual == akhir.kode_virtual
        && awal.kode_pindai == akhir.kode_pindai
        && (awal.status_kontrol & 0x0100) == (akhir.status_kontrol & 0x0100)
}

fn input_win32_membatalkan_navigasi(ditekan: bool, kode_virtual: u16) -> bool {
    ditekan
        && !matches!(
            kode_virtual,
            0x10..=0x12 | 0x5B..=0x5C | 0xA0..=0xA5
        )
}

impl RuangSesi {
    fn kirim_rekaman_win32(&mut self, rekaman: RekamanTombolWin32) -> bool {
        let Some(data) = self.keadaan.motor.sandi_rekaman_win32(rekaman) else {
            return false;
        };
        let Some(sesi) = &self.sesi else {
            return false;
        };
        if let Err(kesalahan) = sesi.kirim_bytes(&data) {
            self.status = format!("Gagal mengirim input Win32: {kesalahan}");
            return false;
        }
        if !data.is_empty() && input_win32_membatalkan_navigasi(rekaman.ditekan, rekaman.kode_virtual) {
            self.batalkan_navigasi_karena_input();
        }
        true
    }
    pub(super) fn tekan_tombol_win32(&mut self, rekaman: RekamanTombolWin32) -> bool {
        if !rekaman.ditekan || self.keadaan.motor.protokol_keyboard() != ProtokolKeyboard::Win32 || self.sesi.is_none()
        {
            return false;
        }
        if self.kirim_rekaman_win32(rekaman) {
            let identitas = identitas_tombol_win32(rekaman);
            self.tombol_win32_ditekan.insert(identitas, rekaman);
        }
        true
    }
    pub(super) fn ulangi_tombol_win32(&mut self, nama: &str, rekaman: Option<RekamanTombolWin32>) -> bool {
        let Some(sebelumnya) = self.tombol_win32_ditekan.get(nama).copied() else {
            return false;
        };
        if let Some(rekaman) = rekaman
            && rekaman.ditekan
            && identitas_sama(&sebelumnya, &rekaman)
            && self.kirim_rekaman_win32(rekaman)
        {
            self.tombol_win32_ditekan.insert(nama.to_owned(), rekaman);
        }
        true
    }
    pub(super) fn lepas_tombol_win32(&mut self, nama: &str, rekaman: Option<RekamanTombolWin32>) -> bool {
        let Some(sebelumnya) = self.tombol_win32_ditekan.remove(nama) else {
            return false;
        };
        let rekaman = rekaman
            .filter(|rekaman| !rekaman.ditekan && identitas_sama(&sebelumnya, rekaman))
            .unwrap_or(RekamanTombolWin32 { ditekan: false, jumlah_pengulangan: NonZeroU16::MIN, ..sebelumnya });
        self.kirim_rekaman_win32(rekaman);
        true
    }
    pub(super) fn lepas_semua_tombol_win32(&mut self) {
        let daftar = std::mem::take(&mut self.tombol_win32_ditekan);
        for rekaman in daftar.into_values() {
            self.kirim_rekaman_win32(RekamanTombolWin32 {
                ditekan: false,
                jumlah_pengulangan: NonZeroU16::MIN,
                ..rekaman
            });
        }
    }
}

#[cfg(test)]
mod pengujian_pembatalan_input_win32 {
    use super::*;
    #[test]
    fn penekanan_karakter_membatalkan_navigasi() {
        for kode in 0x41..=0x5A {
            assert!(input_win32_membatalkan_navigasi(true, kode));
        }
    }
    #[test]
    fn tombol_edit_dan_navigasi_shell_membatalkan_target() {
        for kode in [0x08, 0x09, 0x0D, 0x1B, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2E] {
            assert!(input_win32_membatalkan_navigasi(true, kode));
        }
    }
    #[test]
    fn modifier_umum_tidak_membatalkan_target() {
        for kode in [0x10, 0x11, 0x12] {
            assert!(!input_win32_membatalkan_navigasi(true, kode));
        }
    }
    #[test]
    fn modifier_kiri_dan_kanan_tidak_membatalkan_target() {
        for kode in 0xA0..=0xA5 {
            assert!(!input_win32_membatalkan_navigasi(true, kode));
        }
    }
    #[test]
    fn tombol_platform_tidak_membatalkan_target() {
        for kode in [0x5B, 0x5C] {
            assert!(!input_win32_membatalkan_navigasi(true, kode));
        }
    }
    #[test]
    fn pelepasan_tombol_tidak_membatalkan_target() {
        for kode in 0..=255 {
            assert!(!input_win32_membatalkan_navigasi(false, kode));
        }
    }
    #[test]
    fn pengulangan_penekanan_karakter_tetap_membatalkan_target() {
        for _ in 0..10 {
            assert!(input_win32_membatalkan_navigasi(true, 0x41));
        }
    }
    #[test]
    fn pengulangan_modifier_tetap_mempertahankan_target() {
        for _ in 0..10 {
            assert!(!input_win32_membatalkan_navigasi(true, 0x11));
        }
    }
}
