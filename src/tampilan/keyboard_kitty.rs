/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Kitty keyboard
 * Purpose: Routes keyboard events to their owning terminal session
 */

use gpui::{KeyDownEvent, Keystroke};
use waifujahat_terminal::terminal::{JenisAksiTombol, PengubahTombol, RekamanTombolWin32, TombolKhusus, TombolTerminal};
use super::{input_win32::identitas_tombol_win32, interaksi::petakan_tombol_khusus, ruang_sesi::RuangSesi};

pub(super) fn identitas_tombol_kitty(nama: &str, rekaman: Option<RekamanTombolWin32>) -> String {
    match rekaman {
        Some(rekaman) if matches!(rekaman.kode_virtual, 0x21..=0x28 | 0x2D | 0x2E) => {
            format!("kitty:{}", identitas_tombol_win32(rekaman))
        }
        _ => nama.to_owned(),
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum IdentitasTombolKitty {
    Unicode(char),
    Khusus(TombolKhusus),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TombolKittyDitekan {
    identitas: IdentitasTombolKitty,
    pengubah: PengubahTombol,
}

impl IdentitasTombolKitty {
    fn dari_keystroke(tombol: &Keystroke) -> Option<Self> {
        let nama = tombol.key.to_ascii_lowercase();
        if let Some(khusus) = petakan_tombol_khusus(&nama) {
            return Some(Self::Khusus(khusus));
        }
        if matches!(nama.as_str(), "escape" | "esc") {
            return Some(Self::Unicode('\x1b'));
        }
        if !tombol.modifiers.control && !tombol.modifiers.alt {
            return None;
        }
        if nama == "space" {
            return Some(Self::Unicode(' '));
        }
        let mut karakter = nama.chars();
        let pertama = karakter.next()?;
        karakter.next().is_none().then_some(Self::Unicode(pertama))
    }
}

fn pengubah_keystroke(tombol: &Keystroke) -> PengubahTombol {
    PengubahTombol { shift: tombol.modifiers.shift, alt: tombol.modifiers.alt, kontrol: tombol.modifiers.control }
}

fn aksi_kitty_membatalkan_navigasi(aksi: JenisAksiTombol) -> bool {
    matches!(aksi, JenisAksiTombol::Tekan | JenisAksiTombol::Ulang)
}

impl RuangSesi {
    fn kirim_aksi_kitty(
        &mut self,
        identitas: IdentitasTombolKitty,
        pengubah: PengubahTombol,
        aksi: JenisAksiTombol,
    ) -> bool {
        if !self.keadaan.motor.kitty_aktif() {
            return false;
        }
        let data = match identitas {
            IdentitasTombolKitty::Unicode(karakter) => self.keadaan.motor.sandi_unicode_kitty(karakter, pengubah, aksi),
            IdentitasTombolKitty::Khusus(khusus) => {
                self.keadaan.motor.sandi_tombol_dengan_aksi(TombolTerminal::Khusus(khusus, pengubah), aksi)
            }
        };
        let Some(data) = data else {
            return false;
        };
        let Some(sesi) = &self.sesi else {
            return false;
        };
        if let Err(kesalahan) = sesi.kirim_bytes(&data) {
            self.status = format!("Gagal mengirim input Kitty: {kesalahan}");
            return false;
        }
        if !data.is_empty() && aksi_kitty_membatalkan_navigasi(aksi) {
            self.batalkan_navigasi_karena_input();
        }
        true
    }
    pub(super) fn kirim_tombol_kitty(
        &mut self,
        kejadian: &KeyDownEvent,
        rekaman: Option<RekamanTombolWin32>,
        identitas_rute: &str,
        diulang: bool,
    ) -> bool {
        if !self.keadaan.motor.kitty_aktif() || kejadian.keystroke.modifiers.platform {
            return false;
        }
        let keypad = rekaman.and_then(|rekaman| rekaman.kode_keypad_navigasi_kitty());
        let identitas = if self.keadaan.motor.kitty_disambiguasi_aktif() && let Some(keypad) = keypad {
            Some(IdentitasTombolKitty::Unicode(keypad))
        } else {
            IdentitasTombolKitty::dari_keystroke(&kejadian.keystroke)
        };
        let Some(identitas) = identitas else {
            return false;
        };
        if diulang {
            return true;
        }
        let pengubah = pengubah_keystroke(&kejadian.keystroke);
        if self.kirim_aksi_kitty(identitas, pengubah, JenisAksiTombol::Tekan) {
            self.tombol_kitty_ditekan
                .insert(identitas_rute.to_owned(), TombolKittyDitekan { identitas, pengubah });
        }
        true
    }
    pub(super) fn ulangi_tombol_kitty(&mut self, identitas_rute: &str, tombol: &Keystroke) -> bool {
        let Some(ditekan) = self.tombol_kitty_ditekan.get(identitas_rute).copied() else {
            return false;
        };
        let pengubah = pengubah_keystroke(tombol);
        if self.kirim_aksi_kitty(ditekan.identitas, pengubah, JenisAksiTombol::Ulang)
            && let Some(ditekan) = self.tombol_kitty_ditekan.get_mut(identitas_rute)
        {
            ditekan.pengubah = pengubah;
        }
        true
    }
    pub(super) fn lepas_tombol_kitty(&mut self, identitas_rute: &str, tombol: &Keystroke) -> bool {
        let Some(ditekan) = self.tombol_kitty_ditekan.remove(identitas_rute) else {
            return false;
        };
        self.kirim_aksi_kitty(ditekan.identitas, pengubah_keystroke(tombol), JenisAksiTombol::Lepas);
        true
    }
    pub(super) fn lepas_semua_tombol_kitty(&mut self) {
        let daftar = std::mem::take(&mut self.tombol_kitty_ditekan);
        if !self.keadaan.motor.kitty_pelaporan_aksi_aktif() {
            return;
        }
        for tombol in daftar.into_values() {
            self.kirim_aksi_kitty(tombol.identitas, tombol.pengubah, JenisAksiTombol::Lepas);
        }
    }
}

#[cfg(test)]
mod pengujian_pembatalan_input_kitty {
    use super::*;
    #[test]
    fn aksi_tekan_membatalkan_navigasi() {
        assert!(aksi_kitty_membatalkan_navigasi(JenisAksiTombol::Tekan));
    }
    #[test]
    fn aksi_ulang_membatalkan_navigasi() {
        assert!(aksi_kitty_membatalkan_navigasi(JenisAksiTombol::Ulang));
    }
    #[test]
    fn aksi_lepas_mempertahankan_navigasi() {
        assert!(!aksi_kitty_membatalkan_navigasi(JenisAksiTombol::Lepas));
    }
}
