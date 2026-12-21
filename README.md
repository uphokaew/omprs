# omprs (open.mp Bevy Rust SDK)

**omprs** คือชุดเครื่องมือพัฒนา (SDK) ที่ช่วยให้คุณสามารถเขียน Gamemode สำหรับเกม GTA San Andreas Multiplayer (SA-MP) และเซิร์ฟเวอร์ [open.mp](https://open.mp/) ได้เต็มรูปแบบด้วยระบบ **Bevy 0.18.1** และภาษา **Rust** ที่มีความปลอดภัยสูง รวดเร็ว และไม่มีการใช้พอยน์เตอร์ที่ไม่ปลอดภัย (`unsafe`) ในพื้นที่โค้ดของฝั่งผู้พัฒนา

---

## ⚡ คุณสมบัติหลัก (Key Features)

* **Bevy ECS Integration**: พัฒนาเกมโหมดในสไตล์ Bevy ดั่งเดิมโดยใช้งานระบบ Entities, Components, Systems, Resources และ Observers ได้เต็มระบบ
* **73 Safe Bevy Events**: เชื่อมโยง Callback ทั้งหมด 73 เหตุการณ์ของเซิร์ฟเวอร์ C++ เข้าสู่ระบบ Bevy Event/Observer อย่างสมบูรณ์แบบ
* **Safe Interior Mutability**: ใช้โครงสร้าง `Rc<Cell<bool>>` แทนการใช้ดิบพอยน์เตอร์ (`*mut bool`) ในเหตุการณ์ที่ต้องส่งค่าความจริงกลับไปบอกเซิร์ฟเวอร์ ช่วยรับประกันความปลอดภัยของหน่วยความจำระดับสูง (Memory Safety)
* **Single-threaded Optimization**: ออกแบบมาสำหรับลูปการทำงานแบบเทรดเดี่ยว (Single-threaded Execution Model) ของ C++ Core (`Icore`) โดยปราศจาก overhead ของระบบ atomic หรือการชนกันของเธรด

---

## 📦 โครงสร้างโมดูล (SDK Structure)

| Crate (โมดูล) | คำอธิบายหน้าที่การทำงาน |
|---------------|-----------------------|
| `omprs` | **โมดูลสำหรับผู้ใช้หลัก (Facade)** จัดระเบียบ API นำออก Bevy Events และ Re-export Bevy crates ที่จำเป็น (`bevy_app`, `bevy_ecs`, `bevy_log`) |
| `omprs-core` | แกนระบบ (GDK) จัดการโหลด Function Pointers จาก C++ บันทึก Bevy App เข้ากับ Global Runtime และเป็นสะพานส่งผ่าน Callback |
| `omprs-macros`| Procedural Macros สำหรับสร้าง Entry Point (`#[main]`) เพื่อเชื่อมต่อ API เซิร์ฟเวอร์ |

---

## 🚀 เริ่มต้นเขียน Bevy Gamemode แรกของคุณด้วย Rust

### 1. โครงสร้างไฟล์แนะนำ (Modern Rust Module Structure)
แนะนำให้เขียนแยกไฟล์ออกเป็นสัดส่วนชัดเจนโดยไม่มีการใช้ไฟล์โบราณแบบ `mod.rs`:

* `src/lib.rs` -> จัดการโมดูลย่อยและกำหนดจุดเริ่มต้นของ Gamemode
* `src/components.rs` -> สำหรับนิยาม Bevy ECS Components (เช่น ข้อมูลผู้เล่น)
* `src/plugins.rs` -> บันทึกปลั๊กอินและ Observers ที่คอยดักจับ Events ต่างๆ ของตัวเกม

---

### 2. ตัวอย่างการเขียนโค้ด

#### 📄 `src/components.rs`
```rust
use bevy_ecs::component::Component;

#[derive(Component, Debug)]
pub struct PlayerInfo {
    pub name: String,
    pub score: i32,
}
```

#### 📄 `src/plugins.rs`
```rust
use crate::components::PlayerInfo;
use omprs::bevy_app::{App, Plugin};
use omprs::bevy_ecs::prelude::*;
use omprs::bevy_log::info;
use omprs::{
    Colour, PlayerConnectEvent, PlayerSpawnEvent, PlayerCommandTextEvent
};

pub struct CoreGamemodePlugin;

impl Plugin for CoreGamemodePlugin {
    fn build(&self, app: &mut App) {
        // ลงทะเบียนระบบ Observer รับฟังเหตุการณ์ต่างๆ
        app.add_observer(on_player_connect);
        app.add_observer(on_player_spawn);
        app.add_observer(on_player_command);
    }
}

fn on_player_connect(trigger: On<PlayerConnectEvent>, mut commands: Commands) {
    let name = trigger.player.get_name();
    info!("ผู้เล่นเชื่อมต่อเข้าเกม: {}", name);

    // เสก Entity ผู้เล่นเข้า Bevy World
    commands.spawn(PlayerInfo {
        name,
        score: 0,
    });
}

fn on_player_spawn(trigger: On<PlayerSpawnEvent>) {
    let welcome_color = Colour::from_rgb(0, 255, 0); // สีเขียว
    let _ = trigger.player.send_client_message(welcome_color, "ยินดีต้อนรับเข้าสู่ Bevy Gamemode!");
}

fn on_player_command(trigger: On<PlayerCommandTextEvent>) {
    let player = &trigger.player;
    if trigger.message == "/help" {
        let help_color = Colour::from_rgb(255, 255, 0); // สีเหลือง
        let _ = player.send_client_message(help_color, "คำสั่งที่มี: /help");
        
        // แก้ไขค่าการตอบกลับผ่าน Cell API อย่างปลอดภัย ไร้ unsafe
        trigger.handled.set(true); 
    }
}
```

#### 📄 `src/lib.rs`
```rust
pub mod components;
pub mod plugins;

use omprs::bevy_app::App;
use omprs::bevy_log::LogPlugin;
use omprs::{main, register_app};
use plugins::CoreGamemodePlugin;

#[main(name = "My Bevy Gamemode", version = (1, 0, 0, 0))]
fn main() {
    let mut app = App::new();

    // ติดตั้ง Log และปลั๊กอินเกมโหมดหลัก
    app.add_plugins(LogPlugin::default());
    app.add_plugins(CoreGamemodePlugin);

    // ลงทะเบียนแอป ระบบ GDK จะผูกเหตุการณ์ callbacks ให้อัตโนมัติเบื้องหลัง
    register_app(app);
}
```

---

## 🛠️ การคอมไพล์และติดตั้ง (Build & Deployment)

**1. กำหนดเป้าหมาย (Target) ให้เป็น 32-bit (i686)**
เพิ่ม Target ใน Rust:
```bash
rustup target add i686-unknown-linux-gnu # สำหรับเซิร์ฟเวอร์ Linux
```

**2. คอมไพล์ชิ้นงานในโหมด Release**
```bash
cargo build --release --target i686-unknown-linux-gnu
```

**3. ติดตั้งบนเซิร์ฟเวอร์**
* ทำการคัดลอกไฟล์ `.so` ที่ได้จากโฟลเดอร์ `target/i686-unknown-linux-gnu/release/libgamemode.so` ไปเก็บที่โฟลเดอร์ `components/` ของเซิร์ฟเวอร์จริง
* ทำการเปิดไฟล์รันไทม์เซิร์ฟเวอร์ตามปกติ

---

## ⚡ การเพิ่มประสิทธิภาพตรรกะแบบซิงโครนัส (High-Performance Synchronous Execution)

เพื่อให้สอดคล้องกับลักษณะการทำงานแบบ Single-Threaded ของเอนจินเกมหลักของ open.mp การเขียนโค้ดแบบ Synchronous ที่รวดเร็วและใช้หน่วยความจำน้อยที่สุดจึงเป็นเรื่องสำคัญ ระบบนี้ได้ถูกปรับแต่งในระดับโครงสร้างเพื่อรองรับเป้าหมายดังกล่าว ดังนี้:

### 1. การปรับแต่งฝั่งโครงสร้างระบบและคอมไพเลอร์ (Low-Footprint Optimizations)

*   **ตัวจัดสรรหน่วยความจำความเร็วสูง (`mimalloc`)**: 
    ระบบถูกกำหนดให้ใช้ `mimalloc` เป็น `global_allocator` แทนระบบจัดการเริ่มต้นของระบบปฏิบัติการ (glibc malloc) เพื่อเพิ่มความเร็วในการทำ FFI String Conversion และการสร้าง Component ใน Bevy โดยมีอัตราการจัดสรรและคืนพื้นที่หน่วยความจำที่คงที่และเร็วมาก ช่วยลดปัญหา Heap Fragmentation ตลอดระยะเวลาการรันเซิร์ฟเวอร์
*   **การคอมไพล์ Bevy แบบ Single-Threaded**: 
    เราตั้งค่าการปิดใช้งานฟีเจอร์ Multi-threading ใน Bevy (`default-features = false` บน `bevy_app`, `bevy_ecs`) เพื่อถอนมัลติเธรดดิ้งส่วนเกินออกไป ทำให้ Bevy ทำการรันระบบตรรกะทั้งหมดบนเธรดหลักแบบเรียงลำดับ ช่วยประหยัดทรัพยากร CPU และลด Overhead ของการสลับสลับขอบเขตการรัน (Context Switching) ลงเหลือศูนย์
*   **โปรไฟล์คอมไพล์คอมเพรสไบนารี**: 
    เปิดใช้ `strip = true` (ตัดสัญลักษณ์ Debug ออกทั้งหมด), `panic = "abort"` (ยกเลิก stack unwinding) และ `lto = "fat"` (Link-Time Optimization) เพื่อลดขนาดไฟล์ `.so` / `.dll` ให้มีขนาดเล็กที่สุด และรีดความเร็วในการทำงาน (Execution Speed) ระดับดิบสูงสุด

---

### 2. แนวทางปฏิบัติที่ดีที่สุดในการเขียน Sync Code (Sync Code Best Practices)

เพื่อรักษาระดับอัตรา Tick Rate (เฟรมเรต) ของเซิร์ฟเวอร์ให้อยู่ในระดับ 100 FPS เสมอ มีแนวทางปฏิบัตดังนี้:

#### ก. หลีกเลี่ยงการจองหน่วยความจำซ้ำซ้อนในลูป (String Allocation Prevention)
เนื่องจาก FFI String conversion มีการแปลงการทำงานข้ามระบบ ให้ใช้การเก็บแคชชื่อผู้เล่น หรือเช็คสถานะการจองหน่วยความจำก่อนเรียกใช้คำสั่ง GDK เสมอ

```rust
// ❌ ตัวอย่างการเขียนที่ไม่ดี (เกิด String Allocation ทุกติ๊กเวลา)
fn inefficient_tick_system(query: Query<&PlayerInfo>) {
    for player_info in query.iter() {
        // มีการสร้าง String ใหม่เพื่อส่งให้ GDK ทุกเฟรม
        log(&format!("Player {} is online", player_info.name)); 
    }
}

//  ตัวอย่างการเขียนที่ดี (ใช้การตรวจสอบสถานะการอัปเดต)
fn efficient_tick_system(query: Query<&PlayerInfo, Changed<PlayerInfo>>) {
    // ระบบจะทำงานเฉพาะเมื่อข้อมูล PlayerInfo เปลี่ยนแปลงเท่านั้น
    for player_info in query.iter() {
        log(&format!("Player {} status changed", player_info.name));
    }
}
```

#### ข. ใช้ประโยชน์จากระบบระบุการอัปเดตของ Bevy (Change Detection)
แทนที่ระบบจะประมวลผลตรรกะในทุก ๆ เฟรม ให้ใช้ `Changed<T>` หรือ `Added<T>` ใน Query พารามิเตอร์เพื่อให้ตรรกะทำงานเฉพาะเมื่อจำเป็นเท่านั้น วิธีนี้สามารถลดการใช้เวลาประมวลผลต่อติ๊ก (Frame Time) ลงได้มากกว่า 90%

```rust
fn update_player_scoreboard(
    mut query: Query<(&PlayerInfo, &mut PlayerScore), Changed<PlayerScore>>
) {
    for (info, mut score) in query.iter_mut() {
        // รันคำสั่งเฉพาะตอนที่คะแนนมีการอัปเดตจริงๆ เท่านั้น
        set_player_score(info.player_id, score.value);
    }
}
```

#### ค. ทำ Local Cache ใน Bevy Resources
หลีกเลี่ยงการ Query ข้อมูลขนาดใหญ่จากฐานข้อมูลบ่อยครั้งในลูปหลัก ให้ดึงข้อมูลมาเก็บไว้ใน Bevy `Resource` ตอนที่เซิร์ฟเวอร์เปิดใช้งาน และทำการดึงผ่าน Resource นั้นแทนการทำ I/O บ่อย ๆ ครับ

```rust
#[derive(Resource)]
pub struct ServerConfigCache {
    pub max_players: i32,
    pub server_name: String,
}
```

---

## 💎 แนวทางปฏิบัติที่ดีที่สุดเชิงสถาปัตยกรรม (Architectural Best Practices)

เพื่อพัฒนาเกมโหมดของคุณให้รันได้มีประสิทธิภาพและปลอดภัยสูงสุดบนโครงสร้าง Bevy ECS ซิงโครนัส ขอแนะนำให้ปฏิบัติตามแนวทางการออกแบบดังต่อไปนี้:

### 1. การจัดกลุ่มข้อมูลตัวละคร (Component Grouping & Archetype Minimization)

ในระบบ Bevy ECS การสร้าง Component ยิบย่อยเกินไปสำหรับข้อมูลที่มักอัปเดตหรือเรียกอ่านพร้อมกัน (เช่น การแยก Component สำหรับเงิน, คะแนน, ระดับเลเวล) จะบังคับให้ Bevy ต้องสร้างตารางจำลองหน่วยความจำแยกส่วนขึ้นมาเรียกว่า **Archetypes** ซึ่งจะทำให้ CPU เกิด Cache-miss และใช้พลังงานประมวลผลสูงขึ้นเมื่อวนลูปตรวจจับตารางจำนวนมาก

**แนวทางที่ถูกต้อง:** ให้รวบรวมตัวแปรสถานะที่เกี่ยวเนื่องกันไว้ใน Component หลักเพียงโครงสร้างเดียว เพื่อรักษาความต่อเนื่องในหน่วยความจำบล็อกเดียวกัน (Data Locality) และลดจำนวน Archetypes

```rust
// ❌ รูปแบบที่ไม่ดี (ทำให้ตาราง Archetype ในหน่วยความจำแตกแยก)
commands.spawn((
    Player,
    MoneyComponent(100),
    ScoreComponent(10),
    LevelComponent(1),
));

//  รูปแบบที่ดีที่สุด (รวบรวมข้อมูลให้อยู่ในบล็อกหน่วยความจำแถวเดียวกัน)
#[derive(Component)]
pub struct PlayerStats {
    pub money: i32,
    pub score: i32,
    pub level: i32,
    pub faction_id: u32,
}

commands.spawn((Player, PlayerStats {
    money: 100,
    score: 10,
    level: 1,
    faction_id: 0,
}));
```

---

### 2. การแยกความถี่การรันของแต่ละระบบย่อย (System Interval Throttling)

แม้ว่าเราจะควบคุมความถี่ลูปอัปเดตหลักของ Bevy App ไว้ที่ 20Hz (รันระบบทุก ๆ 50ms) แล้ว แต่ในความเป็นจริงมีระบบย่อยจุกจิกจำนวนมากที่ไม่จำเป็นต้องประมวลผลในทุก ๆ 50ms (เช่น การเซฟข้อมูลผู้เล่น, การลดค่าความหิว, หรือการหมุนรอบเวลาสภาพอากาศ) การรันระบบเหล่านี้ถี่เกินไปจะก่อให้เกิดภาระงาน CPU เปล่าประโยชน์

**แนวทางที่ถูกต้อง:** ใช้ตัวกรองคำสั่งเวลา `run_if(on_timer(...))` ของ Bevy เพื่อแยกความถี่ระบบต่าง ๆ ให้เหมาะสม:

```rust
use std::time::Duration;
use bevy_ecs::schedule::common_conditions::on_timer;

fn build(&self, app: &mut App) {
    app.add_systems(
        Update,
        (
            // ระบบ 1: รันทุก 50ms (ตามเฟรมติ๊กของ Bevy) เหมาะสำหรับลอจิกความเร็วสูง
            fast_game_logic_system,

            // ระบบ 2: รันทุกๆ 1 วินาที (เหมาะสำหรับการตรวจสอบสถานะหรือจับเวลาบัฟ)
            check_buff_timers_system.run_if(on_timer(Duration::from_secs(1))),

            // ระบบ 3: รันทุกๆ 1 นาที (เหมาะสำหรับการลดหลั่นระดับความหิว/กระหาย)
            hunger_decay_system.run_if(on_timer(Duration::from_secs(60))),

            // ระบบ 4: รันทุกๆ 5 นาที (เหมาะสำหรับการสั่ง Auto-Save ข้อมูลลงฐานข้อมูลอย่างปลอดภัย)
            database_autosave_system.run_if(on_timer(Duration::from_secs(300))),
        )
    );
}
```

---

### 3. การแคชข้อมูลผู้เล่นถาวร (FFI Caching & Allocation Prevention)

การเรียกใช้ฟังก์ชันสอบถามข้อมูลสตริงจาก open.mp เอนจินโดยตรงผ่าน GDK (เช่น `player.get_name()` หรือ `player.get_ip()`) ในลูปประมวลผลหลัก จะบังคับให้ Rust ต้องทำงานข้ามภาษา (FFI Call) และสั่งให้ระบบจัดสรรหน่วยความจำจองพื้นที่บน Heap ใหม่เพื่อเก็บ String นั้นเสมอ ส่งผลให้ความเร็วโดยรวมลดลงเรื่อย ๆ

**แนวทางที่ถูกต้อง:** ให้ทำการสอบถามข้อมูลของฟังก์ชันเหล่านี้**เพียงครั้งเดียว**เมื่อผู้เล่นเชื่อมต่อเข้าเซิร์ฟเวอร์ จากนั้นจัดเก็บค่าไว้ใน Component ของผู้เล่นคนนั้นบน Bevy ECS และเรียกใช้สตริงนั้นจาก Bevy เสมอแทนการสั่ง GDK FFI ซ้ำซาก

```rust
// กำหนดโครงสร้างแคชข้อมูลสำหรับผู้เล่น
#[derive(Component)]
pub struct CachedPlayerProfile {
    pub name: String,
    pub ip_address: String,
}

// สอบถามผ่าน FFI เพียงครั้งเดียวตอนเข้าเซิร์ฟเวอร์
fn on_player_connect(trigger: On<PlayerConnectEvent>, mut commands: Commands) {
    let player = trigger.player;
    
    // สอบถามและ Allocate ข้อมูลเพียงรอบเดียว
    let cached_profile = CachedPlayerProfile {
        name: player.get_name(),
        ip_address: player.get_ip(),
    };

    commands.spawn((player, cached_profile));
}

// ในระบบอื่นให้เรียกใช้งานข้อมูลจาก Bevy memory โดยตรง (ไม่ต้อง FFI)
fn welcome_player_system(query: Query<(&Player, &CachedPlayerProfile), Added<CachedPlayerProfile>>) {
    for (player, profile) in query.iter() {
        // ดึงจากหน่วยความจำ Rust โดยตรง มีประสิทธิภาพสูงและไม่มี Heap allocations เพิ่มเติม
        log(&format!("ยินดีต้อนรับผู้เล่น {} (IP: {})", profile.name, profile.ip_address));
    }
}
```

#### การเคลียร์หน่วยความจำแคชเมื่อผู้เล่นตัดการเชื่อมต่อ (Cache & Entity Cleanup on Disconnect)

> [!IMPORTANT]
> หากไม่มีการทำความสะอาดแคชเมื่อผู้เล่นออก (Disconnect) ข้อมูล Entity และ Component เก่าจะยังค้างอยู่ใน Bevy World ซึ่งทำให้เกิด **Memory Leak** และยังอาจเกิดความสับสนเมื่อผู้เล่นคนใหม่เข้าเซิร์ฟเวอร์มาแล้วได้รับ ID ซ้ำกับตัวแปรเดิม (ทำให้ดึงแคชผู้เล่นคนเก่ามาใช้ผิดพลาด)

**แนวทางการเคลียร์ข้อมูลเมื่อออกเกม:** ลงทะเบียนดักจับ `PlayerDisconnectEvent` แล้วค้นหา Entity ที่มี `Player` และทำการ `.despawn()` ทันที:

```rust
fn on_player_disconnect(
    trigger: On<PlayerDisconnectEvent>,
    mut commands: Commands,
    query: Query<(Entity, &Player)>,
) {
    let disconnect_player = trigger.player;
    
    // วนลูปค้นหา Entity ที่มี ID เดียวกันกับผู้เล่นที่ตัดการเชื่อมต่อ
    for (entity, player) in query.iter() {
        if player.get_id() == disconnect_player.get_id() {
            // ลบ Entity และแคช Component ทั้งหมดออกจาก Bevy World เพื่อคืนพื้นที่หน่วยความจำ
            commands.entity(entity).despawn();
            info!("เคลียร์ข้อมูลผู้เล่น ID {} สำเร็จ", disconnect_player.get_id());
            break;
        }
    }
}
```

และอย่าลืมลงทะเบียน Observer ใน Plugin หลักของคุณ:
```rust
fn build(&self, app: &mut App) {
    app.add_observer(on_player_connect)
       .add_observer(on_player_disconnect);
}
```

---

### 4. การทำงาน I/O หนัก ๆ และ HTTP GET API แบบไม่บล็อก Tick (Non-Blocking Heavy I/O)

เนื่องจากลูปหลักของ `open.mp` และ Bevy ใน `omprs` ทำงานแบบ **Single-Thread** หากเรียก HTTP GET, Database Query, หรืออ่าน/เขียนไฟล์ขนาดใหญ่โดยตรงใน Observer หรือ System จะทำให้ทั้งเซิร์ฟเวอร์ค้าง (Tick ตก)

> [!WARNING]
> **กฎเหล็ก:** ห้ามเรียกฟังก์ชัน FFI ของ `omprs` (เช่น `player.get_name()`, `player.get_ip()`, `player.send_client_message()`) หรือถือ handle (`Player`, `Vehicle`, `Object` ฯลฯ) ข้ามไปใช้ใน Worker Thread โดยตรง
> ให้ **อ่านและคัดลอกข้อมูลที่จำเป็นบน Main Thread ก่อน** (เช่น `player_id`, `Entity`, `session_token`, `String`) แล้วส่งเฉพาะข้อมูลปกติไปให้ Worker Thread ทำงาน

#### แนวทางที่ 1: ใช้ `std::thread::spawn` คู่กับ `omprs::queue_api_call` (เหมาะกับงานที่นาน ๆ ทำที)

ส่งงาน I/O ไปรันบน Worker Thread แล้วส่งผลลัพธ์กลับมาทำงานบน Main Thread ผ่าน `queue_api_call` ซึ่ง `OMPRS_OnTick` จะดึงไปรันให้อัตโนมัติ

> [!IMPORTANT]
> ควรเก็บ `session_id` / `token` (หรือ `Entity`) ไว้ตรวจสอบเสมอ เพราะระหว่างที่รอ API ตอบกลับ ผู้เล่นอาจออกเกมแล้วมีผู้เล่นใหม่เข้ามาใช้ `player_id` เดิมซ้ำ

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use omprs::{Colour, Player, queue_api_call};
use omprs::bevy_ecs::prelude::*;
use omprs::PlayerCommandTextEvent;

static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

#[derive(Component)]
pub struct PlayerSession {
    pub player_id: i32,
    pub token: u64,
}

// ใช้ใน Bevy Resource เก็บ token ปัจจุบันของแต่ละ slot เพื่อตรวจตอน callback กลับมา
#[derive(Resource, Default)]
pub struct ActiveSessions {
    pub tokens: std::collections::HashMap<i32, u64>,
}

fn on_player_command(
    trigger: On<PlayerCommandTextEvent>,
    sessions: Res<ActiveSessions>,
) {
    if trigger.message == "/profile" {
        // 1. อ่านข้อมูลที่ต้องใช้บน Main Thread เท่านั้น (ไม่ส่ง Player handle ข้ามเธรด)
        let player_id = trigger.player.get_id();
        let name = trigger.player.get_name();
        let Some(&expected_token) = sessions.tokens.get(&player_id) else {
            return;
        };

        let _ = trigger
            .player
            .send_client_message(Colour::from_rgb(200, 200, 200), "กำลังดึงข้อมูล...");
        trigger.handled.set(true);

        // 2. ทำงาน I/O / HTTP GET บน Worker Thread (ไม่บล็อกเซิร์ฟเวอร์)
        std::thread::spawn(move || {
            // ตัวอย่าง: เรียก HTTP GET ด้วยไลบรารีของฝั่ง gamemode เช่น ureq / reqwest
            let result_text = fetch_profile_blocking(&name);

            // 3. ส่งผลลัพธ์กลับไปทำงานบน Main Thread ในรอบ onTick ถัดไป
            queue_api_call(Box::new(move || {
                // ตรวจสอบอีกครั้งว่าผู้เล่นคนเดิมยังออนไลน์อยู่ (กัน slot ID ซ้ำ)
                let still_same_player = omprs::BEVY_APP.with_borrow(|app_opt| {
                    app_opt
                        .as_ref()
                        .and_then(|app| app.world().get_resource::<ActiveSessions>())
                        .and_then(|s| s.tokens.get(&player_id))
                        .is_some_and(|&t| t == expected_token)
                });

                if !still_same_player {
                    return;
                }

                if let Some(player) = Player::from_id(player_id) {
                    let _ = player.send_client_message(
                        Colour::from_rgb(0, 255, 0),
                        &format!("ผลลัพธ์ API: {result_text}"),
                    );
                }
            }));
        });
    }
}

fn fetch_profile_blocking(name: &str) -> String {
    // ใส่โค้ดเรียก API จริงของคุณที่นี่ (ทำงานใน Worker Thread จึงไม่ทำให้ Tick ตก)
    format!("profile({name})")
}
```

#### แนวทางที่ 2: ใช้ `std::sync::mpsc::channel` + Bevy System จำกัดจำนวนต่อ Tick (แนะนำสำหรับ I/O ปริมาณมาก)

ข้อดีเหนือ `queue_api_call` คือคุณสามารถ **จำกัดจำนวนผลลัพธ์ที่ประมวลผลต่อ 1 Tick** ได้เอง (เช่นไม่เกิน 32 รายการ/ติ๊ก) ป้องกันเฟรมกระตุกเวลาผลลัพธ์ API ไหลกลับมาพร้อมกันจำนวนมาก

```rust
use std::sync::{Mutex, mpsc};
use omprs::{Colour, Player};
use omprs::bevy_app::{App, Plugin};
use omprs::bevy_ecs::prelude::*;

pub struct ApiResult {
    pub player_id: i32,
    pub session_token: u64,
    pub payload: String,
}

#[derive(Resource)]
pub struct ApiBridge {
    pub tx: mpsc::Sender<ApiResult>,
    pub rx: Mutex<mpsc::Receiver<ApiResult>>,
}

impl Default for ApiBridge {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx: Mutex::new(rx),
        }
    }
}

