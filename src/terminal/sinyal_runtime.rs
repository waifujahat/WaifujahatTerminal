/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Runtime signal
 * Purpose : Coalesces work notifications and wakes a single async consumer
 */

#![forbid(unsafe_code)]

use std::{future::Future, pin::Pin, sync::{Arc, Mutex}, task::{Context, Poll, Waker}};

#[derive(Default)]
struct KeadaanSinyal {
    tertunda: bool,
    waker: Option<Waker>,
}

#[derive(Clone)]
pub struct PengirimSinyalRuntime(Arc<Mutex<KeadaanSinyal>>);
pub struct PenerimaSinyalRuntime(Arc<Mutex<KeadaanSinyal>>);
pub struct TungguSinyalRuntime<'a> { penerima: &'a mut PenerimaSinyalRuntime }

pub fn kanal_sinyal_runtime() -> (PengirimSinyalRuntime, PenerimaSinyalRuntime) {
    let keadaan = Arc::new(Mutex::new(KeadaanSinyal::default()));
    (PengirimSinyalRuntime(Arc::clone(&keadaan)), PenerimaSinyalRuntime(keadaan))
}

impl PengirimSinyalRuntime {
    pub fn beri_sinyal(&self) {
        let waker = {
            let mut keadaan = self.0.lock().unwrap();
            keadaan.tertunda = true;
            keadaan.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

impl PenerimaSinyalRuntime {
    pub fn tunggu(&mut self) -> TungguSinyalRuntime<'_> { TungguSinyalRuntime { penerima: self } }
}

impl Future for TungguSinyalRuntime<'_> {
    type Output = ();
    fn poll(self: Pin<&mut Self>, konteks: &mut Context<'_>) -> Poll<()> {
        let baru = konteks.waker().clone();
        let (hasil, lama) = {
            let mut keadaan = self.penerima.0.lock().unwrap();
            if keadaan.tertunda {
                keadaan.tertunda = false;
                (Poll::Ready(()), keadaan.waker.take())
            } else {
                (Poll::Pending, keadaan.waker.replace(baru))
            }
        };
        drop(lama);
        hasil
    }
}

impl Drop for TungguSinyalRuntime<'_> {
    fn drop(&mut self) {
        let lama = self.penerima.0.lock().unwrap().waker.take();
        drop(lama);
    }
}

impl Drop for PenerimaSinyalRuntime {
    fn drop(&mut self) {
        let lama = self.0.lock().unwrap().waker.take();
        drop(lama);
    }
}

#[cfg(test)]
mod pengujian {
    use super::*;
    use std::{sync::{Barrier, atomic::{AtomicUsize, Ordering}}, task::Wake, thread};

