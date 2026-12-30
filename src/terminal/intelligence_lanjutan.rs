/*
 * Waifujahat Terminal
 * Author : waifujahat
 * Module : Terminal / Advanced Inline Intelligence
 * Purpose : Ranks bounded local command completion, correction, continuation and advisory diagnostics.
 */
#![forbid(unsafe_code)]

use super::{FaktaLingkunganIntelligence, KonteksEdgeIntelligence, KonteksIntelligence, KonteksProyekIntelligence,
    ModeInputIntelligence, ShellIntelligence, SnapshotIntelligence, WaifujahatIntelligence};

const MAX_SUGGESTIONS: usize = 8;
const MAX_INPUT_BYTES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family { Git, Rust, DotNet, CMake, Native, PowerShell, Scripting, Containers, System, Editor, Build, Cloud, Database, Network }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Project { Unknown, Git, Rust, RustGit, DotNet, CMake, NativeCpp, NodeJs, Python }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Context {
    pub project: Project,
    pub git: FaktaLingkunganIntelligence,
    pub cargo: FaktaLingkunganIntelligence,
}
impl Default for Context {
    fn default() -> Self { Self { project: Project::Unknown, git: FaktaLingkunganIntelligence::TidakDiketahui, cargo: FaktaLingkunganIntelligence::TidakDiketahui } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Prediction, Correction, Multiline, Warning }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason { CatalogPrefix, KnownOption, ContextMatch, UniqueTokenEdit, CaseNormalization, ContinuationTemplate, AdvisoryRule, LocalExecutablePresence, ImportedCmdletPresence }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub kind: Kind,
    pub text: &'static str,
    pub reason: Reason,
    pub score: u16,
}
impl Offer {
    pub fn replacement(self) -> Option<&'static str> { (self.kind != Kind::Warning).then_some(self.text) }
}
#[derive(Clone, Copy)]
pub struct Input<'a> {
    pub session: u64,
    pub prompt: u64,
    pub revision: u64,
    pub cursor: usize,
    pub selected: bool,
    pub text: &'a str,
    pub context: Context,
}

