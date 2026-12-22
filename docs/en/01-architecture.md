# 01. Framework Overview, Architecture, Techniques & `lib` Configuration

This document explains how **`omprs`** works under the hood, how it differs from traditional open.mp scripting, how the repository is structured, and how to configure the library and your gamemode builds.

---

## 1. Why `omprs`?

| Area | Pawn (SA-MP / open.mp) | C++ Component SDK | `omprs` (Rust + Bevy ECS) |
|---|---|---|---|
| **Memory safety** | Mostly runtime bounds checks; mistakes can crash or fail silently | Full control, higher risk of UB / dangling pointers / leaks | Borrow checker prevents data races and memory bugs at compile time |
| **Modularity / teamwork** | Centralized callbacks; typically relies on hooking (`y_hooks`) to split files | Possible, but verbose boilerplate | Independent `Plugin` and `Observer` units; multiple modules can observe `On<PlayerConnectEvent>` without conflicts |
| **Async / heavy I/O (DB, HTTP)** | Usually relies on separate plugins and nested callbacks | Manual thread-safety management | Offload to worker threads and marshal results back via `API_QUEUE` + `PlayerSessionTracker` |
| **Automated testing** | Hard to unit test | Requires custom build/test harness | Native `cargo test` for unit and integration tests (32-bit ABI, `badret`, Bevy observers) |
| **Ecosystem** | Limited to community includes | Large, harder dependency management | Standard crates from crates.io via `Cargo.toml` |

---

## 2. Architecture & Data Flow

`omprs` bridges the **open.mp C-API** to a **single-threaded Bevy ECS** runtime. All callbacks and systems that touch game state execute strictly on the **open.mp main tick thread**:

```text
open.mp Server (32-bit C/C++ Process)
  └── C-API Component ($CAPI / CAPI.so / CAPI.dll)
        ├── Inbound (Events / Callbacks — 91/91)
        │     └── omprs-core::scripting::*::events (extern "C" fn OMPRS_On*)
        │           ├── Null / badret default guards
        │           ├── Safe enum conversion (FromPrimitive + default)
        │           └── Dispatched via BevyEventDispatcher -> app.world_mut().trigger(Event)
        │                 └── Observers (On<PlayerConnectEvent>, On<TickEvent>, ...)
        │
        └── Outbound (Natives — 772/772)
              └── Resolved at startup via helper::get_module_symbol_address
                    ├── Linux: dlsym(NULL / RTLD_DEFAULT, symbol)
                    └── Windows: OnceLock cache -> GetModuleHandleW -> EnumProcessModules fallback

Worker Threads (std::thread::spawn — HTTP / DB / File I/O)
  └── Never call the C-API directly from a worker thread!
        └── Marshal back to the main thread via:
              ├── queue_api_call(Box::new(|| { ... }))
              └── queue_world_call(Box::new(|world| { ... }))
                    └── Drained during OMPRS_OnTick (capped by API_QUEUE_BUDGET)
```

---

## 3. Core Engineering Techniques

1. **Single-Threaded Bevy ECS (`default-features = false`)**
   - Disables Bevy's multi-threaded scheduler so systems never call open.mp's C-API concurrently.
   - `BevyTickConfig` controls how frequently `app.update()` runs (`from_millis(0)` = every open.mp tick).
2. **Main-Thread `API_QUEUE` with Budget & Backpressure**
   - `OMPRS_OnTick` drains up to `API_QUEUE_BUDGET` queued closures per tick (default `64`) to prevent lag spikes.
   - Emits a `log::warn!` when the queue reaches `API_QUEUE_WARN_THRESHOLD` (default `1024`).
3. **`player_id` Reuse Protection (`SessionToken` / `PlayerSessionTracker`)**
   - Assigns each connection a generation-stamped `SessionToken`.
   - Worker callbacks verify `sessions().is_valid(token)` on the main thread before applying results.
4. **RAII `AppRestoreGuard`**
   - Guarantees the Bevy `App` is restored to `thread_local!` storage even if a panic occurs during `OMPRS_OnTick` or `queue_world_call`.
5. **FFI Safety & 32-bit ABI Alignment**
   - Replaced enum `transmute` calls with `num_derive::FromPrimitive` and safe defaults.
   - Replaced `std::mem::zeroed()` in `EventArgs::value` with `EventArgDefault` plus zero-size/null guards.
   - Locked 32-bit C ABI structs (`CAPIStringView` = 8 bytes, `CAPIStringBuffer` = 12 bytes, `PeerAddress` = 20 bytes, `IpV6Data` = 16 bytes).
   - Null/error callback return values match open.mp's `badret` specification.
   - Interior NUL bytes (`\0`) are stripped/guarded in `encode_to_cstring` and macro conversions.
