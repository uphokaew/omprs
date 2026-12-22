# 05. องค์ประกอบของสคริปต์ ท่าพื้นฐาน และการแยกโมดูล

บทนี้จะช่วยให้คุณวางโครงสร้าง gamemode ได้สะอาดเหมือนโปรเจค production และเข้าใจว่าสถานการณ์ไหนควรใช้เครื่องมือตัวใดของ `omprs`

---

## 1. โครงสร้างโปรเจค Gamemode ที่แนะนำ

แทนที่จะรวมโค้ดทั้งหมดไว้ในไฟล์เดียวแบบ Pawn ให้แบ่งตามฟีเจอร์เป็น `Plugin` แต่ละก้อน:

```text
my_gamemode/
├── Cargo.toml
└── src/
    ├── lib.rs          # entry point, logger, config, รวม Plugins
    ├── state.rs        # Components & Resources กลาง (PlayerId, Money, SessionTracker)
    ├── auth/
    │   ├── mod.rs      # AuthPlugin
    │   └── events.rs   # On<PlayerConnectEvent>, On<PlayerDisconnectEvent>
    ├── economy/
    │   ├── mod.rs      # EconomyPlugin
    │   ├── events.rs   # On<PlayerConnectEvent> (ตั้งค่าเงินเริ่มต้น)
    │   └── commands.rs # /money, /pay
    ├── vehicles/
    │   └── mod.rs      # VehiclePlugin (spawn รถ, On<VehicleDeathEvent>)
    └── commands/
        └── mod.rs      # คำสั่งทั่วไป (/ping, /help, /stats)
```

---

## 2. สถานการณ์ไหนควรใช้อะไร?

| สถานการณ์ | เครื่องมือที่แนะนำ | เหตุผล |
|---|---|---|
| ตอบสนอง event จาก open.mp ทันที (คนเข้า, พิมพ์แชท, พิมพ์คำสั่ง, รถพัง) | `app.add_observer(fn_name)` (`On<T>`) | ทำงานตรงจังหวะ callback ส่งค่ากลับ `bool` (`EventReturn`) ได้ทันที |
| ทำงานเป็นรอบๆ เช่น payday, เช็ก AFK, อัปเดต HUD | `app.add_systems(Update, fn_name)` + `BevyTickConfig` | ควบคุมความถี่การอัปเดตได้ ไม่ผูกกับ callback ใด callback หนึ่ง |
| ทำงานหนัก / I/O (HTTP, SQL, อ่าน/เขียนไฟล์) | `std::thread::spawn` + `queue_api_call` | ไม่บล็อก main tick thread ผู้เล่นคนอื่นไม่แลค |
| ต้องการอัปเดต Bevy `Resource`/`Entity` จาก worker thread | `std::thread::spawn` + `queue_world_call` | เข้าถึง `&mut World` บน main thread อย่างปลอดภัย |
| จัดกลุ่มฟีเจอร์ให้ทีมพัฒนาแยกกันทำงานได้ | `impl Plugin for XxxPlugin` | แยกไฟล์ชัดเจน เปิด/ปิดฟีเจอร์ได้ในบรรทัดเดียว |

---

## 3. จุดเด่นของ `omprs`: เขียน `On<PlayerConnectEvent>` หลายที่ได้โดยไม่ชนกัน!

ใน Pawn ถ้าไฟล์ `auth.pwn`, `economy.pwn` และ `welcome.pwn` ต่างต้องการใช้ `OnPlayerConnect` คุณต้องรวมไว้ที่เดียวหรือพึ่ง macro hooking (`y_hooks`) ซึ่งไล่ลำดับยากเมื่อโปรเจคใหญ่

ใน `omprs` **แต่ละโมดูลลงทะเบียน Observer ของตัวเองได้เลย**:

```rust
// src/welcome.rs
pub fn on_connect_welcome(trigger: On<PlayerConnectEvent>) {
    let _ = trigger.player.send_client_message(
        Colour::from_rgba(0x33AA_33FF),
        "Welcome to the server!",
    );
}

// src/auth.rs
pub fn on_connect_session(trigger: On<PlayerConnectEvent>) {
    let token = crate::state::sessions().begin_session(trigger.player.get_id());
    log::info!("Session started: player={} gen={}", token.player_id, token.generation);
}

// src/economy.rs
pub fn on_connect_load_money(trigger: On<PlayerConnectEvent>) {
    let token = crate::state::sessions().begin_session(trigger.player.get_id());
    // ยิง DB query บน worker thread — ไม่บล็อกผู้เล่นคนอื่นที่กำลังเข้าเซิร์ฟเวอร์!
    std::thread::spawn(move || {
        let money = 2_500; // สมมติผลจากฐานข้อมูล
        queue_api_call(Box::new(move || {
            if !crate::state::sessions().is_valid(token) {
                return;
            }
            if let Some(p) = Player::from_id(token.player_id) {
                let _ = p.give_money(money);
            }
        }));
    });
}
```

