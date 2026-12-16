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
