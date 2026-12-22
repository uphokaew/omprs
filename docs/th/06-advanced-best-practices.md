# 06. เชิงลึก: Callbacks, Async I/O, ประสิทธิภาพ และ Production Checklist

บทนี้รวมเทคนิคเชิงลึกและข้อควรระวังที่ช่วยให้ gamemode ของคุณเสถียร ปลอดภัย และรองรับผู้เล่นจำนวนมากได้จริง

---

## 1. เข้าใจ `badret` และค่า Return ของ Callbacks

ใน open.mp C-API แต่ละ callback มีความหมายของค่า `bool` ไม่เหมือนกัน — `omprs` ตั้งค่า default ให้ตรงสเปก `badret` อยู่แล้ว แต่เวลาคุณเขียน logic ต้องใช้ให้ถูกความหมาย:

| กลุ่ม Event | ตัวอย่าง | `true` หมายถึง | `false` หมายถึง | Default ของ `omprs` |
|---|---|---|---|---|
| **Handled / Intercept** (`badret = true`) | `PlayerCommandTextEvent`, `RconLoginAttemptEvent`, `ConsoleTextEvent`, `NpcGiveDamageEvent` | จัดการแล้ว / หยุด default behavior | ปล่อยให้ระบบอื่นหรือ server ทำงานต่อ | `false` |
| **Allow / Cancel** (`badret = false`) | `PlayerTextEvent`, `PlayerUpdateEvent`, `PlayerShot*`, `VehicleModEvent`, `NpcShot*` | **อนุญาต** ให้เหตุการณ์เกิดขึ้น | **ยกเลิก** เหตุการณ์นั้น | `true` |

ตัวอย่างการใช้ `EventReturn` เพื่อทำระบบป้องกันสแปม/คำสั่ง:

```rust
fn on_command_guard(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/secret" && !is_admin(trigger.player.get_id()) {
        let _ = trigger.player.send_client_message(
            Colour::from_rgba(0xFF44_44FF),
            "You do not have permission.",
        );
        trigger.handled.set(true); // หยุดไม่ให้ตกไปหา observer ถัดไปหรือ Unknown command
    }
}
```

---

## 2. Async & Heavy I/O ที่ปลอดภัย 100%

กฎเหล็ก: **ห้าม block บน main tick thread เด็ดขาด** (ไม่ว่าจะเป็น HTTP request, SQL query, bcrypt hash หรืออ่านไฟล์ใหญ่)

### 2.1 Pattern มาตรฐาน + กัน `player_id` Reuse Bug
สมมติผู้เล่น ID `5` กดเข้าเกมแล้วระบบไปโหลดข้อมูลจาก DB (ใช้เวลา 800ms) แต่ผ่านไป 300ms ผู้เล่น ID `5` หลุด และผู้เล่นใหม่เข้ามาได้ ID `5` แทน ถ้าไม่ตรวจ session ข้อมูลของผู้เล่นเก่าจะถูกยัดให้ผู้เล่นใหม่!

ใช้ `PlayerSessionTracker` + `SessionToken`:

```rust
use omprs_core::runtime::{PlayerSessionTracker, queue_api_call, queue_world_call};
use std::sync::OnceLock;

pub fn sessions() -> &'static PlayerSessionTracker {
    static TRACKER: OnceLock<PlayerSessionTracker> = OnceLock::new();
    TRACKER.get_or_init(PlayerSessionTracker::new)
}

// 1) ตอนเข้าเกม: ออก token
let token = sessions().begin_session(player.get_id());

// 2) ส่งงานหนักไป worker thread
std::thread::spawn(move || {
    let loaded_name = format!("User_{}", token.player_id); // แทนที่ด้วย DB/HTTP จริง

    // 3) ส่งกลับเข้า main thread
    queue_api_call(Box::new(move || {
        if !sessions().is_valid(token) {
            return; // ผู้เล่นออกไปแล้ว หรือ ID ถูกคนใหม่ใช้ซ้ำ
        }
        log::info!("Applied profile '{loaded_name}' to player {}", token.player_id);
    }));
});

// 4) หรืออัปเดต Bevy Resource/Entity โดยตรงบน main thread
queue_world_call(Box::new(|world| {
    let _ = world; // insert_resource, query, spawn/despawn ได้ปลอดภัย
}));

// 5) ตอนออกเกม: ยกเลิก token
sessions().end_session(player.get_id());
```

### 2.2 Tuning `API_QUEUE` และ `BevyTickConfig`

