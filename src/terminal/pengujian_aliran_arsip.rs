/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Archive stream tests
 * Purpose: Verifies history overflow and controlled archival
 */

use std::{thread, time::{Duration, Instant}};
use super::{
    ArsipRiwayat, BufferKeluaran, HasilArsipSesi, HasilLangkahAliran, KeadaanSesi, MotorTerminalVt, PengarsipSesi,
    PengendaliAliranArsip, PengendaliArsip, PenulisArsip,
};

#[test]
fn riwayat_dapat_hilang_ketika_kapasitas_penuh() {
    let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(40, 3, Some(4)).expect("Motor VT tidak tersedia");
    motor.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\nsix\r\n");
    assert_eq!(motor.jumlah_baris_riwayat(), 4);
    assert_eq!(motor.siapkan_batch_arsip(1), vec!["one"]);
    motor.terima(b"seven\r\n");
    assert_eq!(motor.jumlah_baris_riwayat(), 4);
    assert_eq!(motor.siapkan_batch_arsip(1), vec!["two"]);
}

#[test]
fn output_tanpa_newline_juga_dapat_mengisi_riwayat() {
    let mut motor = MotorTerminalVt::baru_dengan_kitty_dan_riwayat(8, 3, Some(10)).expect("Motor VT tidak tersedia");
    motor.terima(b"abcdefghijklmnopqrstuvwxyz0123456789");
    assert!(motor.jumlah_baris_riwayat() > 0, "Soft wrapping seharusnya dapat menghasilkan history");
}

#[test]
fn aliran_bertahap_dapat_diarsipkan_tanpa_kehilangan_baris() {
    const JUMLAH_BARIS: usize = 90;
    let direktori = tempfile::tempdir().unwrap();
    let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
    let penulis = PenulisArsip::baru(arsip).unwrap();
    let pengendali = PengendaliArsip::baru(penulis);
    let mut pengarsip = PengarsipSesi::baru(pengendali);
    let mut keadaan = KeadaanSesi::baru_dengan_pengaturan(40, 3, false, Some(6));
    let baris_diharapkan: Vec<String> = (0..JUMLAH_BARIS).map(|indeks| format!("baris-{indeks:03}")).collect();
    let mut masukan = Vec::new();
    for baris in &baris_diharapkan {
        masukan.extend_from_slice(baris.as_bytes());
        masukan.extend_from_slice(b"\r\n");
    }
    let mut buffer = BufferKeluaran::baru(masukan).unwrap();
    while let Some(potongan) = buffer.ambil_potongan(4096).unwrap() {
        if keadaan.motor.jumlah_baris_riwayat() >= 4 {
            assert!(pengarsip.kirim_dari_motor(&keadaan.motor, 2).unwrap());
            let batas = Instant::now() + Duration::from_secs(5);
            let hasil = loop {
                if let Some(hasil) = pengarsip.periksa(&mut keadaan.motor) {
                    break hasil;
                }
                assert!(Instant::now() < batas, "Acknowledgment arsip tidak diterima");
                thread::sleep(Duration::from_millis(1));
            };
            assert_eq!(hasil, HasilArsipSesi::Tersimpan(2));
        }
        keadaan.terima(&potongan);
    }
    assert!(buffer.selesai());
    pengarsip.selesaikan().unwrap();
    let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
    let mut seluruh_baris = arsip.baca_baris_terakhir(1000).unwrap();
    seluruh_baris.extend(keadaan.motor.semua_baris());
    while seluruh_baris.last().is_some_and(String::is_empty) {
        seluruh_baris.pop();
    }
    assert_eq!(seluruh_baris, baris_diharapkan, "Ada baris yang hilang, berubah, atau terduplikasi");
}

#[test]
fn satu_potongan_output_mempertahankan_riwayat_dengan_reservasi() {
    let direktori = tempfile::tempdir().unwrap();
    let arsip = ArsipRiwayat::baru(direktori.path()).unwrap();
    let penulis = PenulisArsip::baru(arsip).unwrap();
    let pengendali = PengendaliArsip::baru(penulis);
    let pengarsip = PengarsipSesi::baru(pengendali);
    let mut aliran = PengendaliAliranArsip::baru(pengarsip, 6).unwrap();
    let mut keadaan = KeadaanSesi::baru_dengan_pengaturan(8, 3, false, Some(6));
    keadaan.terima(b"one\r\ntwo\r\nthree\r\nfour\r\nfive\r\n");
    assert_eq!(keadaan.motor.jumlah_baris_riwayat(), 3);
    assert_eq!(keadaan.motor.siapkan_batch_arsip(1), vec!["one"]);
    assert!(aliran.terima_buffer(vec![b'X'; 64]).unwrap());
    let hasil = aliran.langkah(&mut keadaan).unwrap();
    assert!(matches!(hasil, HasilLangkahAliran::OutputDiproses { jumlah_byte: 64, .. }));
    assert_eq!(keadaan.motor.siapkan_batch_arsip(1), vec!["one"]);
    assert!(keadaan.motor.jumlah_baris_riwayat() > 6);
    assert_eq!(keadaan.motor.batas_riwayat(), 6);
    assert!(!aliran.ada_buffer());
    assert!(!direktori.path().join("scrollback.log").exists());
    aliran.selesaikan().unwrap();
}
