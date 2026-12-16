/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / Archive viewport reader
 * Purpose: Reads bounded archive history outside the UI thread
 */

use std::{sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError}, thread};
use anyhow::{Context, Result, anyhow, ensure};
use super::PenyimpananArsip;

const BATAS_BACA: usize = 512;

struct PermintaanPembacaan {
    nomor: u64,
    identitas: String,
    batas: usize,
    lewati_terakhir: usize,
}

#[derive(Debug)]
pub struct HasilPembacaanViewport {
    pub nomor: u64,
    pub baris: Result<Vec<String>>,
}

pub struct PembacaViewportArsip {
    pengirim: SyncSender<PermintaanPembacaan>,
    penerima: Receiver<HasilPembacaanViewport>,
    sedang_membaca: bool,
}

impl PembacaViewportArsip {
    pub fn baru(penyimpanan: PenyimpananArsip) -> Result<Self> {
        let (pengirim, penerima_permintaan) = mpsc::sync_channel::<PermintaanPembacaan>(1);
        let (pengirim_hasil, penerima) = mpsc::sync_channel::<HasilPembacaanViewport>(1);
        thread::Builder::new()
            .name("waifujahat-pembaca-arsip".to_owned())
            .spawn(move || {
                while let Ok(permintaan) = penerima_permintaan.recv() {
                    let baris = penyimpanan.baca_rentang_jauh_rantai(
                        &permintaan.identitas,
                        permintaan.lewati_terakhir,
                        permintaan.batas,
                    );
                    let hasil = HasilPembacaanViewport { nomor: permintaan.nomor, baris };
                    if pengirim_hasil.send(hasil).is_err() {
                        break;
                    }
                    penyimpanan.beri_sinyal_runtime();
                }
            })
            .context("Gagal membuat pekerja pembacaan arsip")?;
        Ok(Self { pengirim, penerima, sedang_membaca: false })
    }
    pub fn minta(&mut self, nomor: u64, identitas: &str, batas: usize) -> Result<bool> {
        self.minta_rentang(nomor, identitas, 0, batas)
    }
    pub fn minta_rentang(&mut self, nomor: u64, identitas: &str, lewati_terakhir: usize, batas: usize) -> Result<bool> {
        ensure!(PenyimpananArsip::identitas_valid(identitas), "Identitas arsip tidak valid");
        ensure!((1..=BATAS_BACA).contains(&batas), "Jumlah baris pembacaan tidak valid");
        ensure!(lewati_terakhir.checked_add(batas).is_some(), "Rentang pembacaan arsip tidak valid");
        if self.sedang_membaca {
            return Ok(false);
        }
        let permintaan = PermintaanPembacaan { nomor, identitas: identitas.to_owned(), batas, lewati_terakhir };
        match self.pengirim.try_send(permintaan) {
            Ok(()) => {
                self.sedang_membaca = true;
                Ok(true)
            }
            Err(TrySendError::Full(_)) => Ok(false),
            Err(TrySendError::Disconnected(_)) => Err(anyhow!("Pekerja pembacaan arsip terputus")),
        }
    }
    pub fn periksa(&mut self) -> Result<Option<HasilPembacaanViewport>> {
        match self.penerima.try_recv() {
            Ok(hasil) => {
                self.sedang_membaca = false;
                Ok(Some(hasil))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(anyhow!("Saluran hasil pembacaan arsip terputus")),
        }
    }
}
