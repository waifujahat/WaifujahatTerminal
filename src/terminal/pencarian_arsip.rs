/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Asynchronous archive search
 * Purpose: Searches rotated session archives without blocking the interface
 */

use std::{
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}, mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError}},
    thread,
};
use anyhow::{Context, Result, anyhow, ensure};
use regex::{Regex, RegexBuilder};
use crate::konfigurasi::PenyimpananArsip;
use super::{HasilPencarian, OpsiPencarian};

const BATAS_KATA: usize = 512;
const BATAS_HASIL: usize = 20_000;

#[derive(Debug)]
struct PermintaanPencarianArsip {
    nomor: u64,
    identitas: String,
    kata: String,
    opsi: OpsiPencarian,
}

#[derive(Debug)]
pub struct HasilPencarianArsip {
    pub nomor: u64,
    pub hasil: Vec<HasilPencarian>,
    pub jumlah_baris_dipindai: usize,
    pub dibatasi: bool,
    pub kesalahan: Option<String>,
}

pub struct PembacaPencarianArsip {
    pengirim: SyncSender<()>,
    penerima: Receiver<()>,
    permintaan: Arc<Mutex<Option<PermintaanPencarianArsip>>>,
    hasil: Arc<Mutex<Option<HasilPencarianArsip>>>,
    generasi: Arc<AtomicU64>,
    nomor_terakhir: u64,
}

struct PolaPencarian {
    teks: String,
    pola: Option<Regex>,
}

impl PolaPencarian {
    fn baru(kata: &str, opsi: OpsiPencarian) -> Result<Self> {
        let pola = if opsi == OpsiPencarian::default() || kata.is_empty() {
            None
        } else {
            let sumber = if opsi.regex { kata.to_owned() } else { regex::escape(kata) };
            let sumber = if opsi.kata_utuh { format!(r"\b(?:{sumber})\b") } else { sumber };
            Some(
                RegexBuilder::new(&sumber)
                    .case_insensitive(!opsi.peka_huruf)
                    .build()
                    .context("Pola pencarian arsip tidak valid")?,
            )
        };
        Ok(Self { teks: kata.to_owned(), pola })
    }
    fn cari_baris(&self, nomor: usize, teks: &str, hasil: &mut Vec<HasilPencarian>) -> bool {
        if self.teks.is_empty() {
            return false;
        }
        let mut batas_bita = 0usize;
        let mut batas_karakter = 0usize;
        let mut catat = |awal: usize, akhir: usize| {
            let mulai = batas_karakter + teks[batas_bita..awal].chars().count();
            let selesai = mulai + teks[awal..akhir].chars().count();
            hasil.push(HasilPencarian { baris: nomor, mulai, selesai });
            batas_bita = akhir;
            batas_karakter = selesai;
            hasil.len() >= BATAS_HASIL
        };
        if let Some(pola) = &self.pola {
            for temuan in pola.find_iter(teks) {
                if !temuan.is_empty() && catat(temuan.start(), temuan.end()) {
                    return true;
                }
            }
        } else {
            for (posisi, cocok) in teks.match_indices(self.teks.as_str()) {
                if catat(posisi, posisi + cocok.len()) {
                    return true;
                }
            }
        }
        false
    }
}

fn jalankan_pencarian(
    penyimpanan: &PenyimpananArsip,
    permintaan: &PermintaanPencarianArsip,
    generasi: &AtomicU64,
) -> Option<HasilPencarianArsip> {
    if generasi.load(Ordering::Acquire) != permintaan.nomor {
        return None;
    }
    let mut hasil = Vec::new();
    let mut dibatasi = false;
    let mut jumlah_baris_dipindai = 0;
    let pencarian = (|| -> Result<()> {
        let pola = PolaPencarian::baru(&permintaan.kata, permintaan.opsi)?;
        penyimpanan.kunjungi_baris_rantai(&permintaan.identitas, |nomor, teks| {
            if generasi.load(Ordering::Acquire) != permintaan.nomor {
                return Ok(false);
            }
            jumlah_baris_dipindai = nomor.saturating_add(1);
            dibatasi = pola.cari_baris(nomor, teks, &mut hasil);
            Ok(!dibatasi)
        })?;
        Ok(())
    })();
    if generasi.load(Ordering::Acquire) != permintaan.nomor {
        return None;
    }
    let kesalahan = pencarian.err().map(|kesalahan| format!("{kesalahan:#}"));
    if kesalahan.is_some() {
        hasil.clear();
        dibatasi = false;
    }
    Some(HasilPencarianArsip { nomor: permintaan.nomor, hasil, jumlah_baris_dipindai, dibatasi, kesalahan })
}