const CATALOG: &[(&str, Family)] = &[
    ("git status",Family::Git),("git diff",Family::Git),("git log --oneline",Family::Git),("git branch",Family::Git),
    ("git --version",Family::Git),("git status --short",Family::Git),("git status --branch",Family::Git),
    ("git diff --stat",Family::Git),("git diff --cached",Family::Git),("git diff --check",Family::Git),
    ("git log --graph",Family::Git),("git log --all",Family::Git),("git log --oneline --graph",Family::Git),
    ("git branch --list",Family::Git),("git branch --show-current",Family::Git),("git branch --verbose",Family::Git),
    ("git show",Family::Git),("git show --stat",Family::Git),("git rev-parse --show-toplevel",Family::Git),
    ("git rev-parse HEAD",Family::Git),("git remote -v",Family::Git),("git tag --list",Family::Git),
    ("git help",Family::Git),("git ls-files",Family::Git),("git worktree list",Family::Git),
    ("cargo check",Family::Rust),("cargo test",Family::Rust),("cargo fmt --check",Family::Rust),("cargo clippy",Family::Rust),
    ("cargo --version",Family::Rust),("cargo build",Family::Rust),("cargo tree",Family::Rust),("rustc --version",Family::Rust),
    ("cargo check --all-targets",Family::Rust),("cargo check --all-features",Family::Rust),("cargo check --workspace",Family::Rust),
    ("cargo test --no-run",Family::Rust),("cargo test --no-fail-fast",Family::Rust),("cargo test --workspace",Family::Rust),
    ("cargo test --all-features",Family::Rust),("cargo test --all-targets",Family::Rust),("cargo test --lib",Family::Rust),
    ("cargo test --doc",Family::Rust),("cargo test -- --nocapture",Family::Rust),("cargo test -- --show-output",Family::Rust),
    ("cargo build --release",Family::Rust),("cargo build --locked",Family::Rust),("cargo build --offline",Family::Rust),
    ("cargo build --all-targets",Family::Rust),("cargo build --workspace",Family::Rust),
    ("cargo clippy --all-targets",Family::Rust),("cargo clippy --all-features",Family::Rust),
    ("cargo clippy -- -D warnings",Family::Rust),("cargo tree --duplicates",Family::Rust),("cargo tree --depth 1",Family::Rust),
    ("cargo metadata --no-deps",Family::Rust),("cargo bench --no-run",Family::Rust),("cargo doc --no-deps",Family::Rust),
    ("cargo help",Family::Rust),("rustc --explain",Family::Rust),("rustc --print target-list",Family::Rust),
    ("rustc --print sysroot",Family::Rust),("rustup show",Family::Rust),("rustup toolchain list",Family::Rust),
    ("rustup target list --installed",Family::Rust),("rustup component list --installed",Family::Rust),("rustup --version",Family::Rust),
    ("dotnet --version",Family::DotNet),("dotnet --info",Family::DotNet),("dotnet --list-sdks",Family::DotNet),
    ("dotnet --list-runtimes",Family::DotNet),("dotnet build",Family::DotNet),("dotnet test",Family::DotNet),
    ("dotnet build --no-restore",Family::DotNet),("dotnet build --configuration Debug",Family::DotNet),
    ("dotnet build --configuration Release",Family::DotNet),("dotnet test --no-build",Family::DotNet),
    ("dotnet test --no-restore",Family::DotNet),("dotnet test --list-tests",Family::DotNet),
    ("dotnet test --configuration Debug",Family::DotNet),("dotnet test --configuration Release",Family::DotNet),
    ("dotnet list package",Family::DotNet),("dotnet list package --outdated",Family::DotNet),
    ("dotnet list package --vulnerable",Family::DotNet),("dotnet sln list",Family::DotNet),
    ("dotnet tool list --local",Family::DotNet),("dotnet help",Family::DotNet),
    ("msbuild -version",Family::DotNet),("msbuild -help",Family::DotNet),
    ("cmake --version",Family::CMake),("cmake --help",Family::CMake),("cmake --list-presets",Family::CMake),
    ("cmake --build .",Family::CMake),("cmake --build . --config Debug",Family::CMake),
    ("cmake --build . --config Release",Family::CMake),("cmake --build . --verbose",Family::CMake),
    ("cmake --build . --parallel",Family::CMake),("cmake -S . -B build",Family::CMake),
    ("ctest --version",Family::CMake),("ctest --output-on-failure",Family::CMake),("ctest --show-only",Family::CMake),
    ("ctest --test-dir build",Family::CMake),("ctest --rerun-failed",Family::CMake),
    ("ninja --version",Family::CMake),("ninja -n",Family::CMake),("ninja -t targets",Family::CMake),
    ("cl /?",Family::Native),("link /?",Family::Native),("clang --version",Family::Native),
    ("clang++ --version",Family::Native),("gcc --version",Family::Native),("g++ --version",Family::Native),
    ("lldb --version",Family::Native),("gdb --version",Family::Native),
    ("Get-ChildItem",Family::PowerShell),("Get-Location",Family::PowerShell),("Get-Command",Family::PowerShell),
    ("Get-Help",Family::PowerShell),("Get-ChildItem -Force",Family::PowerShell),("Get-ChildItem -File",Family::PowerShell),
    ("Get-ChildItem -Directory",Family::PowerShell),("Get-Command -CommandType Application",Family::PowerShell),
    ("Get-Process",Family::PowerShell),("Get-Module",Family::PowerShell),("Get-Module -ListAvailable",Family::PowerShell),
    ("Get-Variable",Family::PowerShell),("Get-Item",Family::PowerShell),("Get-FileHash",Family::PowerShell),
    ("Test-Path",Family::PowerShell),("Get-Alias",Family::PowerShell),("Get-Date",Family::PowerShell),
    ("where.exe git",Family::Native),("where.exe cargo",Family::Native),("where.exe rustc",Family::Native),
    ("where.exe dotnet",Family::Native),("where.exe cl",Family::Native),("where.exe cmake",Family::Native),
    ("cargo run",Family::Rust),("cargo run --release",Family::Rust),("cargo run --locked",Family::Rust),
    ("cargo run --offline",Family::Rust),("cargo run --quiet",Family::Rust),("cargo run --help",Family::Rust),
    ("cargo add",Family::Rust),("cargo add --help",Family::Rust),("cargo remove",Family::Rust),
    ("cargo remove --help",Family::Rust),("cargo new",Family::Rust),("cargo new --lib",Family::Rust),
    ("cargo new --bin",Family::Rust),("cargo init",Family::Rust),("cargo init --lib",Family::Rust),
    ("cargo init --bin",Family::Rust),("cargo fetch",Family::Rust),("cargo fetch --locked",Family::Rust),
    ("cargo update --dry-run",Family::Rust),("cargo search",Family::Rust),("cargo info",Family::Rust),
    ("cargo install --list",Family::Rust),("cargo package --list",Family::Rust),("cargo package",Family::Rust),
    ("cargo publish --dry-run",Family::Rust),("cargo bench",Family::Rust),("cargo bench --workspace",Family::Rust),
    ("cargo bench --locked",Family::Rust),("cargo doc",Family::Rust),("cargo doc --open",Family::Rust),
    ("cargo doc --workspace",Family::Rust),("cargo doc --document-private-items",Family::Rust),("cargo fmt",Family::Rust),
    ("cargo fmt --all",Family::Rust),("cargo fmt --all --check",Family::Rust),("cargo fmt --help",Family::Rust),
    ("cargo fix --help",Family::Rust),("cargo check --locked",Family::Rust),("cargo check --offline",Family::Rust),
    ("cargo check --release",Family::Rust),("cargo check --lib",Family::Rust),("cargo check --bins",Family::Rust),
    ("cargo check --tests",Family::Rust),("cargo check --examples",Family::Rust),("cargo check --benches",Family::Rust),
    ("cargo check --no-default-features",Family::Rust),("cargo test --locked",Family::Rust),("cargo test --offline",Family::Rust),
    ("cargo test --release",Family::Rust),("cargo test --bins",Family::Rust),("cargo test --tests",Family::Rust),
    ("cargo test --examples",Family::Rust),("cargo test -- --list",Family::Rust),("cargo test -- --ignored",Family::Rust),
    ("cargo test -- --include-ignored",Family::Rust),("cargo test -- --test-threads 1",Family::Rust),("cargo build --lib",Family::Rust),
    ("cargo build --bins",Family::Rust),("cargo build --examples",Family::Rust),("cargo build --all-features",Family::Rust),
    ("cargo build --no-default-features",Family::Rust),("cargo build --verbose",Family::Rust),("cargo build --timings",Family::Rust),
    ("cargo clippy --workspace",Family::Rust),("cargo clippy --no-default-features",Family::Rust),("cargo clippy --locked",Family::Rust),
    ("cargo tree --workspace",Family::Rust),("cargo tree --offline",Family::Rust),("cargo tree --depth 2",Family::Rust),
    ("cargo tree --edges features",Family::Rust),("cargo metadata",Family::Rust),("cargo metadata --format-version 1",Family::Rust),
    ("cargo locate-project",Family::Rust),("cargo locate-project --workspace",Family::Rust),("cargo --list",Family::Rust),
    ("cargo --help",Family::Rust),("cargo audit",Family::Rust),("cargo audit --help",Family::Rust),
    ("cargo deny check",Family::Rust),("cargo nextest run",Family::Rust),("cargo nextest list",Family::Rust),
    ("cargo llvm-cov",Family::Rust),("cargo llvm-cov --html",Family::Rust),("cargo expand",Family::Rust),
    ("cargo outdated",Family::Rust),("cargo machete",Family::Rust),("cargo fmt --version",Family::Rust),
    ("cargo clippy --version",Family::Rust),("rustc --help",Family::Rust),("rustc -V",Family::Rust),
    ("rustc -vV",Family::Rust),("rustc --print cfg",Family::Rust),("rustc --print target-libdir",Family::Rust),
    ("rustc -C help",Family::Rust),("rustc -W help",Family::Rust),("rustup --help",Family::Rust),
    ("rustup show active-toolchain",Family::Rust),("rustup show home",Family::Rust),("rustup target list",Family::Rust),
    ("rustup component list",Family::Rust),("rustup check",Family::Rust),("rustup doc",Family::Rust),
    ("rustup which rustc",Family::Rust),("rustup which cargo",Family::Rust),("rustfmt --version",Family::Rust),
    ("rustfmt --help",Family::Rust),("rust-analyzer --version",Family::Rust),("rust-analyzer --help",Family::Rust),
    ("git add",Family::Git),("git add --help",Family::Git),("git add --patch",Family::Git),
    ("git add --dry-run",Family::Git),("git commit",Family::Git),("git commit --help",Family::Git),
    ("git commit --dry-run",Family::Git),("git commit --verbose",Family::Git),("git switch",Family::Git),
    ("git switch --help",Family::Git),("git checkout --help",Family::Git),("git fetch",Family::Git),
    ("git fetch --dry-run",Family::Git),("git fetch --all",Family::Git),("git pull --help",Family::Git),
    ("git pull --ff-only",Family::Git),("git clone",Family::Git),("git clone --help",Family::Git),
    ("git init",Family::Git),("git init --help",Family::Git),("git merge --help",Family::Git),
    ("git rebase --help",Family::Git),("git stash list",Family::Git),("git stash show",Family::Git),
    ("git stash show --stat",Family::Git),("git stash show --patch",Family::Git),("git status --porcelain",Family::Git),
    ("git status --ignored",Family::Git),("git status --untracked-files",Family::Git),("git diff --name-only",Family::Git),
    ("git diff --name-status",Family::Git),("git diff --numstat",Family::Git),("git diff --staged",Family::Git),
    ("git diff --word-diff",Family::Git),("git diff HEAD",Family::Git),("git diff --no-ext-diff",Family::Git),
    ("git log --stat",Family::Git),("git log --patch",Family::Git),("git log --decorate",Family::Git),
    ("git log --oneline --all",Family::Git),("git log --oneline --decorate",Family::Git),("git log --max-count 10",Family::Git),
    ("git log --max-count 20",Family::Git),("git log --first-parent",Family::Git),("git log --show-signature",Family::Git),
    ("git branch --all",Family::Git),("git branch --remotes",Family::Git),("git branch --merged",Family::Git),
    ("git branch --no-merged",Family::Git),("git branch -vv",Family::Git),("git show --name-only",Family::Git),
    ("git show --name-status",Family::Git),("git show --oneline",Family::Git),("git show HEAD",Family::Git),
    ("git show --show-signature",Family::Git),("git remote",Family::Git),("git remote show",Family::Git),
    ("git rev-parse --is-inside-work-tree",Family::Git),("git rev-parse --abbrev-ref HEAD",Family::Git),("git rev-parse --git-dir",Family::Git),
    ("git ls-files --stage",Family::Git),("git ls-files --modified",Family::Git),("git ls-files --others --exclude-standard",Family::Git),
    ("git ls-tree HEAD",Family::Git),("git reflog",Family::Git),("git reflog show",Family::Git),
    ("git tag",Family::Git),("git describe --tags",Family::Git),("git describe --always",Family::Git),
    ("git shortlog -sn",Family::Git),("git count-objects -vH",Family::Git),("git fsck",Family::Git),
    ("git config --get user.name",Family::Git),("git config --get user.email",Family::Git),("git worktree list --porcelain",Family::Git),
    ("git submodule status",Family::Git),("git submodule summary",Family::Git),("git sparse-checkout list",Family::Git),
    ("git check-ignore --help",Family::Git),("git blame --help",Family::Git),("git bisect log",Family::Git),
    ("git help -a",Family::Git),("git help -g",Family::Git),
    ("dotnet run",Family::DotNet),("dotnet run --no-build",Family::DotNet),("dotnet run --no-restore",Family::DotNet),
    ("dotnet run --configuration Release",Family::DotNet),("dotnet run --configuration Debug",Family::DotNet),("dotnet run --help",Family::DotNet),
    ("dotnet restore",Family::DotNet),("dotnet restore --locked-mode",Family::DotNet),("dotnet restore --help",Family::DotNet),
    ("dotnet build --no-incremental",Family::DotNet),("dotnet build --verbosity minimal",Family::DotNet),("dotnet build --verbosity diagnostic",Family::DotNet),
    ("dotnet build --nologo",Family::DotNet),("dotnet test --verbosity normal",Family::DotNet),("dotnet test --blame",Family::DotNet),
    ("dotnet test --logger trx",Family::DotNet),("dotnet test --help",Family::DotNet),("dotnet publish --help",Family::DotNet),
    ("dotnet publish --configuration Release",Family::DotNet),("dotnet publish --no-build",Family::DotNet),("dotnet pack",Family::DotNet),
    ("dotnet pack --configuration Release",Family::DotNet),("dotnet pack --no-build",Family::DotNet),("dotnet format",Family::DotNet),
    ("dotnet format --verify-no-changes",Family::DotNet),("dotnet format --no-restore",Family::DotNet),("dotnet format whitespace",Family::DotNet),
    ("dotnet format style",Family::DotNet),("dotnet format analyzers",Family::DotNet),("dotnet new list",Family::DotNet),
    ("dotnet new search",Family::DotNet),("dotnet new console",Family::DotNet),("dotnet new classlib",Family::DotNet),
    ("dotnet new sln",Family::DotNet),("dotnet new webapi",Family::DotNet),("dotnet new xunit",Family::DotNet),
    ("dotnet new mstest",Family::DotNet),("dotnet new nunit",Family::DotNet),("dotnet add package",Family::DotNet),
    ("dotnet add reference",Family::DotNet),("dotnet remove package --help",Family::DotNet),("dotnet list reference",Family::DotNet),
    ("dotnet list package --include-transitive",Family::DotNet),("dotnet package list",Family::DotNet),("dotnet package list --outdated",Family::DotNet),
    ("dotnet package list --vulnerable",Family::DotNet),("dotnet sln add",Family::DotNet),("dotnet sln --help",Family::DotNet),
    ("dotnet tool list --global",Family::DotNet),("dotnet tool search",Family::DotNet),("dotnet workload list",Family::DotNet),
    ("dotnet workload search",Family::DotNet),("dotnet nuget list source",Family::DotNet),("dotnet nuget locals all --list",Family::DotNet),
    ("dotnet dev-certs https --check",Family::DotNet),("dotnet watch",Family::DotNet),("dotnet watch run",Family::DotNet),
    ("dotnet watch --help",Family::DotNet),("dotnet ef --version",Family::DotNet),("dotnet ef migrations list",Family::DotNet),
    ("dotnet ef dbcontext list",Family::DotNet),("dotnet ef dbcontext info",Family::DotNet),("dotnet --help",Family::DotNet),
    ("msbuild -nologo -version",Family::DotNet),("msbuild -restore",Family::DotNet),("csc /?",Family::DotNet),
    ("cl /Bv",Family::Native),("clang --help",Family::Native),("clang -v",Family::Native),
    ("clang -print-search-dirs",Family::Native),("clang -print-target-triple",Family::Native),("clang++ --help",Family::Native),
    ("clang++ -v",Family::Native),("gcc --help",Family::Native),("gcc -v",Family::Native),
    ("gcc -dumpmachine",Family::Native),("gcc -dumpversion",Family::Native),("g++ --help",Family::Native),
    ("g++ -v",Family::Native),("g++ -dumpmachine",Family::Native),("clang-cl --version",Family::Native),
    ("clang-cl /?",Family::Native),("clang-format --version",Family::Native),("clang-format --help",Family::Native),
    ("clang-format --dry-run",Family::Native),("clang-tidy --version",Family::Native),("clang-tidy --help",Family::Native),
    ("clang-tidy --list-checks",Family::Native),("clangd --version",Family::Native),("lld --version",Family::Native),
    ("lld-link /?",Family::Native),("llvm-ar --version",Family::Native),("llvm-objdump --version",Family::Native),
    ("llvm-objdump --help",Family::Native),("llvm-readobj --version",Family::Native),("llvm-nm --version",Family::Native),
    ("llvm-profdata --version",Family::Native),("llvm-cov --version",Family::Native),("dumpbin /?",Family::Native),
    ("dumpbin /headers",Family::Native),("dumpbin /dependents",Family::Native),("dumpbin /exports",Family::Native),
    ("lib /?",Family::Native),("rc /?",Family::Native),("nmake /?",Family::Native),
    ("nmake /N",Family::Native),("lldb --help",Family::Native),("gdb --help",Family::Native),
    ("where.exe clang",Family::Native),("where.exe clang-cl",Family::Native),("where.exe gcc",Family::Native),
    ("where.exe g++",Family::Native),("where.exe link",Family::Native),("where.exe msbuild",Family::Native),
    ("where.exe ninja",Family::Native),("where.exe python",Family::Native),("where.exe node",Family::Native),
    ("where.exe code",Family::Native),
    ("cmake --help-command-list",Family::CMake),("cmake --help-variable-list",Family::CMake),("cmake --help-module-list",Family::CMake),
    ("cmake --help-policy-list",Family::CMake),("cmake --help-property-list",Family::CMake),("cmake --system-information",Family::CMake),
    ("cmake --build . --target help",Family::CMake),("cmake --build . --parallel 4",Family::CMake),("cmake --build build",Family::CMake),
    ("cmake --build build --config Release",Family::CMake),("cmake --build build --config Debug",Family::CMake),("cmake --build build --parallel",Family::CMake),
    ("cmake --build build --verbose",Family::CMake),("cmake -S . -B build -G Ninja",Family::CMake),("cmake -S . -B build --fresh",Family::CMake),
    ("cmake -E help",Family::CMake),("cmake -E capabilities",Family::CMake),("cmake --install build --help",Family::CMake),
    ("cmake --find-package --help",Family::CMake),("ctest --help",Family::CMake),("ctest --list-presets",Family::CMake),
    ("ctest --verbose",Family::CMake),("ctest --progress",Family::CMake),("ctest --parallel 4",Family::CMake),
    ("ctest --test-dir build --output-on-failure",Family::CMake),("ctest --show-only --verbose",Family::CMake),("ctest -N",Family::CMake),
    ("ctest -V",Family::CMake),("ninja --help",Family::CMake),("ninja -v",Family::CMake),
    ("ninja -t list",Family::CMake),("ninja -t commands",Family::CMake),("ninja -t compdb",Family::CMake),
    ("ninja -t graph",Family::CMake),("ninja -t deps",Family::CMake),("ninja -t rules",Family::CMake),
    ("ninja -C build",Family::CMake),
    ("Get-ChildItem -Hidden",Family::PowerShell),("Get-ChildItem -Recurse",Family::PowerShell),("Get-ChildItem -Name",Family::PowerShell),
    ("Get-ChildItem -Directory -Force",Family::PowerShell),("Get-ChildItem -File -Force",Family::PowerShell),("Get-Location -Stack",Family::PowerShell),
    ("Set-Location",Family::PowerShell),("Set-Location ..",Family::PowerShell),("Set-Location .",Family::PowerShell),
    ("Push-Location",Family::PowerShell),("Pop-Location",Family::PowerShell),("Get-Command -CommandType Cmdlet",Family::PowerShell),
    ("Get-Command -CommandType Function",Family::PowerShell),("Get-Command -All",Family::PowerShell),("Get-Help -Examples",Family::PowerShell),
    ("Get-Help -Online",Family::PowerShell),("Get-Help -Detailed",Family::PowerShell),("Get-Help -Full",Family::PowerShell),
    ("Get-Process -Name",Family::PowerShell),("Get-Service",Family::PowerShell),("Get-Service -Name",Family::PowerShell),
    ("Get-Module -All",Family::PowerShell),("Get-Module -ListAvailable -Name",Family::PowerShell),("Get-PSDrive",Family::PowerShell),
    ("Get-PSDrive -PSProvider FileSystem",Family::PowerShell),("Get-ItemProperty",Family::PowerShell),("Get-ItemPropertyValue",Family::PowerShell),
    ("Get-Content",Family::PowerShell),("Get-Content -Tail 20",Family::PowerShell),("Get-Content -Tail 50",Family::PowerShell),
    ("Get-Content -Raw",Family::PowerShell),("Get-FileHash -Algorithm SHA256",Family::PowerShell),("Get-FileHash -Algorithm SHA512",Family::PowerShell),
    ("Resolve-Path",Family::PowerShell),("Resolve-Path .",Family::PowerShell),("Join-Path",Family::PowerShell),
    ("Split-Path",Family::PowerShell),("Split-Path -Parent",Family::PowerShell),("Split-Path -Leaf",Family::PowerShell),
    ("Test-Path -PathType Container",Family::PowerShell),("Test-Path -PathType Leaf",Family::PowerShell),("Select-String",Family::PowerShell),
    ("Select-String -Pattern",Family::PowerShell),("Select-String -SimpleMatch",Family::PowerShell),("Measure-Object",Family::PowerShell),
    ("Measure-Object -Line",Family::PowerShell),("Compare-Object",Family::PowerShell),("Sort-Object",Family::PowerShell),
    ("Group-Object",Family::PowerShell),("Where-Object",Family::PowerShell),("ForEach-Object",Family::PowerShell),
    ("Select-Object",Family::PowerShell),("Select-Object -First 10",Family::PowerShell),("Select-Object -Last 10",Family::PowerShell),
    ("Format-Table",Family::PowerShell),("Format-Table -AutoSize",Family::PowerShell),("Format-List",Family::PowerShell),
    ("Out-String",Family::PowerShell),("Get-Member",Family::PowerShell),("Get-History",Family::PowerShell),
    ("Get-History -Count 10",Family::PowerShell),("Clear-Host",Family::PowerShell),("Get-Host",Family::PowerShell),
    ("Get-Culture",Family::PowerShell),("Get-UICulture",Family::PowerShell),("Get-TimeZone",Family::PowerShell),
    ("Get-Random",Family::PowerShell),("Get-Date -Format yyyy-MM-dd",Family::PowerShell),("Get-ComputerInfo",Family::PowerShell),
    ("Get-CimInstance Win32_OperatingSystem",Family::PowerShell),("Get-CimInstance Win32_Processor",Family::PowerShell),("Get-CimInstance Win32_PhysicalMemory",Family::PowerShell),
    ("Get-CimInstance Win32_VideoController",Family::PowerShell),("Get-Volume",Family::PowerShell),("Get-Disk",Family::PowerShell),
    ("Get-Partition",Family::PowerShell),("Get-NetAdapter",Family::PowerShell),("Get-NetIPConfiguration",Family::PowerShell),
    ("Get-NetIPAddress",Family::PowerShell),("Get-NetRoute",Family::PowerShell),("Get-NetTCPConnection",Family::PowerShell),
    ("Get-NetUDPEndpoint",Family::PowerShell),("Get-DnsClientServerAddress",Family::PowerShell),("Resolve-DnsName",Family::PowerShell),
    ("Test-Connection",Family::PowerShell),("Test-NetConnection",Family::PowerShell),("Get-ScheduledTask",Family::PowerShell),
    ("Get-WinEvent -ListLog",Family::PowerShell),("Get-EventLog -List",Family::PowerShell),("Get-ExecutionPolicy",Family::PowerShell),
    ("Get-ExecutionPolicy -List",Family::PowerShell),("Get-PSReadLineOption",Family::PowerShell),("Get-PSReadLineKeyHandler",Family::PowerShell),
    ("Get-PSReadLineKeyHandler -Bound",Family::PowerShell),("Get-PSReadLineKeyHandler -Unbound",Family::PowerShell),("Get-Package",Family::PowerShell),
    ("Get-PackageProvider",Family::PowerShell),("Get-InstalledModule",Family::PowerShell),("Find-Module",Family::PowerShell),
    ("Get-AuthenticodeSignature",Family::PowerShell),("Get-LocalUser",Family::PowerShell),("Get-LocalGroup",Family::PowerShell),
    ("Get-Item -Force",Family::PowerShell),("Get-Item -LiteralPath",Family::PowerShell),("Get-Help Get-ChildItem",Family::PowerShell),
    ("Get-Help Get-Command",Family::PowerShell),("Get-Help about_Operators",Family::PowerShell),("Get-Help about_Quoting_Rules",Family::PowerShell),
    ("Get-Help about_Functions",Family::PowerShell),("Get-Help about_Arrays",Family::PowerShell),
    ("python --version",Family::Scripting),("python --help",Family::Scripting),("python -V",Family::Scripting),
    ("python -m pip --version",Family::Scripting),("python -m pip list",Family::Scripting),("python -m pip list --outdated",Family::Scripting),
    ("python -m pip check",Family::Scripting),("python -m pip freeze",Family::Scripting),("python -m pip show",Family::Scripting),
    ("python -m pip install",Family::Scripting),("python -m pip install --help",Family::Scripting),("python -m pip wheel",Family::Scripting),
    ("python -m venv .venv",Family::Scripting),("python -m unittest",Family::Scripting),("python -m unittest discover",Family::Scripting),
    ("python -m unittest -v",Family::Scripting),("python -m pytest",Family::Scripting),("python -m pytest -q",Family::Scripting),
    ("python -m pytest -v",Family::Scripting),("python -m pytest --collect-only",Family::Scripting),("python -m compileall .",Family::Scripting),
    ("python -m json.tool",Family::Scripting),("python -m sysconfig",Family::Scripting),("py --version",Family::Scripting),
    ("py -0p",Family::Scripting),("py --list",Family::Scripting),("py -m pip list",Family::Scripting),
    ("py -m pytest",Family::Scripting),("pip --version",Family::Scripting),("pip --help",Family::Scripting),
    ("pip list",Family::Scripting),("pip list --outdated",Family::Scripting),("pip freeze",Family::Scripting),
    ("pip check",Family::Scripting),("pip show",Family::Scripting),("pip install",Family::Scripting),
    ("pip install --help",Family::Scripting),("pytest --version",Family::Scripting),("pytest --help",Family::Scripting),
    ("pytest -q",Family::Scripting),("pytest -v",Family::Scripting),("pytest --collect-only",Family::Scripting),
    ("pytest --maxfail 1",Family::Scripting),("pytest --durations 10",Family::Scripting),("ruff --version",Family::Scripting),
    ("ruff check",Family::Scripting),("ruff check .",Family::Scripting),("ruff format --check",Family::Scripting),
    ("black --version",Family::Scripting),("black --check .",Family::Scripting),("mypy --version",Family::Scripting),
    ("mypy .",Family::Scripting),("uv --version",Family::Scripting),("uv --help",Family::Scripting),
    ("uv pip list",Family::Scripting),("uv pip check",Family::Scripting),("uv tree",Family::Scripting),
    ("uv run",Family::Scripting),("uv run pytest",Family::Scripting),("uv lock --check",Family::Scripting),
    ("uv sync --locked",Family::Scripting),("poetry --version",Family::Scripting),("poetry check",Family::Scripting),
    ("poetry show",Family::Scripting),("poetry show --tree",Family::Scripting),("poetry run pytest",Family::Scripting),
    ("node --version",Family::Scripting),("node --help",Family::Scripting),("node --check",Family::Scripting),
    ("node --test",Family::Scripting),("node --test-reporter spec",Family::Scripting),("npm --version",Family::Scripting),
    ("npm --help",Family::Scripting),("npm run",Family::Scripting),("npm run dev",Family::Scripting),
    ("npm run build",Family::Scripting),("npm run test",Family::Scripting),("npm run lint",Family::Scripting),
    ("npm run format",Family::Scripting),("npm test",Family::Scripting),("npm install",Family::Scripting),
    ("npm ci",Family::Scripting),("npm list",Family::Scripting),("npm list --depth 0",Family::Scripting),
    ("npm outdated",Family::Scripting),("npm audit",Family::Scripting),("npm audit --omit dev",Family::Scripting),
    ("npm pack --dry-run",Family::Scripting),("npm view",Family::Scripting),("npm root",Family::Scripting),
    ("npm root --global",Family::Scripting),("npm exec --help",Family::Scripting),("npx --version",Family::Scripting),
    ("npx --help",Family::Scripting),("pnpm --version",Family::Scripting),("pnpm --help",Family::Scripting),
    ("pnpm run",Family::Scripting),("pnpm dev",Family::Scripting),("pnpm build",Family::Scripting),
    ("pnpm test",Family::Scripting),("pnpm lint",Family::Scripting),("pnpm install",Family::Scripting),
    ("pnpm list",Family::Scripting),("pnpm outdated",Family::Scripting),("pnpm audit",Family::Scripting),
    ("yarn --version",Family::Scripting),("yarn --help",Family::Scripting),("yarn run",Family::Scripting),
    ("yarn install",Family::Scripting),("yarn test",Family::Scripting),("yarn build",Family::Scripting),
    ("yarn lint",Family::Scripting),("deno --version",Family::Scripting),("deno --help",Family::Scripting),
    ("deno check",Family::Scripting),("deno test",Family::Scripting),("deno lint",Family::Scripting),
    ("deno fmt --check",Family::Scripting),("deno task",Family::Scripting),("deno info",Family::Scripting),
    ("bun --version",Family::Scripting),("bun --help",Family::Scripting),("bun run",Family::Scripting),
    ("bun test",Family::Scripting),("bun install",Family::Scripting),("bun build --help",Family::Scripting),
    ("tsc --version",Family::Scripting),("tsc --help",Family::Scripting),("tsc --noEmit",Family::Scripting),
    ("tsc --showConfig",Family::Scripting),("eslint --version",Family::Scripting),("eslint --help",Family::Scripting),
    ("eslint .",Family::Scripting),("prettier --version",Family::Scripting),("prettier --check .",Family::Scripting),
    ("lua -v",Family::Scripting),("lua -h",Family::Scripting),("luac -v",Family::Scripting),
    ("luac -p",Family::Scripting),
    ("docker --version",Family::Containers),("docker version",Family::Containers),("docker info",Family::Containers),
    ("docker --help",Family::Containers),("docker ps",Family::Containers),("docker ps -a",Family::Containers),
    ("docker ps --all",Family::Containers),("docker ps --no-trunc",Family::Containers),("docker images",Family::Containers),
    ("docker images --digests",Family::Containers),("docker image ls",Family::Containers),("docker image inspect",Family::Containers),
    ("docker container ls",Family::Containers),("docker container ls --all",Family::Containers),("docker container inspect",Family::Containers),
    ("docker inspect",Family::Containers),("docker stats --no-stream",Family::Containers),("docker system df",Family::Containers),
    ("docker system df -v",Family::Containers),("docker network ls",Family::Containers),("docker network inspect",Family::Containers),
    ("docker volume ls",Family::Containers),("docker volume inspect",Family::Containers),("docker context ls",Family::Containers),
    ("docker context show",Family::Containers),("docker build --help",Family::Containers),("docker build .",Family::Containers),
    ("docker buildx version",Family::Containers),("docker buildx ls",Family::Containers),("docker buildx inspect",Family::Containers),
    ("docker compose version",Family::Containers),("docker compose config --services",Family::Containers),("docker compose config --images",Family::Containers),
    ("docker compose ps",Family::Containers),("docker compose ps --all",Family::Containers),("docker compose ls",Family::Containers),
    ("docker compose images",Family::Containers),("docker compose logs",Family::Containers),("docker compose logs --tail 100",Family::Containers),
    ("docker compose build",Family::Containers),("docker compose up --help",Family::Containers),("docker compose up -d",Family::Containers),
    ("docker logs",Family::Containers),("docker logs --tail 100",Family::Containers),("docker top",Family::Containers),
    ("docker port",Family::Containers),("docker scout version",Family::Containers),("docker scout quickview",Family::Containers),
    ("docker scout cves",Family::Containers),("podman --version",Family::Containers),("podman info",Family::Containers),
    ("podman ps",Family::Containers),("podman ps -a",Family::Containers),("podman images",Family::Containers),
    ("podman system df",Family::Containers),("podman compose --help",Family::Containers),("kubectl version",Family::Containers),
    ("kubectl version --client",Family::Containers),("kubectl cluster-info",Family::Containers),("kubectl get pods",Family::Containers),
    ("kubectl get pods -A",Family::Containers),("kubectl get pods -o wide",Family::Containers),("kubectl get deployments",Family::Containers),
    ("kubectl get services",Family::Containers),("kubectl get nodes",Family::Containers),("kubectl get namespaces",Family::Containers),
    ("kubectl get events",Family::Containers),("kubectl get configmaps",Family::Containers),("kubectl get ingress",Family::Containers),
    ("kubectl get jobs",Family::Containers),("kubectl get cronjobs",Family::Containers),("kubectl get replicasets",Family::Containers),
    ("kubectl get endpoints",Family::Containers),("kubectl get persistentvolumes",Family::Containers),("kubectl get persistentvolumeclaims",Family::Containers),
    ("kubectl describe pod",Family::Containers),("kubectl describe node",Family::Containers),("kubectl describe deployment",Family::Containers),
    ("kubectl logs",Family::Containers),("kubectl logs --tail 100",Family::Containers),("kubectl top pods",Family::Containers),
    ("kubectl top nodes",Family::Containers),("kubectl api-resources",Family::Containers),("kubectl api-versions",Family::Containers),
    ("kubectl config current-context",Family::Containers),("kubectl config get-contexts",Family::Containers),("kubectl explain pod",Family::Containers),
    ("kubectl rollout status deployment",Family::Containers),("kubectl --help",Family::Containers),("helm version",Family::Containers),
    ("helm list",Family::Containers),("helm list --all-namespaces",Family::Containers),("helm repo list",Family::Containers),
    ("helm search repo",Family::Containers),("helm lint",Family::Containers),("helm template",Family::Containers),
    ("helm show chart",Family::Containers),("helm --help",Family::Containers),
    ("ipconfig",Family::System),("ipconfig /all",Family::System),("ipconfig /displaydns",Family::System),
    ("systeminfo",Family::System),("hostname",Family::System),("whoami",Family::System),
    ("whoami /all",Family::System),("whoami /groups",Family::System),("whoami /priv",Family::System),
    ("tasklist",Family::System),("tasklist /v",Family::System),("tasklist /svc",Family::System),
    ("driverquery",Family::System),("driverquery /v",Family::System),("netstat -ano",Family::System),
    ("netstat -an",Family::System),("netstat -r",Family::System),("route print",Family::System),
    ("arp -a",Family::System),("ping",Family::System),("ping /?",Family::System),
    ("tracert",Family::System),("tracert /?",Family::System),("nslookup",Family::System),
    ("pathping",Family::System),("getmac",Family::System),("getmac /v",Family::System),
    ("wsl --version",Family::System),("wsl --status",Family::System),("wsl --list",Family::System),
    ("wsl --list --verbose",Family::System),("wsl --list --online",Family::System),("wsl --help",Family::System),
    ("winget --version",Family::System),("winget --info",Family::System),("winget list",Family::System),
    ("winget search",Family::System),("winget show",Family::System),("winget source list",Family::System),
    ("winget upgrade",Family::System),("winget --help",Family::System),("choco --version",Family::System),
    ("choco list",Family::System),("choco search",Family::System),("choco info",Family::System),
    ("scoop --version",Family::System),("scoop list",Family::System),("scoop status",Family::System),
    ("scoop search",Family::System),("scoop bucket list",Family::System),("scoop info",Family::System),
    ("scoop help",Family::System),("schtasks /query",Family::System),("schtasks /query /fo LIST",Family::System),
    ("sc.exe query",Family::System),("sc.exe queryex",Family::System),("fc.exe /?",Family::System),
    ("robocopy /?",Family::System),("xcopy /?",Family::System),("findstr /?",Family::System),
    ("certutil -hashfile",Family::System),("fsutil /?",Family::System),("powercfg /list",Family::System),
    ("powercfg /getactivescheme",Family::System),("nvidia-smi",Family::System),("nvidia-smi -L",Family::System),
    ("nvidia-smi -q",Family::System),
    ("code --version",Family::Editor),("code --help",Family::Editor),("code --list-extensions",Family::Editor),
    ("code --list-extensions --show-versions",Family::Editor),("code --status",Family::Editor),("code --reuse-window .",Family::Editor),
    ("code .",Family::Editor),("code-insiders --version",Family::Editor),("code-insiders --list-extensions",Family::Editor),
    ("nvim --version",Family::Editor),("nvim --help",Family::Editor),("nvim .",Family::Editor),
    ("vim --version",Family::Editor),("vim --help",Family::Editor),("hx --version",Family::Editor),
    ("hx --health",Family::Editor),("hx --help",Family::Editor),("zed --version",Family::Editor),
    ("zed --help",Family::Editor),
    ("make --version",Family::Build),("make --help",Family::Build),("make -n",Family::Build),
    ("make -j 4",Family::Build),("meson --version",Family::Build),("meson --help",Family::Build),
    ("meson compile",Family::Build),("meson test",Family::Build),("meson configure",Family::Build),
    ("meson introspect --help",Family::Build),("xmake --version",Family::Build),("xmake --help",Family::Build),
    ("xmake build",Family::Build),("xmake show",Family::Build),("bazel --version",Family::Build),
    ("bazel help",Family::Build),("bazel info",Family::Build),("bazel query --help",Family::Build),
    ("bazel build --help",Family::Build),("bazel test --help",Family::Build),("gradle --version",Family::Build),
    ("gradle tasks",Family::Build),("gradle dependencies",Family::Build),("gradle build",Family::Build),
    ("gradle test",Family::Build),("mvn --version",Family::Build),("mvn --help",Family::Build),
    ("mvn test",Family::Build),("mvn package",Family::Build),("java --version",Family::Build),
    ("javac --version",Family::Build),("go version",Family::Build),("go env",Family::Build),
    ("go help",Family::Build),("go build",Family::Build),("go test",Family::Build),
    ("go test ./...",Family::Build),("go test -v ./...",Family::Build),("go vet ./...",Family::Build),
    ("go list ./...",Family::Build),("go mod graph",Family::Build),("go mod verify",Family::Build),
    ("go mod tidy --help",Family::Build),("zig version",Family::Build),("zig env",Family::Build),
    ("zig build",Family::Build),("zig build --help",Family::Build),("zig fmt --check",Family::Build),
    ("gh --version",Family::Cloud),("gh --help",Family::Cloud),("gh auth status",Family::Cloud),
    ("gh repo view",Family::Cloud),("gh repo list",Family::Cloud),("gh repo clone",Family::Cloud),
    ("gh pr list",Family::Cloud),("gh pr view",Family::Cloud),("gh pr status",Family::Cloud),
    ("gh pr checks",Family::Cloud),("gh pr diff",Family::Cloud),("gh issue list",Family::Cloud),
    ("gh issue view",Family::Cloud),("gh issue status",Family::Cloud),("gh release list",Family::Cloud),
    ("gh release view",Family::Cloud),("gh run list",Family::Cloud),("gh run view",Family::Cloud),
    ("gh run watch",Family::Cloud),("gh workflow list",Family::Cloud),("gh workflow view",Family::Cloud),
    ("gh label list",Family::Cloud),("gh search repos",Family::Cloud),("gh search issues",Family::Cloud),
    ("gh search prs",Family::Cloud),("terraform version",Family::Cloud),("terraform -help",Family::Cloud),
    ("terraform fmt -check",Family::Cloud),("terraform validate",Family::Cloud),("terraform providers",Family::Cloud),
    ("terraform plan",Family::Cloud),("terraform show",Family::Cloud),("terraform output -help",Family::Cloud),
    ("terraform workspace list",Family::Cloud),("terraform state list",Family::Cloud),("az version",Family::Cloud),
    ("az --help",Family::Cloud),("az account show",Family::Cloud),("az account list",Family::Cloud),
    ("az group list",Family::Cloud),("az vm list",Family::Cloud),("aws --version",Family::Cloud),
    ("aws help",Family::Cloud),("aws sts get-caller-identity",Family::Cloud),("aws configure list",Family::Cloud),
    ("aws s3 ls",Family::Cloud),("gcloud --version",Family::Cloud),("gcloud info",Family::Cloud),
    ("gcloud projects list",Family::Cloud),("gcloud config list",Family::Cloud),
    ("sqlite3 --version",Family::Database),("sqlite3 --help",Family::Database),("psql --version",Family::Database),
    ("psql --help",Family::Database),("pg_isready --version",Family::Database),("pg_isready --help",Family::Database),
    ("pg_dump --version",Family::Database),("pg_dump --help",Family::Database),("mysql --version",Family::Database),
    ("mysql --help",Family::Database),("mysqldump --version",Family::Database),("mysqldump --help",Family::Database),
    ("sqlcmd -?",Family::Database),("mongosh --version",Family::Database),("mongosh --help",Family::Database),
    ("redis-cli --version",Family::Database),("redis-cli --help",Family::Database),
    ("curl.exe --version",Family::Network),("curl.exe --help",Family::Network),("ssh -V",Family::Network),
    ("ssh -Q cipher",Family::Network),("ssh -Q key",Family::Network),("ssh -Q kex",Family::Network),
    ("openssl version",Family::Network),("openssl version -a",Family::Network),("openssl list -commands",Family::Network),
    ("openssl list -digest-algorithms",Family::Network),
];

