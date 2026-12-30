/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Intelligence runtime draft
 * Purpose : Bridges a bounded application-owned draft to local advisory intelligence.
 */
#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicU64, Ordering};
use super::{FaktaLingkunganIntelligence, IdSesi, JenisEdgeIntelligence, KonteksEdgeIntelligence, KonteksIntelligence,
    KonteksProyekIntelligence, ModeInputIntelligence, ShellIntelligence, SnapshotIntelligence, WaifujahatIntelligence};

const BATAS_DRAF: usize = 256;
static ID_DRAF: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisSaranDrafIntelligence {
    Prediksi,
    Koreksi,
    Multibaris,
    Peringatan(JenisEdgeIntelligence),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaranDrafIntelligence {
    identitas: u64,
    sesi: IdSesi,
    revisi: u64,
    jenis: JenisSaranDrafIntelligence,
    teks: Option<&'static str>,
}

impl SaranDrafIntelligence {
    pub fn jenis(&self) -> JenisSaranDrafIntelligence { self.jenis }
    pub fn teks_lengkap(&self) -> Option<&'static str> { self.teks }
    pub fn pesan(&self) -> Option<&'static str> {
        match self.jenis {
            JenisSaranDrafIntelligence::Peringatan(jenis) => Some(jenis.pesan()),
            _ => None,
        }
    }
}

pub(super) struct DrafIntelligence {
    identitas: u64,
    sesi: IdSesi,
    eksekusi: u64,
    shell: ShellIntelligence,
    revisi: u64,
    teks: String,
    kursor: usize,
}

impl DrafIntelligence {
    pub(super) fn baru(sesi: IdSesi, shell: ShellIntelligence, eksekusi: u64) -> Option<Self> {
        let identitas = ID_DRAF.try_update(Ordering::Relaxed, Ordering::Relaxed, |nilai| nilai.checked_add(1)).ok()?;
        Some(Self { identitas, sesi, eksekusi, shell, revisi: 0, teks: String::new(), kursor: 0 })
    }
    pub(super) fn cocok(&self, sesi: IdSesi, eksekusi: u64) -> bool { self.sesi == sesi && self.eksekusi == eksekusi }
    pub(super) fn teks(&self) -> &str { &self.teks }
    pub(super) fn ubah(&mut self, teks: &str, kursor: usize) -> bool {
        if teks.len() > BATAS_DRAF || !teks.is_char_boundary(kursor) || teks.split('\n').count() > 3
            || teks.chars().any(|c| c != '\n' && c.is_control()) {
            return false;
        }
        let Some(revisi) = self.revisi.checked_add(1) else { return false; };
        self.teks.clear();
        self.teks.push_str(teks);
        self.kursor = kursor;
        self.revisi = revisi;
        true
    }
    fn snapshot(&self) -> SnapshotIntelligence<'_> {
        SnapshotIntelligence { sesi: self.sesi.nilai(), revisi: self.revisi, shell: self.shell,
            mode: ModeInputIntelligence::DrafLokalTerverifikasi, teks: &self.teks, kursor_byte: self.kursor }
    }
    fn hasil(&self, jenis: JenisSaranDrafIntelligence, teks: Option<&'static str>) -> SaranDrafIntelligence {
        SaranDrafIntelligence { identitas: self.identitas, sesi: self.sesi, revisi: self.revisi, jenis, teks }
    }
    pub(super) fn saran(&self) -> Vec<SaranDrafIntelligence> {
        let engine = WaifujahatIntelligence::baru();
        let snapshot = self.snapshot();
        if self.teks.contains('\n') {
            return engine.sarankan_multibaris(&snapshot).into_iter().filter_map(|saran| {
                saran.suntingan(&snapshot)?;
                Some(self.hasil(JenisSaranDrafIntelligence::Multibaris, Some(saran.teks_lengkap())))
            }).collect();
        }
        let konteks = KonteksIntelligence { sesi: snapshot.sesi, revisi: snapshot.revisi, shell: snapshot.shell,
            proyek: KonteksProyekIntelligence::TidakTerverifikasi, riwayat: None };
        let mut hasil: Vec<_> = engine.sarankan_kontekstual(&snapshot, &konteks).into_iter().filter_map(|saran| {
            saran.suntingan(&snapshot)?;
            Some(self.hasil(JenisSaranDrafIntelligence::Prediksi, Some(saran.teks_lengkap())))
        }).collect();
        if let Some(koreksi) = engine.sarankan_koreksi(&snapshot).and_then(|saran| saran.validasi(&snapshot)) {
            hasil.push(self.hasil(JenisSaranDrafIntelligence::Koreksi, Some(koreksi.teks_lengkap)));
        }
        let edge = KonteksEdgeIntelligence { sesi: snapshot.sesi, revisi: snapshot.revisi, shell: snapshot.shell,
            repositori_git: FaktaLingkunganIntelligence::TidakDiketahui, manifest_cargo: FaktaLingkunganIntelligence::TidakDiketahui };
        if let Some(jenis) = engine.sarankan_edge(&snapshot, &edge).and_then(|saran| saran.validasi(&snapshot, &edge)) {
            hasil.push(self.hasil(JenisSaranDrafIntelligence::Peringatan(jenis), None));
        }
        hasil
    }
    pub(super) fn terapkan(&mut self, saran: SaranDrafIntelligence) -> bool {
        if !self.saran().contains(&saran) {
            return false;
        }
        let Some(teks) = saran.teks else { return false; };
        self.ubah(teks, teks.len())
    }
}
