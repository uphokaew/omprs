# แผนและจุดบันทึกความคืบหน้าการแก้ไข `omprs`

อัปเดตล่าสุด: หลังรัน `cargo check --workspace --target x86_64-unknown-linux-gnu` ผ่าน (exit code 0, 0 code warnings)
เอกสารอ้างอิงหลัก: [audit.md](file:///home/uphokaew/Desktop/samp/omprs/audit.md)

---

## 1. สิ่งที่ดำเนินการแก้ไขและเพิ่มแล้ว (`[x]`)

### เอกสาร
- [x] สร้างรายงานตรวจสอบความปลอดภัย ความถูกต้อง และมาตรฐาน Rust crate ใน [audit.md](file:///home/uphokaew/Desktop/samp/omprs/audit.md) (ภาษาไทยสไตล์ ASD-STE100)
- [x] ตรวจสอบโมเดลเธรดเทียบกับ `openmultiplayer/open.mp` และเพิ่มหัวข้อที่ 5 ต่อท้ายใน [audit.md](file:///home/uphokaew/Desktop/samp/omprs/audit.md)
- [x] เพิ่มตัวอย่างการทำงาน I/O หนัก ๆ และ HTTP GET API แบบไม่บล็อก Tick (แนวทาง `std::thread::spawn` + `queue_api_call` และ `mpsc::channel` + จำกัดจำนวนต่อ Tick + ตรวจ session token) ใน [README.md](file:///home/uphokaew/Desktop/samp/omprs/README.md#L351-L532)

### ความสอดคล้องของโมเดลเธรดและ Heavy I/O (รอบที่ 1–2)
- [x] เปลี่ยน `API_QUEUE` เป็น global thread-safe `Mutex<VecDeque<Box<dyn FnOnce() + Send>>>` พร้อม `queue_api_call`, `drain_api_queue`, `drain_api_queue_limited`, และ `DEFAULT_API_QUEUE_BUDGET = 64` ใน [runtime.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/runtime.rs#L8-L59)
- [x] ปรับ `defer_api_call` ให้รับ `Box<dyn FnOnce(Self) + Send>` ครบทั้ง 6 ไฟล์:
  - [actors.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/actors.rs#L215)
  - [gangzones.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/gangzones.rs#L189)
  - [objects.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects.rs#L384)
  - [pickups.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/pickups.rs#L164)
  - [players.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players.rs#L1820)
  - [vehicles.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/vehicles.rs#L622)
- [x] เปลี่ยน `EventReturn<T>` จาก `Rc<Cell<T>>` เป็น `Arc<Mutex<T>>` และถอด `unsafe impl Send`/`Sync` ออก ใน [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L21-L43)
- [x] เพิ่ม `// SAFETY:` comments ให้ `unsafe impl Send`/`Sync` ของ C++ handle structs และ `ReceivePacketEvent`/`ReceiveRpcEvent` ใน [bevy.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/bevy.rs#L45-L195)
- [x] ปรับ `OmpLogger` ให้บันทึก `main_thread: ThreadId` และส่ง log จาก Worker Thread เข้า `queue_api_call` แทนการเรียก `Core_Log` ข้ามเธรด ใน [logger.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs/src/logger.rs#L8-L65)
- [x] ลดสิทธิ์ `pub static OMPRS_*` เป็น `pub(crate) static OMPRS_*` และเปลี่ยน atomic ordering จาก `Relaxed` เป็น `Release`/`Acquire` ใน [helper.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L43) และ [natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L207-L250)
- [x] ลบ `dashmap` ที่ไม่ได้ใช้ออกจาก [omprs/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs/Cargo.toml) (และอัปเดต `Cargo.lock`)
- [x] แก้ `OMPRS_OnTick` ใน [core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L24-L66):
  - จำกัด drain budget ต่อ Tick ด้วย `drain_api_queue_limited(DEFAULT_API_QUEUE_BUDGET)`
  - นำ `App` ออกจาก `BEVY_APP` ชั่วคราวระหว่างรัน `app.update()` เพื่อป้องกัน `BorrowMutError` จาก re-entrancy
  - เปลี่ยน `static mut ACCUMULATED_MS` เป็น `thread_local! { Cell<i64> }` ที่สะสมหน่วยไมโครวินาที (`ACCUMULATED_US`) เพื่อกัน overflow และปัญหาปัดเศษต่ำกว่า 1ms

### ความปลอดภัย ความถูกต้อง และไฟล์ (รอบที่ 2)
- [x] แก้ชื่อฟิลด์ `green`/`blue` ที่สลับกันใน `ColourData::fmt` ([colour.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/colour.rs#L37-L42))
- [x] ตรวจ/clamp `self.len` ไม่ให้เกิน `self.capacity` ใน `StringBuffer::get_data()` พร้อม `// SAFETY:` comment ([stringview.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/stringview.rs#L82-L91))
- [x] เอา `unwrap()` ออกจาก `CString::new` ใน `get_module_symbol_address` และ `add_handler!` พร้อม log error เมื่อ `Event_AddHandler` คืน `false` ([helper.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/helper.rs#L63-L115))
- [x] แก้ callback 3 ตัวที่ทิ้งค่าคืน `bool`:
  - `OMPRS_OnPlayerRequestDownload` ([models/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/models/events.rs#L33-L49))
  - `OMPRS_OnPlayerCancelTextDrawSelection` ([textdraws/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/textdraws/events.rs#L10-L24))
  - `OMPRS_OnPlayerCancelPlayerTextDrawSelection` ([textdraws/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/textdraws/events.rs#L31-L45))
- [x] เปลี่ยน `transmute` ที่แปลงได้ปลอดภัยทันที 8 จุด:
  - ลบ `transmute` `i32 -> i32` ที่ไม่จำเป็นใน `OMPRS_OnUnoccupiedVehicleUpdate` ([vehicles/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/vehicles/events.rs#L292))
  - เปลี่ยน `PlayerWeapon` 5 จุดเป็น `PlayerWeapon::from_i32(...).unwrap_or_default()` ([players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L247-L386))
  - เปลี่ยน `PlayerState` 2 จุดเป็น `PlayerState::from(...)` ([players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L532-L533))
- [x] ลบไฟล์ว่าง `omprs-core/src/scripting/npc/events.rs`

---

## 2. แผนงานที่ยังค้างอยู่ (`[ ]` — เรียงตามลำดับความสำคัญ)

### กลุ่ม A: ความปลอดภัยและ UB ที่เหลือ (Critical / High)
- [ ] **เปลี่ยน enum `transmute` ที่เหลือ 8 จุด** เป็น `TryFrom<i32>` หรือ `FromPrimitive` (และจัดการกรณีค่าไม่ถูกต้องแทน UB):
  - `BodyPart` ใน [actors/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/actors/events.rs#L30), [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L453), [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L481)
  - `DialogResponse` ใน [dialogs/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/dialogs/events.rs#L26)
  - `ModelDownloadType` ใน [models/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/models/events.rs#L44)
  - `ObjectEditResponse` ใน [objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L72)
  - `PeerDisconnectReason` ใน [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L136)
  - `PlayerClickSource` ใน [players/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/players/events.rs#L587)
- [ ] **แก้ `EventArgs::value` ให้เลิกใช้ `std::mem::zeroed()`** และตรวจ `self.size` ใน [events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L111-L122) (ต้องรองรับ `*const c_void`, `StringView`, primitive — แนะนำสร้าง helper trait `EventArgDefault` หรือคืน `Option<U>`)
- [ ] **แก้ layout ABI และ `PartialEq`/`Debug` ของ `IpV6Data` / `PeerAddresssData`** ใน [network.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/network.rs#L79-L116) ให้ตรงกับ C-API (`IpV6Data` 16 ไบต์ และเช็ก `self.ipv6` ก่อนอ่าน union)
- [ ] **ป้องกัน dangling pointer ใน `From<&str> for StringView`** ([stringview.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/stringview.rs#L60-L67))
- [ ] **ป้องกัน integer overflow / truncation** ของ `#addr_len + 1` และ `as u32` ในมาโคร `native!` ([natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L133-L150))
- [ ] **ปรับ `encode_to_cstring` และ `entrypoint.rs`** ไม่ให้ทิ้งข้อความเป็น `""` แบบเงียบ ๆ เมื่อเจอ NUL byte ([stringview.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/stringview.rs#L55-L58), [entrypoint.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/entrypoint.rs#L87))
- [ ] **เติม `// SAFETY:` comments** ให้ `unsafe` block ที่เหลือทั้งหมดทั้งโปรเจกต์
- [ ] **เปลี่ยน constructor ที่รับ raw `*const c_void`** ให้พิจารณาความปลอดภัย/เอกสาร `unsafe`

### กลุ่ม B: ฟีเจอร์รองรับ Heavy I/O & Ergonomics เพิ่มเติม
- [ ] เพิ่ม helper **ส่งงานเข้า Bevy ECS World/Events โดยตรง** (เช่น `queue_ecs_event` หรือ `queue_world_call(Box<dyn FnOnce(&mut World) + Send>)`) เพื่อไม่ต้องเรียก `BEVY_APP.with_borrow_mut` เอง
- [ ] เปิดให้ **ปรับค่า `API_QUEUE` budget ต่อ Tick ได้** (เช่นเก็บใน `BevyTickConfig` หรือ resource) และพิจารณาจัดการ queue backpressure / warning เมื่อคิวสะสมสูงผิดปกติ
- [ ] พิจารณาเพิ่ม **Session/Generation ID helper** ใน SDK เพื่อกันปัญหา `player_id` ถูกนำมาใช้ซ้ำระหว่างรอผล async I/O
- [ ] พิจารณานำ `App` กลับเข้า `BEVY_APP` ด้วย RAII guard ใน `OMPRS_OnTick` เพื่อรองรับกรณี dev build ที่ `panic = "unwind"` (ไม่ให้ `BEVY_APP` หายถาวรถ้า system panic)

### กลุ่ม C: ความถูกต้องของ Event & Macro ที่เหลือ
- [ ] เติม/จัดการ **Event ที่ยังไม่ตรงกัน (66 registered vs 73 declared)**:
  - Dead arg structs: `OnConsoleTextArgs` ([core/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/core/events.rs#L61)), `OnPlayerEditPlayerObjectArgs` ([objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L90)), `OnPlayerSelectPlayerObjectArgs` ([objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L194))
  - `OMPRS_OnReceivePacket` / `OMPRS_OnReceiveRpc` ที่คอมเมนต์ปิดไว้ ([events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/events.rs#L64))
- [ ] ปรับ **ค่าคืนเมื่อ `args.is_null()`** ใน callback ที่คืน `bool` ให้ตรงกับค่าเริ่มต้นใน trait `Events` (`true` หรือตามสัญญา C-API)
- [ ] เติมค่าสี `colour1` / `colour2` ใน `OMPRS_OnPlayerEditAttachedObject` ([objects/events.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/scripting/objects/events.rs#L151))
- [ ] แก้ **macro hygiene** ใน [natives.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/natives.rs#L268) (เลิกอ้างตัวแปร `player` แบบตายตัว) และ [entrypoint.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-macros/src/entrypoint.rs#L78-L98) (ใช้ `$crate` แทน `omprs::`)

### กลุ่ม D: มาตรฐาน Rust Crate, Manifest, และ Tests
- [ ] Commit การลบ `omprs-core/Cargo.lock` (ให้เหลือ `Cargo.lock` ที่ root ไฟล์เดียว)
- [ ] ลบ unused dependencies ที่ `cargo check` แจ้งเตือน:
  - Root [Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/Cargo.toml): `env_logger`, `mimalloc`, `rand`
  - [omprs/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs/Cargo.toml): `rand`, `crc32fast`
  - [omprs-core/Cargo.toml](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/Cargo.toml): `bevy_log`
- [ ] จัดการ metadata ใน `Cargo.toml`:
  - ปรับ `workspace.package.version` และ `repository` ให้ถูกสืบทอด หรือลบที่ไม่ได้ใช้
  - เพิ่ม `rust-version` (MSRV), `readme`, `keywords`, `categories`, และแยก `description` ระหว่าง `omprs` กับ `omprs-core`
  - เพิ่ม `[workspace.lints]` ใน root `Cargo.toml`
  - แก้ข้อความใน [README.md](file:///home/uphokaew/Desktop/samp/omprs/README.md#L149-L150) เรื่อง `mimalloc` ให้ตรงกับโค้ดจริง
- [ ] ถอด `#![allow(clippy::all)]` ใน `omprs-core/src/scripting/*/events.rs` ทั้ง 13 ไฟล์ และแก้คำเตือน clippy ที่พบ
- [ ] แก้คำสะกดผิดใน [network.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/types/network.rs#L41) (`PeerAddresssData`, `acknowlegements_*`) และชื่อ static `Runtime` ใน [runtime.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs-core/src/runtime.rs#L16) (ต้องระวัง breaking change)
- [ ] ปรับ glob re-export ที่ซ้ำซ้อนใน [omprs/src/lib.rs](file:///home/uphokaew/Desktop/samp/omprs/omprs/src/lib.rs#L9-L19)
- [ ] ปรับ [.cargo/config.toml](file:///home/uphokaew/Desktop/samp/omprs/.cargo/config.toml) ไม่ให้บังคับ `i686` จนรัน `cargo test` บน `x86_64` ยาก (และเพิ่ม newline ท้ายไฟล์)
- [ ] แก้ [.gitignore](file:///home/uphokaew/Desktop/samp/omprs/.gitignore#L6) หากต้องการเก็บ `examples/` ใน git
- [ ] เพิ่ม unit tests สำหรับ `Colour`, `StringView`/`StringBuffer`, `Vector*`, การแปลง enum, และ `API_QUEUE` budget

---

## 3. หมายเหตุการตรวจสอบ
- คำสั่งตรวจล่าสุด: `cargo check --workspace --target x86_64-unknown-linux-gnu` → ผ่าน (0 errors, 0 code warnings; เหลือเฉพาะ 8 manifest warnings เดิม)
- ยังไม่ได้คอมไพล์บน target `i686-unknown-linux-gnu` เพราะไม่ได้ติดตั้ง target ในเครื่องนี้ (ติดตั้งได้ด้วย `rustup target add i686-unknown-linux-gnu`)
