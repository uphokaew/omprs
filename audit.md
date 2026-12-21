# รายงานการตรวจสอบ `omprs` (Audit Report)

รายงานนี้ตรวจสอบแบบ Static Audit ใน 3 หัวข้อ: ความปลอดภัย, ความถูกต้อง, และระเบียบไฟล์ตามมาตรฐานการสร้าง Rust crate
ไม่มีการแก้ไขไฟล์ซอร์สโค้ดใด ๆ
เครื่องนี้ไม่ได้ติดตั้ง target `i686-unknown-linux-gnu` ดังนั้นรายงานนี้จึงไม่มีผลจากคอมไพเลอร์

---

## 1. ความปลอดภัยและความปลอดภัยของหน่วยความจำ (Security & Memory Safety)

### ระดับวิกฤต (Critical)

1. **การประกาศ `Send` และ `Sync` ที่ไม่ปลอดภัยบน `Rc<Cell<T>>`**
   - ไฟล์: [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L44-L45)
   - `EventReturn<T>` ห่อ `Rc<Cell<T>>` ซึ่งไม่ปลอดภัยต่อการทำงานข้ามเธรด
   - `unsafe impl<T> Send` และ `Sync` ทำให้เกิด data race และหน่วยความจำเสียหายได้หากส่งข้ามเธรด
   - แนวทางแก้ไข: ถอด `Send` และ `Sync` ออก หรือเปลี่ยน `Rc<Cell<T>>` เป็น `Arc<AtomicU8>` / `Arc<Mutex<T>>`

2. **การประกาศ `Send` และ `Sync` บน Raw Pointer จาก C++**
   - ไฟล์: [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L47-L100), [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L166-L179)
   - Handle structs (`Player`, `Vehicle`, `Actor`, `NPC`, `Object`, `PlayerObject`, `Pickup`, `TextDraw`, `PlayerTextDraw`, `GangZone`) เก็บ `*const c_void`
   - `ReceivePacketEvent` และ `ReceiveRpcEvent` เปิดเผย `*mut u8` และ `data_len: i32` แบบ `pub`
   - ชนิดข้อมูลเหล่านี้ถูกประกาศ `Send` และ `Sync` โดยไม่มีการรับประกันความปลอดภัยข้ามเธรดหรือ lifetime
   - แนวทางแก้ไข: ถอด `unsafe impl Send`/`Sync` ออก เว้นแต่ C++ รับประกัน thread safety และเปลี่ยน constructor ที่รับ raw pointer เป็น `unsafe fn`

