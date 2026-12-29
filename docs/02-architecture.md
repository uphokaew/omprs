# 02 · Architecture

`omprs-ecs` is a **native open.mp C-API component** written in Rust. Instead of exposing raw C pointers or forcing Pawn-style global arrays, it wraps the C-API behind safe Rust handles and drives gameplay through a **single-threaded Bevy ECS `App`**.

---

## Workspace Layout

```text
omprs-ecs/
├── omprs-ecs/          # Public SDK facade: prelude, api, runtime re-exports, OmpLogger
├── omprs-ecs-core/     # C-API FFI bindings, runtime (API_QUEUE, worker pool, sessions), types, Bevy bridge
├── omprs-ecs-macros/   # Procedural macros: #[omprs_ecs::main] and native!
├── examples/       # 5 standalone pure-ECS cdylib examples
└── docs/           # English SDK documentation
```

| Crate | Version | Responsibility |
| :--- | :--- | :--- |
| `omprs-ecs` | `3.0.1` | Re-exports `omprs-ecs-core`, `omprs-ecs-macros`, `bevy_app`, `bevy_ecs`, `prelude`, and provides `OmpLogger`. |
| `omprs-ecs-core` | `3.0.0` | Holds all 15 scripting FFI modules, 6 core C-ABI types, Bevy event bridge (`bevy/events.rs`, `bevy/dispatch.rs`), and `runtime.rs`. |
| `omprs-ecs-macros` | `1.0.0` | Generates component entrypoint exports (`#[omprs_ecs::main]`) and Pawn/C-API native registrations (`native!`). |

---

## Execution & Data Flow

```mermaid
flowchart LR
    OMP["open.mp Server (C++ Main Thread)"]
    FFI["omprs-ecs-core FFI Callbacks (catch_ffi_panic)"]
    BEVY["BEVY_APP (Single-Thread World)"]
    OBS["Bevy Observers (On<T>)"]
    SYS["Update Systems (BevyTickConfig)"]
    Q["API_QUEUE (Budgeted Mutex<VecDeque>)"]
    POOL["Worker Pool (spawn_task / spawn_player_task)"]

    OMP -->|"Events / OMPRS_ECS_OnTick"| FFI
    FFI -->|"trigger(Event)"| BEVY
    BEVY --> OBS
    BEVY --> SYS
    OBS -->|"defer / defer_world"| Q
    SYS -->|"defer / defer_world"| Q
    OBS -->|"offload blocking I/O"| POOL
    POOL -->|"result + SessionToken check"| Q
    Q -->|"run_api_queue_budgeted()"| OMP
```

---

## Key Architectural Invariants

### 1. Single-Threaded Server Thread (`main thread`)
open.mp C-API functions are **not thread-safe**. All direct FFI calls (sending messages, moving objects, spawning NPCs, updating textdraws) must run on the server main thread.

- `BEVY_APP` lives inside a thread-local (`thread_local!`) on the main thread.
- `OmpLogger` detects whether a `log::*!` call originates on the main thread or a worker thread; off-thread logs are automatically queued onto `API_QUEUE` instead of calling the C-API directly.

### 2. Re-entrancy Protection (`API_QUEUE`)
Calling certain open.mp C-API functions directly from inside their own callback (or mutating the Bevy `World` while an observer is active) can trigger re-entrancy bugs or double-borrows.

- Use `defer(|| { ... })` to push a C-API call onto `API_QUEUE` for execution at the end of the current tick.
- Use `defer_world(|world| { ... })` to push a closure requiring `&mut World` onto the queue.
- Each tick drains at most `api_queue_budget()` items (default **`64`**) to prevent burst spikes from stalling the server tick.

### 3. Panic Isolation at the FFI Boundary (`catch_ffi_panic`)
Unwinding across `extern "C"` is Undefined Behavior in Rust. Every generated/public FFI callback boundary is wrapped in `catch_ffi_panic(label, default, || { ... })`, logging any panic safely instead of unwinding into C++.

*(Note: release builds also configure `panic = "abort"` for minimal binary size and deterministic crash behavior.)*

### 4. Character Encoding (UTF-8 ↔ Windows-874 / TIS-620)
`omprs-ecs-core` includes `encoding_rs` and stack-allocated `SmallVec` buffers in `types::stringview` for fast FFI string encoding and interior-NUL sanitization (`encode_to_cstring`).

### 5. No `mod.rs` Layout
All three crates follow the modern Rust 2024 module layout (`foo.rs` + `foo/bar.rs`) with zero `mod.rs` files.