- `set_api_queue_budget(n)` — จำกัดจำนวน callback ที่ `OMPRS_OnTick` ดึงจากคิวต่อ tick (ค่าเริ่มต้น `64`, ปรับขั้นต่ำอัตโนมัติเป็น `1`)
- `set_api_queue_warn_threshold(n)` — หากคิวค้าง >= ค่านี้จะพ่น `log::warn!` แจ้งเตือน backpressure (ค่าเริ่มต้น `1024`)
- `api_queue_len()` — ใช้วัดความยาวคิวปัจจุบันสำหรับคำสั่ง `/stats` หรือ monitoring
- `BevyTickConfig::from_millis(ms)` — คุมความถี่ `app.update()` ของ Bevy (`0` = ทุก tick, `50` = ~20 Hz)

---

## 3. เทคนิคเพิ่มประสิทธิภาพ (Hot Path Optimization)

1. **ระวัง callback ที่ยิงถี่มาก** (`TickEvent`, `PlayerUpdateEvent`):
   - อย่า `format!`, อย่า allocate `Vec`/`String`, และอย่า log ระดับ `info!` ทุกรอบ
   - ใช้ early-return ให้เร็วที่สุดเมื่อเงื่อนไขไม่ตรง
2. **ย้ายงานที่ไม่ต้อง real-time ออกจากทุก tick**:
   - ใช้ `BevyTickConfig::from_millis(50)` หรือ `100` สำหรับระบบ `Update` ที่ไม่ต้องการความถี่สูงสุด
3. **Batch/ลดการเรียก C-API ซ้ำๆ**:
   - ดึงค่าอย่าง `player.get_id()` หรือตำแหน่งเก็บไว้ในตัวแปร local ครั้งเดียวต่อ callback
4. **Release Build เสมอสำหรับ Production**:
   - `Cargo.toml` ของ workspace เปิด `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true` ไว้ให้แล้ว

---

## 4. NPC, Config, Recording และการจัดการ Handler

- **อ่าน `config.json`**:
  ```rust
  let max_players = config_get_as_int("max_players");
  let use_lan = config_get_as_bool("network.use_lan_mode");
  let gravity = config_get_as_float("game.gravity");
  let server_name = config_get_as_string("name");
  ```
- **NPC (22 events / 54 functions)**:
  - ใช้เหมือนผู้เล่นทั่วไปผ่าน Bevy observers เช่น `On<NpcCreateEvent>`, `On<NpcDeathEvent>`, `On<NpcFinishMoveEvent>`, `On<NpcShotPlayerEvent>`
- **Recording API**:
  - `recording_start` / `recording_stop` สำหรับบันทึกการเคลื่อนไหวเพื่อนำไปเล่นกับ NPC
- **Dynamic Unregister**:
  - `Event_RemoveHandler` / `Event_RemoveAllHandlers` พร้อมใช้งานใน `omprs-core::events` สำหรับกรณีต้องการถอด handler แบบไดนามิก

---

## 5. Logging & การทดสอบ (Testing)

- ใช้ `omprs::init_omp_logger(log::Level::Info)` และ macro `log::trace!/debug!/info!/warn!/error!` แทน `println!` (เพื่อให้ไปลง open.mp console/log และปลอดภัยจาก worker thread)
- แยก pure logic ออกจาก C-API call เพื่อให้เขียน `#[test]` รันด้วย `cargo test` ได้เร็วโดยไม่ต้องเปิดเซิร์ฟเวอร์จริง
- รันชุดตรวจมาตรฐานก่อน release ทุกครั้ง:
  ```bash
  cargo test -p omprs-core --target i686-unknown-linux-gnu
  cargo clippy --workspace --target i686-unknown-linux-gnu --all-targets
  ```

---

## 6. Production Release Checklist

- [ ] Build ด้วย `--release` และ target **32-bit** (`i686-unknown-linux-gnu` หรือ `i686-pc-windows-msvc`)
- [ ] ไม่มี `.unwrap()`, `panic!()`, หรือ blocking I/O บน main tick thread
- [ ] ทุก async callback ที่แตะผู้เล่นผ่าน `sessions().is_valid(token)` และเรียก `end_session` ใน `PlayerDisconnectEvent`
- [ ] ตั้งค่า `API_QUEUE_BUDGET` และ `BevyTickConfig` ให้เหมาะกับจำนวนผู้เล่นเป้าหมาย
- [ ] ใน `components/` ของเซิร์ฟเวอร์มีทั้ง C-API component (`CAPI.so`/`CAPI.dll`) และไฟล์ gamemode ของคุณ
- [ ] ตรวจสอบ `cargo test` และ `cargo clippy` ผ่าน 0 errors / 0 warnings
- [ ] ทดสอบบน Windows server จริงหากนำไปรันบน Windows (เนื่องจาก `helper.rs` ใช้ `EnumProcessModules` fallback)

กลับไปหน้าสารบัญ: [docs/README.md](../README.md)
