/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Waifujahat Intelligence
 * Purpose : Produces bounded local command predictions and contextual catalog ranking.
 */
#![forbid(unsafe_code)]

const BATAS_AWALAN: usize = 256;
const BATAS_SARAN: usize = 5;
const UMUM: &[&str] = &[
    "git status", "git diff", "git log --oneline", "git branch", "git --version",
    "cargo check", "cargo test", "cargo fmt --check", "cargo clippy", "cargo --version",
    "cargo build", "cargo tree", "rustc --version",
];
const POWERSHELL: &[&str] = &["Get-ChildItem", "Get-Location", "Get-Command", "Get-Help"];
const CMD: &[&str] = &["dir", "cls", "ver", "help"];
const POSIX: &[&str] = &["pwd", "ls", "ls -la", "clear"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellIntelligence {
    PowerShell,
    Cmd,
    Bash,
    Wsl,
    TidakDikenal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeInputIntelligence {
    PromptLokalTerverifikasi,
    DrafLokalTerverifikasi,
    PromptTidakTerverifikasi,
    ProsesBerjalan,
    LayarPenuh,
    SesiJarakJauh,
    InputSensitif,
}

#[derive(Clone, Copy)]
pub struct SnapshotIntelligence<'a> {
    pub sesi: u64,
    pub revisi: u64,
    pub shell: ShellIntelligence,
    pub mode: ModeInputIntelligence,
    pub teks: &'a str,
    pub kursor_byte: usize,
}

impl SnapshotIntelligence<'_> {
    fn aman(&self) -> bool {
        matches!(self.mode, ModeInputIntelligence::PromptLokalTerverifikasi | ModeInputIntelligence::DrafLokalTerverifikasi)
            && self.shell != ShellIntelligence::TidakDikenal
            && self.kursor_byte == self.teks.len()
            && (2..=BATAS_AWALAN).contains(&self.teks.len())
            && !self.teks.chars().any(char::is_control)
            && !self.teks.starts_with(' ')
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaranIntelligence {
    perintah: &'static str,
    panjang_awalan: usize,
    sesi: u64,
    revisi: u64,
    shell: ShellIntelligence,
    mode: ModeInputIntelligence,
}

impl SaranIntelligence {
    pub fn teks_lengkap(&self) -> &'static str { self.perintah }
    pub fn suntingan(&self, snapshot: &SnapshotIntelligence<'_>) -> Option<&'static str> {
        if !snapshot.aman() || snapshot.sesi != self.sesi || snapshot.revisi != self.revisi
            || snapshot.shell != self.shell || snapshot.mode != self.mode || snapshot.teks.len() != self.panjang_awalan
            || !self.perintah.starts_with(snapshot.teks)
        {
            return None;
        }
        self.perintah.get(self.panjang_awalan..).filter(|tambahan| !tambahan.is_empty())
    }
}

#[derive(Default)]
pub struct WaifujahatIntelligence;

impl WaifujahatIntelligence {
    pub fn baru() -> Self { Self }
    pub fn sarankan(&self, snapshot: &SnapshotIntelligence<'_>) -> Vec<SaranIntelligence> {
        if !snapshot.aman() {
            return Vec::new();
        }
        let Some(khusus) = katalog_khusus(snapshot.shell) else { return Vec::new(); };
        khusus.iter().chain(UMUM.iter()).copied()
            .filter(|perintah| perintah.len() > snapshot.teks.len() && perintah.starts_with(snapshot.teks))
            .take(BATAS_SARAN)
            .map(|perintah| SaranIntelligence {
                perintah,
                panjang_awalan: snapshot.teks.len(),
                sesi: snapshot.sesi,
                revisi: snapshot.revisi,
                shell: snapshot.shell, mode: snapshot.mode,
            })
            .collect()
    }
}

const KAPASITAS_RIWAYAT: usize = UMUM.len() + POWERSHELL.len() + CMD.len() + POSIX.len();
const BATAS_CATATAN: u8 = 15;

fn katalog_khusus(shell: ShellIntelligence) -> Option<&'static [&'static str]> {
    match shell {
        ShellIntelligence::PowerShell => Some(POWERSHELL),
        ShellIntelligence::Cmd => Some(CMD),
        ShellIntelligence::Bash | ShellIntelligence::Wsl => Some(POSIX),
        ShellIntelligence::TidakDikenal => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KonteksProyekIntelligence {
    TidakTerverifikasi,
    Umum,
    Git,
    Rust,
    RustGit,
}

impl KonteksProyekIntelligence {
    fn bobot(self, perintah: &str) -> u16 {
        let git = matches!(self, Self::Git | Self::RustGit)
            && matches!(perintah, "git status" | "git diff" | "git log --oneline" | "git branch");
        let rust = matches!(self, Self::Rust | Self::RustGit)
            && matches!(perintah, "cargo check" | "cargo test" | "cargo fmt --check" | "cargo clippy" | "cargo build" | "cargo tree");
        if git || rust { 4 } else { 0 }
    }
}

pub struct RiwayatKatalogIntelligence {
    sesi: u64,
    shell: ShellIntelligence,
    jumlah: [u8; KAPASITAS_RIWAYAT],
}

impl RiwayatKatalogIntelligence {
    pub fn baru(sesi: u64, shell: ShellIntelligence) -> Self {
        Self { sesi, shell, jumlah: [0; KAPASITAS_RIWAYAT] }
    }
    fn cocok(&self, sesi: u64, shell: ShellIntelligence) -> bool {
        self.sesi == sesi && self.shell == shell && shell != ShellIntelligence::TidakDikenal
    }
    pub fn catat(&mut self, sesi: u64, shell: ShellIntelligence, perintah: &str, kode_keluar: Option<i32>, lokal_terverifikasi: bool) -> bool {
        if !lokal_terverifikasi || kode_keluar != Some(0) || !self.cocok(sesi, shell) || perintah.len() > BATAS_AWALAN {
            return false;
        }
        let Some(khusus) = katalog_khusus(shell) else { return false; };
        let Some(indeks) = khusus.iter().chain(UMUM.iter()).position(|nilai| *nilai == perintah) else { return false; };
        let Some(jumlah) = self.jumlah.get_mut(indeks) else { return false; };
        *jumlah = jumlah.saturating_add(1).min(BATAS_CATATAN);
        true
    }
    pub fn hapus(&mut self) { self.jumlah.fill(0); }
    fn bobot(&self, indeks: usize) -> u16 {
        u16::from(self.jumlah.get(indeks).copied().unwrap_or(0)) * 2
    }
}

#[derive(Clone, Copy)]
pub struct KonteksIntelligence<'a> {
    pub sesi: u64,
    pub revisi: u64,
    pub shell: ShellIntelligence,
    pub proyek: KonteksProyekIntelligence,
    pub riwayat: Option<&'a RiwayatKatalogIntelligence>,
}

impl KonteksIntelligence<'_> {
    fn cocok(&self, snapshot: &SnapshotIntelligence<'_>) -> bool {
        self.sesi == snapshot.sesi && self.revisi == snapshot.revisi && self.shell == snapshot.shell
            && self.riwayat.is_none_or(|riwayat| riwayat.cocok(self.sesi, self.shell))
    }
}

impl WaifujahatIntelligence {
    pub fn sarankan_kontekstual(&self, snapshot: &SnapshotIntelligence<'_>, konteks: &KonteksIntelligence<'_>) -> Vec<SaranIntelligence> {
        if !snapshot.aman() || !konteks.cocok(snapshot) {
            return Vec::new();
        }
        let Some(khusus) = katalog_khusus(snapshot.shell) else { return Vec::new(); };
        let mut peringkat: Vec<_> = khusus.iter().chain(UMUM.iter()).copied().enumerate()
            .filter(|(_, perintah)| perintah.len() > snapshot.teks.len() && perintah.starts_with(snapshot.teks))
            .map(|(indeks, perintah)| {
                let bobot = konteks.proyek.bobot(perintah) + konteks.riwayat.map_or(0, |riwayat| riwayat.bobot(indeks));
                (indeks, perintah, bobot)
            })
            .collect();
        peringkat.sort_unstable_by(|kiri, kanan| kanan.2.cmp(&kiri.2).then_with(|| kiri.0.cmp(&kanan.0)));
        peringkat.into_iter().take(BATAS_SARAN).map(|(_, perintah, _)| SaranIntelligence {
            perintah,
            panjang_awalan: snapshot.teks.len(),
            sesi: snapshot.sesi,
            revisi: snapshot.revisi,
            shell: snapshot.shell, mode: snapshot.mode,
        }).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaktaLingkunganIntelligence {
    TidakDiketahui,
    AdaTerverifikasi,
    TidakAdaTerverifikasi,
}

#[derive(Clone, Copy)]
pub struct KonteksEdgeIntelligence {
    pub sesi: u64,
    pub revisi: u64,
    pub shell: ShellIntelligence,
    pub repositori_git: FaktaLingkunganIntelligence,
    pub manifest_cargo: FaktaLingkunganIntelligence,
}

impl KonteksEdgeIntelligence {
    fn cocok(&self, snapshot: &SnapshotIntelligence<'_>) -> bool {
        self.sesi == snapshot.sesi && self.revisi == snapshot.revisi && self.shell == snapshot.shell
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisEdgeIntelligence {
    DiLuarRepositoriGit,
    ManifestCargoTidakAda,
    PesanCommitBelumAda,
    NamaBranchBelumAda,
    NamaExampleBelumAda,
    NamaPaketBelumAda,
    TargetBelumAda,
}

impl JenisEdgeIntelligence {
    pub fn pesan(self) -> &'static str {
        match self {
            Self::DiLuarRepositoriGit => "Konteks diverifikasi berada di luar repositori Git.",
            Self::ManifestCargoTidakAda => "Manifest Cargo tidak ditemukan pada konteks yang diverifikasi.",
            Self::PesanCommitBelumAda => "Opsi pesan commit memerlukan nilai.",
            Self::NamaBranchBelumAda => "Opsi pembuatan branch memerlukan nama branch.",
            Self::NamaExampleBelumAda => "Opsi example memerlukan nama example.",
            Self::NamaPaketBelumAda => "Opsi package memerlukan nama paket.",
            Self::TargetBelumAda => "Opsi target memerlukan nilai target.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaranEdgeIntelligence {
    jenis: JenisEdgeIntelligence,
    perintah: &'static str,
    panjang_teks: usize,
    sesi: u64,
    revisi: u64,
    shell: ShellIntelligence,
    mode: ModeInputIntelligence,
}

impl SaranEdgeIntelligence {
    pub fn validasi(&self, snapshot: &SnapshotIntelligence<'_>, konteks: &KonteksEdgeIntelligence) -> Option<JenisEdgeIntelligence> {
        if snapshot.sesi != self.sesi || snapshot.revisi != self.revisi || snapshot.shell != self.shell || snapshot.mode != self.mode
            || snapshot.teks.len() != self.panjang_teks || snapshot.teks.trim_end_matches(' ') != self.perintah
        {
            return None;
        }
        WaifujahatIntelligence::baru().sarankan_edge(snapshot, konteks)
            .filter(|hasil| hasil.jenis == self.jenis).map(|hasil| hasil.jenis)
    }
}

const ARGUMEN_EDGE: &[(&str, JenisEdgeIntelligence)] = &[
    ("git commit -m", JenisEdgeIntelligence::PesanCommitBelumAda),
    ("git commit --message", JenisEdgeIntelligence::PesanCommitBelumAda),
    ("git switch -c", JenisEdgeIntelligence::NamaBranchBelumAda),
    ("git switch --create", JenisEdgeIntelligence::NamaBranchBelumAda),
    ("git checkout -b", JenisEdgeIntelligence::NamaBranchBelumAda),
    ("cargo run --example", JenisEdgeIntelligence::NamaExampleBelumAda),
    ("cargo test -p", JenisEdgeIntelligence::NamaPaketBelumAda),
    ("cargo test --package", JenisEdgeIntelligence::NamaPaketBelumAda),
    ("cargo build --target", JenisEdgeIntelligence::TargetBelumAda),
];
const PERINTAH_EDGE_GIT: &[&str] = &["git status", "git diff", "git log --oneline", "git branch"];
const PERINTAH_EDGE_CARGO: &[&str] = &["cargo check", "cargo test", "cargo fmt --check", "cargo clippy", "cargo build", "cargo tree"];

impl WaifujahatIntelligence {
    pub fn sarankan_edge(&self, snapshot: &SnapshotIntelligence<'_>, konteks: &KonteksEdgeIntelligence) -> Option<SaranEdgeIntelligence> {
        if !snapshot.aman() || !konteks.cocok(snapshot) {
            return None;
        }
        let teks = snapshot.teks.trim_end_matches(' ');
        let pasangan = ARGUMEN_EDGE.iter().copied().find(|(perintah, _)| *perintah == teks)
            .or_else(|| {
                if konteks.repositori_git == FaktaLingkunganIntelligence::TidakAdaTerverifikasi {
                    PERINTAH_EDGE_GIT.iter().copied().find(|perintah| *perintah == teks)
                        .map(|perintah| (perintah, JenisEdgeIntelligence::DiLuarRepositoriGit))
                } else { None }
            })
            .or_else(|| {
                if konteks.manifest_cargo == FaktaLingkunganIntelligence::TidakAdaTerverifikasi {
                    PERINTAH_EDGE_CARGO.iter().copied().find(|perintah| *perintah == teks)
                        .map(|perintah| (perintah, JenisEdgeIntelligence::ManifestCargoTidakAda))
                } else { None }
            });
        pasangan.map(|(perintah, jenis)| SaranEdgeIntelligence {
            jenis, perintah, panjang_teks: snapshot.teks.len(), sesi: snapshot.sesi, revisi: snapshot.revisi, shell: snapshot.shell, mode: snapshot.mode,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuntinganKoreksiIntelligence {
    pub mulai_byte: usize,
    pub akhir_byte: usize,
    pub pengganti: &'static str,
    pub teks_lengkap: &'static str,
}

#[derive(Clone, Copy)]
pub struct SaranKoreksiIntelligence<'a> {
    awal: &'a str,
    perintah: &'static str,
    sesi: u64,
    revisi: u64,
    shell: ShellIntelligence,
    mode: ModeInputIntelligence,
}

impl SaranKoreksiIntelligence<'_> {
    pub fn validasi(&self, snapshot: &SnapshotIntelligence<'_>) -> Option<SuntinganKoreksiIntelligence> {
        if !snapshot.aman() || snapshot.sesi != self.sesi || snapshot.revisi != self.revisi
            || snapshot.shell != self.shell || snapshot.mode != self.mode || snapshot.teks != self.awal
        {
            return None;
        }
        let (akar, pengganti) = self.perintah.split_once(' ')?;
        Some(SuntinganKoreksiIntelligence {
            mulai_byte: akar.len() + 1, akhir_byte: self.awal.len(), pengganti, teks_lengkap: self.perintah,
        })
    }
}

const KOREKSI_GIT: &[&str] = &["git status", "git diff", "git branch"];
const KOREKSI_CARGO: &[&str] = &["cargo check", "cargo test", "cargo clippy", "cargo build", "cargo tree"];

fn satu_sisipan(pendek: &[u8], panjang: &[u8]) -> bool {
    if panjang.len() != pendek.len() + 1 {
        return false;
    }
    let indeks = pendek.iter().zip(panjang).position(|(a, b)| a != b).unwrap_or(pendek.len());
    pendek[indeks..] == panjang[indeks + 1..]
}

fn satu_suntingan(a: &[u8], b: &[u8]) -> bool {
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Less => satu_sisipan(a, b),
        std::cmp::Ordering::Greater => satu_sisipan(b, a),
        std::cmp::Ordering::Equal => {
            let mut beda = a.iter().zip(b).enumerate().filter_map(|(i, (x, y))| (x != y).then_some(i));
            let Some(i) = beda.next() else { return false; };
            let Some(j) = beda.next() else { return true; };
            j == i + 1 && a[i] == b[j] && a[j] == b[i] && beda.next().is_none()
        }
    }
}

impl WaifujahatIntelligence {
    pub fn sarankan_koreksi<'a>(&self, snapshot: &SnapshotIntelligence<'a>) -> Option<SaranKoreksiIntelligence<'a>> {
        if !snapshot.aman() {
            return None;
        }
        let (akar, token) = snapshot.teks.split_once(' ')?;
        if !(4..=16).contains(&token.len()) || !token.bytes().all(|b| b.is_ascii_lowercase()) {
            return None;
        }
        let katalog = match akar {
            "git" => KOREKSI_GIT,
            "cargo" => KOREKSI_CARGO,
            _ => return None,
        };
        if katalog.iter().any(|perintah| perintah.starts_with(snapshot.teks)) {
            return None;
        }
        let mut cocok = katalog.iter().copied().filter(|perintah| {
            perintah.split_once(' ').is_some_and(|(_, tujuan)| satu_suntingan(token.as_bytes(), tujuan.as_bytes()))
        });
        let perintah = cocok.next()?;
        if cocok.next().is_some() {
            return None;
        }
        Some(SaranKoreksiIntelligence { awal: snapshot.teks, perintah, sesi: snapshot.sesi, revisi: snapshot.revisi, shell: snapshot.shell, mode: snapshot.mode })
    }
}

const BATAS_MULTIBARIS: usize = 256;
const BATAS_BARIS_MULTIBARIS: usize = 3;
const KATALOG_MULTIBARIS_POWERSHELL: &[&str] = &[
    "git status `\n    --short `\n    --branch",
    "git log `\n    --oneline `\n    --max-count=10",
    "git diff `\n    --stat `\n    --no-ext-diff",
    "cargo tree `\n    --depth 1",
];
const KATALOG_MULTIBARIS_CMD: &[&str] = &[
    "git status ^\n    --short ^\n    --branch",
    "git log ^\n    --oneline ^\n    --max-count=10",
    "git diff ^\n    --stat ^\n    --no-ext-diff",
    "cargo tree ^\n    --depth 1",
];
const KATALOG_MULTIBARIS_POSIX: &[&str] = &[
    "git status \\\n    --short \\\n    --branch",
    "git log \\\n    --oneline \\\n    --max-count=10",
    "git diff \\\n    --stat \\\n    --no-ext-diff",
    "cargo tree \\\n    --depth 1",
];

fn katalog_multibaris(shell: ShellIntelligence) -> Option<&'static [&'static str]> {
    match shell {
        ShellIntelligence::PowerShell => Some(KATALOG_MULTIBARIS_POWERSHELL),
        ShellIntelligence::Cmd => Some(KATALOG_MULTIBARIS_CMD),
        ShellIntelligence::Bash | ShellIntelligence::Wsl => Some(KATALOG_MULTIBARIS_POSIX),
        ShellIntelligence::TidakDikenal => None,
    }
}

fn aman_multibaris(snapshot: &SnapshotIntelligence<'_>) -> bool {
    matches!(snapshot.mode, ModeInputIntelligence::PromptLokalTerverifikasi | ModeInputIntelligence::DrafLokalTerverifikasi)
        && snapshot.shell != ShellIntelligence::TidakDikenal
        && snapshot.kursor_byte == snapshot.teks.len()
        && (2..=BATAS_MULTIBARIS).contains(&snapshot.teks.len())
        && snapshot.teks.contains('\n')
        && snapshot.teks.split('\n').count() <= BATAS_BARIS_MULTIBARIS
        && snapshot.teks.bytes().all(|b| b == b'\n' || (b' '..=b'~').contains(&b))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaranMultibarisIntelligence<'a> {
    awal: &'a str,
    perintah: &'static str,
    sesi: u64,
    revisi: u64,
    shell: ShellIntelligence,
    mode: ModeInputIntelligence,
}

impl SaranMultibarisIntelligence<'_> {
    pub fn teks_lengkap(&self) -> &'static str { self.perintah }
    pub fn suntingan(&self, snapshot: &SnapshotIntelligence<'_>) -> Option<&'static str> {
        if !aman_multibaris(snapshot) || snapshot.sesi != self.sesi || snapshot.revisi != self.revisi
            || snapshot.shell != self.shell || snapshot.mode != self.mode || snapshot.teks != self.awal
        {
            return None;
        }
        self.perintah.strip_prefix(snapshot.teks).filter(|sisa| !sisa.is_empty())
    }
}

impl WaifujahatIntelligence {
    pub fn sarankan_multibaris<'a>(&self, snapshot: &SnapshotIntelligence<'a>) -> Option<SaranMultibarisIntelligence<'a>> {
        if !aman_multibaris(snapshot) {
            return None;
        }
        let mut cocok = katalog_multibaris(snapshot.shell)?.iter().copied()
            .filter(|perintah| perintah.len() > snapshot.teks.len() && perintah.starts_with(snapshot.teks));
        let perintah = cocok.next()?;
        if cocok.next().is_some() {
            return None;
        }
        Some(SaranMultibarisIntelligence { awal: snapshot.teks, perintah, sesi: snapshot.sesi, revisi: snapshot.revisi, shell: snapshot.shell, mode: snapshot.mode })
    }
}
