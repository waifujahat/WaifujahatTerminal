/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Keyboard protocol
 * Purpose: Defines keyboard protocols, Kitty mode stacks and negotiation
 */

use std::collections::VecDeque;
use super::parser_kitty::{ParserModeKitty, PerintahModeKitty};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProtokolKeyboard {
    #[default]
    Xterm,
    Win32,
    Kitty,
}

const BATAS_STACK: usize = 32;
const FLAG_DIDUKUNG: u16 = 0b00011;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PengaturanModeKitty {
    Ganti,
    Tambah,
    Hapus,
}

pub struct ModeKeyboardKitty {
    flag: u16,
    flag_didukung: u16,
    stack: VecDeque<u16>,
}

impl Default for ModeKeyboardKitty {
    fn default() -> Self { Self::dengan_flag_didukung(FLAG_DIDUKUNG) }
}

impl ModeKeyboardKitty {
    pub fn baru() -> Self { Self::default() }
    fn dengan_flag_didukung(flag_didukung: u16) -> Self {
        Self { flag: 0, flag_didukung: flag_didukung & 31, stack: VecDeque::new() }
    }
    pub fn flag(&self) -> u16 { self.flag }
    pub fn kedalaman(&self) -> usize { self.stack.len() }
    pub fn disambiguasi_aktif(&self) -> bool {
        self.flag & 9 != 0
    }
    pub fn pelaporan_aksi_aktif(&self) -> bool {
        self.flag & 2 != 0
    }
    pub fn atur(&mut self, flag: u16, pengaturan: PengaturanModeKitty) {
        let flag = flag & self.flag_didukung;
        self.flag = match pengaturan {
            PengaturanModeKitty::Ganti => flag,
            PengaturanModeKitty::Tambah => self.flag | flag,
            PengaturanModeKitty::Hapus => self.flag & !flag,
        };
    }
    pub fn dorong(&mut self, flag: u16) {
        if self.stack.len() >= BATAS_STACK {
            self.stack.pop_front();
        }
        self.stack.push_back(self.flag);
        self.flag = flag & self.flag_didukung;
    }
    pub fn keluarkan(&mut self, jumlah: usize) {
        if jumlah == 0 {
            return;
        }
        if jumlah > self.stack.len() {
            self.reset();
            return;
        }
        for _ in 0..jumlah {
            self.flag = self.stack.pop_back().unwrap_or_default();
        }
    }
    pub fn respons(&self) -> Vec<u8> {
        format!("\x1b[?{}u", self.flag).into_bytes()
    }
    pub fn reset(&mut self) {
        self.flag = 0;
        self.stack.clear();
    }
}

pub(super) struct NegosiasiKitty {
    parser: ParserModeKitty,
    utama: ModeKeyboardKitty,
    alternatif: ModeKeyboardKitty,
}

impl NegosiasiKitty {
    pub(super) fn baru() -> Self {
        Self {
            parser: ParserModeKitty::baru(),
            utama: ModeKeyboardKitty::baru(),
            alternatif: ModeKeyboardKitty::baru(),
        }
    }
    pub(super) fn baru_dengan_csi_u() -> Self {
        Self {
            parser: ParserModeKitty::baru(),
            utama: ModeKeyboardKitty::dengan_flag_didukung(31),
            alternatif: ModeKeyboardKitty::dengan_flag_didukung(31),
        }
    }
    pub(super) fn terima(&mut self, data: &[u8]) -> (usize, Option<PerintahModeKitty>) { self.parser.terima(data) }
    pub(super) fn mode(&self, alternatif: bool) -> &ModeKeyboardKitty {
        if alternatif { &self.alternatif } else { &self.utama }
    }
    pub(super) fn proses(&mut self, perintah: PerintahModeKitty, alternatif: bool) -> Option<Vec<u8>> {
        let mode = if alternatif { &mut self.alternatif } else { &mut self.utama };
        match perintah {
            PerintahModeKitty::Tanya => {
                return Some(mode.respons());
            }
            PerintahModeKitty::Dorong(flag) => {
                mode.dorong(flag);
            }
            PerintahModeKitty::Keluarkan(jumlah) => {
                mode.keluarkan(jumlah);
            }
            PerintahModeKitty::Atur(flag, pengaturan) => {
                mode.atur(flag, pengaturan);
            }
            PerintahModeKitty::Reset => {
                self.utama.reset();
                self.alternatif.reset();
            }
            PerintahModeKitty::PeralihanLayar => {}
        }
        None
    }
}
