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
