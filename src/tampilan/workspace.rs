/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Interface / Workspace management
 * Purpose : Restores and persists active terminal workspaces
 */

use std::{fs::{self, OpenOptions}, io::{ErrorKind, Read, Write}, path::{Path, PathBuf}, sync::Mutex};
use anyhow::{Context, Result, anyhow, ensure};
use waifujahat_terminal::{
    konfigurasi::{
        DaftarProfilSsh, PengaturanTerminal, PenyimpanWorkspace, PenyimpananArsip, PenyimpananRuangKerja,
        PenyimpananSsh, RuangKerja,
    },
    terminal::{JenisSesiTerminal, ManajerTab},
};

use super::{JendelaTerminal, ruang_sesi::RuangSesi};

const PENANDA_RESET: &[u8] = b"waifujahat-reset-v1\n";

struct KeadaanAutosave {
    penyimpan: PenyimpanWorkspace,
    ditutup: bool,
    kesalahan_terakhir: Option<String>,
}

pub(super) struct AutosaveWorkspace {
    keadaan: Mutex<KeadaanAutosave>,
}

impl AutosaveWorkspace {
    pub(super) fn baru(penyimpan: PenyimpanWorkspace) -> Self {
        Self { keadaan: Mutex::new(KeadaanAutosave { penyimpan, ditutup: false, kesalahan_terakhir: None }) }
    }
    pub(super) fn simpan_akhir(&self, snapshot: RuangKerja) -> Result<()> {
        let mut keadaan = self.keadaan.lock().map_err(|_| anyhow!("Mutex workspace tidak tersedia"))?;
        ensure!(!keadaan.ditutup, "Workspace sudah ditutup");
        keadaan.penyimpan.simpan_jika_berubah(&snapshot)?;
        keadaan.ditutup = true;
        Ok(())
    }
    pub(super) fn tandai_reset(&self) -> Result<()> {
        let mut keadaan = self.keadaan.lock().map_err(|_| anyhow!("Mutex workspace tidak tersedia"))?;
        Self::tandai_reset_tanpa_penyimpan()?;
        keadaan.ditutup = true;
        Ok(())
    }
    pub(super) fn tandai_reset_tanpa_penyimpan() -> Result<()> {
        let penyimpanan = PenyimpananRuangKerja::bawaan()?;
        Self::tulis_penanda_reset(&penyimpanan)
    }
    pub(super) fn selesaikan_reset_tertunda() -> Result<bool> {
        let penyimpanan = PenyimpananRuangKerja::bawaan()?;
        let arsip = PenyimpananArsip::bawaan()?;
        Self::selesaikan_reset_dengan(&penyimpanan, &arsip)
    }
    fn jalur_penanda(penyimpanan: &PenyimpananRuangKerja) -> PathBuf {
        penyimpanan.jalur().with_extension("reset-pending")
    }
    fn validasi_penanda_reset(penanda: &Path, metadata: &fs::Metadata) -> Result<()> {
        ensure!(metadata.is_file() && !metadata.file_type().is_symlink(), "Penanda reset tidak valid");
        ensure!(metadata.len() == PENANDA_RESET.len() as u64, "Isi penanda reset tidak valid");
        let mut isi = Vec::new();
        fs::File::open(penanda)?.take(PENANDA_RESET.len() as u64 + 1).read_to_end(&mut isi)?;
        ensure!(isi == PENANDA_RESET, "Isi penanda reset tidak valid");
        Ok(())
    }
    fn tulis_penanda_reset(penyimpanan: &PenyimpananRuangKerja) -> Result<()> {
        let penanda = Self::jalur_penanda(penyimpanan);
        let induk = penanda.parent().context("Induk penanda reset tidak tersedia")?;
        fs::create_dir_all(induk).context("Gagal menyiapkan direktori reset")?;
        match fs::symlink_metadata(&penanda) {
            Ok(metadata) => {
                return Self::validasi_penanda_reset(&penanda, &metadata);
            }
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => {}
            Err(kesalahan) => return Err(kesalahan).context("Gagal memeriksa penanda reset"),
        }
        let mut berkas =
            OpenOptions::new().write(true).create_new(true).open(&penanda).context("Gagal membuat penanda reset")?;
        berkas.write_all(PENANDA_RESET)?;
        berkas.sync_all()?;
        Ok(())
    }
    fn selesaikan_reset_dengan(penyimpanan: &PenyimpananRuangKerja, arsip: &PenyimpananArsip) -> Result<bool> {
        let penanda = Self::jalur_penanda(penyimpanan);
        let metadata = match fs::symlink_metadata(&penanda) {
            Ok(metadata) => metadata,
            Err(kesalahan) if kesalahan.kind() == ErrorKind::NotFound => return Ok(false),
            Err(kesalahan) => return Err(kesalahan).context("Gagal membaca penanda reset"),
        };
        Self::validasi_penanda_reset(&penanda, &metadata)?;
        penyimpanan.hapus()?;
        arsip.hapus_seluruh_sesi_terkelola()?;
        fs::remove_file(&penanda).context("Gagal menghapus penanda reset")?;
        Ok(true)
    }
    pub(super) fn simpan(&self, snapshot: Result<RuangKerja>, tutup: bool) {
        let Ok(mut keadaan) = self.keadaan.lock() else {
            return;
        };
        if keadaan.ditutup {
            return;
        }
        if tutup {
            keadaan.ditutup = true;
        }
        let hasil = snapshot.and_then(|workspace| keadaan.penyimpan.simpan_jika_berubah(&workspace));
        match hasil {
            Ok(_) => {
                keadaan.kesalahan_terakhir = None;
            }
            Err(kesalahan) => {
                let pesan = format!("{kesalahan:#}");
                if keadaan.kesalahan_terakhir.as_ref() != Some(&pesan) {
                    eprintln!("Gagal menyimpan workspace : {pesan}");
                    keadaan.kesalahan_terakhir = Some(pesan);
                }
            }
        }
    }
}

