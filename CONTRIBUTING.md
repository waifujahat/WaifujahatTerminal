# Contributing to Waifujahat Terminal

Thank you for helping improve Waifujahat Terminal. Contributions from developers, testers, translators and documentation contributors are welcome. We value focused changes that can be understood, reproduced and reviewed independently.

## Contribution scope

Contributions are welcome in terminal compatibility, native Windows behavior, regression coverage, accessibility, localization, documentation, performance and maintainability. Discuss architectural changes, new dependencies, platform expansion or breaking changes in an issue before implementing them.

Do not send credentials, local configuration, private terminal output, personal data, proprietary third-party work, generated binaries or the maintainer's private development and regression infrastructure.

## Development environment

Use Windows x64, the MSVC C++ Build Tools, a compatible Windows SDK, Git and Rust via rustup. The repository uses Rust edition 2024 and the pinned Windows x64 MSVC toolchain documented in [README.md](README.md).

```powershell
git clone https://github.com/YOUR-USERNAME/WaifujahatTerminal.git
Set-Location WaifujahatTerminal
rustup toolchain install 1.99.1-x86_64-pc-windows-msvc --profile minimal --component rustfmt --component clippy
rustup override set 1.99.1-x86_64-pc-windows-msvc
git switch -c your-focused-branch
```

Fork the upstream repository first. Replace YOUR-USERNAME with your GitHub username. Run the commands in the fork's checkout; the rustup override is local to that directory.

## Engineering standards

- Follow the existing Compact Source Style: grouped imports, consistent indentation, concise readable expressions, minimal unnecessary whitespace and no mass reformatting.
- Preserve existing source file headers and the module's conventions. Avoid adding inline comments merely to restate code.
- Understand the implementation boundaries in [ARCHITECTURE.md](ARCHITECTURE.md). Keep VT parsing, native ConPTY, runtime scheduling and GPUI presentation responsibilities distinct.
- Respect native Windows API safety invariants. Explain any new unsafe code, dependency or platform assumption in the pull request.
- Keep changes small and logically separated. Do not rename modules, expose private tooling or rewrite unrelated code without an agreed reason.
- Prefer testable fixes and evidence over speculative refactoring.

## Validation before submission

Run the checks used by the public Windows CI:

```powershell
cargo check --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --locked
cargo fmt --all -- --check
```

Formatting is advisory because the project uses Compact Source Style, including grouped imports; review the report and avoid unrelated reformatting. Compilation and Clippy must pass without new warnings. If a change adds public tests, run the relevant tests and report the actual command and result. Public tests authored by contributors are welcome; the maintainer's private suite is not included and must not be represented as publicly reproducible.

For a runtime, terminal behavior or GUI change, include a minimal reproduction and summarize the Windows version, shell and observed behavior. For performance claims, provide the method, baseline and measured result.

## Localization and settings

Keep locale keys and formatting placeholders consistent across all supported catalogs. Review wording for natural usage in the intended locale rather than literal translation; preserve command names, CLI switches, identifiers and external program output. Test the language selector, settings persistence, notifications, dialogs, Unicode glyphs and long labels. Verify that appearance changes and the Default action do not reset unrelated preferences.

## Documentation and visual assets

Use repository-relative media paths, preserve asset attribution and verify Markdown links and GIF playback in the GitHub preview. Include only artwork you have permission to distribute. Follow [SOURCE_PROVENANCE.md](SOURCE_PROVENANCE.md) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Commit and pull request process

1. Create a focused branch in your fork and keep it up to date with upstream main.
2. Use clear commit subjects and separate unrelated changes. Signed commits are encouraged; follow the active repository rules when they are enforced.
3. Open a pull request against upstream main. Describe the problem, intended behavior, implementation, validation and any known limitations. Link related issues when applicable.
4. Review the diff and respond to reviewer feedback. Allow maintainer edits where appropriate for your fork.
5. The maintainer reviews scope, correctness, maintainability, compatibility, security and evidence. A passing build does not guarantee acceptance.

Report suspected security vulnerabilities privately using [SECURITY.md](SECURITY.md), not a public issue or pull request. Follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## License

By intentionally submitting a contribution, you agree to its licensing under [Apache License 2.0](LICENSE) as described in Section 5, unless explicitly agreed otherwise. Submit only material you have the right to contribute.
