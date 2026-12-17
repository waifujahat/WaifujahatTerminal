/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Localization / Status presentation
 * Purpose : Localizes known legacy session messages without changing runtime identity
 */

use std::borrow::Cow;
use super::{Bahasa, Kunci};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisStatusKritis {
    BacaPty,
    ArsipCobaLagi,
    ArsipTimeout,
}
impl JenisStatusKritis {
    pub fn dari_status(pesan: &str) -> Option<Self> {
        if pesan.starts_with("Gagal membaca PTY:") { Some(Self::BacaPty) }
        else if pesan.starts_with("Pengarsipan menunggu retry:") { Some(Self::ArsipCobaLagi) }
        else if pesan == "Finalisasi arsip belum selesai setelah 10 detik" { Some(Self::ArsipTimeout) }
        else { None }
    }
    pub fn peringatan_arsip(self) -> bool { matches!(self, Self::ArsipCobaLagi | Self::ArsipTimeout) }
}

fn kunci_status(pesan: &str) -> Option<Kunci> {
    Some(match pesan {
        "Penutupan ditahan: proses aktif atau status proses belum terverifikasi" => Kunci::StatusTutupProses,
        "Penutupan ditahan: finalisasi sesi atau arsip bermasalah" => Kunci::StatusTutupArsip,
        "Hentikan perintah sebelum menutup panel" => Kunci::StatusHentikanPanel,
        "Hentikan perintah sebelum menutup tab" => Kunci::StatusHentikanTab,
        "Selesaikan sesi dengan exit dan tunggu pengarsipan sebelum menutup panel" => Kunci::StatusTungguPanel,
        "Selesaikan sesi dengan exit dan tunggu pengarsipan sebelum menutup tab" => Kunci::StatusTungguTab,
        "Tab tidak dapat ditutup" => Kunci::StatusTabTidakDapatDitutup,
        "Menunggu penutupan sesi dan finalisasi arsip" => Kunci::StatusTungguPenutupan,
        "Snapshot akhir tidak tersedia; tab dipertahankan" => Kunci::StatusSnapshotTidakAda,
        "Penutupan tab gagal; tab dipertahankan" => Kunci::StatusTabGagal,
        "Penutupan tab belum selesai; coba lagi setelah arsip selesai" => Kunci::StatusTabBelumSelesai,
        "Finalisasi arsip sedang berlangsung" => Kunci::StatusFinalisasiBerjalan,
        "Finalisasi arsip selesai" => Kunci::StatusFinalisasiSelesai,
        "Finalisasi arsip belum selesai setelah 10 detik" => Kunci::StatusFinalisasiTimeout,
        "Copy" => Kunci::StatusSalin,
        "Paste" => Kunci::StatusTempel,
        "Sesi terminal tidak tersedia" => Kunci::StatusSesiTidakAda,
        "Sesi PowerShell tidak tersedia" => Kunci::StatusPowerShellTidakAda,
        "Seleksi arsip tidak tersedia di cache" => Kunci::StatusSeleksiCache,
        "Seleksi bukan bagian dari perintah aktif" => Kunci::StatusSeleksiPerintah,
        "Konfirmasi menjalankan perintah diaktifkan" => Kunci::StatusKonfirmasiAktif,
        "Konfirmasi menjalankan perintah dinonaktifkan" => Kunci::StatusKonfirmasiNonaktif,
        "Perintah tidak dijalankan" => Kunci::StatusPerintahBatal,
        "Resize tertunda: kapasitas riwayat belum tersedia" => Kunci::StatusResizeTertunda,
        "Resize ditolak oleh motor VT: ukuran atau riwayat tidak dapat dipertahankan" => Kunci::StatusResizeDitolak,
        _ => return None,
    })
}

pub fn teks_status(bahasa: Bahasa, pesan: &str) -> &str {
    kunci_status(pesan).map_or(pesan, |kunci| bahasa.teks(kunci))
}

#[derive(Debug, PartialEq, Eq)]
enum PesanDinamis<'a> {
    Eksekusi { nomor: Option<u64>, durasi: &'a str, kode: Option<i32> },
    Ssh { kode: Option<i32> },
}

