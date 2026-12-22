# 01. ภาพรวมเฟรมเวิร์ก สถาปัตยกรรม เทคนิค และการคอนฟิก `lib`

เอกสารนี้อธิบายภาพรวมของ **`omprs`** สำหรับนักพัฒนาที่ต้องการเข้าใจว่าเฟรมเวิร์กนี้ทำงานอย่างไร แตกต่างจากวิธีเดิมตรงไหน โครงสร้างซอร์สโค้ดจัดวางอย่างไร และควรตั้งค่าโปรเจคแบบใด

---

## 1. ทำไมต้องใช้ `omprs`?

| ประเด็น | Pawn (SA-MP / open.mp ดั้งเดิม) | C++ Component SDK | `omprs` (Rust + Bevy ECS) |
|---|---|---|---|
| **ความปลอดภัยของหน่วยความจำ** | ตรวจขอบเขต runtime เป็นหลัก พลาดแล้ว crash หรือบั๊กเงียบ | ควบคุมได้สูงสุด แต่เสี่ยง UB / dangling pointer / leak | Rust borrow checker ป้องกัน data race และ memory bug ตั้งแต่ตอนคอมไพล์ |
| **การแยกโมดูล / ทีมหลายคน** | Callback รวมศูนย์ มักต้องใช้ hooking (`y_hooks`) เพื่อแยกไฟล์ | ทำได้แต่ boilerplate เยอะ | แยก `Plugin` และ `Observer` ได้อิสระ เขียน `On<PlayerConnectEvent>` กี่ไฟล์ก็ได้โดยไม่ชนกัน |
| **Async / งานหนัก (DB, HTTP)** | มักอาศัย plugin แยกและ callback ซ้อน | ต้องดูแล thread-safety เอง | แยก worker thread แล้วส่งผลกลับเข้า main thread ผ่าน `API_QUEUE` + `PlayerSessionTracker` |
| **การทดสอบอัตโนมัติ** | ทดสอบแบบ unit test ยาก | ต้องตั้ง build system เอง | ใช้ `cargo test` ทดสอบ unit และ integration test (ABI, `badret`, Bevy observer) ได้ทันที |
| **ระบบนิเวศ (Ecosystem)** | จำกัดเฉพาะ include ในวงการ | ใหญ่แต่จัดการ dependency ยาก | ใช้ crates บน crates.io ได้ผ่าน `Cargo.toml` |

---

## 2. สถาปัตยกรรมและการไหลของข้อมูล

`omprs` ออกแบบเป็นสะพานเชื่อมระหว่าง **open.mp C-API** กับ **Bevy ECS (Single-Threaded)** โดยทุก callback และ system ที่แตะสถานะเกมจะทำงานบน **main tick thread ของ open.mp** เสมอ:

```text
open.mp Server (32-bit C/C++ Process)
  └── C-API Component ($CAPI / CAPI.so / CAPI.dll)
        ├── เรียกเข้ามา (Events / Callbacks, 91 รายการ)
        │     └── omprs-core::scripting::*::events (extern "C" fn OMPRS_On*)
        │           ├── ตรวจ null / badret default
        │           ├── แปลง enum อย่างปลอดภัย (FromPrimitive + default)
        │           └── ส่งต่อเข้า BevyEventDispatcher -> app.world_mut().trigger(Event)
        │                 └── Observers (On<PlayerConnectEvent>, On<TickEvent>, ...)
        │
        └── ถูกเรียกออกไป (Natives, 772 ฟังก์ชัน)
              └── โหลด symbol ตอน boot ผ่าน helper::get_module_symbol_address
                    ├── Linux: dlsym(NULL / RTLD_DEFAULT, symbol)
                    └── Windows: OnceLock cache -> GetModuleHandleW -> EnumProcessModules fallback

Worker Threads (std::thread::spawn — HTTP / DB / File I/O)
  └── ห้ามเรียก C-API ตรงๆ จาก worker thread!
        └── ส่งงานกลับเข้า main thread ผ่าน:
              ├── queue_api_call(Box::new(|| { ... }))
              └── queue_world_call(Box::new(|world| { ... }))
                    └── ถูก drain ใน OMPRS_OnTick (จำกัดจำนวนด้วย API_QUEUE_BUDGET)
```

