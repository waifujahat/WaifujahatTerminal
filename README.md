<a name="readme-top"></a>
<div align="center">
  <img src="./assets/readme-animated/welcome-left.gif" width="45" alt=""> <img src="./assets/readme-animated/welcome.gif" alt="Welcome"> <img src="./assets/readme-animated/animebop.gif" width="45" alt="">
  <p>𝓦𝓮𝓵𝓬𝓸𝓶𝓮 ^_^</p>
  <h1>Waifujahat Terminal</h1>
  <p><strong>A native Windows terminal, built in Rust.</strong></p>
  <p>WaifujahatVT · WaifujahatPTY · Native ConPTY · GPUI</p>
  <p>
    <a href="https://github.com/waifujahat/WaifujahatTerminal/actions/workflows/ci.yml"><img src="https://github.com/waifujahat/WaifujahatTerminal/actions/workflows/ci.yml/badge.svg?branch=main" alt="Windows CI"></a>
    <img src="https://img.shields.io/badge/Platform-Windows%20x64-2563EB?style=flat-square" alt="Windows x64">
    <img src="https://img.shields.io/badge/Rust-2024%20edition-DEA584?style=flat-square" alt="Rust 2024 edition">
    <img src="https://img.shields.io/badge/UI-GPUI-BC9AFF?style=flat-square" alt="GPUI">
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache%202.0-72D4AB?style=flat-square" alt="Apache License 2.0"></a>
  </p>
  <p>
    <a href="#demo">Demo</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#features">Features</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#architecture">Architecture</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#quick-start">Quick Start</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#configuration">Configuration</a>
  </p>
  <p>
    <a href="#important-considerations">Important Considerations</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#documentation">Documentation</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#development-status">Status &amp; Contributing</a> <img src="./assets/readme-animated/cool-colours.gif" width="18" alt="">
    <a href="#support">Support</a>
  </p>
</div>

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

Waifujahat Terminal is a Windows desktop terminal for developers who want to use local shells, manage multiple terminal sessions, search their output and preserve work across application restarts. It combines a project-developed terminal emulation core with the native Windows API and an interface built with GPUI.

<p align="center"><img src="./assets/readme-animated/blue-butterfly-holo.gif" width="45" alt=""> <a href="#features"><b>Explore Waifujahat Terminal</b></a> <img src="./assets/readme-animated/colorful-heart.gif" width="45" alt=""></p>

> [!NOTE]
> The repository currently distributes source code only. No prebuilt executable or installer is provided. This is an actively developed project, not a claim of a production-ready or independently audited binary release.

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="demo"></a>

## [Demo](#demo) <img src="./assets/readme-animated/blue-butterfly-holo.gif" width="44" alt="">

A recorded development preview of Waifujahat Terminal. The current source may differ from the recording.

https://github.com/user-attachments/assets/cfd43168-e3cf-4cc6-862f-51681e4c013a