fn beri_sinyal(pengirim: &SyncSender<()>) -> bool {
    matches!(pengirim.try_send(()), Ok(()) | Err(TrySendError::Full(())))
}

impl PembacaPencarianArsip {
    pub fn baru(penyimpanan: PenyimpananArsip) -> Result<Self> {
        let (pengirim, penerima_permintaan) = mpsc::sync_channel(1);
        let (pengirim_hasil, penerima) = mpsc::sync_channel(1);
        let permintaan = Arc::new(Mutex::new(None::<PermintaanPencarianArsip>));
        let hasil = Arc::new(Mutex::new(None));
        let permintaan_pekerja = Arc::clone(&permintaan);
        let hasil_pekerja = Arc::clone(&hasil);
        let generasi = Arc::new(AtomicU64::new(0));
        let generasi_pekerja = Arc::clone(&generasi);
        thread::Builder::new()
            .name("waifujahat-pencarian-arsip".to_owned())
            .spawn(move || {
                while penerima_permintaan.recv().is_ok() {
                    let permintaan = match permintaan_pekerja.lock() {
                        Ok(mut slot) => slot.take(),
                        Err(_) => break,
                    };
                    let Some(permintaan) = permintaan else { continue };
                    let Some(hasil) = jalankan_pencarian(&penyimpanan, &permintaan, &generasi_pekerja) else {
                        continue;
                    };
                    match hasil_pekerja.lock() {
                        Ok(mut slot) => *slot = Some(hasil),
                        Err(_) => break,
                    }
                    if !beri_sinyal(&pengirim_hasil) {
                        break;
                    }
                    penyimpanan.beri_sinyal_runtime();
                }
            })
            .context("Gagal menjalankan pekerja pencarian arsip")?;
        Ok(Self { pengirim, penerima, permintaan, hasil, generasi, nomor_terakhir: 0 })
    }
    pub fn minta(&mut self, identitas: &str, kata: &str, opsi: OpsiPencarian) -> Result<u64> {
        ensure!(PenyimpananArsip::identitas_valid(identitas), "Identitas arsip pencarian tidak valid");
        ensure!(kata.chars().count() <= BATAS_KATA, "Kata pencarian arsip melebihi batas");
        let nomor = self.nomor_terakhir.checked_add(1).context("Nomor permintaan pencarian arsip habis")?;
        let mut slot = self.permintaan.lock().map_err(|_| anyhow!("Slot permintaan pencarian arsip rusak"))?;
        self.generasi.store(nomor, Ordering::Release);
        *slot = Some(PermintaanPencarianArsip { nomor, identitas: identitas.to_owned(), kata: kata.to_owned(), opsi });
        drop(slot);
        ensure!(beri_sinyal(&self.pengirim), "Pekerja pencarian arsip terputus");
        self.nomor_terakhir = nomor;
        Ok(nomor)
    }
    pub fn batalkan(&mut self) {
        self.generasi.store(0, Ordering::Release);
    }
    pub fn periksa(&mut self) -> Result<Option<HasilPencarianArsip>> {
        match self.penerima.try_recv() {
            Ok(()) => {
                let mut slot = self.hasil.lock().map_err(|_| anyhow!("Slot hasil pencarian arsip rusak"))?;
                Ok(slot.take().filter(|hasil| self.generasi.load(Ordering::Acquire) == hasil.nomor))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(anyhow!("Pekerja pencarian arsip berhenti")),
        }
    }
}

impl Drop for PembacaPencarianArsip {
    fn drop(&mut self) {
        self.batalkan();
    }
}
