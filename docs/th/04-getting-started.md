# 04. เริ่มต้นสร้างโปรเจค ติดตั้ง Build และ Deploy ลง Server

บทนี้พาตั้งแต่การเตรียมเครื่อง สร้างโปรเจค gamemode ตัวแรก build เป็นไฟล์ `.so` / `.dll` ไปจนถึงนำเข้าเซิร์ฟเวอร์ open.mp และตรวจสอบว่าโหลดสำเร็จจริง

---

## 1. สิ่งที่ต้องเตรียม (Prerequisites)

- **Rust toolchain** (แนะนำ stable รุ่น **1.85+** รองรับ Rust Edition `2024`)
- **Target 32-bit** (open.mp server เป็นโปรแกรม 32-bit):
  - **Linux**:
    ```bash
    rustup target add i686-unknown-linux-gnu
    sudo apt-get update && sudo apt-get install -y gcc-multilib g++-multilib
    ```
  - **Windows**:
    ```powershell
    rustup target add i686-pc-windows-msvc
    ```
    *(ติดตั้ง Visual Studio Build Tools พร้อม C++ desktop workload)*
- **open.mp server** ที่มี **C-API component** (`CAPI.so` บน Linux หรือ `CAPI.dll` บน Windows) เปิดใช้งานอยู่ในโฟลเดอร์ `components/`

---

## 2. สร้างโปรเจค Gamemode แบบ `cdylib`

```bash
cargo new --lib my_gamemode
cd my_gamemode
```

แก้ไข `Cargo.toml` เพื่อเรียกใช้ `omprs` และสร้างเป็น dynamic library (`cdylib`):

```toml
[package]
name = "my_gamemode"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
omprs = { path = "../omprs/omprs" }
omprs-core = { path = "../omprs/omprs-core" } # เพิ่มเมื่อใช้ runtime::PlayerSessionTracker / API queue
bevy_app = { version = "0.18.1", default-features = false }
bevy_ecs = { version = "0.18.1", default-features = false }
log = "0.4"

# ถ้าโปรเจควางอยู่ในโฟลเดอร์ย่อยของ workspace omprs ให้เพิ่มบรรทัดนี้:
# [workspace]
```

> **หมายเหตุเรื่อง Path**: ถ้าคุณเก็บโฟลเดอร์ `my_gamemode` ไว้ที่อื่น ให้แก้ `path = "..."` ให้ชี้ไปที่โฟลเดอร์ `omprs` และ `omprs-core` หรืออ้างอิงผ่าน `git = "https://github.com/uphokaew/omprs"` พร้อม tag เวอร์ชัน

---

## 3. เขียน Entry Point แรก (`src/lib.rs`)

```rust
use bevy_app::App;
use omprs::prelude::*;
use omprs_core::runtime::set_api_queue_budget;

#[omprs::main(name = "My Gamemode", version = (0, 1, 0, 0))]
fn main() {
    // เปิด logger ของ open.mp (รองรับเรียกจาก worker thread)
    let _ = omprs::init_omp_logger(log::Level::Info);

    // ปรับงบการ drain async queue ต่อ tick (ค่าเริ่มต้น 64)
    set_api_queue_budget(128);

    // อ่านค่าจาก config.json ของเซิร์ฟเวอร์
    let max_players = config_get_as_int("max_players");
    log::info!("My Gamemode starting (max_players = {max_players})");

    // สร้าง Bevy App และลงทะเบียน observer
    let mut app = App::new();
    app.insert_resource(BevyTickConfig::from_millis(0));
    app.add_observer(on_player_connect);
    app.add_observer(on_player_command);

    register_app(app);
}

fn on_player_connect(trigger: On<PlayerConnectEvent>) {
    let player = trigger.player;
    let _ = player.send_client_message(
        Colour::from_rgba(0x33AA_33FF),
        "Welcome to open.mp with omprs!",
    );
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/ping" {
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0xFFFF_FFFF),
            "Pong!",
        );
        trigger.handled.set(true);
    }
}
```

---

## 4. Build เป็นไฟล์ `.so` หรือ `.dll`

### บน Linux (32-bit)
```bash
# Release (แนะนำสำหรับเปิดเซิร์ฟเวอร์จริง)
cargo build --release --target i686-unknown-linux-gnu
# ไฟล์ที่ได้: target/i686-unknown-linux-gnu/release/libmy_gamemode.so

# หรือถ้าลอง build ตัวอย่างใน repo:
cargo build --release \
  --manifest-path examples/hello_gamemode/Cargo.toml \
  --target i686-unknown-linux-gnu
# ไฟล์ที่ได้: examples/hello_gamemode/target/i686-unknown-linux-gnu/release/libhello_gamemode.so
```

### บน Windows (32-bit)
```powershell
cargo build --release --target i686-pc-windows-msvc
# ไฟล์ที่ได้: target\i686-pc-windows-msvc\release\my_gamemode.dll
```

> **ทริก**: ช่วงพัฒนาและลองบ่อยๆ ให้ตัด `--release` ออกเพื่อให้คอมไพล์เร็วขึ้น (ไฟล์จะอยู่ในโฟลเดอร์ `debug/` แทน `release/`)

---

## 5. นำไฟล์ไปวางใน open.mp Server

โครงสร้างโฟลเดอร์เซิร์ฟเวอร์ open.mp:

```text
omp-server/
├── omp-server          # (หรือ omp-server.exe บน Windows)
├── config.json
└── components/
    ├── CAPI.so         # (หรือ CAPI.dll บน Windows — จำเป็นต้องมี!)
    └── libmy_gamemode.so   # (หรือ my_gamemode.dll บน Windows)
```

ขั้นตอน:
1. ตรวจสอบว่ามี **C-API component** (`CAPI.so` / `CAPI.dll`) อยู่ใน `components/` และเปิดใช้งานอยู่
2. คัดลอก `.so` หรือ `.dll` ของคุณลงใน `components/`:
   ```bash
   cp target/i686-unknown-linux-gnu/release/libmy_gamemode.so /path/to/omp-server/components/
   ```
3. สตาร์ตเซิร์ฟเวอร์ open.mp ตามปกติ

---

## 6. ตรวจสอบว่าโหลดสำเร็จ

1. ดู console/log ตอนเปิดเซิร์ฟเวอร์ ควรเห็น:
   ```text
   My Gamemode starting (max_players = ...)
   ```
2. เข้าเกม → ควรได้รับข้อความ `"Welcome to open.mp with omprs!"`
3. พิมพ์ `/ping` → ควรตอบกลับ `"Pong!"`

---

## 7. คำสั่งทดสอบโค้ดและตรวจคุณภาพ

```bash
# รัน unit & integration tests ของ omprs-core
cargo test -p omprs-core --target i686-unknown-linux-gnu

# ตรวจคำเตือนด้วย clippy
cargo clippy --workspace --target i686-unknown-linux-gnu --all-targets
```

อ่านบทถัดไป: [05. องค์ประกอบของสคริปต์ ท่าพื้นฐาน และการแยกโมดูล](05-scripting-basics.md)
