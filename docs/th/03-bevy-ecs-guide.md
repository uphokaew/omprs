# 03. ปูพื้นฐาน Bevy ECS 0.18.1 สำหรับ `omprs`

ถ้าคุณเคยเขียน Pawn/SA-MP มาก่อนแล้วรู้สึกงงกับคำว่า `App`, `Component`, `Resource`, `Observer`, `Query` บทนี้จะแปลทุกอย่างให้ตรงกับภาพจำของ open.mp เพื่อให้เขียน gamemode จริงได้ทันที

---

## 1. เทียบวิธีคิดจาก Pawn → Bevy ECS

| แนวคิด Pawn / open.mp | แนวคิดใน Bevy ECS (`omprs`) | ตัวอย่าง |
|---|---|---|
| ตัวแปร global (`new gServerTax;`) | **`Resource`** | `#[derive(Resource)] struct ServerSettings { tax_rate: f32 }` |
| อาร์เรย์ข้อมูลผู้เล่น (`new pMoney[MAX_PLAYERS];`) | **`Component`** ผูกกับ **`Entity`** | `#[derive(Component)] struct Money(i32);` |
| ID ของผู้เล่น/รถในระบบของเรา | **`Entity`** | เอนทิตีที่แทนผู้เล่นหนึ่งคน รถหนึ่งคัน หรือระบบหนึ่งตัว |
| `public OnPlayerConnect(playerid)` | **`Observer`** รับ `On<PlayerConnectEvent>` | `app.add_observer(on_player_connect);` |
| `SetTimer("UpdateHUD", 1000, true)` | **`System`** ใน `Update` หรือ `Resource` นับเวลา | `app.add_systems(Update, update_hud);` |
| include / module แยกไฟล์ (`y_hooks`) | **`Plugin`** | `app.add_plugins((AuthPlugin, EconomyPlugin));` |

---

## 2. องค์ประกอบหลักทั้ง 6 ตัว

### 2.1 `App` — กล่องรวมทั้ง gamemode
เป็นจุดศูนย์กลางที่เราลงทะเบียน `Resource`, `Observer`, `System` และ `Plugin` จากนั้นส่งให้ `register_app(app)` ตอนเซิร์ฟเวอร์เริ่ม:

```rust
use bevy_app::App;
use omprs::prelude::*;

let mut app = App::new();
app.insert_resource(BevyTickConfig::from_millis(0));
app.add_observer(on_player_connect);
register_app(app);
```

### 2.2 `Component` — ข้อมูลที่แปะอยู่กับสิ่งหนึ่งสิ่งใด
```rust
use bevy_ecs::prelude::*;

#[derive(Component)]
struct PlayerId(i32);

#[derive(Component)]
struct Money(i32);

#[derive(Component)]
struct LoggedIn; // marker component ไม่ต้องมีข้อมูลข้างใน
```

### 2.3 `Resource` — ข้อมูลกลางของทั้งเซิร์ฟเวอร์
```rust
#[derive(Resource, Default)]
struct ServerStats {
    total_joins: u64,
}
```
เพิ่มเข้า `App` ด้วย `app.init_resource::<ServerStats>()` หรือ `app.insert_resource(...)`

### 2.4 `Observer` (`On<Event>`) — ตัวรับ Event จาก open.mp
ใน `omprs` เหตุการณ์จาก open.mp ทั้ง 91 ตัว (เช่น `PlayerConnectEvent`, `PlayerCommandTextEvent`, `NpcCreateEvent`, `TickEvent`) ถูกส่งเข้ามาเป็น Bevy Event ที่รับด้วย `Observer`:

```rust
fn on_player_connect(trigger: On<PlayerConnectEvent>, mut stats: ResMut<ServerStats>) {
    stats.total_joins += 1;
    let player = trigger.player;
    log::info!("Player {} joined (total joins = {})", player.get_id(), stats.total_joins);
}
```

### 2.5 `Commands` & `Query` — สร้าง ลบ และค้นหาข้อมูล
- `Commands`: ใช้สร้าง (`spawn`), ลบ (`despawn`), หรือเพิ่ม/ถอด `Component`
- `Query`: ใช้ค้นหาทุก `Entity` ที่มีชุด `Component` ตามต้องการ

```rust
fn on_player_connect_spawn(trigger: On<PlayerConnectEvent>, mut commands: Commands) {
    commands.spawn((
        trigger.player,                 // handle ของ open.mp ก็เป็น Component ได้!
        PlayerId(trigger.player.get_id()),
        Money(1_000),
    ));
}

fn payday_system(mut query: Query<(&PlayerId, &mut Money), With<LoggedIn>>) {
    for (pid, mut money) in &mut query {
        money.0 += 500;
        log::debug!("Payday +500 for player {} (now {})", pid.0, money.0);
    }
}
```

### 2.6 `Plugin` — แพ็กฟีเจอร์เป็นก้อนแยกกันชัดเจน
```rust
use bevy_app::{App, Plugin};

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EconomyConfig>()
            .add_observer(on_connect_init_money)
            .add_observer(on_money_command);
    }
}
```
ทำให้ใน `src/lib.rs` อ่านง่ายมาก:
```rust
app.add_plugins((AuthPlugin, EconomyPlugin, AdminPlugin));
```

---

## 3. `EventReturn` — การส่งค่ากลับไปยัง open.mp

บาง callback ต้องการค่ากลับ (`bool`) เพื่อบอก open.mp ว่าจะอนุญาตหรือหยุดการทำงานเริ่มต้น:

```rust
fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    if trigger.message == "/ping" {
        let _ = trigger.player.send_client_message(Colour::from_rgba(0xFFFF_FFFF), "Pong!");
        trigger.handled.set(true); // บอก open.mp ว่าคำสั่งนี้จัดการแล้ว
    }
}
```

`EventReturn<T>` ใช้ `Arc<Mutex<T>>` ภายใน ดังนั้นเมื่อมี **หลาย observer** รับ event เดียวกัน ค่าที่ observer ตัวใดตัวหนึ่ง `set(...)` จะแชร์กลับไปยัง open.mp ทันที

---

## 4. ข้อควรระวังสำคัญเมื่อใช้ Bevy ECS กับ `omprs`

1. **`default-features = false`**: ใน `Cargo.toml` ของ gamemode ให้ใช้ `bevy_app` และ `bevy_ecs` แบบ `default-features = false` เพื่อคงโหมด single-thread ให้เข้ากับ open.mp
2. **อย่าดึง `Player` / `Vehicle` handle ไปใช้ใน thread อื่น**: หากต้องทำ I/O หนักๆ ให้ใช้ `player_id` หรือ `SessionToken` แล้วค่อยกลับมาใช้ handle บน main thread ผ่าน `queue_api_call`
3. **เคลียร์ Entity เมื่อผู้เล่นออก**: ตอน `PlayerDisconnectEvent` ควรลบ Entity ของผู้เล่นนั้นออก เพื่อไม่ให้ข้อมูลค้างหรือไปชนกับคนถัดไปที่ได้ `player_id` เดิม
4. **ตั้งค่า `BevyTickConfig`**: หากระบบ `Update` ของคุณไม่จำเป็นต้องวิ่งทุก tick (เช่น เช็กเศรษฐกิจ/เวลาเล่น) ใช้ `BevyTickConfig::from_millis(50)` หรือ `100` เพื่อลดภาระ CPU (แต่ event observers จะยังทำงานทันทีตาม open.mp callback)

อ่านบทถัดไป: [04. เริ่มต้นสร้างโปรเจค ติดตั้ง Build และ Deploy ลง Server](04-getting-started.md)