impl JendelaTerminal {
    pub(super) fn siapkan_manajer(
        pengaturan: Option<&PengaturanTerminal>,
        workspace: Option<&RuangKerja>,
    ) -> (ManajerTab<RuangSesi>, bool) {
        let bawaan = PengaturanTerminal::default();
        let pengaturan_workspace = pengaturan.unwrap_or(&bawaan);
        if let Some(workspace) = workspace {
            let hasil = (|| {
                workspace.validasi()?;
                let daftar_ssh = if workspace.memiliki_ssh() {
                    PenyimpananSsh::bawaan()?.muat()?.unwrap_or_default()
                } else {
                    DaftarProfilSsh::default()
                };
                workspace
                    .bangun_manajer_dengan_jenis_dan_arsip(&daftar_ssh, |jenis, direktori, identitas_lama| {
                        let ruang = RuangSesi::baru_dengan_jenis_dan_arsip(
                            jenis,
                            pengaturan_workspace,
                            direktori,
                            identitas_lama,
                        )?;
                        ensure!(ruang.sesi.is_some(), "{}", ruang.status);
                        Ok(ruang)
                    })
                    .and_then(|manajer| {
                        Self::snapshot_workspace(&manajer)?;
                        Ok(manajer)
                    })
            })();
            match hasil {
                Ok(manajer) => return (manajer, true),
                Err(kesalahan) => {
                    eprintln!("Gagal memulihkan workspace : {kesalahan:#}");
                    eprintln!("Menggunakan sesi terminal bawaan");
                }
            }
        }
        let mut kesalahan_ssh = None;
        if workspace.is_none() && pengaturan_workspace.ssh_auto_connect {
            match Self::muat_profil_ssh_default(pengaturan_workspace) {
                Ok(Some(profil)) => {
                    let nama = profil.nama.clone();
                    let ruang =
                        RuangSesi::baru_dengan_jenis(JenisSesiTerminal::Ssh(profil), pengaturan_workspace, None);
                    if ruang.sesi.is_some() {
                        let mut manajer = ManajerTab::baru();
                        let id_tab = manajer.tambah_tab(ruang);
                        manajer.ubah_nama_tab(id_tab, &nama);
                        return (manajer, true);
                    }
                    kesalahan_ssh = Some(ruang.status);
                }
                Ok(None) => {
                    kesalahan_ssh = Some("Profil SSH default belum ditentukan".to_owned());
                }
                Err(kesalahan) => {
                    kesalahan_ssh = Some(format!("{kesalahan:#}"));
                }
            }
        }
        let mut ruang = match pengaturan {
            Some(pengaturan) => {
                let profil = pengaturan.shell_default.profil_tersedia().unwrap_or_default();
                RuangSesi::baru_dengan_pengaturan(profil, pengaturan)
            }
            None => RuangSesi::baru(),
        };
        if ruang.sesi.is_some()
            && let Some(pesan) = kesalahan_ssh
        {
            ruang.status = format!("Menggunakan shell lokal | {pesan}");
        }
        let aman_disimpan = workspace.is_none() && ruang.sesi.is_some();
        let mut manajer = ManajerTab::baru();
        manajer.tambah_tab(ruang);
        (manajer, aman_disimpan)
    }
    pub(super) fn snapshot_workspace(manajer: &ManajerTab<RuangSesi>) -> Result<RuangKerja> {
        RuangKerja::dari_manajer_dengan_jenis_dan_arsip(manajer, |ruang| {
            let direktori = match &ruang.jenis {
                JenisSesiTerminal::Lokal(_) => ruang.direktori_workspace().map(Path::to_path_buf),
                JenisSesiTerminal::Ssh(_) => None,
            };
            (ruang.jenis.clone(), direktori, ruang.identitas_arsip_snapshot.clone())
        })
    }
    pub(super) fn simpan_workspace_akhir(&mut self) -> Result<()> {
        let penyimpan = self.penyimpan_workspace.as_ref().context("Workspace tidak memiliki penyimpan aktif")?;
        penyimpan.simpan_akhir(Self::snapshot_workspace(&self.manajer)?)?;
        self.penyimpan_workspace = None;
        Ok(())
    }
}

