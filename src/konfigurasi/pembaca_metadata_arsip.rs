/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Configuration / Archive metadata reader
 * Purpose: Counts available archive lines on a worker thread, rejecting stale results
 */

use std::{sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError}, thread};
use anyhow::{Context, Result, anyhow, ensure};
use super::PenyimpananArsip;

struct PermintaanMetadata {
    nomor: u64,
    identitas: String,
    generasi: u64,
}

struct HasilMetadata {
    nomor: u64,
    identitas: String,
    generasi: u64,
    jumlah: Result<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PerkembanganMetadataArsip {
    Diam,
    Diajukan(u64),
    Ditunda,
    Diterima { generasi: u64, jumlah: usize },
    Diabaikan(u64),
    Gagal(String),
}

pub struct PembacaMetadataArsip {
    pengirim: SyncSender<PermintaanMetadata>,
    penerima: Receiver<HasilMetadata>,
    aktif: Option<PermintaanMetadata>,
    nomor: u64,
    generasi_gagal: Option<u64>,
}

impl PembacaMetadataArsip {
    pub fn baru(penyimpanan: PenyimpananArsip) -> Result<Self> {
        let (pengirim, penerima_permintaan) = mpsc::sync_channel::<PermintaanMetadata>(1);
        let (pengirim_hasil, penerima) = mpsc::sync_channel::<HasilMetadata>(1);
        thread::Builder::new()
            .name("waifujahat-metadata-arsip".to_owned())
            .spawn(move || {
                while let Ok(permintaan) = penerima_permintaan.recv() {
                    let jumlah = penyimpanan.jumlah_baris_tersedia_rantai(&permintaan.identitas);
                    let hasil = HasilMetadata {
                        nomor: permintaan.nomor,
                        identitas: permintaan.identitas,
                        generasi: permintaan.generasi,
                        jumlah,
                    };
                    if pengirim_hasil.send(hasil).is_err() {
                        break;
                    }
                    penyimpanan.beri_sinyal_runtime();
                }
            })
            .context("Gagal membuat worker metadata arsip")?;
        Ok(Self { pengirim, penerima, aktif: None, nomor: 0, generasi_gagal: None })
    }
    pub fn langkah(
        &mut self,
        identitas: &str,
        generasi: u64,
        sudah_tersedia: bool,
    ) -> Result<PerkembanganMetadataArsip> {
        ensure!(PenyimpananArsip::identitas_valid(identitas), "Identitas metadata arsip tidak valid");
        match self.penerima.try_recv() {
            Ok(hasil) => {
                let Some(aktif) = self.aktif.take() else {
                    return Ok(PerkembanganMetadataArsip::Diabaikan(hasil.nomor));
                };
                if hasil.nomor != aktif.nomor {
                    self.aktif = Some(aktif);
                    return Ok(PerkembanganMetadataArsip::Diabaikan(hasil.nomor));
                }
                if hasil.identitas != identitas
                    || hasil.identitas != aktif.identitas
                    || hasil.generasi != generasi
                    || hasil.generasi != aktif.generasi
                    || sudah_tersedia
                {
                    return Ok(PerkembanganMetadataArsip::Diabaikan(hasil.nomor));
                }
                return match hasil.jumlah {
                    Ok(jumlah) => Ok(PerkembanganMetadataArsip::Diterima { generasi, jumlah }),
                    Err(kesalahan) => {
                        self.generasi_gagal = Some(generasi);
                        Ok(PerkembanganMetadataArsip::Gagal(kesalahan.to_string()))
                    }
                };
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                return Err(anyhow!("Saluran hasil metadata arsip terputus"));
            }
        }
        if sudah_tersedia || self.aktif.is_some() || self.generasi_gagal == Some(generasi) {
            return Ok(PerkembanganMetadataArsip::Diam);
        }
        let nomor = self.nomor.checked_add(1).context("Nomor permintaan metadata habis")?;
        let permintaan = PermintaanMetadata { nomor, identitas: identitas.to_owned(), generasi };
        match self.pengirim.try_send(PermintaanMetadata { nomor, identitas: permintaan.identitas.clone(), generasi }) {
            Ok(()) => {
                self.nomor = nomor;
                self.aktif = Some(permintaan);
                Ok(PerkembanganMetadataArsip::Diajukan(nomor))
            }
            Err(TrySendError::Full(_)) => Ok(PerkembanganMetadataArsip::Ditunda),
            Err(TrySendError::Disconnected(_)) => Err(anyhow!("Pekerja metadata arsip terputus")),
        }
    }
}