pub struct AsyncApiPlugin;

impl Plugin for AsyncApiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ApiBridge>()
            .add_systems(Update, drain_api_results);
    }
}

// จำกัดงานสูงสุดต่อ Tick เพื่อไม่ให้ Tick ตกเมื่อ API ตอบกลับพร้อมกันจำนวนมาก
const MAX_RESULTS_PER_TICK: usize = 32;

fn drain_api_results(
    bridge: Res<ApiBridge>,
    sessions: Res<ActiveSessions>,
) {
    let Ok(rx) = bridge.rx.lock() else {
        return;
    };

    for _ in 0..MAX_RESULTS_PER_TICK {
        let Ok(res) = rx.try_recv() else {
            break;
        };

        // ตรวจ token ก่อนนำผลลัพธ์ไปอัปเดตเกมหรือส่งข้อความ
        if sessions.tokens.get(&res.player_id) != Some(&res.session_token) {
            continue;
        }

        if let Some(player) = Player::from_id(res.player_id) {
            let _ = player.send_client_message(
                Colour::from_rgb(0, 255, 255),
                &res.payload,
            );
        }
    }
}

// ตัวอย่างตอนสั่งยิงงานจาก Observer (รับ `bridge: Res<ApiBridge>`):
fn dispatch_get_api(tx: mpsc::Sender<ApiResult>, player_id: i32, session_token: u64) {
    std::thread::spawn(move || {
        // ทำ HTTP GET / DB Query หนัก ๆ บน Worker Thread
        let payload = "ข้อมูลจาก API".to_string();
        let _ = tx.send(ApiResult {
            player_id,
            session_token,
            payload,
        });
    });
}
```

#### หมายเหตุการใช้งานร่วมกับ `tokio` / HTTP Client
* ตัว SDK `omprs` ไม่ผูกติดกับ async runtime ตัวใด คุณสามารถเพิ่ม `tokio`, `reqwest`, `ureq`, หรือ `sqlx` ใน `Cargo.toml` ของโปรเจกต์ **gamemode** เองได้
* หากใช้ `tokio` ให้สร้าง runtime ไว้ใน `Resource` (หรือ thread pool แยก) แล้วยิง `runtime.spawn(...)` จาก Main Thread จากนั้นส่งผลลัพธ์กลับผ่าน `mpsc::Sender` หรือ `queue_api_call` ตามตัวอย่างข้างต้น
* การเรียก `log::info!` / `log::error!` จาก Worker Thread ผ่าน `OmpLogger` ปลอดภัยแล้ว เพราะระบบจะส่งข้อความเข้า `queue_api_call` ไปรัน `Core_Log` บน Main Thread ให้อัตโนมัติ