6. **Cross-OS Dynamic Symbol Discovery (`helper.rs`)**
   - Linux: `dlsym(ptr::null_mut(), symbol)` (`RTLD_DEFAULT`).
   - Windows: caches the resolved `HMODULE` in `OnceLock`, probes standard names (`$CAPI`, `CAPI.dll`, `CAPI`, `$CAPI.dll`), and falls back to `EnumProcessModules`.

---

## 4. Repository Layout & Size

Codebase overview (excluding `.git/` and `target/`):

| Component | Files | Size | Lines | Responsibility |
|---|---:|---:|---:|---|
| `omprs-core` | 58 | 546.5 KB | 14,743 | Core FFI, runtime queue/session, 91 events, 772 functions, Bevy event bridge, core types |
| `omprs-core/tests` | 1 | 4.5 KB | 144 | Integration tests (32-bit ABI `size_of`, null-arg `badret`, enum defaults, `OMPRS_OnTick` + observer) |
| `omprs` | 5 | 15.2 KB | 316 | User-facing facade: `prelude`, `api`, `logger` (`init_omp_logger`), macro re-exports |
| `omprs-macros` | 4 | 20.6 KB | 443 | Proc-macros: `#[omprs::main]` (`entrypoint.rs`) and `native!` (`natives.rs`) |
| `examples/hello_gamemode` | 2 | 2.2 KB | 71 | Standalone `cdylib` example showing observers, config reads, and async queues |

### Key Files
- `omprs-core/src/lib.rs` — component bootstrap and `Component_Create` loading
- `omprs-core/src/helper.rs` — `get_module_symbol_address`, `load_function!`, `add_handler!`, `gen_uid`
- `omprs-core/src/runtime.rs` — `API_QUEUE`, budget/backpressure, `SessionToken`, `PlayerSessionTracker`, `register_app`, `each_module`
- `omprs-core/src/events.rs` — `EventArgs`, `EventArgDefault`, `Events` trait, `Event_AddHandler` / `Event_RemoveHandler` / `Event_RemoveAllHandlers`
- `omprs-core/src/bevy.rs` — `EventReturn<T>`, Bevy `Component` impls for open.mp handles, event structs, and `BevyEventDispatcher`
- `omprs-core/src/scripting/*` — organized by domain (`players`, `vehicles`, `objects`, `actors`, `npc`, `dialogs`, `textdraws`, `gangzones`, `pickups`, `checkpoints`, `classes`, `menus`, `models`, `core`)
- `omprs-core/src/types/*` — `vector`, `colour`, `stringview`, `network`, `animationdata`, `staticarray`
- `omprs/src/logger.rs` — `init_omp_logger(log::Level)` and thread-safe `OmpLogger`

---

## 5. Library & Build Configuration

### 5.1 Workspace `Cargo.toml`
- `rust-version = "1.85"`, `edition = "2024"`
- Recommended `[profile.release]` for game-server components:
  ```toml
  [profile.release]
  opt-level = 3
  lto = "fat"
  codegen-units = 1
  debug = false
  strip = true
  panic = "abort"
  incremental = false
  rpath = false
  ```
  - `panic = "abort"` shrinks binary size and avoids unwinding across FFI boundaries.
  - `lto = "fat"` + `codegen-units = 1` maximizes runtime performance (use debug builds during local iteration for fast compile times).

### 5.2 32-bit Targets (`.cargo/config.toml`)
open.mp servers are **32-bit**, so components must target 32-bit architectures:
- Linux: `i686-unknown-linux-gnu` (requires `gcc-multilib` / `g++-multilib`)
- Windows: `i686-pc-windows-msvc`

### 5.3 Runtime Configuration
```rust
// 1) Initialize the open.mp logger (safe to call from worker threads)
let _ = omprs::init_omp_logger(log::Level::Info);

// 2) Tune per-tick API_QUEUE budget and backpressure warning threshold
use omprs_core::runtime::{set_api_queue_budget, set_api_queue_warn_threshold};
set_api_queue_budget(128);
set_api_queue_warn_threshold(2048);

// 3) Control Bevy's app.update() interval (0 = every open.mp tick)
app.insert_resource(BevyTickConfig::from_millis(0));

// 4) Read open.mp server config.json values
let max_players = config_get_as_int("max_players");
let hostname = config_get_as_string("name");
```

Next: [02. Practical Rust Primer for `omprs`](02-rust-primer.md)
