/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Output buffer
 * Purpose: Processes bounded PTY output incrementally
 */

use anyhow::{Result, ensure};

const BATAS_BUFFER: usize = 4096;

#[derive(Debug)]
pub struct BufferKeluaran {
    data: Vec<u8>,
    posisi: usize,
}

impl BufferKeluaran {
    pub fn baru(data: Vec<u8>) -> Result<Self> {
        ensure!(!data.is_empty(), "Buffer keluaran tidak boleh kosong");
        ensure!(data.len() <= BATAS_BUFFER, "Buffer keluaran melebihi batas");
        Ok(Self { data, posisi: 0 })
    }
    pub fn sisa_byte(&self) -> usize { self.data.len().saturating_sub(self.posisi) }
    pub fn selesai(&self) -> bool { self.sisa_byte() == 0 }
    pub fn ambil_potongan(&mut self, batas: usize) -> Result<Option<Vec<u8>>> {
        ensure!((1..=BATAS_BUFFER).contains(&batas), "Batas potongan keluaran tidak valid");
        if self.selesai() {
            return Ok(None);
        }
        let akhir_batas = self.posisi.saturating_add(batas).min(self.data.len());
        let akhir = self.data[self.posisi..akhir_batas]
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(akhir_batas, |indeks| self.posisi + indeks + 1);
        let potongan = self.data[self.posisi..akhir].to_vec();
        self.posisi = akhir;
        Ok(Some(potongan))
    }
}

#[cfg(test)]
mod pengujian {
    use super::*;
    #[test]
    fn mempertahankan_seluruh_byte_output() {
        let data = "PowerShell\r\nTerminal 日本語 ✓\r\n\x1b[31mMerah\x1b[0m\r\n".as_bytes().to_vec();
        for batas in [1, 2, 3, 7, 64, 256] {
            let mut buffer = BufferKeluaran::baru(data.clone()).unwrap();
            let mut hasil = Vec::new();
            while let Some(potongan) = buffer.ambil_potongan(batas).unwrap() {
                hasil.extend_from_slice(&potongan);
            }
            assert_eq!(hasil, data);
            assert!(buffer.selesai());
            assert_eq!(buffer.sisa_byte(), 0);
        }
    }
    #[test]
    fn membatasi_satu_newline_per_potongan() {
        let data = b"one\ntwo\nthree\n".to_vec();
        let mut buffer = BufferKeluaran::baru(data).unwrap();
        assert_eq!(buffer.ambil_potongan(256).unwrap(), Some(b"one\n".to_vec()));
        assert_eq!(buffer.ambil_potongan(256).unwrap(), Some(b"two\n".to_vec()));
        assert_eq!(buffer.ambil_potongan(256).unwrap(), Some(b"three\n".to_vec()));
        assert!(buffer.selesai());
        assert_eq!(buffer.ambil_potongan(256).unwrap(), None);
    }
    #[test]
    fn mempertahankan_sisa_saat_pemrosesan_dijeda() {
        let mut buffer = BufferKeluaran::baru(b"AAAA\nBBBB\n".to_vec()).unwrap();
        let pertama = buffer.ambil_potongan(256).unwrap();
        assert_eq!(pertama, Some(b"AAAA\n".to_vec()));
        assert_eq!(buffer.sisa_byte(), 5);
        assert!(!buffer.selesai());
        assert_eq!(buffer.sisa_byte(), 5);
        let kedua = buffer.ambil_potongan(256).unwrap();
        assert_eq!(kedua, Some(b"BBBB\n".to_vec()));
        assert!(buffer.selesai());
    }
    #[test]
    fn menolak_buffer_dan_batas_tidak_valid() {
        assert!(BufferKeluaran::baru(Vec::new()).is_err());
        assert!(BufferKeluaran::baru(vec![b'A'; 4097]).is_err());
        let mut buffer = BufferKeluaran::baru(b"data".to_vec()).unwrap();
        assert!(buffer.ambil_potongan(0).is_err());
        assert!(buffer.ambil_potongan(4097).is_err());
        assert_eq!(buffer.sisa_byte(), 4);
    }
}
