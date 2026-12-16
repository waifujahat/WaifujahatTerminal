/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Win32 keyboard
 * Purpose: Encodes native Windows keyboard records
 */

use std::num::NonZeroU16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RekamanTombolWin32 {
    pub kode_virtual: u16,
    pub kode_pindai: u16,
    pub unicode: u16,
    pub ditekan: bool,
    pub status_kontrol: u32,
    pub jumlah_pengulangan: NonZeroU16,
}

fn kode_keypad_navigasi_kitty(kode: u16) -> Option<char> {
    char::from_u32(match kode {
        0x25 => 57417,
        0x27 => 57418,
        0x26 => 57419,
        0x28 => 57420,
        0x21 => 57421,
        0x22 => 57422,
        0x24 => 57423,
        0x23 => 57424,
        0x2D => 57425,
        0x2E => 57426,
        _ => return None,
    })
}

impl RekamanTombolWin32 {
    pub fn kode_keypad_navigasi_kitty(&self) -> Option<char> {
        if self.status_kontrol & 0x0100 != 0 || self.kode_pindai == 0 {
            return None;
        }
        kode_keypad_navigasi_kitty(self.kode_virtual)
    }
    pub fn sandi(&self) -> Vec<u8> {
        format!(
            "\x1b[{};{};{};{};{};{}_",
            self.kode_virtual,
            self.kode_pindai,
            self.unicode,
            u8::from(self.ditekan),
            self.status_kontrol,
            self.jumlah_pengulangan,
        )
        .into_bytes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetadataTombolWin32 {
    pub kode_virtual: u16,
    pub kode_pindai: u16,
    pub ditekan: bool,
    pub ditekan_sebelumnya: bool,
    pub diperluas: bool,
    pub konteks_alt: bool,
    pub jumlah_pengulangan: NonZeroU16,
}

impl MetadataTombolWin32 {
    pub fn dari_pesan(kode_virtual: u16, parameter: u32) -> Option<Self> {
        let jumlah_pengulangan = NonZeroU16::new(parameter as u16)?;
        Some(Self {
            kode_virtual,
            kode_pindai: ((parameter >> 16) & 0xff) as u16,
            ditekan: parameter & (1 << 31) == 0,
            ditekan_sebelumnya: parameter & (1 << 30) != 0,
            diperluas: parameter & (1 << 24) != 0,
            konteks_alt: parameter & (1 << 29) != 0,
            jumlah_pengulangan,
        })
    }
}

impl MetadataTombolWin32 {
    pub fn status_kontrol(&self, keadaan: &[u8; 256]) -> u32 {
        let mut status = if self.diperluas { 0x0100 } else { 0 };
        for (kode, flag) in [
            (0xA5, 0x0001), // Right Alt
            (0xA4, 0x0002), // Left Alt
            (0xA3, 0x0004), // Right Ctrl
            (0xA2, 0x0008), // Left Ctrl
            (0x10, 0x0010), // Shift
        ] {
            if keadaan[kode] & 0x80 != 0 {
                status |= flag;
            }
        }
        for (kode, flag) in [
            (0x90, 0x0020), // Num Lock
            (0x91, 0x0040), // Scroll Lock
            (0x14, 0x0080), // Caps Lock
        ] {
            if keadaan[kode] & 0x01 != 0 {
                status |= flag;
            }
        }
        status
    }
    pub fn ke_rekaman(&self, unicode: u16, keadaan: &[u8; 256]) -> RekamanTombolWin32 {
        RekamanTombolWin32 {
            kode_virtual: self.kode_virtual,
            kode_pindai: self.kode_pindai,
            unicode,
            ditekan: self.ditekan,
            status_kontrol: self.status_kontrol(keadaan),
            jumlah_pengulangan: self.jumlah_pengulangan,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetadataKittyWin32 {
    kode: u32,
    akhiran: char,
    kode_shift: Option<char>,
    kode_layout_dasar: Option<char>,
    modifier: u8,
    aksi: super::JenisAksiTombol,
    pub jumlah_pengulangan: NonZeroU16,
}

impl MetadataKittyWin32 {
    pub fn sandi_report_all(&self, flag: u16, teks: &str) -> Option<Vec<u8>> {
        use super::JenisAksiTombol;
        if flag & 8 == 0 || (self.aksi == JenisAksiTombol::Lepas && flag & 2 == 0) {
            return None;
        }
        if self.akhiran == 'u' {
            return super::sandi_kitty_csi_u_lanjutan(
                super::PeristiwaKittyCsiU {
                    kode: self.kode,
                    kode_shift: self.kode_shift,
                    kode_layout_dasar: self.kode_layout_dasar,
                    modifier: self.modifier,
                    aksi: self.aksi,
                    teks,
                },
                flag,
            );
        }
        if !teks.is_empty() && self.aksi != JenisAksiTombol::Lepas {
            return None;
        }
        let parameter = u16::from(self.modifier) + 1;
        let aksi = match (flag & 2 != 0, self.aksi) {
            (true, JenisAksiTombol::Ulang) => ":2",
            (true, JenisAksiTombol::Lepas) => ":3",
            _ => "",
        };
        let kode = self.kode;
        let akhiran = self.akhiran;
        let hasil = if parameter == 1 && aksi.is_empty() {
            if kode == 1 && akhiran != '~' { format!("\x1b[{akhiran}") } else { format!("\x1b[{kode}{akhiran}") }
        } else {
            format!("\x1b[{kode};{parameter}{aksi}{akhiran}")
        };
        Some(hasil.into_bytes())
    }
}

impl MetadataTombolWin32 {
    fn kode_virtual_kitty(&self) -> u16 {
        match self.kode_virtual {
            0x10 if self.kode_pindai == 0x36 => 0xA1,
            0x10 => 0xA0,
            0x11 if self.diperluas => 0xA3,
            0x11 => 0xA2,
            0x12 if self.diperluas => 0xA5,
            0x12 => 0xA4,
            kode => kode,
        }
    }
    fn modifier_kitty(&self, keadaan: &[u8; 256]) -> u8 {
        let kode = self.kode_virtual_kitty();
        let aktif = |k: u16| {
            if kode == k { self.ditekan } else { keadaan[usize::from(k)] & 0x80 != 0 }
        };
        u8::from(aktif(0xA0) || aktif(0xA1))
            | (u8::from(aktif(0xA4) || aktif(0xA5)) << 1)
            | (u8::from(aktif(0xA2) || aktif(0xA3)) << 2)
            | (u8::from(aktif(0x5B) || aktif(0x5C)) << 3)
            | (u8::from(keadaan[0x14] & 1 != 0) << 6)
            | (u8::from(keadaan[0x90] & 1 != 0) << 7)
    }
    fn kode_fungsional_kitty(&self) -> Option<(u32, char)> {
        let kode = self.kode_virtual_kitty();
        if !self.diperluas {
            if let Some(keypad) = kode_keypad_navigasi_kitty(kode) {
                return Some((u32::from(keypad), 'u'));
            }
            if kode == 0x0C {
                return Some((1, 'E'));
            }
        }
        Some(match kode {
            0x1B => (27, 'u'),
            0x0D if self.diperluas => (57414, 'u'),
            0x0D => (13, 'u'),
            0x09 => (9, 'u'),
            0x08 => (127, 'u'),
            0x2D => (2, '~'),
            0x2E => (3, '~'),
            0x25 => (1, 'D'),
            0x27 => (1, 'C'),
            0x26 => (1, 'A'),
            0x28 => (1, 'B'),
            0x21 => (5, '~'),
            0x22 => (6, '~'),
            0x24 => (1, 'H'),
            0x23 => (1, 'F'),
            0x14 => (57358, 'u'),
            0x91 => (57359, 'u'),
            0x90 => (57360, 'u'),
            0x2C => (57361, 'u'),
            0x13 => (57362, 'u'),
            0x5D => (57363, 'u'),
            0x70 => (1, 'P'),
            0x71 => (1, 'Q'),
            0x72 => (13, '~'),
            0x73 => (1, 'S'),
            0x74 => (15, '~'),
            0x75 => (17, '~'),
            0x76 => (18, '~'),
            0x77 => (19, '~'),
            0x78 => (20, '~'),
            0x79 => (21, '~'),
            0x7A => (23, '~'),
            0x7B => (24, '~'),
            0x7C..=0x87 => (57376 + u32::from(kode - 0x7C), 'u'),
            0x60..=0x69 => (57399 + u32::from(kode - 0x60), 'u'),
            0x6E => (57409, 'u'),
            0x6F => (57410, 'u'),
            0x6A => (57411, 'u'),
            0x6D => (57412, 'u'),
            0x6B => (57413, 'u'),
            0x6C => (57416, 'u'),
            0xB3 => (57430, 'u'),
            0xB2 => (57432, 'u'),
            0xB0 => (57435, 'u'),
            0xB1 => (57436, 'u'),
            0xAE => (57438, 'u'),
            0xAF => (57439, 'u'),
            0xAD => (57440, 'u'),
            0xA0 => (57441, 'u'),
            0xA2 => (57442, 'u'),
            0xA4 => (57443, 'u'),
            0x5B => (57444, 'u'),
            0xA1 => (57447, 'u'),
            0xA3 => (57448, 'u'),
            0xA5 => (57449, 'u'),
            0x5C => (57450, 'u'),
            _ => return None,
        })
    }
    fn kode_layout_pc101(&self) -> Option<char> {
        if self.diperluas {
            return None;
        }
        let kode = self.kode_pindai;
        let nilai = match kode {
            0x02..=0x0D => b"1234567890-="[usize::from(kode - 0x02)],
            0x10..=0x1B => b"qwertyuiop[]"[usize::from(kode - 0x10)],
            0x1E..=0x28 => b"asdfghjkl;'"[usize::from(kode - 0x1E)],
            0x29 => b'`',
            0x2B => b'\\',
            0x2C..=0x35 => b"zxcvbnm,./"[usize::from(kode - 0x2C)],
            0x39 => b' ',
            _ => return None,
        };
        Some(char::from(nilai))
    }
    pub fn ke_kitty(
        &self,
        keadaan: &[u8; 256],
        normal: Option<char>,
        shift: Option<char>,
    ) -> Option<MetadataKittyWin32> {
        use super::JenisAksiTombol;
        let (kode, akhiran, kode_shift, kode_layout_dasar) = if let Some((kode, akhiran)) = self.kode_fungsional_kitty()
        {
            (kode, akhiran, None, None)
        } else {
            let karakter = normal.filter(|karakter| !karakter.is_control())?;
            (u32::from(karakter), 'u', shift.filter(|nilai| !nilai.is_control()), self.kode_layout_pc101())
        };
        let aksi = if !self.ditekan {
            JenisAksiTombol::Lepas
        } else if self.ditekan_sebelumnya {
            JenisAksiTombol::Ulang
        } else {
            JenisAksiTombol::Tekan
        };
        Some(MetadataKittyWin32 {
            kode,
            akhiran,
            kode_shift,
            kode_layout_dasar,
            modifier: self.modifier_kitty(keadaan),
            aksi,
            jumlah_pengulangan: self.jumlah_pengulangan,
        })
    }
}