3. **Undefined Behavior (UB) จากการใช้ `transmute` แปลงเป็น Enum**
   - ไฟล์:
     - [actors/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/actors/events.rs#L30) (`BodyPart` เริ่มที่ค่า 3)
     - [dialogs/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/dialogs/events.rs#L26) (`DialogResponse`)
     - [models/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/models/events.rs#L44) (`ModelDownloadType`)
     - [objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L72) (`ObjectEditResponse`)
     - [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L136) (`PeerDisconnectReason`)
     - [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L247), [L281](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L281), [L315](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L315), [L349](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L349), [L386](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L386) (`PlayerWeapon` มีช่วงค่าที่ขาดหาย)
     - [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L453), [L481](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L481) (`BodyPart`)
     - [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L532-L533) (`PlayerState` ซึ่งมี `From<i32>` อยู่แล้วที่ [players.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players.rs#L1952))
     - [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L587) (`PlayerClickSource` มีเพียง 1 variant)
   - ค่าตัวเลขจาก C++ ที่อยู่นอกช่วง variant จะทำให้เกิด UB ทันที
   - แนวทางแก้ไข: เปลี่ยน `transmute` ของ enum ทั้ง 15 จุดเป็น `TryFrom<i32>` หรือ `num_traits::FromPrimitive`

4. **Undefined Behavior ใน `EventArgs::value`**
   - ไฟล์: [events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L111-L122)
   - เมื่อเจอ null pointer ฟังก์ชันคืน `std::mem::zeroed::<U>()` ซึ่งเป็น UB สำหรับชนิดข้อมูลที่เลขศูนย์ทั้งหมดไม่ถูกต้อง
   - ฟังก์ชันไม่ตรวจสอบ `self.size` ก่อน dereference `self.list`
   - แนวทางแก้ไข: เปลี่ยน bound เป็น `U: Default` (หรือคืน `Option<U>`) แทน `mem::zeroed()` และตรวจสอบ `self.size`

5. **Out-of-bounds read ใน `StringBuffer::get_data`**
   - ไฟล์: [stringview.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/stringview.rs#L82-L90)
   - `slice::from_raw_parts` ใช้ `self.len` โดยไม่ตรวจว่า `self.len <= self.capacity`
   - แนวทางแก้ไข: จำกัดค่า (clamp) หรือปฏิเสธเมื่อ `self.len > self.capacity`

6. **การใช้ตัวแปร Global Mutable Static `ACCUMULATED_MS`**
   - ไฟล์: [core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L42-L47)
   - `static mut ACCUMULATED_MS: i32 = 0;` เป็น UB เมื่อถูกเรียกพร้อมกันหรือเรียกซ้อน (re-entrancy)
   - แนวทางแก้ไข: ย้ายตัวแปรสะสมไปไว้ใน `BevyTickConfig` หรือ `thread_local! { Cell<i32> }`

### ระดับสูง / ปานกลาง (High / Medium)

7. **เปิด `pub` ให้ตัวแปรเก็บ Function Pointer**
   - ไฟล์: [natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L207-L209)
   - มาโครสร้าง `pub static OMPRS_*: AtomicUsize` ทำให้โค้ดภายนอกเขียนค่า address ใด ๆ ลงไปได้
   - wrapper จะนำ address นั้นไป `transmute` เป็น function pointer แล้วเรียกใช้งาน
   - ใช้ `Ordering::Relaxed` ([helper.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L43), [natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L230))
   - แนวทางแก้ไข: จำกัดสิทธิ์การมองเห็นเป็น `pub(crate)` หรือ private และใช้ `Release`/`Acquire`

8. **ความเสี่ยง Panic ใน FFI helpers**
   - ไฟล์: [helper.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L63), [L76](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L76), [L100](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L100)
   - `CString::new(...).unwrap()` จะ panic หากข้อความมี NUL byte ภายใน
   - แนวทางแก้ไข: คืน `None` หรือ log error แทน `unwrap()`

9. **ความเสี่ยง Dangling Pointer ใน `From<&str> for StringView`**
   - ไฟล์: [stringview.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/stringview.rs#L60-L67)
   - `StringView` ไม่มี lifetime parameter จึงมีอายุยาวกว่า `&str` ต้นทางได้
   - แนวทางแก้ไข: ใช้ `StringView` เฉพาะขอบเขต FFI หรือสร้าง wrapper ที่มี lifetime

10. **Integer overflow / truncation ในการจองบัฟเฟอร์ของ `native!`**
    - ไฟล์: [natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L133-L150)
    - `#addr_len + 1` เกิด overflow ได้ถ้า `addr_len == usize::MAX`
    - การแปลงเป็น `u32` จะตัดบิตบนสถาปัตยกรรม 64-bit
    - แนวทางแก้ไข: ใช้ `checked_add` และ `u32::try_from`

11. **ไม่มีคอมเมนต์ `// SAFETY:`**
    - พบคำว่า `unsafe` 194 จุด และไม่พบคอมเมนต์ `SAFETY:` เลยทั้งโปรเจกต์
    - แนวทางแก้ไข: เขียนเงื่อนไขความปลอดภัย (invariants) กำกับทุก `unsafe` block และ `unsafe impl`

---

## 2. ข้อบกพร่องด้านความถูกต้อง (Correctness Bugs)

1. **สลับชื่อฟิลด์ `green` และ `blue` ใน `ColourData::fmt`**
   - ไฟล์: [colour.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/colour.rs#L39-L40)
   - ฟิลด์ `"blue"` แสดงค่า `self.rgba.g` และฟิลด์ `"green"` แสดงค่า `self.rgba.b`

2. **Layout ABI ผิดและอ่าน Union ผิดใน `PeerAddresssData` / `IpV6Data`**
   - ไฟล์: [network.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/network.rs#L79-L116)
   - `IpV6Data` เป็น `struct` ขนาด 32 ไบต์ ไม่ใช่ `union` ขนาด 16 ไบต์
   - `PartialEq::eq` อ่านทั้ง `self.v4` และ `self.v6.segments[2..8]` โดยไม่ตรวจ `PeerAddress.ipv6`
   - `Debug::fmt` อ่าน union ทั้งสองด้านพร้อมกันเสมอ

3. **ทิ้งค่าคืน `bool` ใน Event Callback 3 ตัว**
   - [models/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/models/events.rs#L34): `OMPRS_OnPlayerRequestDownload` คืน `()`
   - [textdraws/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/textdraws/events.rs#L11): `OMPRS_OnPlayerCancelTextDrawSelection` คืน `()`
   - [textdraws/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/textdraws/events.rs#L31): `OMPRS_OnPlayerCancelPlayerTextDrawSelection` คืน `()`
   - ใน trait `Events` ทั้ง 3 ฟังก์ชันถูกกำหนดให้คืน `bool`

4. **จำนวน Event ไม่ตรงกัน (ลงทะเบียนจริง 66 จากที่ประกาศ 73)**
   - [README.md](file:///home/uphokaew/Desktop/samp/omprs/README.md#L10), [events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L202), และ [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs) ประกาศ 73 events
   - [events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L131-L198) เรียก `add_handler!` เพียง 66 ตัว
   - Struct ที่ไม่มี handler รองรับ: `OnConsoleTextArgs` ([core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L61)), `OnPlayerEditPlayerObjectArgs` ([objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L90)), `OnPlayerSelectPlayerObjectArgs` ([objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L194))
   - `OMPRS_OnReceivePacket` และ `OMPRS_OnReceiveRpc` ถูกคอมเมนต์ปิดไว้ ([events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L64))

5. **ละเลยค่าคืนของ `Event_AddHandler`**
   - ไฟล์: [helper.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L102-L106)
   - `add_handler!` ไม่ตรวจค่าคืน `bool` ทำให้การลงทะเบียน event ที่ล้มเหลวเงียบหายไป

6. **ค่าคืนไม่สอดคล้องกันเมื่อ `args.is_null()`**
   - callback ที่คืน `bool` ส่วนใหญ่คืน `false` (`Default::default()`) เมื่อ `args.is_null()` แต่ค่าเริ่มต้นใน trait `Events` คือ `true`

7. **ขาดค่าสีของ Attached Object**
   - ไฟล์: [objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L151)
   - `OMPRS_OnPlayerEditAttachedObject` เติม `colour1` และ `colour2` ด้วย `Default::default()`

8. **การปัดเศษเวลาติ๊กต่ำกว่า 1 มิลลิวินาที**
   - ไฟล์: [core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L22)
   - `elapsed_us / 1000` ตัดค่าที่น้อยกว่า 1000 µs เป็น `0` ทำให้ `ACCUMULATED_MS` ค้างอยู่ที่ `0` บนลูปที่เร็ว

9. **ข้อความหายเงียบเมื่อพบ NUL byte**
   - [stringview.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/stringview.rs#L55-L58) และ [entrypoint.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/entrypoint.rs#L87) แปลงข้อผิดพลาดของ `CString::new` เป็น `""`

10. **Macro hygiene ไม่รัดกุม**
    - [natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L268) อ้างอิงตัวแปรชื่อ `player` จาก scope ผู้เรียกโดยตรง
    - [entrypoint.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/entrypoint.rs#L78-L98) เขียน path `omprs::` ตายตัวแทนการใช้ `$crate`
    - [vehicles/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/vehicles/events.rs#L292) ใช้ `transmute` แปลง `i32` เป็น `i32` โดยไม่จำเป็น

---

## 3. ระเบียบไฟล์และมาตรฐานการสร้าง Rust Crate

### ส่วนที่ดี
- ใช้โครงสร้างโมดูลมาตรฐาน Rust 2024 ไม่มีไฟล์ `mod.rs` แบบเก่า
- แบ่ง workspace ออกเป็น 3 crate ชัดเจน: `omprs` (facade), `omprs-core` (FFI/runtime), `omprs-macros` (proc-macro)

### ประเด็นที่ต้องแก้ไข

1. **มีไฟล์ `Cargo.lock` ซ้ำใน git**
   - `git ls-files` พบทั้ง `Cargo.lock` และ `omprs-core/Cargo.lock` (ปัจจุบัน `omprs-core/Cargo.lock` ถูกลบใน working tree)
   - มาตรฐาน: Workspace ต้องมี `Cargo.lock` ที่ root เพียงไฟล์เดียว ให้ commit การลบ `omprs-core/Cargo.lock`

2. **ไม่มีชุดทดสอบ, ตัวอย่าง, หรือ benchmark**
   - ทั้งโปรเจกต์ไม่มี `#[test]`, โฟลเดอร์ `tests/`, `examples/`, หรือ `benches/`
   - [.gitignore](file:///home/uphokaew/Desktop/samp/omprs/.gitignore#L6) ปิดกั้นโฟลเดอร์ `examples/`

3. **Dependency ที่ไม่ได้ใช้งาน**
   - [omprs/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs/Cargo.toml#L17-L20): `lazy_static`, `dashmap`, `rand`, และ `crc32fast` ไม่ถูกเรียกใช้ในโค้ด
   - [Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/Cargo.toml#L26-L41): `rand`, `env_logger`, และ `mimalloc` ไม่ถูกใช้โดย crate ใดใน workspace
   - [README.md](file:///home/uphokaew/Desktop/samp/omprs/README.md#L149-L150) ระบุว่าระบบเปิดใช้ `mimalloc` เป็น global allocator แต่โค้ดไม่ได้ตั้งค่าไว้

4. **ข้อมูล metadata ใน `Cargo.toml` ไม่สอดคล้องกัน**
   - [Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/Cargo.toml#L8-L13): `[workspace.package]` กำหนด `version = "1.0.0"`, `repository = "git@github.com:..."`, และ `publish = true`
   - [omprs/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs/Cargo.toml#L3) และ [omprs-core/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/Cargo.toml#L3) เขียนทับ `version` เป็น `"2.1.0"`
   - ไม่มี crate ใดสืบทอด `repository.workspace = true`, หรือระบุ `readme`, `keywords`, `categories`
   - ไม่ระบุ `rust-version` (MSRV) สำหรับ `edition = "2024"`
   - `omprs` และ `omprs-core` ใช้ข้อความ `description` ซ้ำกัน

5. **ปิดคำเตือน Clippy ทั้งไฟล์ และไม่มี `[workspace.lints]`**
   - ไฟล์ `omprs-core/src/scripting/*/events.rs` ทั้ง 13 ไฟล์ที่ใช้งานจริงใส่ `#![allow(clippy::all)]`
   - [omprs-core/src/lib.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/lib.rs#L9) ใส่ `#![allow(clippy::missing_transmute_annotations)]`
   - [Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/Cargo.toml) ไม่มีตาราง `[workspace.lints]`

6. **ไฟล์ว่างและชื่อที่สะกดผิด**
   - [npc/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/npc/events.rs) เป็นไฟล์ว่าง (0 ไบต์)
   - [network.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/network.rs#L41) มีคำสะกดผิด: `PeerAddresssData`, `acknowlegements_*`
   - [runtime.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/runtime.rs#L16) ใช้ PascalCase กับตัวแปร static `Runtime`

7. **การ re-export กว้างเกินไป**
   - [omprs/src/lib.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs/src/lib.rs#L9-L19) ใช้ glob re-export หลายชุด (`api::*`, `logger::*`, `bevy::*`) และประกาศซ้ำใน `prelude`

8. **บังคับ target cross-compile แบบถาวร**
   - [.cargo/config.toml](file:///home/uphokaew/Desktop/samp/omprs/.cargo/config.toml#L4-L12) บังคับ `target = "i686-unknown-linux-gnu"` กับทั้ง workspace ทำให้รัน `cargo test` บนเครื่อง `x86_64` ปกติไม่ได้หากไม่ระบุ `--target` และไฟล์ไม่มี newline ท้ายไฟล์

---

## 4. ลำดับการแก้ไขที่แนะนำ

1. ถอด `unsafe impl Send`/`Sync` ออกจาก `EventReturn` และ handle/packet types ใน `bevy.rs`
2. เปลี่ยน `transmute` ของ enum ทั้ง 15 จุดเป็นการแปลงที่ปลอดภัยด้วย `TryFrom` หรือ `FromPrimitive`
3. แก้ไข `EventArgs::value` (`mem::zeroed`), `StringBuffer::get_data` (ตรวจขอบเขต), และ `static mut ACCUMULATED_MS`
4. แก้ไขการสลับฟิลด์ใน `ColourData::fmt`, layout ของ `PeerAddresssData`/`IpV6Data`, และค่าคืน `bool` ที่หายไป 3 จุด
5. ลดสิทธิ์การมองเห็นของ `OMPRS_*` statics พร้อมเปลี่ยนเป็น `Release`/`Acquire` และจัดการ error จาก `CString::new` แทน `unwrap()`
6. ลบ `#![allow(clippy::all)]`, dependency ที่ไม่ใช้, และไฟล์ว่าง `npc/events.rs` พร้อม commit การลบ `omprs-core/Cargo.lock`
7. เพิ่ม unit test สำหรับ `Colour`, `StringView`/`StringBuffer`, `Vector*`, และการแปลง enum พร้อมเพิ่ม `[workspace.lints]` และ `rust-version`

---

## 5. การตรวจสอบโมเดลเธรด (Single-Thread vs Mixed-Thread) เทียบกับ `open.mp`

### สรุปผลการตรวจสอบ
- **`omprs` ทำงานแบบ Single-Thread ในตรรกะหลัก แต่มีโค้ดแบบผสมที่ขัดแย้งกันอยู่บางส่วน**
- โค้ดทั้งโปรเจกต์ไม่มีการใช้ `std::thread`, `tokio`, `rayon`, หรือ `async`/`await`
- `Cargo.toml` ตั้งค่า `default-features = false` บน `bevy_app`, `bevy_ecs`, และ `bevy_log` ([Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/Cargo.toml#L17-L19)) จึงไม่ได้เปิดโหมด `multi_threaded` ของ Bevy
- สิ่งที่เห็นใน `Cargo.lock` เช่น `bevy_tasks`, `async-channel`, `async-executor`, `async-task`, และ `crossbeam-queue` เป็น transitive dependency ของ `bevy_app`/`bevy_ecs` ไม่ใช่หลักฐานว่า `omprs` สร้างเธรดทำงานจริง

### การทำงานของฝั่งเซิร์ฟเวอร์ `openmultiplayer/open.mp` (C-API / Component)
- Main loop ของ `open.mp` (`Core::run` → `DefaultEventDispatcher::dispatch`) ทำงานแบบ **Single-Thread** บนเธรดหลัก
- Event หลักของเกม (เช่น `onTick`, player, vehicle, actor, object, dialog, menu, textdraw callbacks) ถูกเรียกตามลำดับบนเธรดหลัก
- ชั้นเครือข่ายของ `open.mp` (RakNet / `SAMPRakNet`) มีการใช้ thread และ mutex (`std::mutex` / `std::shared_mutex`) ภายใน
- การเรียกฟังก์ชัน core/game state จากเธรดอื่นโดยตรงไม่ปลอดภัย งานจาก background thread ต้องส่งคิวกลับมาประมวลผลบนเธรดหลักใน `onTick`
- การใช้ `ICore::logLn` / `Core_Log` ข้ามเธรดควรตรวจสอบการ synchronize หรือส่งผ่านคิวกลับไปที่เธรดหลัก

### ส่วนที่ยืนยันว่า `omprs` เป็น Single-Thread
- สถานะ runtime ทั้งหมดใช้ `thread_local!` ([runtime.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/runtime.rs#L8-L20)):
  - `BEVY_APP: RefCell<Option<bevy_app::App>>`
  - `API_QUEUE: RefCell<Vec<Box<dyn FnOnce()>>>`
  - `Runtime: RefCell<Vec<Rc<RefCell<dyn Events + 'static>>>>`
  - `__terminate_event_chain: Cell<bool>`
- `EventReturn<T>` ใช้ `Rc<Cell<T>>` ([bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L25)) ซึ่งเป็นโครงสร้างสำหรับเธรดเดียว
- โมเดล callback ทั้งหมดส่งต่อเข้า `each_module` และ `BEVY_APP.with_borrow_mut` บนเธรดเดียวกับที่ C++ เรียกเข้ามา

### ส่วนที่เป็นแบบผสมและข้อขัดแย้งที่ตรวจพบ

1. **ตัวแปร Global แบบ Thread-Safe (เหมาะกับการโหลด FFI ครั้งเดียว)**
   - `OMPRS_COMPONENT_CREATE: OnceLock<ComponentCreateFn>` ([omprs-core/src/lib.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/lib.rs#L108))
   - `OMPRS_Event_AddHandler: OnceLock<EventAddHandlerFn>` ([events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L95))
   - `OMPRS_*: AtomicUsize` จากมาโคร `native!` ([natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L208-L209)) แต่ยังใช้ `Ordering::Relaxed` แทน `Release`/`Acquire`

2. **`queue_api_call` ใช้งานข้ามเธรดไม่ได้จริง**
   - ไฟล์: [runtime.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/runtime.rs#L13), [L38-L42](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/runtime.rs#L38-L42)
   - `API_QUEUE` เป็น `thread_local!`
   - หาก worker thread (เช่น DB หรือ I/O) เรียก `queue_api_call` งานจะถูกเก็บในคิวของ worker thread นั้นเอง
   - `OMPRS_OnTick` บนเธรดหลัก ([core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L25-L28)) จะไม่มีทางดึงงานนั้นมารัน
   - แนวทางแก้ไข: หากต้องการรองรับการ defer จากเธรดอื่น ให้เปลี่ยน `API_QUEUE` เป็น global thread-safe queue (เช่น `Mutex<Vec<...>>` หรือ channel)

3. **`unsafe impl Send + Sync` ขัดแย้งกับธรรมชาติ Single-Thread**
   - ไฟล์: [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L44-L100), [L166-L167](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L166-L167), [L178-L179](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L178-L179)
   - `bevy_ecs` บังคับให้ `Component` และ `Event` เป็น `Send + Sync`
   - โค้ดจึงใช้ `unsafe impl` บังคับให้ `EventReturn<T>` (`Rc<Cell<T>>`), handle raw pointers, และ packet/rpc pointers ผ่าน trait bound
   - ผลคือคอมไพเลอร์ไม่ช่วยป้องกันหากมีการส่งข้อมูลเหล่านี้ออกไปใช้ในเธรดอื่น

4. **`OmpLogger` เรียก `Core_Log` ข้ามเธรดได้โดยตรง**
   - ไฟล์: [logger.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs/src/logger.rs#L25-L46), [L64-L69](file:///home/uphokaew/Desktop/samp/omprs/omprs/src/logger.rs#L64-L69)
   - `OmpLogger` ติดตั้งเป็น global logger ซึ่งรับการเรียกจากทุกเธรดได้
   - `OmpLogger::log` เรียก `Core_Log(&msg)` โดยตรงโดยไม่ผ่านคิวเธรดหลัก
   - หมายเหตุ: หากจะปล่อยให้เรียกจากเธรดอื่นได้ ต้องยืนยันจากสัญญา ABI/C-API ของ `open.mp` ว่า `Core_Log` ปลอดภัยข้ามเธรด

5. **`static mut ACCUMULATED_MS` ไม่ปลอดภัยทั้งแบบ Re-entrant และข้ามเธรด**
   - ไฟล์: [core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L42-L47)
   - แม้รันเธรดเดียว หากเกิดการเรียกซ้อนจะเกิด UB ได้ทันที และจะไม่ปลอดภัยหากถูกเรียกจากเธรดอื่น

6. **Dependency แบบ Multi-Thread ที่ค้างอยู่**
   - [omprs/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs/Cargo.toml#L18) ระบุ `dashmap = "6.1.0"` ทั้งที่ไม่ได้ใช้งานในโค้ด
   - คำแนะนำ: ควรถอดออกเพื่อลดความสับสนเรื่องโมเดลเธรดและลดขนาด build

### สรุปคำแนะนำด้านสถาปัตยกรรมเธรด
- **ถ้าต้องการ Single-Thread 100%**: ระบุข้อกำหนดชัดเจนว่า API ทั้งหมดเรียกได้เฉพาะ Main Thread, ตรวจสิทธิ์/ลบ `dashmap`, แก้ `static mut ACCUMULATED_MS` เป็น `thread_local!`, และจัดการ `OmpLogger` / `API_QUEUE` ให้ชัดเจน
- **ถ้าต้องการรองรับ Worker Thread (เช่น Async DB / HTTP)**: เปลี่ยน `API_QUEUE` เป็น global thread-safe queue (เช่น `Mutex<Vec<Box<dyn FnOnce() + Send>>>` หรือ channel), ถอด `unsafe impl Send`/`Sync` ออกจาก `EventReturn<T>` (`Rc<Cell<T>>`), และใช้ `Release`/`Acquire` กับ `OMPRS_*` statics
