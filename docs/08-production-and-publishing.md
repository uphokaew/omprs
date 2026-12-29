# 08 · Production, Testing & Publishing

---

## Production Performance Checklist

- [ ] **Never block the main thread.** Run SQL, HTTP, disk I/O, and compression inside `spawn_task` or `spawn_player_task`.
- [ ] **Use `DirtyHud`-style marker components.** Update `PlayerTextDraw` strings only when the underlying data changes.
- [ ] **Prefer `Res<DeltaTime>` + `TickTimer`** over calling `Instant::now()` inside high-frequency systems.
- [ ] **Maintain O(1) index resources** (`HashMap<i32, Entity>`) and remove entries on disconnect/destroy to prevent entity leaks.
- [ ] **Tune `API_QUEUE` budget** via `set_api_queue_budget()` if your gamemode regularly flushes large bursts of deferred calls.
- [ ] **Monitor tick timing** with `tick_stats()` and `set_slow_tick_warn_ms()`.
- [ ] **Use `spawn_player_task`** (not raw `spawn_task`) for player-scoped async work so disconnected or reused IDs never receive stale data.

---

## FFI Safety Rules

- Do **not** call open.mp C-API functions directly from background threads — always go through `defer` / `defer_world` / `spawn_*_task`.
- Do **not** bypass `catch_ffi_panic` when writing custom `extern "C"` callbacks.
- All `pub unsafe extern "C" fn` exports in `omprs-ecs-core` document their invariants under `# Safety` (0 `clippy::missing_safety_doc` warnings).
- Use `unsafe_op_in_unsafe_fn = "warn"` (already enabled at workspace level in `Cargo.toml`).

---

## Verification Workflow

Run these checks on your 32-bit target before every release or PR:

```bash
# Unit tests + integration tests + doctests
cargo test --workspace --target i686-unknown-linux-gnu

# Lints across all targets
cargo clippy --workspace --target i686-unknown-linux-gnu --all-targets

# Build API documentation
cargo doc --workspace --no-deps --target i686-unknown-linux-gnu

# Build standalone pure-ECS examples
for ex in ecs_blank_starter ecs_npc_patrol ecs_async_gamemode ecs_combat_hud ecs_world_interactive; do
  (cd "examples/$ex" && cargo check --target i686-unknown-linux-gnu)
done
```

---

## Release Profile

The workspace `Cargo.toml` is pre-configured for small, fast production binaries:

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

---

## Publishing to `crates.io` & `docs.rs`

Both `omprs-ecs` and `omprs-ecs-core` include `[package.metadata.docs.rs]` targeting `i686-unknown-linux-gnu` so `docs.rs` builds clean 32-bit documentation automatically.

Publish crates strictly in dependency order:

```bash
# 1. Dry-run verification
cargo publish -p omprs-ecs-macros --dry-run --target i686-unknown-linux-gnu
cargo publish -p omprs-ecs-core   --dry-run --target i686-unknown-linux-gnu
cargo publish -p omprs-ecs        --dry-run --target i686-unknown-linux-gnu

# 2. Publish (in exact order)
cargo publish -p omprs-ecs-macros
cargo publish -p omprs-ecs-core
cargo publish -p omprs-ecs
```
