# Architecture & Threading Model

## 1. Crate Structure

```text
omprs/
├── omprs/              # Public SDK facade (api, prelude, logger, re-exports)
├── omprs-core/         # FFI bindings, types, runtime, Bevy event bridge
│   └── src/
│       ├── bevy.rs     # Bevy Event structs & BevyEventDispatcher
│       ├── events.rs   # EventArgs, EventArgDefault, Event_AddHandler/Remove*, Events trait
│       ├── helper.rs   # C-API symbol lookup, load_function!, add_handler!
│       ├── runtime.rs  # API_QUEUE, BEVY_APP, BevyTickConfig, PlayerSessionTracker
│       ├── types/      # Colour, Network, StringView/StringBuffer, Vector, StaticArray, AnimationData
│       └── scripting/  # Domain modules (actors, checkpoints, classes, core, dialogs, gangzones,
│                       # menus, models, npc, objects, pickups, players, textdraws, textlabels, vehicles)
├── omprs-macros/       # #[omprs::main] and native! procedural macros
└── examples/           # Sample gamemode crates
```

## 2. Lifecycle

1. open.mp loads your compiled `.so` and calls `ComponentEntryPoint`.
2. `#[omprs::main]` calls `omprs::init_functions()`, resolves C-API function pointers (`load_function!`), and registers all 91 event handlers (`add_handler!`).
3. open.mp invokes `onReady`, which runs your `main()` function.
4. Your `main()` initializes logging (`init_omp_logger(log::Level::Info)`), builds a Bevy `App`, attaches observers/systems, and calls `register_app(app)`.
5. On every server tick, open.mp invokes `OMPRS_OnTick`:
   - Drains up to `api_queue_budget()` callbacks from the global thread-safe `API_QUEUE` on the main thread.
   - Takes `App` out of `BEVY_APP` behind an RAII `AppRestoreGuard` (prevents `BorrowMutError` on re-entrancy and restores `App` even on panic unwind).
   - Runs `app.update()` (optionally throttled by `BevyTickConfig`).
   - Dispatches `on_tick` to registered `Events` modules.

## 3. Threading Model

`omprs` follows open.mp's **single-threaded main loop** model:

- Bevy is compiled with `default-features = false` (no multi-threaded scheduler).
- All open.mp game-state APIs and C++ handle wrappers (`Player`, `Vehicle`, `NPC`, `Object`, etc.) must only be used on the main thread.
- `API_QUEUE` is a global `Mutex<VecDeque<Box<dyn FnOnce() + Send>>>` so worker threads can safely enqueue callbacks to run during the next `OMPRS_OnTick`.
- `OmpLogger` records the main thread ID and routes logs from worker threads through `queue_api_call` rather than calling `Core_Log` cross-thread.
- `EventReturn<T>` wraps `Arc<Mutex<T>>` (no unsound `Rc<Cell<T>>` `Send`/`Sync` impls).

## 4. FFI Safety Invariants

- All C-API enum integers are converted with `num_traits::FromPrimitive::from_i32(...).unwrap_or_default()` instead of `transmute`.
- `EventArgs::value` checks `self.size == 0` and null pointers and returns `EventArgDefault::default_value()` instead of `std::mem::zeroed()`.
- `StringView` matches `CAPIStringView` (`size: u32`, `data: *const c_char`); `StringBuffer::get_data()` clamps `len` to `capacity`.
- `PeerAddress` matches open.mp's 16-byte IPv6 union and checks `self.ipv6` before reading either variant.
- `native!` uses `checked_add` and `u32::try_from` when allocating FFI string buffers.

## 5. Known Platform Scope

- **Supported**: 32-bit Linux (`i686-unknown-linux-gnu`).
- **Deferred**: Windows dynamic library discovery (`GetModuleHandleW` / symbol loading on `.dll`) is present as a stub and has not yet been tested end-to-end.