fn angka_kanonik<T: std::str::FromStr + ToString>(teks: &str) -> Option<T> {
    let nilai: T = teks.parse().ok()?;
    (nilai.to_string() == teks).then_some(nilai)
}
fn durasi_valid(teks: &str) -> bool {
    teks.split_once('.').is_some_and(|(utuh, pecahan)| {
        angka_kanonik::<u64>(utuh).is_some() && pecahan.len() == 2 && pecahan.bytes().all(|b| b.is_ascii_digit())
    })
}
impl<'a> PesanDinamis<'a> {
    fn dari_status(pesan: &'a str) -> Option<Self> {
        if pesan == "Koneksi SSH terputus | Exit code tidak tersedia" { return Some(Self::Ssh { kode: None }); }
        if let Some(kode) = pesan.strip_prefix("Sesi SSH telah berakhir | Exit code: ") {
            return Some(Self::Ssh { kode: Some(angka_kanonik(kode)?) });
        }
        let (nomor, isi) = if let Some(sisa) = pesan.strip_prefix('#') {
            let (nomor, isi) = sisa.split_once(" | ")?;
            (Some(angka_kanonik(nomor)?), isi)
        } else { (None, pesan) };
        let (durasi, kode) = if let Some(isi) = isi.strip_prefix("Berhasil dalam ") {
            (isi.strip_suffix(" detik | Exit code: 0")?, Some(0))
        } else if let Some(isi) = isi.strip_prefix("Gagal dalam ") {
            let (durasi, kode) = isi.split_once(" detik | Exit code: ")?;
            let kode: i32 = angka_kanonik(kode)?;
            if kode == 0 { return None; }
            (durasi, Some(kode))
        } else {
            (isi.strip_prefix("Selesai dalam ")?.strip_suffix(" detik")?, None)
        };
        durasi_valid(durasi).then_some(Self::Eksekusi { nomor, durasi, kode })
    }
    fn teks(&self, bahasa: Bahasa) -> String {
        match self {
            Self::Eksekusi { nomor, durasi, kode } => {
                let kunci = match kode {
                    Some(0) => Kunci::StatusEksekusiBerhasil,
                    Some(_) => Kunci::StatusEksekusiGagal,
                    None => Kunci::StatusEksekusiSelesai,
                };
                let durasi = if matches!(bahasa, Bahasa::Indonesia | Bahasa::Spanyol) { Cow::Owned(durasi.replace('.', ",")) }
                    else { Cow::Borrowed(*durasi) };
                let mut teks = bahasa.teks(kunci).replace("{duration}", &durasi);
                if let Some(kode) = kode { teks = teks.replace("{code}", &kode.to_string()); }
                if let Some(nomor) = nomor { format!("#{nomor} | {teks}") } else { teks }
            }
            Self::Ssh { kode: Some(kode) } => bahasa.teks(Kunci::StatusSshKeluar).replace("{code}", &kode.to_string()),
            Self::Ssh { kode: None } => bahasa.teks(Kunci::StatusSshTerputus).to_owned(),
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Diagnostik<'a> {
    kunci: Kunci,
    detail: &'a str,
}
impl<'a> Diagnostik<'a> {
    fn dari_status(pesan: &'a str) -> Option<Self> {
        if let Some(detail) = pesan.strip_prefix("Menggunakan shell lokal | ") {
            if detail.trim().is_empty() { return None; }
            return Some(Self { kunci: Kunci::DiagShellLokal, detail });
        }
        let (konteks, detail) = pesan.split_once(": ")?;
        if detail.trim().is_empty() { return None; }
        let kunci = match konteks {
            "Gagal mengirim input mouse" => Kunci::DiagMouse,
            "Gagal mengirim input Kitty" => Kunci::DiagKitty,
            "Gagal mengirim input Win32" => Kunci::DiagWin32,
            "Gagal menempel teks" => Kunci::DiagTempel,
            "Gagal mengirim Enter" => Kunci::DiagEnter,
            "Gagal mengirim input" => Kunci::DiagInput,
            "Gagal memindahkan kursor" => Kunci::DiagKursor,
            "Gagal menghapus seleksi" => Kunci::DiagHapusSeleksi,
            "Gagal membalas permintaan terminal" => Kunci::DiagBalasanTerminal,
            "Gagal menjadwalkan penyelesaian arsip" => Kunci::DiagJadwalArsip,
            "Gagal menyinkronkan metadata arsip" => Kunci::DiagSinkronMetadata,
            "Gagal membaca metadata arsip" => Kunci::DiagBacaMetadata,
            "Persistent scrollback tidak aktif" => Kunci::DiagScrollbackNonaktif,
            "Metadata arsip tidak tersedia" => Kunci::DiagMetadataTidakAda,
            "Pembaca halaman arsip tidak tersedia" => Kunci::DiagPembacaArsipTidakAda,
            "Gagal meminta penutupan tab" => Kunci::DiagMintaTutupTab,
            "Gagal membaca PTY" => Kunci::DiagBacaPty,
            "Pengarsipan menunggu retry" => Kunci::StatusArsipCobaLagi,
            _ => return None,
        };
        Some(Self { kunci, detail })
    }
    fn teks(&self, bahasa: Bahasa) -> String {
        let konteks = bahasa.teks(self.kunci);
        if self.kunci == Kunci::DiagShellLokal { return format!("{konteks} | {}", self.detail); }
        if matches!(bahasa, Bahasa::Jepang | Bahasa::Mandarin) { format!("{konteks}：{}", self.detail) }
        else { format!("{konteks}: {}", self.detail) }
    }
}
pub fn teks_status_tampilan(bahasa: Bahasa, pesan: &str) -> Cow<'_, str> {
    if let Some(dinamis) = PesanDinamis::dari_status(pesan) { return Cow::Owned(dinamis.teks(bahasa)); }
    if let Some(diagnostik) = Diagnostik::dari_status(pesan) { return Cow::Owned(diagnostik.teks(bahasa)); }
    Cow::Borrowed(teks_status(bahasa, pesan))
}

#[cfg(test)]
mod pengujian_status {
    use super::*;
    #[test]
    fn status_berganti_bahasa_tanpa_mutasi() {
        let pesan = "Penutupan ditahan: proses aktif atau status proses belum terverifikasi".to_owned();
        assert_eq!(teks_status(Bahasa::Inggris, &pesan), Bahasa::Inggris.teks(Kunci::StatusTutupProses));
        assert_eq!(teks_status(Bahasa::Indonesia, &pesan), Bahasa::Indonesia.teks(Kunci::StatusTutupProses));
        assert_eq!(teks_status(Bahasa::Jepang, &pesan), Bahasa::Jepang.teks(Kunci::StatusTutupProses));
        assert_eq!(pesan, "Penutupan ditahan: proses aktif atau status proses belum terverifikasi");
    }
    #[test]
    fn status_asing_dan_diagnostik_tidak_diterjemahkan() {
        for bahasa in Bahasa::SEMUA {
            for pesan in ["", "Gagal membaca PTY: access denied", "Pengarsipan menunggu retry: 2", "Copy other text", "C:\u{005c}test"] {
                assert_eq!(teks_status(bahasa, pesan), pesan);
            }
        }
    }
    #[test]
    fn status_arsip_dan_clipboard_mempertahankan_identitas() {
        for (pesan, kunci) in [("Copy", Kunci::StatusSalin), ("Paste", Kunci::StatusTempel),
            ("Finalisasi arsip belum selesai setelah 10 detik", Kunci::StatusFinalisasiTimeout)] {
            assert_eq!(kunci_status(pesan), Some(kunci));
            for bahasa in Bahasa::SEMUA { assert_eq!(teks_status(bahasa, pesan), bahasa.teks(kunci)); }
        }
    }
    #[test]
    fn status_dinamis_eksekusi_dan_locale() {
        let pesan = "#42 | Berhasil dalam 1.25 detik | Exit code: 0";
        assert_eq!(teks_status_tampilan(Bahasa::Inggris, pesan), "#42 | Succeeded in 1.25 s | Exit code: 0");
        assert_eq!(teks_status_tampilan(Bahasa::Indonesia, pesan), "#42 | Berhasil dalam 1,25 detik | Kode keluar: 0");
        assert_eq!(teks_status_tampilan(Bahasa::Jepang, pesan), "#42 | 1.25 秒で正常終了 | 終了コード: 0");
        assert_eq!(teks_status_tampilan(Bahasa::Inggris, "Gagal dalam 0.00 detik | Exit code: -1"), "Failed after 0.00 s | Exit code: -1");
        assert_eq!(teks_status_tampilan(Bahasa::Jepang, "Selesai dalam 2.10 detik"), "2.10 秒で完了");
    }
    #[test]
    fn status_dinamis_ssh() {
        assert_eq!(teks_status_tampilan(Bahasa::Inggris, "Sesi SSH telah berakhir | Exit code: 255"), "SSH session ended | Exit code: 255");
        assert_eq!(teks_status_tampilan(Bahasa::Jepang, "Koneksi SSH terputus | Exit code tidak tersedia"), "SSH 接続が切断されました | 終了コードを取得できませんでした");
    }
    #[test]
    fn status_dinamis_format_asing_dipertahankan() {
        for bahasa in Bahasa::SEMUA {
            for pesan in ["#01 | Selesai dalam 1.25 detik", "Gagal dalam 1.25 detik | Exit code: 0",
                "Berhasil dalam NaN detik | Exit code: 0", "Selesai dalam 1.2 detik", "Selesai dalam 1.25 detik tambahan",
                "Sesi SSH telah berakhir | Exit code: 0 | detail", "Gagal membaca PTY:access denied", "Pengarsipan menunggu retry: "] {
                assert!(matches!(teks_status_tampilan(bahasa, pesan), Cow::Borrowed(teks) if teks == pesan));
            }
        }
    }
    #[test]
    fn status_dinamis_katalog_dan_status_statis() {
        for bahasa in Bahasa::SEMUA {
            for (kunci, jumlah) in [(Kunci::StatusEksekusiBerhasil, 2), (Kunci::StatusEksekusiGagal, 2),
                (Kunci::StatusEksekusiSelesai, 1), (Kunci::StatusSshKeluar, 1), (Kunci::StatusSshTerputus, 0)] {
                let teks = bahasa.teks(kunci);
                assert_eq!(teks.matches('{').count(), jumlah);
                assert_eq!(teks.matches('}').count(), jumlah);
            }
            assert_eq!(teks_status_tampilan(bahasa, "Copy"), bahasa.teks(Kunci::StatusSalin));
        }
    }
    #[test]
    fn status_diagnostik_seluruh_konteks() {
        for (konteks, kunci) in [
            ("Gagal mengirim input mouse", Kunci::DiagMouse),
            ("Gagal mengirim input Kitty", Kunci::DiagKitty),
            ("Gagal mengirim input Win32", Kunci::DiagWin32),
            ("Gagal menempel teks", Kunci::DiagTempel),
            ("Gagal mengirim Enter", Kunci::DiagEnter),
            ("Gagal mengirim input", Kunci::DiagInput),
            ("Gagal memindahkan kursor", Kunci::DiagKursor),
            ("Gagal menghapus seleksi", Kunci::DiagHapusSeleksi),
            ("Gagal membalas permintaan terminal", Kunci::DiagBalasanTerminal),
            ("Gagal menjadwalkan penyelesaian arsip", Kunci::DiagJadwalArsip),
            ("Gagal menyinkronkan metadata arsip", Kunci::DiagSinkronMetadata),
            ("Gagal membaca metadata arsip", Kunci::DiagBacaMetadata),
        ] {
            let pesan = format!("{konteks}: E_ACCESSDENIED: path.txt");
            let diagnostik = Diagnostik::dari_status(&pesan).unwrap();
            assert_eq!(diagnostik.kunci, kunci);
            assert_eq!(diagnostik.detail, "E_ACCESSDENIED: path.txt");
            for bahasa in Bahasa::SEMUA {
                let terjemahan = teks_status_tampilan(bahasa, &pesan);
                assert!(terjemahan.starts_with(bahasa.teks(kunci)));
                assert!(terjemahan.ends_with(diagnostik.detail));
            }
        }
    }
    #[test]
    fn status_diagnostik_locale_dan_detail_utuh() {
        let pesan = "Gagal mengirim input: access denied: {code}\nC:\\data\\a.txt";
        assert_eq!(teks_status_tampilan(Bahasa::Inggris, pesan), "Could not send input: access denied: {code}\nC:\\data\\a.txt");
        assert_eq!(teks_status_tampilan(Bahasa::Indonesia, pesan), pesan);
        assert_eq!(teks_status_tampilan(Bahasa::Jepang, pesan), "入力を送信できませんでした：access denied: {code}\nC:\\data\\a.txt");
    }
    #[test]
    fn status_diagnostik_tidak_menebak() {
        for bahasa in Bahasa::SEMUA {
            for pesan in ["Gagal mengirim input: ", "Gagal mengirim input:   ", "Gagal mengirim input tambahan: detail",
                "Gagal membaca PTY:access denied", "Pengarsipan menunggu retry: ", "arbitrary: detail"] {
                assert!(matches!(teks_status_tampilan(bahasa, pesan), Cow::Borrowed(teks) if teks == pesan));
            }
        }
    }
    #[test]
    fn status_kritis_kontrak_runtime() {
        for pesan in ["", "Gagal membaca PTY:", "Gagal membaca PTY:detail", "Gagal membaca PTY: access denied",
            "Pengarsipan menunggu retry:", "Pengarsipan menunggu retry: 2", "Finalisasi arsip belum selesai setelah 10 detik",
            "Finalisasi arsip belum selesai setelah 10 detik.", " Gagal membaca PTY:", "Gagal membaca PTY tambahan: detail",
            "Pengarsipan menunggu retry tambahan: detail", "Copy", "Paste"] {
            let jenis = JenisStatusKritis::dari_status(pesan);
            assert_eq!(jenis == Some(JenisStatusKritis::BacaPty), pesan.starts_with("Gagal membaca PTY:"));
            assert_eq!(jenis.is_some_and(JenisStatusKritis::peringatan_arsip),
                pesan.starts_with("Pengarsipan menunggu retry:") || pesan == "Finalisasi arsip belum selesai setelah 10 detik");
        }
    }
    #[test]
    fn status_kritis_lokalisasi_dan_detail() {
        let pty = "Gagal membaca PTY: access denied";
        let retry = "Pengarsipan menunggu retry: error: 2";
        assert_eq!(teks_status_tampilan(Bahasa::Inggris, pty), "Could not read from the PTY: access denied");
        assert_eq!(teks_status_tampilan(Bahasa::Indonesia, pty), pty);
        assert_eq!(teks_status_tampilan(Bahasa::Jepang, pty), "PTY から読み取れませんでした：access denied");
        assert_eq!(teks_status_tampilan(Bahasa::Inggris, retry), "Archive finalization pending retry: error: 2");
        assert_eq!(teks_status_tampilan(Bahasa::Indonesia, retry), "Finalisasi arsip menunggu percobaan ulang: error: 2");
        assert_eq!(teks_status_tampilan(Bahasa::Jepang, retry), "アーカイブの終了処理は再試行待ちです：error: 2");
        assert_eq!(JenisStatusKritis::dari_status(pty), Some(JenisStatusKritis::BacaPty));
        assert_eq!(JenisStatusKritis::dari_status(retry), Some(JenisStatusKritis::ArsipCobaLagi));
    }
    #[test]
    fn diagnostik_pemulihan_sesi_dan_arsip() {
        let detail = "Access denied: E:/data/日本語\nsecond line | detail";
        for (awal, kunci) in [
            ("Persistent scrollback tidak aktif", Kunci::DiagScrollbackNonaktif),
            ("Metadata arsip tidak tersedia", Kunci::DiagMetadataTidakAda),
            ("Pembaca halaman arsip tidak tersedia", Kunci::DiagPembacaArsipTidakAda),
            ("Gagal meminta penutupan tab", Kunci::DiagMintaTutupTab),
        ] {
            let pesan = format!("{awal}: {detail}");
            for bahasa in Bahasa::SEMUA {
                let pemisah = if matches!(bahasa, Bahasa::Jepang | Bahasa::Mandarin) { "：" } else { ": " };
                assert_eq!(teks_status_tampilan(bahasa, &pesan), format!("{}{pemisah}{detail}", bahasa.teks(kunci)));
            }
        }
        let pesan = format!("Menggunakan shell lokal | {detail}");
        for bahasa in Bahasa::SEMUA {
            assert_eq!(teks_status_tampilan(bahasa, &pesan), format!("{} | {detail}", bahasa.teks(Kunci::DiagShellLokal)));
            for asing in ["Menggunakan shell lokal | ", "Menggunakan shell lokal |", "Metadata arsip tidak tersedia: ",
                "Metadata arsip tidak tersedia: \t", "External: Metadata arsip tidak tersedia: error", "Gagal membuka Custom : error"] {
                assert_eq!(teks_status_tampilan(bahasa, asing), asing);
            }
        }
    }

    #[test]
    fn status_locale_mandarin_dan_spanyol() {
        let pesan = "#42 | Berhasil dalam 1.25 detik | Exit code: 0";
        assert_eq!(teks_status_tampilan(Bahasa::Mandarin, pesan), "#42 | 执行成功，用时 1.25 秒 | 退出代码：0");
        assert_eq!(teks_status_tampilan(Bahasa::Spanyol, pesan), "#42 | Completado correctamente en 1,25 s | Código de salida: 0");
        assert_eq!(teks_status_tampilan(Bahasa::Mandarin, "Gagal mengirim input: Access denied"), "无法发送输入：Access denied");
        assert_eq!(teks_status_tampilan(Bahasa::Spanyol, "Gagal mengirim input: Access denied"), "No se ha podido enviar la entrada: Access denied");
        assert_eq!(teks_status_tampilan(Bahasa::Spanyol, "Gagal dalam 0.00 detik | Exit code: -1"), "Error tras 0,00 s | Código de salida: -1");
        assert_eq!(teks_status_tampilan(Bahasa::Mandarin, "Selesai dalam 2.10 detik"), "执行完成，用时 2.10 秒");
    }

}