const MULTILINE: &[&str] = &[
    "git status `\n    --short `\n    --branch",
    "git log `\n    --oneline `\n    --max-count=10",
    "git diff `\n    --stat `\n    --no-ext-diff",
    "cargo tree `\n    --depth 1",
    "cargo test `\n    --no-fail-fast",
    "cargo test `\n    -- `\n    --nocapture",
    "cargo build `\n    --release `\n    --locked",
    "cargo check `\n    --all-targets `\n    --all-features",
    "dotnet build `\n    --configuration Release `\n    --no-restore",
    "dotnet test `\n    --configuration Release `\n    --no-build",
    "cmake --build . `\n    --config Release `\n    --parallel",
    "ctest `\n    --test-dir build `\n    --output-on-failure",
    "cargo run `\n    --release `\n    --locked",
    "cargo fmt `\n    --all `\n    --check",
    "cargo clippy `\n    --workspace `\n    --all-targets",
    "cargo doc `\n    --no-deps `\n    --workspace",
    "git show `\n    --stat `\n    --oneline",
    "git branch `\n    --all `\n    --verbose",
    "dotnet run `\n    --configuration Release `\n    --no-build",
    "dotnet restore `\n    --locked-mode",
    "dotnet pack `\n    --configuration Release `\n    --no-build",
    "cmake -S . -B build `\n    -G Ninja",
    "ctest --test-dir build `\n    --output-on-failure `\n    --verbose",
    "docker ps `\n    --all `\n    --no-trunc",
    "docker compose logs `\n    --tail 100",
    "kubectl get pods `\n    -A `\n    -o wide",
    "python -m pytest `\n    -v `\n    --collect-only",
    "npm audit `\n    --omit dev",
    "go test `\n    -v `\n    ./...",
    "gh pr list `\n    --limit 20",
    "winget list `\n    --source winget",
    "Get-ChildItem `\n    -File `\n    -Force",
    "Get-Help `\n    Get-ChildItem `\n    -Examples",
    "Get-Command `\n    -CommandType Application",
];
const REQUIRED: &[(&str,&str)] = &[
    ("dotnet build --configuration","DotNetConfigurationMissing"),
    ("dotnet test --configuration","DotNetConfigurationMissing"),
    ("dotnet build -c","DotNetConfigurationMissing"),
    ("dotnet test -c","DotNetConfigurationMissing"),
    ("dotnet test --filter","DotNetTestFilterMissing"),
    ("dotnet build --framework","DotNetFrameworkMissing"),
    ("cmake --build","CMakeBuildDirectoryMissing"),
    ("cmake --build . --config","CMakeConfigurationMissing"),
    ("cmake --preset","CMakePresetMissing"),
    ("cmake -S","CMakeSourceMissing"),
    ("cmake -S . -B","CMakeBuildDirectoryMissing"),
    ("ctest --test-dir","CTestDirectoryMissing"),
    ("rustc --explain","RustcDiagnosticCodeMissing"),
    ("cargo tree --depth","CargoDepthMissing"),
    ("git log --max-count","GitCountMissing"),
    ("Get-FileHash","FilePathMissing"),
];

