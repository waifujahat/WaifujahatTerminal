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

#[cfg(test)]
pub(super) fn jalankan_pembaca(pembaca: Box<dyn Read + Send>, pengirim: SyncSender<PesanTerminal>) {
    let _ = jalankan_pembaca_sesi(pembaca, pengirim, false, &OnceLock::new());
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

#[cfg(test)]
mod pengujian {
    use std::{io::{self, Cursor}, sync::mpsc};
    use super::*;
    use super::super::kanal_sinyal_runtime;
    use std::{future::Future, pin::Pin, task::{Context, Poll, Waker}};
    #[test]
    fn registrasi_mencakup_pesan_sebelum_sinyal() {
        let sinyal = OnceLock::new();
        let (pengirim, penerima) = mpsc::sync_channel(2);
        kirim_peristiwa(&pengirim, &sinyal, PesanTerminal::Keluaran(vec![1])).unwrap();
        let (notifikasi, mut tunggu) = kanal_sinyal_runtime();
        assert!(pasang_sinyal(&sinyal, notifikasi.clone()));
        assert!(!pasang_sinyal(&sinyal, notifikasi));
        let mut konteks = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Keluaran(data)) if data == [1]));
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Pending);
    }
    #[test]
    fn pembaca_memberi_sinyal_output_dan_eof() {
        use std::{sync::{Arc, atomic::AtomicUsize}, task::Wake};
        #[derive(Default)]
        struct Penghitung(AtomicUsize);
        impl Wake for Penghitung {
            fn wake(self: Arc<Self>) { self.0.fetch_add(1, Ordering::Relaxed); }
        }
        let sinyal = OnceLock::new();
        let (notifikasi, mut tunggu) = kanal_sinyal_runtime();
        assert!(pasang_sinyal(&sinyal, notifikasi));
        let mut konteks = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        let hitung = Arc::new(Penghitung::default());
        let waker = Waker::from(Arc::clone(&hitung));
        let mut konteks = Context::from_waker(&waker);
        let mut waiter = tunggu.tunggu();
        assert_eq!(Pin::new(&mut waiter).poll(&mut konteks), Poll::Pending);
        let (pengirim, penerima) = mpsc::sync_channel(3);
        assert_eq!(jalankan_pembaca_sesi(Box::new(Cursor::new(vec![42; 4100])), pengirim, false, &sinyal), 4100);
        assert_eq!(hitung.0.load(Ordering::Relaxed), 1);
        assert_eq!(Pin::new(&mut waiter).poll(&mut konteks), Poll::Ready(()));
        drop(waiter);
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Keluaran(data)) if data == [42; 4096]));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Keluaran(data)) if data == [42; 4]));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Berakhir)));
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Pending);
    }
    #[test]
    fn pembaca_gagal_memberi_sinyal_kesalahan_dan_eof() {
        let sinyal = OnceLock::new();
        let (notifikasi, mut tunggu) = kanal_sinyal_runtime();
        assert!(pasang_sinyal(&sinyal, notifikasi));
        let mut konteks = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        let (pengirim, penerima) = mpsc::sync_channel(2);
        assert_eq!(jalankan_pembaca_sesi(Box::new(PembacaGagal), pengirim, false, &sinyal), 0);
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Kesalahan(teks)) if teks.contains("pembaca uji")));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Berakhir)));
    }
    #[test]
    fn penulis_gagal_memberi_sinyal_kesalahan() {
        struct PenulisGagal;
        impl Write for PenulisGagal {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> { Err(io::Error::other("penulis uji")) }
            fn flush(&mut self) -> io::Result<()> { Ok(()) }
        }
        let sinyal = OnceLock::new();
        let (notifikasi, mut tunggu) = kanal_sinyal_runtime();
        assert!(pasang_sinyal(&sinyal, notifikasi));
        let mut konteks = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        let (masukan, penerima_masukan) = mpsc::channel();
        let (pengirim, penerima) = mpsc::sync_channel(1);
        masukan.send(vec![1]).unwrap();
        jalankan_penulis_sesi(Box::new(PenulisGagal), penerima_masukan, pengirim, &AtomicBool::new(false), &sinyal);
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Kesalahan(teks)) if teks.contains("penulis uji")));
    }
    #[test]
    fn pengiriman_gagal_tidak_memberi_sinyal() {
        let sinyal = OnceLock::new();
        let (notifikasi, mut tunggu) = kanal_sinyal_runtime();
        assert!(pasang_sinyal(&sinyal, notifikasi));
        let mut konteks = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        let (pengirim, penerima) = mpsc::sync_channel(1);
        drop(penerima);
        assert!(kirim_peristiwa(&pengirim, &sinyal, PesanTerminal::Berakhir).is_err());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Pending);
    }
    #[test]
    fn sinyal_tidak_mengganti_backpressure() {
        let sinyal = OnceLock::new();
        let (notifikasi, mut tunggu) = kanal_sinyal_runtime();
        assert!(pasang_sinyal(&sinyal, notifikasi));
        let mut konteks = Context::from_waker(Waker::noop());
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        let (pengirim, penerima) = mpsc::sync_channel(1);
        kirim_peristiwa(&pengirim, &sinyal, PesanTerminal::Keluaran(vec![1])).unwrap();
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        assert!(matches!(pengirim.try_send(PesanTerminal::Berakhir), Err(mpsc::TrySendError::Full(_))));
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Pending);
        std::thread::scope(|lingkup| {
            let pekerja = lingkup.spawn(|| kirim_peristiwa(&pengirim, &sinyal, PesanTerminal::Berakhir));
            assert!(matches!(penerima.recv().unwrap(), PesanTerminal::Keluaran(data) if data == [1]));
            pekerja.join().unwrap().unwrap();
        });
        assert_eq!(Pin::new(&mut tunggu.tunggu()).poll(&mut konteks), Poll::Ready(()));
        assert!(matches!(penerima.try_recv(), Ok(PesanTerminal::Berakhir)));
    }
    #[test]
    fn membaca_output_dalam_pesan_terbatas() {
        let data = vec![b'X'; 4096 * 2 + 17];
        let (pengirim, penerima) = mpsc::sync_channel(4);
        jalankan_pembaca(Box::new(Cursor::new(data.clone())), pengirim);
        let mut hasil = Vec::new();
        loop {
            match penerima.try_recv().unwrap() {
                PesanTerminal::Keluaran(buffer) => {
                    assert!(buffer.len() <= 4096);
                    hasil.extend(buffer);
                }
                PesanTerminal::Berakhir => break,
                PesanTerminal::Kesalahan(pesan) => {
                    panic!("Pembacaan gagal: {pesan}");
                }
            }
        }
        assert_eq!(hasil, data);
    }
    struct PembacaGagal;
    impl Read for PembacaGagal {
        fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("Kesalahan pembaca uji"))
        }
    }
    #[test]
    fn melaporkan_kegagalan_dan_akhir_pembacaan() {
        let (pengirim, penerima) = mpsc::sync_channel(2);
        jalankan_pembaca(Box::new(PembacaGagal), pengirim);
        assert!(matches!(
            penerima.try_recv().unwrap(),
            PesanTerminal::Kesalahan(pesan)
                if pesan.contains("Kesalahan pembaca uji")
        ));
        assert!(matches!(penerima.try_recv().unwrap(), PesanTerminal::Berakhir));
    }
}