    #[derive(Default)]
    struct Penghitung(AtomicUsize);
    impl Wake for Penghitung {
        fn wake(self: Arc<Self>) { self.wake_by_ref(); }
        fn wake_by_ref(self: &Arc<Self>) { self.0.fetch_add(1, Ordering::Relaxed); }
    }
    fn periksa(tunggu: &mut TungguSinyalRuntime<'_>, waker: &Waker) -> Poll<()> {
        Pin::new(tunggu).poll(&mut Context::from_waker(waker))
    }
    fn penghitung() -> (Arc<Penghitung>, Waker) {
        let hitung = Arc::new(Penghitung::default());
        let waker = Waker::from(Arc::clone(&hitung));
        (hitung, waker)
    }
    #[test]
    fn idle_tanpa_wakeup_spontan() {
        let (_pengirim, mut penerima) = kanal_sinyal_runtime();
        let (hitung, waker) = penghitung();
        let mut tunggu = penerima.tunggu();
        for _ in 0..32 {
            assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        }
        assert_eq!(hitung.0.load(Ordering::Relaxed), 0);
    }
    #[test]
    fn sinyal_sebelum_poll_tetap_tersedia() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        pengirim.beri_sinyal();
        assert_eq!(periksa(&mut penerima.tunggu(), Waker::noop()), Poll::Ready(()));
        assert_eq!(periksa(&mut penerima.tunggu(), Waker::noop()), Poll::Pending);
    }
    #[test]
    fn sinyal_setelah_poll_membangunkan() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let (hitung, waker) = penghitung();
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        pengirim.beri_sinyal();
        assert_eq!(hitung.0.load(Ordering::Relaxed), 1);
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Ready(()));
    }
    #[test]
    fn sinyal_berulang_digabung() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let (hitung, waker) = penghitung();
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        for _ in 0..1024 {
            pengirim.beri_sinyal();
        }
        assert_eq!(hitung.0.load(Ordering::Relaxed), 1);
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Ready(()));
        drop(tunggu);
        assert_eq!(periksa(&mut penerima.tunggu(), &waker), Poll::Pending);
    }
    #[test]
    fn waker_terbaru_menggantikan_waker_lama() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let (lama, waker_lama) = penghitung();
        let (baru, waker_baru) = penghitung();
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker_lama), Poll::Pending);
        assert_eq!(periksa(&mut tunggu, &waker_baru), Poll::Pending);
        pengirim.beri_sinyal();
        assert_eq!(lama.0.load(Ordering::Relaxed), 0);
        assert_eq!(baru.0.load(Ordering::Relaxed), 1);
        assert_eq!(periksa(&mut tunggu, &waker_baru), Poll::Ready(()));
    }
    #[test]
    fn pembatalan_melepas_waker_tanpa_membuang_sinyal() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let (hitung, waker) = penghitung();
        assert_eq!(periksa(&mut penerima.tunggu(), &waker), Poll::Pending);
        pengirim.beri_sinyal();
        assert_eq!(hitung.0.load(Ordering::Relaxed), 0);
        assert_eq!(periksa(&mut penerima.tunggu(), &waker), Poll::Ready(()));
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        pengirim.beri_sinyal();
        drop(tunggu);
        assert_eq!(periksa(&mut penerima.tunggu(), &waker), Poll::Ready(()));
    }
    #[test]
    fn banyak_produsen_satu_wakeup() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let (hitung, waker) = penghitung();
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        thread::scope(|lingkup| {
            for _ in 0..8 {
                let pengirim = pengirim.clone();
                lingkup.spawn(move || {
                    for _ in 0..256 {
                        pengirim.beri_sinyal();
                    }
                });
            }
        });
        assert_eq!(hitung.0.load(Ordering::Relaxed), 1);
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Ready(()));
    }
    #[test]
    fn balapan_poll_dan_sinyal_tidak_kehilangan_notifikasi() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        for _ in 0..128 {
            let (hitung, waker) = penghitung();
            let batas = Barrier::new(2);
            let mut tunggu = penerima.tunggu();
            let hasil = thread::scope(|lingkup| {
                lingkup.spawn(|| {
                    batas.wait();
                    pengirim.beri_sinyal();
                });
                batas.wait();
                periksa(&mut tunggu, &waker)
            });
            if hasil.is_pending() {
                assert_eq!(hitung.0.load(Ordering::Relaxed), 1);
                assert_eq!(periksa(&mut tunggu, &waker), Poll::Ready(()));
            } else {
                assert_eq!(hitung.0.load(Ordering::Relaxed), 0);
            }
            drop(tunggu);
            assert_eq!(periksa(&mut penerima.tunggu(), &waker), Poll::Pending);
        }
    }
    #[test]
    fn wakeup_tidak_menahan_mutex() {
        struct Ulang(PengirimSinyalRuntime);
        impl Wake for Ulang {
            fn wake(self: Arc<Self>) { self.0.beri_sinyal(); }
        }
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let waker = Waker::from(Arc::new(Ulang(pengirim.clone())));
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        pengirim.beri_sinyal();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Ready(()));
    }
    #[test]
    fn penerima_dilepas_produsen_tetap_aman() {
        let (pengirim, mut penerima) = kanal_sinyal_runtime();
        let (hitung, waker) = penghitung();
        let mut tunggu = penerima.tunggu();
        assert_eq!(periksa(&mut tunggu, &waker), Poll::Pending);
        std::mem::forget(tunggu);
        drop(penerima);
        pengirim.beri_sinyal();
        assert_eq!(hitung.0.load(Ordering::Relaxed), 0);
    }
}
