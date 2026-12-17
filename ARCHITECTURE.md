# Architecture and implementation boundaries

| Boundary | Implementation anchor | External interfaces |
| --- | --- | --- |
| WaifujahatVT | `src/terminal/parser_vt.rs`, `src/terminal/mesin_vt.rs` | VT byte streams; Rust standard library |
| WaifujahatPTY | `src/terminal/backend/conpty.rs`, `src/terminal/backend/peristiwa.rs`, `src/terminal/sesi/` | Windows ConPTY, process and I/O APIs; Windows bindings |
| Adaptive Runtime | `src/terminal/sinyal_runtime.rs`, `src/terminal/proses_shell.rs`, `src/tampilan/mod.rs`, `src/tampilan/pemantauan.rs` | Rust synchronization; GPUI scheduling at application boundary; Windows process snapshots |
| Application interface | `src/main.rs`, `src/tampilan/`, `src/aset.rs`, `src/tema.rs` | GPUI and platform services |

The public terminal surface is defined in `src/terminal/mod.rs`. These names identify implementation responsibilities, not ownership of protocol specifications, operating-system APIs, third-party crates or external assets.

## Enforced source boundaries

`parser_vt.rs` (including its `mesin_vt.rs` child), `sinyal_runtime.rs`, and `backend/peristiwa.rs` forbid unsafe Rust in their module trees. Native Win32 FFI remains in the native backend and related integration code; this is not a claim that the whole program is free from unsafe code.

The native ConPTY backend uses Windows bindings; the GPUI interface is not a standalone standard-library implementation.

No crate split or public API rename is required for this boundary. Dependency topology and runtime behavior are intentionally preserved.

## Settings and localization

| Boundary | Implementation anchor | Responsibility |
| --- | --- | --- |
| Configuration | `src/konfigurasi/pengaturan.rs` | TOML settings, defaults, input validation and effective application preferences |
| Settings interface | `src/tampilan/menu_pengaturan.rs` | Language selection, wallpaper import, appearance reset and hexadecimal theme color input |
| Localization | `src/lokalisasi/mod.rs`, `src/lokalisasi/kunci.rs`, `src/lokalisasi/status.rs`, `src/lokalisasi/dialog.rs` | Typed application messages, locale resolution, status and dialog text |
| Locale catalogs | `src/lokalisasi/en_us.rs`, `id_id.rs`, `ja_jp.rs`, `zh_cn.rs`, `es_es.rs` | Language-specific application strings |
| Appearance | `src/tema.rs`, `src/aset.rs` | Theme palette and application background resources |

Language selection applies to application-owned messages independently of terminal byte streams. Shell output, OS diagnostics and external application content are not translated by the terminal engine. A locale catalog is not proof of complete graphical font coverage or native-language acceptance.

See [configuration](CONFIGURATION.md) for user-facing settings.
