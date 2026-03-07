# omprs (Open.mp Rust SDK)

[<img alt="crates.io" src="https://img.shields.io/crates/v/omp.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/omp)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-omp-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">](https://docs.rs/omp)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/sreyas-sreelal/omprs-gdk/build.yml?branch=master&style=for-the-badge" height="20">](https://github.com/sreyas-sreelal/omprs-gdk/actions?query=branch%3Amaster)

**omprs** คือชุดเครื่องมือพัฒนา (SDK) ที่ช่วยให้คุณสามารถเขียน Gamemode แนวทางใหม่และสร้าง Components สำหรับเกม GTA San Andreas Multiplayer ผ่านแกนของ [open.mp](https://open.mp/) โดยใช้ภาษา **Rust** ที่มีความปลอดภัยสูง รวดเร็ว และทันสมัย

ด้วยประสิทธิภาพที่ครอบคลุมถึงระบบ C-API พื้นฐาน, omprs จะแปลงความซับซ้อนของ Pointer ให้กลายเป็น Struct และ Trait แบบ Rust-native ที่ใช้งานได้อย่างปลอดภัย ไร้กังวลเรื่องการชนกันของหน่วยความจำ

---

## 📦 โครงสร้างโปรเจกต์ (Structure)

ระบบอาศัยการแบ่งย่อยเป็น 3 โมดูลหลักเพื่อประสิทธิภาพการทำงานเชิงลึก:

| Crate (โมดูล) | คำอธิบายหน้าที่การทำงาน |
|---------------|-----------------------|
| `omprs` | **โมดูลสำหรับผู้ใช้หลัก (Facade)** จัดระเบียบ API ให้นักพัฒนาเข้าถึงฟังก์ชันของเกมได้อย่างง่ายดาย ไร้รอยต่อ |
| `omprs-core` | แกนระบบ (GDK) จัดการโหลด Function Pointers จาก C++, รับรองความปลอดภัยด้วย Event Loop และเชื่อมต่อ Types ต่างๆ |
| `omprs-macros`| เครื่องมือช่วยเขียนโค้ด (Procedural Macros) สร้าง FFI wrapper และ Binding ให้อัตโนมัติเบื้องหลัง |

---

## 🚀 เริ่มต้นเขียน Gamemode แรกของคุณด้วย Rust!

### ข้อกำหนดเบื้องต้น (Prerequisites)
1. ติดตั้ง **Rust** และแพ็กเกจคอมไพล์สำหรับสถาปัตยกรรมแบบ 32-bit:
   ```bash
   rustup target add i686-pc-windows-msvc   # สำหรับรันบน Windows
   rustup target add i686-unknown-linux-gnu # สำหรับรันบน Linux
   ```
2. โหลดคอมโพเนนต์ **open.mp C-API** เวอร์ชันล่าสุดได้จาก [Releases Page](https://github.com/openmultiplayer/omp-capi/releases)

---

### ขั้นตอนการสร้างโปรเจกต์
**1. สร้างโปรเจกต์ไลบรารีใหม่ด้วย Cargo**
```bash
cargo new my_first_gm --lib
cd my_first_gm
```


**2. กำหนดค่าไฟล์ `Cargo.toml`**
แจ้งให้ตัวคอมไพเลอร์รู้ว่าเราต้องการ Build ไฟล์ให้ออกมาเป็น `cdylib` (ไฟล์ `.dll` บนวินโดวส์ หรือ `.so` บนลินุกซ์)
```toml
[lib]
crate-type = ["cdylib"]
```

**3. ลงมือเขียนโค้ดเริ่มต้น (Basic Example)**
เปิดไฟล์ `src/lib.rs` ลบของเดิมทิ้งและวางโค้ดด้านล่างนี้ลงไป:
```rust
use omprs::{events::Events, main, register, types::colour::Colour};
use omprs::players::Player;

// กำหนดโครงสร้างคลาสของ Gamemode เรา
struct MyGamemode;

// เรียกใช้ Traits "Events" ให้กับคลาส เพื่อรับข้อมูล Callback จากตัวเซิร์ฟเวอร์ C++
impl Events for MyGamemode {
    
    // ทริกเกอร์เมื่อมีผู้เล่นล็อกอินเข้ามาในเซิร์ฟเวอร์
    fn on_player_connect(&mut self, player: Player) {
        let text_color = Colour::from_rgba(0x00FF00FF); // สีเขียว
        player.send_client_message(text_color, "ยินดีต้อนรับสู่เซิร์ฟเวอร์ Rust ใบใหม่!");
        
        let player_name = player.get_name();
        println!(">>> ผู้เล่น {} ได้เชื่อมต่อเข้าสู่เซิร์ฟเวอร์", player_name);
    }

    // ทริกเกอร์เมื่อผู้เล่นพิมพ์แชท
    fn on_player_text(&mut self, player: Player, message: String) -> bool {
        if message == "ping" {
            let color = Colour::from_rgba(0xFF0000FF); // สีแดง
            player.send_client_message(color, "Pong! การเชื่อมต่อของคุณปกติ");
            return false; // บล็อกไม่ให้ข้อความ ping ทะลุไปขึ้นบนแชทหลัก
        }
        true // อนุญาตให้ข้อความอื่นๆ แสดงผลบนแชทรวมตามปกติ
    }
}

// ----------------------------------------------------
// ระบบลงทะเบียน (Entry Point) ที่ทำให้ open.mp มองเห็นโค้ด
// ----------------------------------------------------
#[main]
pub fn game_main() {
    register!(MyGamemode);
}
```

**5. คอมไพล์ชิ้นงาน (Build)**
ทำการคอมไพล์โค้ดของคุณตามระบบปฏิบัติการของเซิร์ฟเวอร์เป้าหมาย:
```bash
# บน Linux
cargo +stable-i686 build --release 
#or
CC="gcc -m32" AR="gcc-ar" cargo build --release --target i686-unknown-linux-gnu 
#or
cargo build --release --target i686-unknown-linux-gnu
#or
cargo install cross
cross build --release --target i686-unknown-linux-gnu

# หรือบน Windows
cargo build --target i686-pc-windows-msvc --release
```

**5. RUN (RUN)**
ทำการคอมไพล์โค้ดของคุณตามระบบปฏิบัติการของเซิร์ฟเวอร์เป้าหมาย:
```bash
# บน Linux
cargo run --release 
# or
cargo run-server --release 

# หรือบน Windows
cargo build --target i686-pc-windows-msvc --release
```

**6. ตั้งค่า**
.cargo/config.toml

```toml
		[build]
		# เป้าหมายเริ่มต้นของ workspace คือ i686 — ทั้ง cdylib และ server binary
		target = "i686-unknown-linux-gnu"

		[target.i686-unknown-linux-gnu]
		linker = "gcc"
		rustflags = [
			"-C", "link-arg=-m32",
			"-C", "link-arg=-Wl,-rpath,$ORIGIN/components",
		]

		# CC/AR สำหรับ build ผ่าน cargo โดยตรงบน host
		# ทำให้ crate ที่ต้องการ C compiler (เช่น mimalloc) build ได้โดยไม่ต้องใช้ cross/Docker
		[env]
		CC_i686_unknown_linux_gnu = "gcc"
		CFLAGS_i686_unknown_linux_gnu = "-m32"
		AR_i686_unknown_linux_gnu = "gcc-ar"

		[alias]
		# cargo build i686 ทั้งคู่ (cdylib + server binary) แล้วรัน server (i686)
		# ไม่ต้อง override target — workspace default คือ i686 อยู่แล้ว
		run-server = "run -p gamemode --bin server"
```

**7. นำไปติดตั้งบนเซิร์ฟเวอร์**
- ลากไฟล์ `my_first_gm.dll` (หรือ `libmy_first_gm.so`) ที่ได้จากโฟลเดอร์ `target/release/`
- นำไปวางในโฟลเดอร์ `components` ของเซิร์ฟเวอร์ open.mp
- เปิดเซิร์ฟเวอร์และเชื่อมต่อเข้าเกมได้เลย!

---

## ⚡ การใช้งานแบบ Asynchronous (คู่ขนานกับเกม)
`omprs` มาพร้อมกับการรองรับ **Tokio** ในตัว ช่วยให้คุณสามารถรันคำสั่งที่ล่าช้า (เช่น รอ API, ค้นหา Database, จับเวลา) แบบคู่ขนานได้ **โดยไม่ทำให้เซิร์ฟเวอร์กระตุก** และสามารถโยนผลลัพธ์กลับมารันในเกมได้อย่างปลอดภัยผ่านฟังก์ชันพิเศษ

### 📋 กฎทองคำ (สำคัญมาก)
1. ใช้ `run_async!(async move { ... })` เพื่อกระโดดไปรันโค้ดเบื้องหลัง (Worker Thread)
2. **ห้ามเรียกใช้ API ของเกมโดยตรงข้างในนี้เด็ดขาด** (เช่น การเสกรถ, ส่งข้อความ) เพราะเอนจิ้น SA:MP ไม่ถูกสร้างมารองรับการข้าม Thread
3. เมื่อ Async ทำงานเสร็จและต้องการสั่งผลลัพธ์กลับไปที่เกม ให้ใช้ `run_on_main_thread(move || { ... })` ครอบคำสั่งเหล่านั้นเสมอ เพื่อโอนกลับมาทำที่ Thread หลักของเกมครับ

---

### 💡 ตัวอย่างการใช้งานจริง

#### 1. การดำเนินการกับ "เฉพาะบุคคล" (Target Specific User)
การหน่วงเวลาเพื่อแจกของรางวัล หรือค้นหาข้อมูลส่วนตัวจากฐานข้อมูล:
```rust
use omprs::{run_async, runtime::run_on_main_thread, events::Events, players::Player};
use omprs::types::colour::Colour;
use tokio::time::{sleep, Duration};

impl Events for MyGamemode {
    fn on_player_connect(&mut self, player: Player) {
        // [ข้อควรระวัง] ห้ามส่งตัวแปร Player ข้าม Thread เด็ดขาด
        // ให้บันทึกแค่ ID ของผู้เล่นไว้ก่อนข้ามไปทำงานกับ Async
        let player_id = player.get_id(); 
        
        run_async!(async move {
            // รอเวลา 5 วินาทีแบบเบื้องหลัง (เกมตามปกติจะไม่ค้าง คนอื่นยังยิงกันได้)
            sleep(Duration::from_secs(5)).await;
            
            // กลับเข้าสู่ Main Thread เพื่อสั่งงานตัวเกม
            run_on_main_thread(move || {
                // ต้องค้นหาตัวผู้เล่นจาก ID ใหม่อีกครั้ง ควบคู่กับการเช็คเผื่อเขาออกจากเกมไปแล้ว
                if let Some(p) = Player::from_id(player_id) {
                    p.give_money(500); 
                    p.send_client_message(Colour::from_rgba(0x00FF00FF).rgba(), "(Async) คุณได้รับเงินต้อนรับ $500!");
                }
            });
        });
    }
}
```

#### 2. การดำเนินการกับ "ผู้เล่นทั้งหมด" (Target All Users)
มักใช้เหมาะประยุกต์ใช้ทำระบบนับถอยหลังเริ่มกิจกรรม (Loop Intervals) หรือประกาศข่าวสารที่มีการพักหน่วงเวลา:
```rust
use omprs::{run_async, runtime::run_on_main_thread, events::Events, players::Player};
use omprs::core::GameTextForAll;
use tokio::time::{sleep, Duration};

impl Events for MyGamemode {
    fn on_player_text(&mut self, player: Player, message: String) -> bool {
        if message == "/countdown" {
            run_async!(async move {
                // Loop นับถอยหลังบน Background Thread
                for i in (1..=3).rev() {
                    let text = format!("~r~{}", i);
                    
                    // สั่งโชว์เลขบนหน้าจอทุกคน (สั่งจาก Main Thread เท่านั้น)
                    run_on_main_thread(move || {
                        GameTextForAll(&text, 1000, 3);
                    });
                    
                    // พัก 1 วินาทีแบบ Async
                    sleep(Duration::from_secs(1)).await;
                }

                // สิ้นสุดการนับ
                run_on_main_thread(move || {
                    GameTextForAll("~g~GO GO GO!", 2000, 3);
                });
            });
            return false;
        }
        true
    }
}
```

format check
```bash
cargo cargo fmt --all -- --check
```
and fix
```bash
cargo cargo fmt --all
```
clippy check
```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
and fix
```bash
cargo clippy --fix --workspace --all-targets --all-features --allow-dirty --allow-staged
```
