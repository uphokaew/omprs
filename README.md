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
