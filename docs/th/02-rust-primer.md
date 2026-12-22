# 02. ปูพื้นฐาน Rust ที่ใช้จริงสำหรับ `omprs`

บทนี้คัดเฉพาะแนวคิด Rust ที่คุณจะได้ใช้ทุกวันตอนเขียน gamemode ด้วย `omprs` เพื่อให้อ่านโค้ดตัวอย่างและลงมือเขียนได้ทันทีโดยไม่ต้องอ่านตำราทั้งเล่มก่อน

---

## 1. ตัวแปร ความเปลี่ยนแปลงค่า (`mut`) และชนิดข้อมูล

ใน Rust ตัวแปรทุกตัว **แก้ไขค่าไม่ได้ (immutable)** โดยค่าเริ่มต้น ต้องใส่ `mut` เมื่อต้องการเปลี่ยนค่า:

```rust
let max_players: i32 = 100;       // แก้ไขไม่ได้
let mut online_count: i32 = 0;    // แก้ไขได้
online_count += 1;
```

ชนิดข้อมูลที่เจอบ่อยใน open.mp:
- ตัวเลขจำนวนเต็ม: `i32`, `u32`, `u8`, `usize`
- ทศนิยม (พิกัด/เลือด/เกราะ): `f32`
- จริง/เท็จ: `bool`
- ข้อความ: `&str` (ยืมอ่านอย่างเดียว, เบา) และ `String` (เป็นเจ้าของข้อความ, แก้ไข/ขยายได้)

---

## 2. Ownership & Borrowing (หัวใจของ Rust)

- ค่าหนึ่งค่ามี **เจ้าของ (owner)** ได้ทีละ 1 ตัว
- การส่งค่าแบบยืมอ่านใช้ `&T` (ยืมอ่านพร้อมกันกี่ที่ก็ได้)
- การส่งค่าแบบยืมแก้ไขใช้ `&mut T` (ยืมแก้ไขได้ทีละ 1 ที่เท่านั้น)
- เมื่อเจ้าของออกจาก scope หน่วยความจำจะถูกคืนอัตโนมัติ (ไม่ต้องมี GC และไม่ต้อง `free` เอง)

```rust
fn greet(name: &str) {
    log::info!("Hello, {name}!");
}

let player_name = String::from("Alice");
greet(&player_name); // ยืมอ่าน ไม่เสียสิทธิ์ความเป็นเจ้าของ
greet(&player_name); // เรียกซ้ำได้
```

**ทริกเวลาใช้กับ `omprs`**: พวก handle อย่าง `Player`, `Vehicle`, `NPC`, `Object` เป็น wrapper เล็กๆ ที่อ้างถึงอ็อบเจกต์ฝั่ง open.mp คุณใช้จาก `trigger.player` ได้เลยภายใน callback/observer ของ main thread แต่อย่าส่ง handle เหล่านี้ไปใช้ตรงๆ ใน worker thread — ให้เก็บ `player_id` หรือ `SessionToken` แทน

---

## 3. `Option<T>` และ `Result<T, E>` (แทน `null` และ exception)

Rust ไม่มี `null` แบบที่เรียกแล้ว crash เงียบๆ และควร **หลีกเลี่ยง `.unwrap()`** บนเซิร์ฟเวอร์จริง:

```rust
// Option<T>: มีค่า (Some) หรือไม่มีค่า (None)
if let Some(player) = Player::from_id(player_id) {
    let _ = player.send_client_message(Colour::from_rgba(0xFFFF_FFFF), "Found you!");
} else {
    log::warn!("Player {player_id} is no longer connected");
}

// Result<T, E>: สำเร็จ (Ok) หรือผิดพลาด (Err)
match parse_amount("/pay 10 500") {
    Ok(amount) => log::info!("Paying {amount}"),
    Err(err) => log::warn!("Invalid command input: {err}"),
}
```

---

## 4. `struct`, `impl`, `enum` และ `match`

ใช้จัดกลุ่มข้อมูลและสถานะของเกมให้ชัดเจน:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Citizen,
    Police,
    Admin,
}

struct PlayerData {
    money: i32,
    role: Role,
}

impl PlayerData {
    fn new() -> Self {
        Self { money: 1_000, role: Role::Citizen }
    }

    fn can_kick(&self) -> bool {
        matches!(self.role, Role::Admin)
    }
}
```

การใช้ `match` บังคับให้คุณจัดการครบทุกกรณีของ `enum` ลดบั๊กลืมเช็กสถานะได้มาก

---

## 5. Modules (`mod`, `use`, `pub`) — แยกโค้ดให้สะอาด

แบ่งระบบเป็นไฟล์ย่อยแทนที่จะยัดทุกอย่างไว้ใน `lib.rs` ไฟล์เดียว:

```text
src/
├── lib.rs         # entry point + ลงทะเบียน plugin/observer
├── auth.rs        # ระบบเข้า-ออก / session
├── economy.rs     # ระบบเงิน / ร้านค้า
└── commands.rs    # คำสั่งแชท
```

ใน `src/lib.rs`:

```rust
mod auth;
mod economy;
mod commands;

use auth::AuthPlugin;
use economy::EconomyPlugin;
```

สิ่งใดที่จะให้ไฟล์อื่นเรียกใช้ได้ให้เติม `pub` นำหน้า (เช่น `pub struct AuthPlugin;` หรือ `pub fn init(...)`).

---

## 6. Closures (`move || { ... }`) และ Thread

ตอนส่งงานไป worker thread หรือส่งงานกลับเข้า `queue_api_call` คุณจะเจอ closure แบบ `move`:

```rust
let token = sessions().begin_session(player.get_id());

std::thread::spawn(move || {
    // ทำงานหนัก (DB / HTTP) บน worker thread
    let balance = 5_000;

    // ส่งผลกลับไปทำบน main thread ใน tick ถัดไป
    queue_api_call(Box::new(move || {
        if !sessions().is_valid(token) {
            return;
        }
        log::info!("Player {} balance = {balance}", token.player_id);
    }));
});
```

คำว่า `move` หมายถึงให้ closure **ยึดสิทธิ์ความเป็นเจ้าของ** ตัวแปรที่อ้างถึง (เช่น `token`, `balance`) เพื่อให้อยู่รอดข้าม thread และข้ามฟังก์ชันได้โดยไม่ dangling

---

## 7. `OnceLock`, `Arc`, `Mutex` (ใช้เท่าที่จำเป็น)

- **`OnceLock<T>`**: สร้างค่า global แบบปลอดภัยเพียงครั้งเดียว (นิยมใช้กับ `PlayerSessionTracker`)
- **`Arc<T>`**: นับจำนวนผู้ใช้เพื่อแชร์ข้อมูลข้าม thread
- **`Mutex<T>`**: ล็อกข้อมูลก่อนอ่าน/เขียนเมื่อแชร์ข้าม thread (อย่าถือ lock ไว้นานใน main tick!)

ใน `omprs` คุณไม่จำเป็นต้องห่อข้อมูลเกมทั่วไปด้วย `Arc<Mutex<...>>` เพราะ Bevy ECS ทำงานบน **single thread** อยู่แล้ว — เก็บเป็น Bevy `Resource` หรือ `Component` จะง่ายและเร็วกว่ามาก

อ่านบทถัดไป: [03. ปูพื้นฐาน Bevy ECS 0.18.1](03-bevy-ecs-guide.md)