[View the original demo on GitHub](https://github.com/waifujahat/WaifujahatTerminal/issues/1)

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="features"></a>

## [Features](#features) <img src="./assets/readme-animated/animebop.gif" width="44" alt="">

### Terminal engine & session workflow

| Capability | Description |
| --- | --- |
| **Native terminal emulation** | WaifujahatVT handles terminal control sequences, screen state, cursor behavior and scrollback. |
| **Native Windows pseudoconsole** | WaifujahatPTY connects terminal sessions to Windows ConPTY and handles process lifecycle and I/O. |
| **Multiple sessions** | Manage terminal tabs, rename them and arrange sessions in split panes. |
| **Local shell profiles** | Windows PowerShell, PowerShell 7, Command Prompt and Git Bash when installed. |
| **SSH connections** | Saved SSH connection profiles through the OpenSSH client when available. |
| **Terminal search** | Search the visible screen, history, or both, with case-sensitive, whole-word and regular expression options. |
| **Persistent scrollback** | Opt in to storing terminal history on disk and searching archived output. |
| **Workspace recovery** | Opt in to saving and restoring terminal workspace state. |
| **Configurable appearance** | Set font family, font size, window dimensions, opacity and wallpaper using TOML. |
| **Shell integration** | Command confirmation and execution status for supported PowerShell profiles. |
| **CLI settings management** | Initialize, inspect and validate application settings through built-in command-line options. |

### Personalization & localization

> [!NOTE]
> Settings and application localization are included in the updated source. Implementation, graphical validation and native-language quality are evaluated separately.

| Capability | Description |
| --- | --- |
| **Graphical settings** | Manage application preferences through a dedicated settings interface. |
| **Custom theme colors** | Personalize application colors using hexadecimal color values and restore the default appearance. |
| **Wallpaper customization** | Import custom wallpapers and restore the default background. |
| **Multilingual localization** | English, Bahasa Indonesia, 日本語, 简体中文 and Español. |
| **Localized application feedback** | Localized notifications, dialogs, status messages and application-generated diagnostics. |

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="architecture"></a>

## [Architecture](#architecture) <img src="./assets/readme-animated/diamond1.gif" width="44" alt="">

The project separates terminal emulation, native process integration, scheduling and presentation.

```mermaid
flowchart LR
    Shell["Shell or SSH process"] <-->|Input and output| PTY["WaifujahatPTY"]
    PTY <-->|Events and input| Runtime["Adaptive Runtime"]
    Runtime -->|Terminal output| VT["WaifujahatVT"]
    VT -->|Screen state| UI["GPUI interface"]
    UI -->|User input| Runtime
    classDef core fill:#302345,stroke:#BC9AFF,color:#F3E9FF;
    classDef edge fill:#162B38,stroke:#72D4AB,color:#E6FFF4;
    class PTY,Runtime,VT core;
    class Shell,UI edge;
```

| Component | Responsibility |
| --- | --- |
| **WaifujahatVT** | VT parsing, terminal state and screen representation. |
| **WaifujahatPTY** | Native ConPTY sessions, process control and I/O events. |
| **Waifujahat Adaptive Runtime** | Scheduling, notifications and shell monitoring. |
| **GPUI interface** | Window rendering, tabs, panes, session controls and search. |

Alacritty Terminal, VTE and portable-pty are no longer active terminal-engine dependencies. The project still relies on GPUI, Windows APIs, Rust and supporting third-party crates.

See the [architecture guide](ARCHITECTURE.md) for implementation boundaries and [source provenance](SOURCE_PROVENANCE.md) for distribution and attribution details.

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="quick-start"></a>

## [Quick Start](#quick-start) <img src="./assets/readme-animated/9935-catkeyboard.gif" width="44" alt="">

### Prerequisites

- Windows x64 with the MSVC toolchain
- Rust installed through rustup
- Visual Studio C++ Build Tools and a compatible Windows SDK
- An x64 developer shell

### Build from source

```powershell
git clone https://github.com/waifujahat/WaifujahatTerminal.git
Set-Location WaifujahatTerminal

rustup toolchain install 1.99.1-x86_64-pc-windows-msvc --profile minimal --component rustfmt --component clippy

cargo +1.99.1-x86_64-pc-windows-msvc build --locked --target x86_64-pc-windows-msvc
```

Launch the built application:

```powershell
.\target\x86_64-pc-windows-msvc\debug\waifujahat-terminal.exe
```

> [!TIP]
> The pinned toolchain and target above match the repository's documented Windows build setup. Running the build locally also lets you inspect and validate the source before using the terminal.

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="configuration"></a>

## [Configuration](#configuration) <img src="./assets/readme-animated/colorful-heart.gif" width="44" alt="">

Waifujahat Terminal stores its settings in:

```text
%APPDATA%\Waifujahat Terminal\settings.toml
```

Use the executable's built-in commands to manage configuration:

```powershell
$terminal = ".\target\x86_64-pc-windows-msvc\debug\waifujahat-terminal.exe"

& $terminal --help
& $terminal --settings-path
& $terminal --init-settings
& $terminal --show-settings
& $terminal --validate-settings
& $terminal --list-shells
```

| Command | Purpose |
| --- | --- |
| `--help` or `-h` | Show the available CLI options. |
| `--settings-path` | Print the settings file location. |
| `--init-settings` | Create default settings if the file does not already exist. |
| `--show-settings` | Display the loaded configuration. |
| `--validate-settings` | Validate the configuration. |
| `--list-shells` | List detected shell profiles and WSL distributions. |

### Example settings

The values below are an example configuration, not the application's exact default settings.

```toml
default_shell = "auto"
font_family = "Consolas"
font_size = 19.0
window_width = 1400
window_height = 800
confirmation = true
restore_workspace = true
persistent_scrollback = true
```

After editing, run `--validate-settings` before starting a new terminal instance.

<details>
<summary><b>Personalize your terminal</b> <img src="./assets/readme-animated/colorful-heart.gif" width="22" alt=""></summary>

Use the settings interface to personalize the application:

| Preference | How to customize |
| --- | --- |
| Language | Select a language under Settings, before Appearance. |
| Theme color | Enter a six-digit hexadecimal color such as `#BC9AFF`. |
| Wallpaper | Import a background image from a local file. |
| Default appearance | Restore the default wallpaper and theme color together. |

These appearance changes do not require altering unrelated settings. See the [configuration guide](CONFIGURATION.md) for the full list of settings and locale codes.

</details>

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="important-considerations"></a>

## [Important Considerations](#important-considerations) <img src="./assets/readme-animated/hand-love-gesture.gif" width="44" alt="">

- **Local data:** Workspace restoration and persistent scrollback are optional. Terminal output may contain private commands, paths, connection details or credentials. Review what you allow to be stored before enabling persistent history.
- **Language boundaries:** Application-owned menus, notifications, dialogs and diagnostics can be localized. Shell commands, external program output and some system or technical messages retain their original language.
- **Compatibility:** Terminal applications vary in their use of control sequences, keyboard protocols and Unicode glyphs. Application compatibility, font layout and language quality require separate validation.

> [!TIP]
> For a useful bug report, include the Windows version, shell, application behavior, and a minimal reproduction. Redact sensitive information from screenshots and terminal output.

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="documentation"></a>

## [Documentation](#documentation) <img src="./assets/readme-animated/foxtailwag.gif" width="44" alt="">

| Guide | What you will find |
| --- | --- |
| [Architecture](ARCHITECTURE.md) | Terminal engines, runtime boundaries and application structure. |
| [Source provenance](SOURCE_PROVENANCE.md) | Ownership, dependency boundaries, attribution and what is distributed. |
| [Contributing](CONTRIBUTING.md) | Development setup, scoped changes and contribution checks. |
| [Security](SECURITY.md) | How to report a suspected vulnerability safely. |
| [Third-party notices](THIRD_PARTY_NOTICES.md) | Licensing terms for bundled third-party components. |

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="development-status"></a>

## [Development Status and Contributing](#development-status) <img src="./assets/readme-animated/blue-butterfly-holo.gif" width="44" alt="">

The repository contains the source for the documented functionality, including the settings interface and five-language application localization. Source availability does not imply complete terminal compatibility, independent security certification or a production-ready binary distribution.

The private regression suite and development tooling are not distributed. Community contributions are welcome, especially improvements in terminal compatibility, Windows behavior, maintainability, documentation and public regression coverage.

Start with [CONTRIBUTING.md](CONTRIBUTING.md). For suspected security vulnerabilities, follow [SECURITY.md](SECURITY.md) instead of posting sensitive details in public issues.

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="support"></a>

## [Support](#support) <img src="./assets/readme-animated/colorful-heart.gif" width="44" alt="">

<div align="center">

  <p><img src="./assets/readme-animated/colorful-heart.gif" width="36" alt=""> <strong>Thank you for supporting Waifujahat Terminal!</strong> <img src="./assets/readme-animated/blue-butterfly-holo.gif" width="36" alt=""></p>
  <p>
    <a href="https://github.com/waifujahat/WaifujahatTerminal"><img src="https://img.shields.io/github/stars/waifujahat/WaifujahatTerminal?style=for-the-badge&amp;label=Star%20on%20GitHub&amp;color=BC9AFF" alt="Star Waifujahat Terminal on GitHub"></a>
  </p>
  <p>
    <a href="https://github.com/waifujahat/WaifujahatTerminal/issues">Share feedback</a> ·
    <a href="CONTRIBUTING.md">Contribute</a>
  </p>
</div>

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<a name="license"></a>

## [License](#license) <img src="./assets/readme-animated/stellawave.gif" width="44" alt="">

Project-owned source and project-owned bundled assets are licensed under the [Apache License 2.0](LICENSE).

Third-party material retains its own terms. See [NOTICE](NOTICE), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and asset-specific licenses. The project license does not grant trademark rights except as stated in Section 6.

<p align="center"><img src="./assets/readme-animated/1pxRainbowLine.gif" width="100%" alt=""></p>

<div align="center">
  <a href="https://github.com/waifujahat/WaifujahatTerminal/issues">Issues</a> ·
  <a href="https://github.com/waifujahat/WaifujahatTerminal/actions">Build validation</a>
</div>