> **หมายเหตุ**: ตัวอย่างจริงควรเรียก `begin_session` เพียงจุดเดียว (เช่นใน `auth.rs`) แล้วให้โมดูลอื่นอ่าน token ปัจจุบันเพื่อกันการเพิ่ม generation ซ้ำโดยไม่ตั้งใจ

จากนั้นประกอบทั้งหมดใน `src/lib.rs`:

```rust
app.add_observer(welcome::on_connect_welcome);
app.add_observer(auth::on_connect_session);
app.add_observer(economy::on_connect_load_money);
```

ข้อดีที่เห็นชัดทันที:
- **โค้ดสะอาดแยกความรับผิดชอบ**: แต่ละไฟล์ดูแลเรื่องของตัวเอง
- **เพื่อนร่วมทีมเข้ามาต่อยอดได้เร็ว**: อยากเพิ่มระบบใหม่ (เช่น Anti-Cheat หรือ Logging) แค่สร้างไฟล์ใหม่แล้ว `.add_plugins(...)` ไม่ต้องไปแตะไฟล์เดิม
- **ไม่บล็อกผู้เล่นอื่น**: งานโหลด DB/HTTP ของผู้เล่น A วิ่งบน worker thread ส่วนผู้เล่น B เข้าเกมและเดินเล่นได้ตามปกติ

---

## 4. ท่าพื้นฐานเทียบกับ open.mp (Callbacks & Natives)

### 4.1 สร้างคำสั่ง (Player Command)
```rust
fn on_command(trigger: On<PlayerCommandTextEvent>) {
    let player = trigger.player;
    let msg = trigger.message.as_str();

    if msg == "/heal" {
        let _ = player.set_health(100.0);
        let _ = player.send_client_message(Colour::from_rgba(0x00FF_00FF), "HP restored!");
        trigger.handled.set(true); // หยุดข้อความ Unknown command
    }
}
```

### 4.2 ส่งข้อความ & ใช้สี (`Colour`)
```rust
let white = Colour::from_rgba(0xFFFF_FFFF);
let green = Colour::from_rgba(0x33AA_33FF);
let _ = player.send_client_message(green, "Operation completed.");
```

### 4.3 การจัดการผู้เล่นเข้า/ออกและ Cleanup
```rust
fn on_disconnect(trigger: On<PlayerDisconnectEvent>) {
    let pid = trigger.player.get_id();
    crate::state::sessions().end_session(pid);
    log::info!("Player {pid} disconnected (reason = {:?})", trigger.reason);
}
```

### 4.4 เรียกใช้ Native Functions ข้ามระบบ
`omprs` รองรับ **772 ฟังก์ชัน** ครอบคลุมระบบหลักของ open.mp ทั้งหมด:
- **Player**: ตำแหน่ง, เลือด, เกราะ, เงิน, อาวุธ, แอนิเมชัน, checkpoint, dialog
- **Vehicle**: สร้าง/ลบ, ซ่อม, ตำแหน่ง, ความเร็ว, ประตู, ไซเรน
- **Object / PlayerObject**: สร้าง, ย้าย, หมุน, attach, edit/select
- **TextDraw / PlayerTextDraw**: สร้าง, ข้อความ, สี, alignment, `set_proportional`
- **Actor / GangZone / Pickup / Menu / Class / Model**
- **NPC (54 ฟังก์ชัน + 22 events)**: สร้าง, เดิน, เล็ง/ยิง, path, playback, node
- **Config & Recording**: `config_get_as_bool`, `config_get_as_int`, `config_get_as_float`, `config_get_as_string`, `recording_start`, `recording_stop`

อ่านบทถัดไป: [06. เชิงลึก: Callbacks, Async I/O, ประสิทธิภาพ และ Production Checklist](06-advanced-best-practices.md)
