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

#[cfg(test)]
mod pengujian {
    use std::{fs, thread, time::{Duration, Instant}};
    use super::*;
    #[test]
    fn antrean_menyimpan_satu_permintaan_dan_satu_hasil_terbaru() {
        let (pengirim, penerima_permintaan) = mpsc::sync_channel(1);
        let (pengirim_hasil, penerima) = mpsc::sync_channel(1);
        let mut pembaca = PembacaPencarianArsip {
            pengirim,
            penerima,
            permintaan: Arc::new(Mutex::new(None)),
            hasil: Arc::new(Mutex::new(None)),
            generasi: Arc::new(AtomicU64::new(0)),
            nomor_terakhir: 0,
        };
        for nomor in 1..=256 {
            assert_eq!(pembaca.minta("session-A", &nomor.to_string(), OpsiPencarian::default()).unwrap(), nomor);
        }
        assert_eq!(penerima_permintaan.try_recv(), Ok(()));
        assert_eq!(penerima_permintaan.try_recv(), Err(TryRecvError::Empty));
        let permintaan = pembaca.permintaan.lock().unwrap().take().unwrap();
        assert_eq!((permintaan.nomor, permintaan.kata.as_str()), (256, "256"));
        for nomor in 1..=256 {
            *pembaca.hasil.lock().unwrap() = Some(HasilPencarianArsip {
                nomor,
                hasil: Vec::new(),
                jumlah_baris_dipindai: 0,
                dibatasi: false,
                kesalahan: None,
            });
            assert!(beri_sinyal(&pengirim_hasil));
        }
        assert_eq!(pembaca.periksa().unwrap().unwrap().nomor, 256);
        assert!(pembaca.periksa().unwrap().is_none());
    }
    #[test]
    fn pembatalan_tetap_valid_pada_nomor_maksimum() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.nomor_terakhir = u64::MAX - 1;
        assert_eq!(pembaca.minta(&id, "target", OpsiPencarian::default()).unwrap(), u64::MAX);
        pembaca.batalkan();
        assert_eq!(pembaca.generasi.load(Ordering::Acquire), 0);
        assert!(pembaca.minta(&id, "target", OpsiPencarian::default()).is_err());
        assert!(pembaca.periksa().unwrap().is_none());
    }
    #[test]
    fn lonjakan_permintaan_tetap_menghasilkan_pencarian_terbaru() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        fs::write(penyimpanan.akar().join(&id).join("scrollback.log"), "lama target\n").unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        for _ in 0..256 {
            pembaca.minta(&id, "lama", OpsiPencarian::default()).unwrap();
        }
        let nomor = pembaca.minta(&id, "target", OpsiPencarian::default()).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert_eq!(hasil.nomor, nomor);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.hasil.len(), 1);
        assert_eq!(hasil.hasil[0].mulai, 5);
    }
    fn buat_penyimpanan() -> (tempfile::TempDir, PenyimpananArsip, String) {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let arsip = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let identitas = arsip.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        (sementara, penyimpanan, identitas)
    }
    fn tunggu(pembaca: &mut PembacaPencarianArsip) -> HasilPencarianArsip {
        let akhir = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(hasil) = pembaca.periksa().unwrap() {
                return hasil;
            }
            assert!(Instant::now() < akhir, "Pencarian tidak selesai");
            thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn pencarian_membaca_rotasi_dalam_urutan_kronologis() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        let direktori = penyimpanan.akar().join(&id);
        fs::write(direktori.join("scrollback.2.log"), "awal C7E2\n").unwrap();
        fs::write(direktori.join("scrollback.1.log"), "tengah C7E2\n").unwrap();
        fs::write(direktori.join("scrollback.log"), "akhir C7E2\n").unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.minta(&id, "C7E2", OpsiPencarian::default()).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.jumlah_baris_dipindai, 3);
        assert_eq!(hasil.hasil.iter().map(|h| h.baris).collect::<Vec<_>>(), vec![0, 1, 2]);
    }
    #[test]
    fn pencarian_mengikuti_rantai_sesi() {
        let (_sementara, penyimpanan, lama) = buat_penyimpanan();
        let baru = penyimpanan.mulai_sesi(true).unwrap().unwrap();
        let id_baru = baru.direktori().file_name().unwrap().to_str().unwrap().to_owned();
        fs::write(penyimpanan.akar().join(&lama).join("scrollback.log"), "lama target\n").unwrap();
        fs::write(baru.direktori().join("scrollback.log"), "baru target\n").unwrap();
        penyimpanan.simpan_induk_arsip(&id_baru, &lama).unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.minta(&id_baru, "target", OpsiPencarian::default()).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.hasil.iter().map(|h| h.baris).collect::<Vec<_>>(), vec![0, 1]);
    }
    #[test]
    fn regex_peka_huruf_kata_utuh_dan_unicode() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        fs::write(penyimpanan.akar().join(&id).join("scrollback.log"), "日本語 Halo halo halo123\n").unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        let opsi = OpsiPencarian { peka_huruf: false, kata_utuh: true, regex: true };
        pembaca.minta(&id, "halo", opsi).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.hasil.len(), 2);
        assert_eq!(hasil.hasil[0].mulai, 4);
        assert_eq!(hasil.hasil[0].selesai, 8);
    }
    #[test]
    fn regex_tidak_valid_dilaporkan_tanpa_panik() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        let opsi = OpsiPencarian { regex: true, ..OpsiPencarian::default() };
        pembaca.minta(&id, "[", opsi).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert!(hasil.kesalahan.is_some());
    }
    #[test]
    fn pencarian_melampaui_sepuluh_ribu_baris() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        let mut teks = String::new();
        for indeks in 0..10_050 {
            teks.push_str(&format!("baris {indeks}{}\n", if indeks == 10_049 { " TARGET" } else { "" }));
        }
        fs::write(penyimpanan.akar().join(&id).join("scrollback.log"), teks).unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.minta(&id, "TARGET", OpsiPencarian::default()).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.jumlah_baris_dipindai, 10_050);
        assert_eq!(hasil.hasil[0].baris, 10_049);
    }
    #[test]
    fn hasil_dibatasi_tanpa_menghabiskan_memori() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        fs::write(penyimpanan.akar().join(&id).join("scrollback.log"), format!("{}\n", "x".repeat(BATAS_HASIL + 3)))
            .unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.minta(&id, "x", OpsiPencarian::default()).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert!(hasil.kesalahan.is_none());
        assert_eq!(hasil.hasil.len(), BATAS_HASIL);
        assert!(hasil.dibatasi);
    }
    #[test]
    fn permintaan_terbaru_menolak_hasil_lama() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        fs::write(penyimpanan.akar().join(&id).join("scrollback.log"), "lama baru\n").unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.minta(&id, "lama", OpsiPencarian::default()).unwrap();
        let nomor_baru = pembaca.minta(&id, "baru", OpsiPencarian::default()).unwrap();
        let hasil = tunggu(&mut pembaca);
        assert_eq!(hasil.nomor, nomor_baru);
        assert_eq!(hasil.hasil.len(), 1);
        assert_eq!(hasil.hasil[0].mulai, 5);
    }
    #[test]
    fn pembatalan_mengabaikan_hasil() {
        let (_sementara, penyimpanan, id) = buat_penyimpanan();
        fs::write(penyimpanan.akar().join(&id).join("scrollback.log"), "target\n").unwrap();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        pembaca.minta(&id, "target", OpsiPencarian::default()).unwrap();
        pembaca.batalkan();
        thread::sleep(Duration::from_millis(20));
        assert!(pembaca.periksa().unwrap().is_none());
    }
    #[test]
    fn menolak_identitas_dan_kata_tidak_valid() {
        let (_sementara, penyimpanan, _id) = buat_penyimpanan();
        let mut pembaca = PembacaPencarianArsip::baru(penyimpanan).unwrap();
        assert!(pembaca.minta("../lain", "x", OpsiPencarian::default()).is_err());
        assert!(pembaca.minta("session-A", &"x".repeat(513), OpsiPencarian::default()).is_err());
    }
}