fn valid(input:Input<'_>)->bool {
    input.session!=0 && input.prompt!=0 && input.revision!=0 && !input.selected && input.cursor==input.text.len()
        && (2..=MAX_INPUT_BYTES).contains(&input.text.len()) && input.text.is_ascii() && !input.text.starts_with(' ')
        && input.text.split('\n').count()<=3
        && input.text.bytes().all(|b|b.is_ascii_alphanumeric() || b" -_./?+`\n".contains(&b))
        && (!input.text.contains('`') || input.text.contains('\n')
            || MULTILINE.iter().any(|text|text.strip_prefix(input.text).is_some_and(|tail|tail.starts_with('\n'))))
}
fn weight(context:Context,family:Family)->u16 {
    match (context.project,family) {
        (Project::Rust|Project::RustGit,Family::Rust)|(Project::Git|Project::RustGit,Family::Git)
        |(Project::DotNet,Family::DotNet)|(Project::CMake|Project::NativeCpp,Family::CMake)
        |(Project::NativeCpp,Family::Native)|(Project::NodeJs|Project::Python,Family::Scripting)=>40,_=>0,
    }
}
fn push(list:&mut Vec<Offer>,offer:Offer) {
    if !list.iter().any(|old|old.kind==offer.kind && old.text==offer.text) { list.push(offer); }
}
fn one_edit(a:&str,b:&str)->bool {
    let a=a.as_bytes();let b=b.as_bytes();
    if a.len().abs_diff(b.len())>1 || a==b {return false;}
    if a.len()!=b.len() {
        let (short,long)=if a.len()<b.len(){(a,b)}else{(b,a)};
        let i=short.iter().zip(long).position(|(x,y)|x!=y).unwrap_or(short.len());
        return short[i..]==long[i+1..];
    }
    let diff:Vec<_>=a.iter().zip(b).enumerate().filter_map(|(i,(x,y))|(x!=y).then_some(i)).take(3).collect();
    diff.len()==1 || (diff.len()==2 && diff[1]==diff[0]+1 && a[diff[0]]==b[diff[1]] && a[diff[1]]==b[diff[0]])
}
fn unique_correction(text:&str)->Option<&'static str> {
    let tokens:Vec<_>=text.split(' ').collect();
    if tokens.len()!=2 || tokens.iter().any(|s|s.is_empty()) {return None;}
    let mut matches=CATALOG.iter().filter_map(|(target,_)|{
        let (a,b)=target.split_once(' ')?;
        if b.contains(' ') {return None;}
        let one=(tokens[0]==a && tokens[1].len()>=3 && tokens[1].bytes().all(|c|c.is_ascii_alphabetic()) && one_edit(tokens[1],b))
            || (tokens[1]==b && tokens[0].len()>=3 && tokens[0].bytes().all(|c|c.is_ascii_alphabetic()) && one_edit(tokens[0],a));
        one.then_some(*target)
    });
    let only=matches.next()?;
    matches.next().is_none().then_some(only)
}
fn nested_correction(text:&str)->Option<&'static str> {
    let tokens:Vec<_>=text.split(' ').collect();
    if !(3..=6).contains(&tokens.len()) || tokens.iter().any(|s|s.is_empty()) {return None;}
    fn word(s:&str)->bool {s.len()>=3 && s.bytes().all(|c|c.is_ascii_alphabetic())}
    fn flag(s:&str)->bool {s.strip_prefix("--").is_some_and(|s|s.len()>=3 && s.bytes().all(|c|c.is_ascii_alphabetic() || c==b'-'))}
    let mut matches=CATALOG.iter().filter_map(|(target,_)|{
        let other:Vec<_>=target.split(' ').collect();
        if other.len()!=tokens.len() {return None;}
        let mut diff=tokens.iter().zip(&other).enumerate().filter(|(_, (a,b))|a!=b);
        let (i,(&a,&b))=diff.next()?;
        if diff.next().is_some() || !one_edit(a,b) {return None;}
        let known_nested=i==2 && matches!((other[0],other[1]),
            ("docker","compose"|"image"|"container"|"volume"|"network"|"context"|"buildx"|"system")|
            ("kubectl","get"|"config"|"top"|"describe")|("git","stash"|"worktree"|"submodule")|
            ("dotnet","tool"|"workload"|"sln"|"ef"|"nuget")|("rustup","target"|"component"|"toolchain")|
            ("gh","pr"|"issue"|"repo"|"run"|"release"|"workflow")|("cargo","nextest"|"deny"));
        ((i<=1 || known_nested) && word(a) && word(b) || flag(a) && flag(b)).then_some(*target)
    });
    let only=matches.next()?;
    matches.next().is_none().then_some(only)
}
fn legacy_warning(kind:super::JenisEdgeIntelligence)->&'static str {
    use super::JenisEdgeIntelligence::*;
    match kind { DiLuarRepositoriGit=>"DiLuarRepositoriGit",ManifestCargoTidakAda=>"ManifestCargoTidakAda",
        PesanCommitBelumAda=>"PesanCommitBelumAda",NamaBranchBelumAda=>"NamaBranchBelumAda",
        NamaExampleBelumAda=>"NamaExampleBelumAda",NamaPaketBelumAda=>"NamaPaketBelumAda",TargetBelumAda=>"TargetBelumAda" }
}
pub fn rank(input:Input<'_>)->Vec<Offer> {
    if !valid(input) {return Vec::new();}
    let mut list=Vec::new();
    let snapshot=SnapshotIntelligence { sesi:input.session,revisi:input.revision,shell:ShellIntelligence::PowerShell,
        mode:ModeInputIntelligence::PromptLokalTerverifikasi,teks:input.text,kursor_byte:input.cursor };
    let engine=WaifujahatIntelligence::baru();
    if input.text.contains('\n') || input.text.ends_with('`') {
        if let Some(s)=engine.sarankan_multibaris(&snapshot) {push(&mut list,Offer {kind:Kind::Multiline,text:s.teks_lengkap(),reason:Reason::ContinuationTemplate,score:900});}
        for text in MULTILINE.iter().copied().filter(|s|s.len()>input.text.len() && s.starts_with(input.text)) {
            push(&mut list,Offer {kind:Kind::Multiline,text,reason:Reason::ContinuationTemplate,score:800});
        }
    } else {
        let edge=KonteksEdgeIntelligence {sesi:input.session,revisi:input.revision,shell:snapshot.shell,repositori_git:input.context.git,manifest_cargo:input.context.cargo};
        if let Some(w)=engine.sarankan_edge(&snapshot,&edge).and_then(|s|s.validasi(&snapshot,&edge)) {
            push(&mut list,Offer {kind:Kind::Warning,text:legacy_warning(w),reason:Reason::AdvisoryRule,score:1200});
        }
        let trimmed=input.text.trim_end_matches(' ');
        for (text,code) in REQUIRED.iter().copied().filter(|(s,_)|s.eq_ignore_ascii_case(trimmed)) {
            let _=text;
            push(&mut list,Offer {kind:Kind::Warning,text:code,reason:Reason::AdvisoryRule,score:1190});
        }
        let legacy_context=KonteksIntelligence {sesi:input.session,revisi:input.revision,shell:snapshot.shell,proyek:match input.context.project {
            Project::Rust=>KonteksProyekIntelligence::Rust,Project::Git=>KonteksProyekIntelligence::Git,
            Project::RustGit=>KonteksProyekIntelligence::RustGit,_=>KonteksProyekIntelligence::TidakTerverifikasi},riwayat:None};
        for (i,s) in engine.sarankan_kontekstual(&snapshot,&legacy_context).into_iter().enumerate() {
            if s.suntingan(&snapshot).is_some() {
                push(&mut list,Offer {kind:Kind::Prediction,text:s.teks_lengkap(),reason:Reason::CatalogPrefix,score:1000-i as u16});
            }
        }
        for &(text,family) in CATALOG {
            if text.len()<=input.text.len(){continue;}
            let exact=text.starts_with(input.text);
            let normalized=!exact && family==Family::PowerShell && text.get(..input.text.len()).is_some_and(|s|s.eq_ignore_ascii_case(input.text));
            if !exact && !normalized {continue;}
            let bonus=weight(input.context,family);
            let option=input.text.contains(" -") && text.contains(" -");
            let reason=if normalized{Reason::CaseNormalization}else if option{Reason::KnownOption}else if bonus>0{Reason::ContextMatch}else{Reason::CatalogPrefix};
            let kind=if normalized{Kind::Correction}else{Kind::Prediction};
            let score=800+bonus+(if option{25}else{0})-(text.len()-input.text.len()).min(100) as u16;
            push(&mut list,Offer {kind,text,reason,score});
        }
        if !list.iter().any(|o|o.replacement().is_some()) && !CATALOG.iter().any(|(s,f)|*s==input.text
            || (*f==Family::PowerShell && s.eq_ignore_ascii_case(input.text))) {
            let correction=engine.sarankan_koreksi(&snapshot).and_then(|s|s.validasi(&snapshot)).map(|s|s.teks_lengkap).or_else(||unique_correction(input.text)).or_else(||nested_correction(input.text));
            if let Some(text)=correction {push(&mut list,Offer {kind:Kind::Correction,text,reason:Reason::UniqueTokenEdit,score:700});}
        }
    }
    list.sort_by_key(|a|std::cmp::Reverse(a.score));
    list.truncate(MAX_SUGGESTIONS);
    list
}

