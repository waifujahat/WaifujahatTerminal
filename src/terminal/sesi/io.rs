/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / PTY I/O workers
 * Purpose: Manages PTY reader and writer loops
 */

use std::{io::{ErrorKind, Read, Write}, sync::{OnceLock, atomic::{AtomicBool, Ordering}}};
use std::sync::mpsc::{Receiver, SendError, SyncSender};
use super::{PengirimSinyalRuntime, PesanTerminal};

pub(super) fn pasang_sinyal(sinyal: &OnceLock<PengirimSinyalRuntime>, pengirim: PengirimSinyalRuntime) -> bool {
    if sinyal.set(pengirim).is_err() {
        return false;
    }
    sinyal.get().unwrap().beri_sinyal();
    true
}
fn kirim_peristiwa(
    pengirim: &SyncSender<PesanTerminal>, sinyal: &OnceLock<PengirimSinyalRuntime>, pesan: PesanTerminal,
) -> Result<(), SendError<PesanTerminal>> {
    pengirim.send(pesan)?;
    if let Some(pengirim) = sinyal.get() {
        pengirim.beri_sinyal();
    }
    Ok(())
}

pub(super) fn jalankan_penulis_sesi(
    mut penulis: Box<dyn Write + Send>,
    penerima: Receiver<Vec<u8>>,
    pengirim: SyncSender<PesanTerminal>,
    berhenti: &AtomicBool,
    sinyal: &OnceLock<PengirimSinyalRuntime>,
) {
    while let Ok(masukan) = penerima.recv() {
        if berhenti.load(Ordering::Acquire) {
            break;
        }
        let hasil = penulis.write_all(&masukan).and_then(|_| penulis.flush());
        if let Err(kesalahan) = hasil {
            if berhenti.load(Ordering::Acquire) {
                break;
            }
            let pesan = PesanTerminal::Kesalahan(format!("Gagal menulis ke terminal: {kesalahan}"));
            let _ = kirim_peristiwa(&pengirim, sinyal, pesan);
            break;
        }
    }
}


pub(super) fn jalankan_pembaca_sesi(
    mut pembaca: Box<dyn Read + Send>,
    pengirim: SyncSender<PesanTerminal>,
    kuras_setelah_putus: bool,
    sinyal: &OnceLock<PengirimSinyalRuntime>,
) -> u64 {
    const UKURAN_BUFFER: usize = 4096;
    let mut total = 0_u64;
    let mut tersambung = true;
    let mut buffer = [0u8; UKURAN_BUFFER];
    loop {
        let jumlah = match pembaca.read(&mut buffer) {
            Ok(0) => break,
            Ok(jumlah) => jumlah,
            Err(kesalahan) if kesalahan.kind() == ErrorKind::Interrupted => {
                continue;
            }
            Err(kesalahan) if kesalahan.kind() == ErrorKind::BrokenPipe => {
                break;
            }
            Err(kesalahan) => {
                let pesan = PesanTerminal::Kesalahan(format!("Gagal membaca terminal: {kesalahan}"));
                let _ = kirim_peristiwa(&pengirim, sinyal, pesan);
                break;
            }
        };
        if std::env::var_os("WAIFUJAHAT_DEBUG_PTY").is_some() {
            eprintln!("[ConPTY RAW] {}", buffer[..jumlah].escape_ascii());
        }
        total = total.saturating_add(jumlah as u64);
        if tersambung
            && kirim_peristiwa(&pengirim, sinyal, PesanTerminal::Keluaran(buffer[..jumlah].to_vec())).is_err()
        {
            tersambung = false;
            if !kuras_setelah_putus {
                break;
            }
        }
    }
    let _ = kirim_peristiwa(&pengirim, sinyal, PesanTerminal::Berakhir);
    total
}