---

## 3. เทคนิคสำคัญที่ใช้ภายใน `omprs`

1. **Single-Threaded Bevy ECS (`default-features = false`)**
   - ปิด multi-threaded scheduler ของ Bevy เพื่อไม่ให้ system วิ่งข้าม thread แล้วไปเรียก C-API ของ open.mp พร้อมกัน
   - ใช้ `BevyTickConfig` กำหนดรอบการรัน `app.update()` ได้ (`from_millis(0)` = ทุก open.mp tick)
2. **Main-Thread `API_QUEUE` พร้อม Budget & Backpressure**
   - `OMPRS_OnTick` ดึงงานจากคิวมาทำสูงสุด `API_QUEUE_BUDGET` งานต่อ tick (ค่าเริ่มต้น `64`) เพื่อไม่ให้ spike ลากเซิร์ฟเวอร์กระตุก
   - หากคิวสะสมเกิน `API_QUEUE_WARN_THRESHOLD` (ค่าเริ่มต้น `1024`) จะแจ้งเตือนผ่าน `log::warn!`
3. **ป้องกัน `player_id` Reuse Bug ด้วย `SessionToken` / `PlayerSessionTracker`**
   - ทุกครั้งที่ผู้เล่นเข้าเซิร์ฟเวอร์ จะได้ `SessionToken` ที่ผูกทั้ง `player_id` และ generation counter
   - เมื่อ worker thread ทำงานเสร็จและกลับมาที่ main thread จะเช็ก `sessions().is_valid(token)` ก่อนอัปเดตข้อมูลผู้เล่น
4. **RAII `AppRestoreGuard`**
   - ป้องกันกรณีเกิด panic ระหว่าง `OMPRS_OnTick` หรือ `queue_world_call` โดยคืน `App` กลับเข้า `thread_local!` อย่างปลอดภัยเสมอ
5. **FFI Safety & 32-bit ABI Alignment**
   - ไม่ใช้ enum `transmute` แล้ว — ใช้ `num_derive::FromPrimitive` พร้อมค่า default เมื่อเซิร์ฟเวอร์ส่งค่าที่อยู่นอกช่วง
   - ไม่ใช้ `std::mem::zeroed()` ใน `EventArgs::value` — ใช้ trait `EventArgDefault` และการตรวจ `size == 0` / null pointer
   - ล็อกโครงสร้าง 32-bit C ABI ให้ตรงกับ open.mp (`CAPIStringView` = 8 bytes, `CAPIStringBuffer` = 12 bytes, `PeerAddress` = 20 bytes, `IpV6Data` = 16 bytes)
   - คืนค่า `badret` ตามสเปก open.mp C-API เมื่อเจอ null pointer หรือ error
   - กรอง interior NUL byte (`\0`) ใน `encode_to_cstring` และ macro เพื่อป้องกัน string ถูกตัดกลางคัน
6. **Cross-OS Dynamic Symbol Discovery (`helper.rs`)**
   - Linux: ใช้ `dlsym(ptr::null_mut(), symbol)` (เทียบเท่า `RTLD_DEFAULT`)
   - Windows: เก็บ `HMODULE` ที่เจอไว้ใน `OnceLock`, ลองชื่อมาตรฐาน (`$CAPI`, `CAPI.dll`, `CAPI`, `$CAPI.dll`) ก่อน แล้ว fallback สแกนทุก DLL ใน process ด้วย `EnumProcessModules`

---

## 4. โครงสร้างไฟล์และสัดส่วนของโปรเจค

ภาพรวมขนาดซอร์สโค้ด (ไม่รวม `.git/` และ `target/`):

