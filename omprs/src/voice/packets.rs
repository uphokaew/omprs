//! โครงสร้างข้อมูลแพ็กเก็ตเสียง (Voice/Control Packets) สำหรับการทำงานร่วมกับ sampvoice
use std::mem::size_of;

/// โครงสร้างข้อมูลพื้นฐานส่วนหัว (Header) ของ VoicePacket สำหรับส่งผ่าน UDP.
/// จำลองมาจากโครงสร้าง C++ `#pragma pack(push, 1) struct VoicePacket`
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct VoicePacketHeader {
    pub hash: u32,
    pub svrkey: u32,
    pub packet: u32,
    pub stream: u32,
    pub sender: u16,
    pub length: u16,
    pub packid: u32,
    // [ข้อมูลเสียงดิบ (Voice Data Array) จะถูกต่อท้ายแบบ Dynamic ตามขนาด length]
}

impl VoicePacketHeader {
    /// คำนวณขนาดของเฮดเดอร์อย่างเดียว (คิดเป็นไบต์)
    pub const fn header_size() -> usize {
        size_of::<Self>()
    }

    /// คำนวณขนาดเต็มของแพ็กเก็ต (เฮดเดอร์ + ข้อมูลเสียง)
    pub fn full_size(&self) -> usize {
        Self::header_size() + self.length as usize
    }
}

/// โครงสร้างส่วนหัว (Header) สำหรับข้อมูลสั่งการหรือควบคุมระบบไมค์ (ControlPacket) ส่งผ่าน RakNet
/// จำลองมาจาก C++ `#pragma pack(push, 1) struct ControlPacket`
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct ControlPacketHeader {
    pub packet: u16,
    pub length: u16,
    // [ข้อมูลคำสั่ง Payload จะถูกแนบตามขนาด length]
}

impl ControlPacketHeader {
    pub const fn header_size() -> usize {
        size_of::<Self>()
    }

    pub fn full_size(&self) -> usize {
        Self::header_size() + self.length as usize
    }
}

// ---------------------------------------------------------
// Enumeration สำหรับคัดแยกประเภท Packet (อ้างอิงจาก C++)
// ---------------------------------------------------------

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlPacketType {
    ClientInitialize = 0,
    SpeakerActiveChannels = 1,
    SpeakerPlayedChannels = 2,
    SpeakerSetKey = 3,

    StreamCreate = 4,
    StreamSetVolume = 5,
    StreamSetPanning = 6,
    StreamSetDistance = 7,
    StreamSetPosition = 8,
    StreamSetTarget = 9,
    StreamSetEffect = 10,
    StreamSetIcon = 11,
    StreamDelete = 12,

    EffectCreate = 13,
    EffectAppendFilter = 14,
    EffectRemoveFilter = 15,
    EffectDelete = 16,

    UpdateKey = 17,
}

// ---------------------------------------------------------
// โครงสร้าง Payload ย่อยของแต่ละ ControlPacketType (ส่งหาผู้เล่น)
// ---------------------------------------------------------

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct ControlStreamCreate {
    pub stream: u16,
    pub distance: f32,
}

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct ControlStreamDelete {
    pub stream: u16,
}

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct ControlClientInitialize {
    pub voice_key: u32,
    pub voice_host: u32,
    pub voice_port: u16,
    pub voice_id: u16,
}

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct ControlUpdateKey {
    pub key: u32,
}

impl ControlPacketHeader {
    /// สร้างแพ็กเกต (Header + Payload) ให้เป็น Array ไบต์เพื่อส่งเข้า FFI
    pub fn build_payload<T: Sized>(
        packet_type: ControlPacketType,
        payload: &T,
        extra_bytes: &[u8],
    ) -> Vec<u8> {
        let payload_size = std::mem::size_of::<T>() + extra_bytes.len();
        let header = ControlPacketHeader {
            packet: packet_type as u16,
            length: payload_size as u16,
        };

        let mut data = Vec::with_capacity(Self::header_size() + payload_size);

        // ก๊อปปี้ Header ลง Buffer
        let header_bytes = unsafe {
            std::slice::from_raw_parts(
                (&header as *const ControlPacketHeader) as *const u8,
                Self::header_size(),
            )
        };
        data.extend_from_slice(header_bytes);

        // ก๊อปปี้ Payload ลง Buffer
        let payload_bytes = unsafe {
            std::slice::from_raw_parts((payload as *const T) as *const u8, std::mem::size_of::<T>())
        };
        data.extend_from_slice(payload_bytes);

        // ก๊อปปี้ข้อมูลส่วนเกิน (เช่น Text/Name) ลง Buffer
        if !extra_bytes.is_empty() {
            data.extend_from_slice(extra_bytes);
        }

        data
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoicePacketType {
    KeepAlive = 0,
    VoicePacket = 1,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterType {
    Frequency = 1,
    Volume = 2,
    Panning = 3,
    EaxMix = 4,
    Src = 8,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectType {
    Chorus = 0,
    Compressor = 1,
    Distortion = 2,
    Echo = 3,
    Flanger = 4,
    Gargle = 5,
    I3dl2Reverb = 6,
    ParamEq = 7,
    Reverb = 8,
}

// ---------------------------------------------------------
// อัลกอริทึมเข้ารหัส CRC32c จากตัว sampvoice ดั้งเดิม
// ---------------------------------------------------------

/// ระบบป้องกันด้านความปลอดภัย: เช็ค Hash ป้องกันการปลอมแปลงแพ็กเก็ต UDP ก่อกวนเซิร์ฟ (DDoS ลวงข้อมูล)
pub fn calc_crc32c_hash(buffer: &[u8], starting_crc: u32) -> u32 {
    let mut crc = !starting_crc;

    for &byte in buffer {
        crc ^= byte as u32;

        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0x82f63b78;
            } else {
                crc >>= 1;
            }
        }
    }

    !crc
}