fn rank_with_discovery(input:Input<'_>,discovery:u64)->Vec<Offer> {
    let mut list=rank(input);
    if !valid(input) || !input.text.bytes().all(|b|b.is_ascii_alphanumeric() || b==b'-') {return list;}
    for text in super::command_discovery::matching(discovery,input.text) {
        if list.len()>=MAX_SUGGESTIONS {break;}
        let kind=if text.starts_with(input.text){Kind::Prediction}else{Kind::Correction};
        push(&mut list,Offer {kind,text,reason:Reason::LocalExecutablePresence,score:600});
    }
    list
}

fn rank_with_cmdlets(input:Input<'_>,discovery:u64,cmdlets:u64)->Vec<Offer> {
    let mut list=rank_with_discovery(input,discovery);
    if !valid(input) || !input.text.bytes().all(|b|b.is_ascii_alphanumeric() || b==b'-') {return list;}
    for text in super::cmdlet_discovery::matching(cmdlets,input.text) {
        if list.len()>=MAX_SUGGESTIONS {break;}
        let kind=if text.starts_with(input.text){Kind::Prediction}else{Kind::Correction};
        push(&mut list,Offer {kind,text,reason:Reason::ImportedCmdletPresence,score:590});
    }
    list
}

struct Cached {
    prompt:u64,revision:u64,cursor:usize,text:String,context:Context,offers:Vec<Offer>,discovery:u64,cmdlet_generation:u64,
}
pub struct Session {
    session:u64,prompt:u64,revision:u64,cached:Option<Cached>,discovery:u64,cmdlet_prompt:u64,cmdlets:u64,
}
impl Session {
    pub fn new(session:u64)->Self {Self {session,prompt:0,revision:0,cached:None,discovery:0,cmdlet_prompt:0,cmdlets:0}}
    pub(super) fn set_discovery(&mut self,snapshot:u64){self.discovery=snapshot;}
    pub(super) fn set_cmdlets(&mut self,prompt:u64,mask:u64)->bool {
        if prompt==0 || prompt<=self.prompt || prompt<=self.cmdlet_prompt || !super::cmdlet_discovery::valid_mask(mask){return false;}
        self.cmdlet_prompt=prompt;self.cmdlets=mask;self.cached=None;true
    }
    fn cmdlets_for(&self,prompt:u64)->u64{if prompt==self.cmdlet_prompt{self.cmdlets}else{0}}
    pub(super) fn can_publish_project(&self,prompt:u64)->bool{prompt>self.prompt}
    pub fn update(&mut self,input:Input<'_>)->Vec<Offer>{self.update_checked(input).unwrap_or_default()}
    pub(super) fn update_checked(&mut self,input:Input<'_>)->Option<Vec<Offer>> {
        if input.session!=self.session {return None;}
        self.cached=None;
        if input.prompt==0 || input.revision==0 || input.prompt<self.prompt || (input.prompt==self.prompt && input.revision<=self.revision) {return None;}
        self.prompt=input.prompt;self.revision=input.revision;
        let offers=rank_with_cmdlets(input,self.discovery,self.cmdlets_for(input.prompt));
        if !offers.is_empty() {
            self.cached=Some(Cached {prompt:input.prompt,revision:input.revision,cursor:input.cursor,text:input.text.to_owned(),context:input.context,offers:offers.clone(),discovery:self.discovery,cmdlet_generation:self.cmdlet_prompt});
        }
        Some(offers)
    }
    pub fn accept(&mut self,input:Input<'_>,index:usize)->Option<&'static str> {
        if input.session!=self.session {return None;}
        let cached=self.cached.take()?;
        if !valid(input) || input.prompt!=cached.prompt || input.revision!=cached.revision || input.cursor!=cached.cursor
            || input.text!=cached.text || input.context!=cached.context || self.discovery!=cached.discovery
            || self.cmdlet_prompt!=cached.cmdlet_generation || rank_with_cmdlets(input,self.discovery,self.cmdlets_for(input.prompt))!=cached.offers {return None;}
        cached.offers.get(index).copied()?.replacement()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input(text:&str,revision:u64)->Input<'_> {Input {session:1,prompt:1,revision,cursor:text.len(),selected:false,text,context:Context::default()}}
    fn has(text:&str,kind:Kind,target:&str) {assert!(rank(input(text,1)).iter().any(|x|x.kind==kind && x.text==target));}
    fn top(text:&str,kind:Kind,target:&str) {let list=rank(input(text,1));assert_eq!((list[0].kind,list[0].text),(kind,target));}
    fn discovered(names:&[&str])->u64 {super::super::command_discovery::fixture(names)}
    fn imported(names:&[&str])->u64{super::super::cmdlet_discovery::fixture(names)}
    #[test] fn cmdlet_observed_root_only(){let i=input("Get-Jo",1);let offers=rank_with_cmdlets(i,0,imported(&["Get-Job"]));assert!(offers.iter().any(|o|o.text=="Get-Job" && o.reason==Reason::ImportedCmdletPresence));}
    #[test] fn cmdlet_excludes_args_exact_and_unknown(){for text in ["Get-Job","Get-Job ","Get-Job -","Get-Jo\n","./Get-Jo","Get-Wai"]{assert!(!rank_with_cmdlets(input(text,1),0,imported(&["Get-Job"])).iter().any(|o|o.reason==Reason::ImportedCmdletPresence));}}
    #[test] fn cmdlet_empty_preserves_static_and_executable(){for text in ["cargo-au","cargo b","get-ch","Get-Jo"]{let i=input(text,1);let d=discovered(&["cargo-audit"]);assert_eq!(rank_with_cmdlets(i,d,0),rank_with_discovery(i,d));}}
    #[test] fn cmdlet_session_accept_once(){let mut s=Session::new(1);assert!(s.set_cmdlets(1,imported(&["Get-Job"])));let i=input("Get-Jo",1);let offers=s.update(i);let index=offers.iter().position(|o|o.reason==Reason::ImportedCmdletPresence).unwrap();assert_eq!(s.accept(i,index),Some("Get-Job"));assert_eq!(s.accept(i,index),None);}
    #[test] fn cmdlet_snapshot_new_prompt_and_stale_accept(){let mut s=Session::new(1);assert!(s.set_cmdlets(1,imported(&["Get-Job"])));let i=input("Get-Jo",1);assert!(s.update(i).iter().any(|o|o.reason==Reason::ImportedCmdletPresence));assert!(s.set_cmdlets(2,0));assert_eq!(s.accept(i,0),None);assert!(!s.update(Input{prompt:2,revision:2,..i}).iter().any(|o|o.reason==Reason::ImportedCmdletPresence));}
    #[test] fn cmdlet_snapshot_rejects_old_repeat_invalid_and_late(){let mut s=Session::new(1);assert!(!s.set_cmdlets(0,1));assert!(!s.set_cmdlets(1,1<<63));assert!(s.set_cmdlets(1,0));assert!(!s.set_cmdlets(1,1));s.update(Input{prompt:2,..input("Get-Jo",1)});assert!(!s.set_cmdlets(2,1));assert!(!s.set_cmdlets(1,1));assert!(s.set_cmdlets(3,1));}
    #[test] fn cmdlet_missing_prompt_snapshot_and_session_isolation(){let mut a=Session::new(1);let mut b=Session::new(2);assert!(a.set_cmdlets(1,imported(&["Get-Job"])));let i=input("Get-Jo",1);assert!(a.update(i).iter().any(|o|o.reason==Reason::ImportedCmdletPresence));assert_eq!(b.update(Input{session:2,..i}),rank(i));assert!(!a.update(Input{prompt:2,revision:2,..i}).iter().any(|o|o.reason==Reason::ImportedCmdletPresence));}
    #[test] fn discovery_observed_root_only(){let i=input("cargo-au",1);let offers=rank_with_discovery(i,discovered(&["cargo-audit"]));assert_eq!(offers.last().unwrap().text,"cargo-audit");assert_eq!(offers.last().unwrap().reason,Reason::LocalExecutablePresence);}
    #[test] fn discovery_unobserved_static_unchanged(){for text in ["cargo-au","cargo b","git stat","get-ch","cargo-audit --","hyperfine","hy"]{let i=input(text,1);assert_eq!(rank_with_discovery(i,discovered(&[])),rank(i));}}
    #[test] fn discovery_excludes_arguments_and_exact_root(){for text in ["cargo-audit","cargo-audit ","cargo-audit --","cargo-audit /?","cargo-au\n","./cargo-au","cargo-au+","cargo-au."]{assert!(!rank_with_discovery(input(text,1),discovered(&["cargo-audit"])).iter().any(|o|o.reason==Reason::LocalExecutablePresence));}}
    #[test] fn discovery_bounded_static_priority(){let i=input("ca",1);let old=rank(i);let now=rank_with_discovery(i,discovered(&["cargo-audit","cargo-watch","cargo-expand"]));assert!(now.starts_with(&old) && now.len()<=8);}
    #[test] fn discovery_session_accept_once(){let mut s=Session::new(1);s.set_discovery(discovered(&["cargo-audit"]));let i=input("cargo-au",1);let offers=s.update(i);let n=offers.iter().position(|o|o.reason==Reason::LocalExecutablePresence).unwrap();assert_eq!(s.accept(i,n),Some("cargo-audit"));assert_eq!(s.accept(i,n),None);}
    #[test] fn discovery_stale_generation_rejected(){let mut s=Session::new(1);let i=input("cargo b",1);assert!(!s.update(i).is_empty());s.set_discovery(discovered(&["cargo-audit"]));assert_eq!(s.accept(i,0),None);}
    #[test] fn discovery_session_isolation(){let mut a=Session::new(1);let mut b=Session::new(2);a.set_discovery(discovered(&["cargo-audit"]));let i=input("cargo-au",1);assert!(a.update(i).iter().any(|o|o.reason==Reason::LocalExecutablePresence));assert_eq!(b.update(Input{session:2,..i}),rank(Input{session:2,..i}));}
    #[test] fn legacy_rust_prediction(){top("cargo b",Kind::Prediction,"cargo build");}
    #[test] fn legacy_git_prediction(){top("git stat",Kind::Prediction,"git status");}
    #[test] fn legacy_correction(){top("cargo tset",Kind::Correction,"cargo test");}
    #[test] fn dotnet_prediction(){top("dotnet bu",Kind::Prediction,"dotnet build");}
    #[test] fn dotnet_correction(){top("dotnet bulid",Kind::Correction,"dotnet build");}
    #[test] fn root_correction(){top("cmaek --version",Kind::Correction,"cmake --version");}
    #[test] fn cmake_prediction(){has("cmake --b",Kind::Prediction,"cmake --build .");}
    #[test] fn ctest_options(){has("ctest --out",Kind::Prediction,"ctest --output-on-failure");}
    #[test] fn rustup_options(){has("rustup tool",Kind::Prediction,"rustup toolchain list");}
    #[test] fn rustc_options(){has("rustc --print t",Kind::Prediction,"rustc --print target-list");}
    #[test] fn cargo_options(){has("cargo test --no",Kind::Prediction,"cargo test --no-run");has("cargo test --no",Kind::Prediction,"cargo test --no-fail-fast");}
    #[test] fn dotnet_options(){has("dotnet build --configuration R",Kind::Prediction,"dotnet build --configuration Release");}
    #[test] fn native_help(){has("cl /",Kind::Prediction,"cl /?");}
    #[test] fn powershell_normalization(){has("get-ch",Kind::Correction,"Get-ChildItem");}
    #[test] fn git_warning(){top("git commit -m",Kind::Warning,"PesanCommitBelumAda");}
    #[test] fn dotnet_warning(){top("dotnet build --configuration",Kind::Warning,"DotNetConfigurationMissing");}
    #[test] fn cmake_warning(){top("cmake --build",Kind::Warning,"CMakeBuildDirectoryMissing");}
    #[test] fn unknown_context_no_false_warning(){assert!(!rank(input("cargo test",1)).iter().any(|o|o.kind==Kind::Warning));}
    #[test] fn verified_context_warning(){let mut i=input("cargo test",1);i.context.cargo=FaktaLingkunganIntelligence::TidakAdaTerverifikasi;assert_eq!(rank(i)[0].text,"ManifestCargoTidakAda");}
    #[test] fn legacy_multiline(){top("git log `\n",Kind::Multiline,"git log `\n    --oneline `\n    --max-count=10");}
    #[test] fn extended_multiline(){has("dotnet build `\n",Kind::Multiline,"dotnet build `\n    --configuration Release `\n    --no-restore");}
    #[test] fn continuation_marker_predicts_before_enter(){top("cargo test `",Kind::Multiline,"cargo test `\n    --no-fail-fast");}
    #[test] fn continuation_marker_ranked_choices(){let list=rank(input("cargo test `",1));assert_eq!(list.len(),2);assert!(list.iter().all(|o|o.kind==Kind::Multiline));assert_eq!(list[1].text,"cargo test `\n    -- `\n    --nocapture");}
    #[test] fn continuation_marker_only_allowlisted(){for text in ["cargo test`","cargo test private `","cargo test ``","git push `","cargo test ` "]{assert!(rank(input(text,1)).is_empty());}}
    #[test] fn continuation_marker_accepts_exact_multiline_once(){let mut s=Session::new(1);let i=input("cargo test `",1);s.update(i);assert_eq!(s.accept(i,0),Some("cargo test `\n    --no-fail-fast"));assert_eq!(s.accept(i,0),None);}
    #[test] fn continuation_marker_rejects_stale_and_foreign(){let mut s=Session::new(1);let i=input("cargo test `",1);s.update(i);assert_eq!(s.accept(Input{session:2,..i},0),None);assert_eq!(s.accept(Input{revision:2,..i},0),None);assert_eq!(s.accept(i,0),None);}
    #[test] fn multiple_multiline_choices(){assert_eq!(rank(input("cargo test `\n",1)).len(),2);}
    #[test] fn bounded_distinct_choices(){let o=rank(input("cargo",1));assert_eq!(o.len(),8);for (i,a) in o.iter().enumerate(){assert!(!o[..i].iter().any(|b|b.text==a.text && b.kind==a.kind));}}
    #[test] fn quote_operator_secret_rejected(){for s in ["cargo test;","git status |","cargo test \"secret","cargo test $TOKEN","cargo test &&","git status &","cargo test\t"]{assert!(rank(input(s,1)).is_empty());}}
    #[test] fn arbitrary_argument_no_guess(){for s in ["cargo test my_secret","git push origin","dotnet build C:/secret","curl token123","Remove-Item -Recurse"]{assert!(rank(input(s,1)).is_empty());}}
    #[test] fn unsupported_unicode_and_midcursor(){assert!(rank(input("cargo tést",1)).is_empty());assert!(rank(Input{cursor:1,..input("cargo tset",1)}).is_empty());}
    #[test] fn selection_no_offer(){assert!(rank(Input{selected:true,..input("cargo b",1)}).is_empty());}
    #[test] fn oversized_no_offer(){assert!(rank(input(&"x".repeat(257),1)).is_empty());}
    #[test] fn exact_complete_no_correction(){assert!(!rank(input("cargo test",1)).iter().any(|o|o.kind==Kind::Correction));}
    #[test] fn selected_index_applies_exact_choice(){let mut s=Session::new(1);let i=input("cargo test --no",1);let list=s.update(i);assert!(list.len()>=2);assert_eq!(s.accept(i,1),list[1].replacement());assert_eq!(s.accept(i,0),None);}
    #[test] fn invalid_index_consumes(){let mut s=Session::new(1);let i=input("cargo b",1);s.update(i);assert_eq!(s.accept(i,99),None);assert_eq!(s.accept(i,0),None);}
    #[test] fn stale_revision_rejected(){let mut s=Session::new(1);let i=input("cargo tset",1);s.update(i);assert_eq!(s.accept(input("cargo tset",2),0),None);}
    #[test] fn stale_cursor_text_and_context_rejected(){for other in [Input{cursor:9,..input("cargo tset",1)},input("cargo tste",1),Input{context:Context{project:Project::Rust,..Context::default()},..input("cargo tset",1)}]{let mut s=Session::new(1);s.update(input("cargo tset",1));assert_eq!(s.accept(other,0),None);}}
    #[test] fn warning_not_replacement(){let mut s=Session::new(1);let i=input("git commit -m",1);s.update(i);assert_eq!(s.accept(i,0),None);}
    #[test] fn unrelated_session_no_consumption(){let mut s=Session::new(1);let i=input("cargo tset",1);s.update(i);assert_eq!(s.accept(Input{session:2,..i},0),None);assert_eq!(s.accept(i,0),Some("cargo test"));}
    #[test] fn new_prompt_invalidates(){let mut s=Session::new(1);let i=input("cargo tset",1);s.update(i);s.update(Input{prompt:2,..input("zz",1)});assert_eq!(s.accept(i,0),None);}
    #[test] fn repeated_revision_invalidates(){let mut s=Session::new(1);let i=input("cargo tset",1);s.update(i);assert!(s.update(i).is_empty());assert_eq!(s.accept(i,0),None);}
    #[test] fn context_ranking_known_project(){let i=Input{context:Context{project:Project::DotNet,..Context::default()},..input("dotnet --",1)};assert!(rank(i).iter().all(|x|x.reason==Reason::ContextMatch || x.reason==Reason::KnownOption));}
    #[test] fn expanded_catalog_shape(){assert_eq!(CATALOG.len(),1041);let mut seen=std::collections::BTreeSet::new();
        for &(text,_) in CATALOG {assert!(valid(input(text,1)),"invalid catalog: {text}");assert!(seen.insert(text.to_ascii_lowercase()),"duplicate: {text}");}}
    #[test] fn expanded_catalog_prefixes(){for &(text,family) in CATALOG {
            if text.len()<=2 {continue;} let p=&text[..text.len()-1];let result=rank(input(p,1));
            assert!(result.iter().any(|o|o.replacement().is_some()),"unreachable: {text} ({family:?})");
            assert!(result.len()<=MAX_SUGGESTIONS);
        }}
    #[test] fn expanded_bridge_root_parity(){let bridge=include_str!("sesi/inline_powershell.ps1");
        let line=bridge.lines().find(|s|s.starts_with("$global:WInlineRoots=@(")).unwrap();
        let configured:std::collections::BTreeSet<_>=line.trim_start_matches("$global:WInlineRoots=@(").trim_end_matches(')').split(',').map(|s|s.trim_matches('\'').to_owned()).collect();
        let expected:std::collections::BTreeSet<_>=CATALOG.iter().map(|(s,_)|s.split(' ').next().unwrap().to_ascii_lowercase()).collect();
        assert_eq!(configured,expected);}
    #[test] fn expanded_family_prediction(){for (prefix,expected) in [("cargo ru","cargo run"),("git ad","git add"),("dotnet ru","dotnet run"),("cmake --help-command-lis","cmake --help-command-list"),("clang-format --versio","clang-format --version"),("docker p","docker ps"),("kubectl get po","kubectl get pods"),("python --versio","python --version"),("npm --versio","npm --version"),("gh pr lis","gh pr list"),("winget lis","winget list"),("code --versio","code --version"),("go versio","go version"),("sqlite3 --versio","sqlite3 --version"),("curl.exe --versio","curl.exe --version"),("Get-NetIPConfiguratio","Get-NetIPConfiguration")] {top(prefix,Kind::Prediction,expected);}}
    #[test] fn expanded_unique_correction(){for (prefix,expected) in [("npm isntall","npm install"),("docker pss","docker ps"),("doker ps","docker ps"),("pyhton --version","python --version")] {top(prefix,Kind::Correction,expected);}}
    #[test] fn expanded_nested_correction(){for (prefix,expected) in [("cargo tset --no-run","cargo test --no-run"),("docker copmose ps","docker compose ps"),("kubectl get pdos","kubectl get pods"),("gh pr lits","gh pr list"),("git log --onelnie","git log --oneline")] {top(prefix,Kind::Correction,expected);}
        for text in ["docker logs priate_container","dotnet build --configuration Debgu","git show HAED","npm run not_a_script"] {assert!(rank(input(text,1)).is_empty(),"guessed a positional value: {text}");}}
    #[test] fn expanded_exact_never_rewritten(){for &(text,_) in CATALOG {assert!(!rank(input(text,1)).iter().any(|o|o.kind==Kind::Correction && o.reason==Reason::UniqueTokenEdit),"rewrote exact command: {text}");}}
    #[test] fn expanded_multiline_catalog(){assert_eq!(MULTILINE.len(),34);for &text in MULTILINE {let (prefix,_)=text.split_once('\n').unwrap();
            has(prefix,Kind::Multiline,text);assert!(text.lines().count()<=3);
        }}
    #[test] fn expanded_multiline_new_acceptance(){let mut session=Session::new(1);let i=input("docker ps `",1);session.update(i);
        assert_eq!(session.accept(i,0),Some("docker ps `\n    --all `\n    --no-trunc"));assert_eq!(session.accept(i,0),None);}
    #[test] fn expanded_privacy_and_safety(){for text in ["docker rm -f","kubectl delete","git push origin","git reset --hard","npm token","gh auth token","aws configure set","Remove-Item -Recurse","curl.exe -H private","python -c secret","docker logs private_container","docker ps |","kubectl get pods;","npm install $TOKEN","git add &","python --version C:/secret"] {assert!(rank(input(text,1)).is_empty(),"unexpected: {text}");}}
    #[test] fn expanded_root_boundaries(){for root in ["docker","kubectl","python","npm","gh","winget","code","go","sqlite3","curl.exe","get-net"] {let offers=rank(input(root,1));assert!(!offers.is_empty(),"missing root: {root}");assert!(offers.len()<=MAX_SUGGESTIONS);}}
}