| ส่วน | ไฟล์ | ขนาด | บรรทัดรวม | หน้าที่หลัก |
|---|---:|---:|---:|---|
| `omprs-core` | 58 | 546.5 KB | 14,743 | แกนหลัก FFI, runtime queue/session, 91 events, 772 functions, Bevy event bridge, core types |
| `omprs-core/tests` | 1 | 4.5 KB | 144 | Integration tests (32-bit ABI `size_of`, null-arg `badret`, enum defaults, `OMPRS_OnTick` + observer) |
| `omprs` | 5 | 15.2 KB | 316 | Facade crate สำหรับผู้ใช้ทั่วไป: `prelude`, `api`, `logger` (`init_omp_logger`), re-export macro |
| `omprs-macros` | 4 | 20.6 KB | 443 | Procedural macros: `#[omprs::main]` (`entrypoint.rs`) และ `native!` (`natives.rs`) |
| `examples/hello_gamemode` | 2 | 2.2 KB | 71 | โปรเจคตัวอย่างแบบ standalone (`cdylib`) แสดงการเขียน observer, config และ async queue |
| `docs` | — | — | — | คู่มือภาษาไทยและภาษาอังกฤษ |

### ไฟล์หลักที่ควรรู้จัก

- `omprs-core/src/lib.rs` — ตัวเริ่มต้น component และโหลด `Component_Create`
- `omprs-core/src/helper.rs` — `get_module_symbol_address`, `load_function!`, `add_handler!`, `gen_uid`
- `omprs-core/src/runtime.rs` — `API_QUEUE`, budget/backpressure, `SessionToken`, `PlayerSessionTracker`, `register_app`, `each_module`
- `omprs-core/src/events.rs` — `EventArgs`, `EventArgDefault`, `Events` trait, `Event_AddHandler` / `Event_RemoveHandler` / `Event_RemoveAllHandlers`
- `omprs-core/src/bevy.rs` — `EventReturn<T>`, `Component` impls สำหรับ handle ของ open.mp, event structs และ `BevyEventDispatcher`
- `omprs-core/src/scripting/*` — แยกตามระบบของ open.mp (`players`, `vehicles`, `objects`, `actors`, `npc`, `dialogs`, `textdraws`, `gangzones`, `pickups`, `checkpoints`, `classes`, `menus`, `models`, `core`)
- `omprs-core/src/types/*` — `vector`, `colour`, `stringview`, `network`, `animationdata`, `staticarray`
- `omprs/src/logger.rs` — `init_omp_logger(log::Level)` และ `OmpLogger` ที่รองรับการ log ข้าม thread อย่างปลอดภัย

---

## 5. การคอนฟิกสำหรับ `lib` และโปรเจค Gamemode

### 5.1 Workspace `Cargo.toml`
- `rust-version = "1.85"`, `edition = "2024"`
- กำหนด `[profile.release]` ให้เหมาะกับ component ของ game server:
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
  - `panic = "abort"`: ลดขนาดไฟล์ `.so`/`.dll` และเลี่ยง unwind ข้ามขอบเขต FFI
  - `lto = "fat"` + `codegen-units = 1`: เพิ่มประสิทธิภาพสูงสุดสำหรับ runtime จริง (แต่ตอน dev ให้ใช้ debug build จะคอมไพล์เร็วกว่ามาก)

### 5.2 Target 32-bit (`.cargo/config.toml`)
open.mp server เป็น **32-bit** ดังนั้นไฟล์คอมโพเนนต์ต้อง build เป็น 32-bit เท่านั้น:
- Linux: `i686-unknown-linux-gnu` (ต้องมี `gcc-multilib` / `g++-multilib`)
- Windows: `i686-pc-windows-msvc`

### 5.3 คอนฟิกตอนรัน (Runtime Configuration)
```rust
// 1) เปิด logger ของ open.mp (รองรับเรียกจาก worker thread)
let _ = omprs::init_omp_logger(log::Level::Info);

// 2) ปรับเพดานการ drain API_QUEUE ต่อ tick และเกณฑ์เตือน backpressure
use omprs_core::runtime::{set_api_queue_budget, set_api_queue_warn_threshold};
set_api_queue_budget(128);
set_api_queue_warn_threshold(2048);

// 3) ปรับความถี่การเรียก app.update() ของ Bevy (0 = ทุก open.mp tick)
app.insert_resource(BevyTickConfig::from_millis(0));

// 4) อ่านค่าจาก config.json ของเซิร์ฟเวอร์ open.mp
let max_players = config_get_as_int("max_players");
let hostname = config_get_as_string("name");
```

อ่านบทถัดไป: [02. ปูพื้นฐาน Rust ที่ใช้จริงสำหรับ `omprs`](02-rust-primer.md)
