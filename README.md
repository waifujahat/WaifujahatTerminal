# Waifujahat Terminal

A native Windows desktop terminal written in Rust (edition 2024), with a GPUI interface and a native ConPTY backend.

## Architecture

- **WaifujahatVT**: terminal parsing and screen-state engine.
- **WaifujahatPTY**: native Windows pseudoconsole, process lifecycle and I/O integration.
- **Waifujahat Adaptive Runtime**: scheduling, notification and shell-monitor integration.
- **Interface**: GPUI-based user interface, session management, split panes and persistent scrollback.

See [ARCHITECTURE.md](ARCHITECTURE.md) and [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md).

## Build from source

Windows x64 (MSVC). Install Rust with rustup, Visual Studio C++ Build Tools and a Windows SDK. Use an x64 developer shell:

```powershell
rustup toolchain install 1.99.1-x86_64-pc-windows-msvc --profile minimal --component rustfmt --component clippy
cargo +1.99.1-x86_64-pc-windows-msvc build --locked --target x86_64-pc-windows-msvc
```

The repository contains production source. The original private regression suite and development tooling are not distributed. Community tests are welcome. No prebuilt executable is distributed at this stage.

## Contributing

Fork the repository and submit pull requests. See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md).

## License

Project-owned source and project-owned bundled assets are licensed under [Apache License 2.0](LICENSE). Third-party material retains its own terms; see [NOTICE](NOTICE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The license does not grant trademark rights except as stated in Section 6.
