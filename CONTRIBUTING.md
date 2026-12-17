# Contributing

Fork the repository, create a focused branch and open a pull request. Describe the problem, implementation and validation performed. Keep changes scoped and preserve existing file headers and source style. Do not include credentials, local configuration, personal data, proprietary third-party code or generated binaries.

Use Rust 2024 and the Windows x64 MSVC target. Run `cargo check --locked`, `cargo clippy --all-targets --locked -- -D warnings` and `cargo build --locked` before submission. `cargo fmt --all -- --check` is advisory: the project uses Compact Source Style, including grouped imports. Review the formatting report without mass-reformatting unrelated code. Public tests added by contributors are welcome; the maintainer's private regression suite is not included.

By intentionally submitting a contribution, you agree to its licensing under Apache License 2.0 as described in Section 5, unless explicitly agreed otherwise. Submit only material you have the right to contribute.

## Localization and settings changes

Keep locale keys and formatting placeholders consistent across all supported catalogs. Review wording for natural usage in the intended locale rather than literal translation; preserve command names, CLI switches, identifiers and external program output. Test the language selector, settings persistence, notifications, dialogs, Unicode glyphs and long labels. Verify that appearance changes and the Default action do not reset unrelated preferences.

For documentation changes, use repository-relative media paths, preserve asset attribution and verify Markdown links and GIF playback in the GitHub preview. Include only artwork you have permission to distribute.
