/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Shell process tracking
 * Purpose : Discovers and monitors descendant shell processes
 */

use std::collections::{HashMap, HashSet, VecDeque};
use std::{sync::{Arc, atomic::{AtomicBool, Ordering}}, thread, time::Duration};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use anyhow::Result;
use super::PengirimSinyalRuntime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProsesTerminal {
    pub id: u32,
    pub id_induk: u32,
    pub nama_program: String,
}

impl ProsesTerminal {
    pub fn merupakan_shell(&self) -> bool {
        ["powershell.exe", "pwsh.exe", "cmd.exe", "bash.exe", "wsl.exe"]
            .into_iter().any(|nama| self.nama_program.eq_ignore_ascii_case(nama))
    }
}

pub fn cari_shell_turunan(akar: u32, daftar: &[ProsesTerminal]) -> Vec<ProsesTerminal> {
    if akar == 0 || !daftar.iter().any(|proses| proses.id == akar) {
        return Vec::new();
    }
    let mut indeks = HashMap::<u32, Vec<&ProsesTerminal>>::new();
    for proses in daftar {
        indeks.entry(proses.id_induk).or_default().push(proses);
    }
    let mut antrean = VecDeque::from([akar]);
    let mut dikunjungi = HashSet::from([akar]);
    let mut hasil = Vec::new();
    while let Some(induk) = antrean.pop_front() {
        let Some(turunan) = indeks.get(&induk) else {
            continue;
        };
        for &proses in turunan {
            if !dikunjungi.insert(proses.id) {
                continue;
            }
            antrean.push_back(proses.id);
            if proses.merupakan_shell() {
                hasil.push(proses.clone());
            }
        }
    }
    hasil
}

#[cfg(windows)]
pub(super) fn potret_proses() -> Result<Vec<ProsesTerminal>> {
    use std::io;
    use std::mem::size_of;
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use windows_sys::Win32::{
        Foundation::{ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
        },
    };
    let handle = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error().into());
    }
    let _penjaga = unsafe { OwnedHandle::from_raw_handle(handle) };
    let mut entri = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut daftar = Vec::new();
    let mut berhasil = unsafe { Process32FirstW(handle, &mut entri) };
    while berhasil != 0 {
        let panjang = entri.szExeFile.iter().position(|karakter| *karakter == 0).unwrap_or(entri.szExeFile.len());
        daftar.push(ProsesTerminal {
            id: entri.th32ProcessID,
            id_induk: entri.th32ParentProcessID,
            nama_program: String::from_utf16_lossy(&entri.szExeFile[..panjang]),
        });
        berhasil = unsafe { Process32NextW(handle, &mut entri) };
    }
    let kesalahan = io::Error::last_os_error();
    if kesalahan.raw_os_error() != Some(ERROR_NO_MORE_FILES as i32) {
        return Err(kesalahan.into());
    }
    Ok(daftar)
}

#[cfg(not(windows))]
pub(super) fn potret_proses() -> Result<Vec<ProsesTerminal>> {
    anyhow::bail!("Pelacakan proses belum tersedia pada platform ini")
}

const INTERVAL_AKTIF: Duration = Duration::from_millis(500);
const INTERVAL_IDLE: Duration = Duration::from_secs(2);

fn interval_pemantauan(aktif: bool) -> Duration {
    if aktif { INTERVAL_AKTIF } else { INTERVAL_IDLE }
}

pub struct PemantauProsesShell {
    penerima: Receiver<Result<Vec<ProsesTerminal>>>,
    aktif: Arc<AtomicBool>,
    pengirim_bangun: SyncSender<()>,
}

impl PemantauProsesShell {
    pub fn baru(sinyal: PengirimSinyalRuntime) -> Result<Self> {
        let (pengirim, penerima) = mpsc::sync_channel(1);
        let (pengirim_bangun, penerima_bangun) = mpsc::sync_channel(1);
        let aktif = Arc::new(AtomicBool::new(false));
        let aktif_pekerja = Arc::clone(&aktif);
        let pekerja = thread::Builder::new().name("waifujahat-shell-monitor".into()).spawn(move || {
            loop {
                match pengirim.try_send(potret_proses()) {
                    Ok(()) => sinyal.beri_sinyal(),
                    Err(TrySendError::Full(_)) => {}
                    Err(TrySendError::Disconnected(_)) => {
                        break;
                    }
                }
                let interval = interval_pemantauan(aktif_pekerja.load(Ordering::Acquire));
                match penerima_bangun.recv_timeout(interval) {
                    Ok(()) | Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        })?;
        drop(pekerja);
        Ok(Self { penerima, aktif, pengirim_bangun })
    }
    pub fn atur_aktif(&self, aktif: bool) {
        if self.aktif.swap(aktif, Ordering::AcqRel) != aktif {
            let _ = self.pengirim_bangun.try_send(());
        }
    }
    pub fn ambil(&self) -> Option<Result<Vec<ProsesTerminal>>> {
        self.penerima.try_recv().ok()
    }
}