impl Drop for JendelaTerminal {
    fn drop(&mut self) {
        if self.penyimpan_workspace.is_some()
            && let Err(kesalahan) = self.simpan_workspace_akhir()
        {
            eprintln!("Gagal menyimpan workspace saat ditutup: {kesalahan:#}");
        }
    }
}

#[cfg(test)]
mod pengujian_dialog_penutupan {
    use super::{AutosaveWorkspace, PenyimpananArsip, PenyimpananRuangKerja};
    #[test]
    fn reset_tidak_dijalankan_tanpa_penanda() {
        let sementara = tempfile::tempdir().unwrap();
        let penyimpanan = PenyimpananRuangKerja::baru(sementara.path().join("workspace.toml"));
        let arsip = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        assert!(!AutosaveWorkspace::selesaikan_reset_dengan(&penyimpanan, &arsip).unwrap());
    }
    #[test]
    fn reset_menghapus_workspace_dan_arsip_saat_startup() {
        let sementara = tempfile::tempdir().unwrap();
        let jalur = sementara.path().join("workspace.toml");
        let penyimpanan = PenyimpananRuangKerja::baru(&jalur);
        let arsip = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let sesi = arsip.mulai_sesi(true).unwrap().unwrap();
        sesi.simpan_baris("rahasia-lama").unwrap();
        std::fs::write(&jalur, "workspace-lama").unwrap();
        AutosaveWorkspace::tulis_penanda_reset(&penyimpanan).unwrap();
        assert!(AutosaveWorkspace::selesaikan_reset_dengan(&penyimpanan, &arsip).unwrap());
        assert!(!jalur.exists());
        assert!(!sesi.direktori().exists());
        assert!(!AutosaveWorkspace::jalur_penanda(&penyimpanan).exists());
    }
    #[test]
    fn penanda_berlebih_ditolak_tanpa_menghapus_data() {
        let sementara = tempfile::tempdir().unwrap();
        let jalur = sementara.path().join("workspace.toml");
        let penyimpanan = PenyimpananRuangKerja::baru(&jalur);
        let arsip = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        let sesi = arsip.mulai_sesi(true).unwrap().unwrap();
        let direktori = sesi.direktori().to_path_buf();
        drop(sesi);
        std::fs::write(&jalur, "workspace-lama").unwrap();
        let penanda = AutosaveWorkspace::jalur_penanda(&penyimpanan);
        AutosaveWorkspace::tulis_penanda_reset(&penyimpanan).unwrap();
        AutosaveWorkspace::tulis_penanda_reset(&penyimpanan).unwrap();
        let isi = b"waifujahat-reset-v1\nX";
        std::fs::write(&penanda, isi).unwrap();
        assert!(AutosaveWorkspace::tulis_penanda_reset(&penyimpanan).is_err());
        assert!(AutosaveWorkspace::selesaikan_reset_dengan(&penyimpanan, &arsip).is_err());
        assert_eq!(std::fs::read(&penanda).unwrap(), isi);
        assert_eq!(std::fs::read_to_string(&jalur).unwrap(), "workspace-lama");
        assert!(direktori.exists());
    }
    #[test]
    fn penanda_tidak_valid_mencegah_penghapusan() {
        let sementara = tempfile::tempdir().unwrap();
        let jalur = sementara.path().join("workspace.toml");
        let penyimpanan = PenyimpananRuangKerja::baru(&jalur);
        let arsip = PenyimpananArsip::baru(sementara.path().join("scrollback"));
        std::fs::write(&jalur, "workspace-lama").unwrap();
        std::fs::write(AutosaveWorkspace::jalur_penanda(&penyimpanan), "salah").unwrap();
        assert!(AutosaveWorkspace::selesaikan_reset_dengan(&penyimpanan, &arsip).is_err());
        assert!(jalur.exists());
    }
}
