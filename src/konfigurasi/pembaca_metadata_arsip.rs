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

#[cfg(test)]
mod pengujian {
    use std::{thread, time::{Duration, Instant}};
    use super::{PembacaMetadataArsip, PenyimpananArsip, PerkembanganMetadataArsip};
    use crate::terminal::ArsipRiwayat;
    fn identitas(arsip: &ArsipRiwayat) -> String {
        arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned()
    }
    fn tunggu(
        pembaca: &mut PembacaMetadataArsip,
        identitas: &str,
        generasi: u64,
        kondisi: impl Fn(&PerkembanganMetadataArsip) -> bool,
    ) -> PerkembanganMetadataArsip {
        let batas = Instant::now() + Duration::from_secs(5);
        loop {
            let hasil = pembaca.langkah(identitas, generasi, false).unwrap();
            if kondisi(&hasil) {
                return hasil;
            }
            assert!(Instant::now() < batas, "Worker metadata tidak menyelesaikan permintaan");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn menghitung_jumlah_arsip_di_thread_lain() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        arsip.simpan_baris("baris-1").unwrap();
        arsip.simpan_baris("baris-2").unwrap();
        let mut pembaca = PembacaMetadataArsip::baru(penyimpanan).unwrap();
        assert_eq!(pembaca.langkah(&id, 0, false).unwrap(), PerkembanganMetadataArsip::Diajukan(1));
        assert_eq!(
            tunggu(&mut pembaca, &id, 0, |hasil| matches!(hasil, PerkembanganMetadataArsip::Diterima { .. })),
            PerkembanganMetadataArsip::Diterima { generasi: 0, jumlah: 2 }
        );
        assert_eq!(pembaca.langkah(&id, 1, true).unwrap(), PerkembanganMetadataArsip::Diam);
    }
    #[test]
    fn menghitung_rantai_induk_setelah_workspace_dipulihkan() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let induk = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        induk.simpan_baris("lama").unwrap();
        let anak = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        anak.simpan_baris("baru").unwrap();
        let id = identitas(&anak);
        penyimpanan.simpan_induk_arsip(&id, &identitas(&induk)).unwrap();
        let mut pembaca = PembacaMetadataArsip::baru(penyimpanan).unwrap();
        pembaca.langkah(&id, 4, false).unwrap();
        assert_eq!(
            tunggu(&mut pembaca, &id, 4, |hasil| matches!(hasil, PerkembanganMetadataArsip::Diterima { .. })),
            PerkembanganMetadataArsip::Diterima { generasi: 4, jumlah: 2 }
        );
    }
    #[test]
    fn hasil_usang_ditolak_setelah_generasi_berubah() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        arsip.simpan_baris("tulisan").unwrap();
        let mut pembaca = PembacaMetadataArsip::baru(penyimpanan).unwrap();
        pembaca.langkah(&id, 1, false).unwrap();
        assert!(matches!(
            tunggu(&mut pembaca, &id, 2, |hasil| matches!(hasil, PerkembanganMetadataArsip::Diabaikan(_))),
            PerkembanganMetadataArsip::Diabaikan(1)
        ));
        assert_eq!(pembaca.langkah(&id, 2, false).unwrap(), PerkembanganMetadataArsip::Diajukan(2));
        assert_eq!(
            tunggu(&mut pembaca, &id, 2, |hasil| matches!(hasil, PerkembanganMetadataArsip::Diterima { .. })),
            PerkembanganMetadataArsip::Diterima { generasi: 2, jumlah: 1 }
        );
    }
    #[test]
    fn error_dibatasi_sampai_generasi_berubah() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let mut pembaca = PembacaMetadataArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.langkah("../rahasia", 1, false).is_err());
        assert_eq!(pembaca.langkah("session-TidakAda", 1, false).unwrap(), PerkembanganMetadataArsip::Diajukan(1));
        assert!(matches!(
            tunggu(&mut pembaca, "session-TidakAda", 1, |hasil| matches!(hasil, PerkembanganMetadataArsip::Gagal(_))),
            PerkembanganMetadataArsip::Gagal(_)
        ));
        assert_eq!(pembaca.langkah("session-TidakAda", 1, false).unwrap(), PerkembanganMetadataArsip::Diam);
        assert_eq!(pembaca.langkah("session-TidakAda", 2, false).unwrap(), PerkembanganMetadataArsip::Diajukan(2));
    }
    #[test]
    fn permintaan_berjalan_tidak_digandakan() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("arsip"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id = identitas(&arsip);
        let mut pembaca = PembacaMetadataArsip::baru(penyimpanan).unwrap();
        assert_eq!(pembaca.langkah(&id, 1, false).unwrap(), PerkembanganMetadataArsip::Diajukan(1));
        let hasil = pembaca.langkah(&id, 1, false).unwrap();
        assert!(matches!(hasil, PerkembanganMetadataArsip::Diam | PerkembanganMetadataArsip::Diterima { .. }));
    }
}
