//! ระบบเครือข่ายและการรับส่งแพ็กเก็ตอิงตามผู้เล่น (Network Stats & Endpoints)
//!
//! เก็บข้อมูลเชิงลึกเกี่ยวกับหมายเลขประจำตัว IP, ประวัติการส่งผ่านข้อมูล
//! รวมถึงสถานะและเหตุผลที่หลุดการเชื่อมต่อของ Network Node (ผู้เล่น)

use std::{
    fmt::{Debug, Display},
    net::{Ipv4Addr, Ipv6Addr},
};

/// สาเหตุการตัดการเชื่อมต่อของเครือข่าย (Peer Disconnect Reason)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum PeerDisconnectReason {
    /// ตัดการเชื่อมต่อเนื่องจากหมดเวลา (Timeout)
    #[default]
    PeerDisconnectReasonTimeout,
    /// ผู้เล่นกดออกด้วยตัวเอง (Quit)
    PeerDisconnectReasonQuit,
    /// ถูกเตะออกจากเซิร์ฟเวอร์โดยระบบหรือแอดมิน (Kicked)
    PeerDisconnectReasonKicked,
    /// ไม่เคยถูกใช้งาน (สงวนไว้เข้ากันได้กับไลบรารีเก่า)
    PeerDisconnectReasonCustom,
    /// โหมดเกมจบลง (Mode End)
    PeerDisconnectReasonModeEnd,
}

/// โครงสร้างสำหรับเก็บข้อมูลสถิติเครือข่ายของผู้เล่นหรือเซิร์ฟเวอร์
/// ครอบคลุมตั้งแต่อัตราการสูญเสียแพ็กเก็ต (Packetloss) และประวัติแบนด์วิธ (BPS)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct NetworkStats {
    /// เวลาที่ระบบเริ่มทำการเชื่อมต่อ (มิลลิวินาที)
    pub connection_start_time: u32,
    /// ขนาดบัฟเฟอร์การส่งข้อความเครือข่ายที่เก็บสะสมไว้
    pub message_send_buffer: u32,
    /// จำนวนข้อความเครือข่ายที่ถูกส่งออกไปสำเร็จ
    pub messages_sent: u32,
    /// ปริมาณข้อมูลโดยรวมที่ส่งออกไปทั้งหมด (หน่วยไบต์)
    pub total_bytes_sent: u32,
    /// จำนวนแพ็กเก็ตตอบรับ (ACK) ที่ส่งกลับไป
    pub acknowlegements_sent: u32,
    /// จำนวนแพ็กเก็ตตอบรับที่ค้างอยู่ในระบบรอการประมวลผล
    pub acknowlegements_pending: u32,
    /// จำนวนข้อความที่ค้างอยู่ในคิวสำหรับการรอส่งซ้ำเมื่อสูญหาย
    pub messages_on_resend_queue: u32,
    /// สถิติการส่งข้อความซ้ำ (Retries)
    pub message_resends: u32,
    /// ปริมาณข้อมูลที่ถูกส่งซ้ำเพื่อชดเชยข้อมูลที่หล่นหาย (ไบต์)
    pub messages_total_bytes_resent: u32,
    /// อัตราการสูญเสียแพ็กเก็ตระหว่างทาง (Packetloss เป็นหน่วยเปอร์เซ็นต์)
    pub packetloss: f32,
    /// จำนวนข้อความทั้งหมดที่รับได้จากผู้เล่นหรือเซิร์ฟเวอร์
    pub messages_received: u32,
    /// จำนวนข้อความที่รับได้ต่อวินาที
    pub messages_received_per_second: u32,
    /// ปริมาณข้อมูลที่ทางระบบได้รับมา (หน่วยไบต์)
    pub bytes_received: u32,
    /// จำนวนแพ็กเก็ตตอบรับ (ACK) ที่ได้รับเพื่อยืนยันการเชื่อมต่อ
    pub acknowlegements_received: u32,
    /// จำนวนแพ็กเก็ตตอบรับที่มีการรับซ้ำ (Duplicate)
    pub duplicate_acknowlegements_received: u32,
    /// อัตราการประมวลผลแบนด์วิธรวม (Bits per second)
    pub bits_per_second: f64,
    /// ความเร็วของข้อมูลที่ถูกส่งออกไปในขณะนี้ (BPS)
    pub bps_sent: f64,
    /// ความเร็วของข้อมูลที่ฝั่งคลายเอนต์ส่งเข้ามา (BPS)
    pub bps_received: f64,
    /// เฉพาะสำหรับสถิติเครือข่ายรายบุคคล (แสดงว่าการเชื่อมต่อยังคงมีค่า Active หรือไม่)
    pub is_active: bool,
    /// โหมดการเชื่อมต่อของผู้เล่น (โปรโตคอลการเข้ารหัส/ความปลอดภัย)
    pub connect_mode: i32,
    /// ระยะเวลาที่เชื่อมต่อกับต้นทางมาอย่างต่อเนื่อง (มิลลิวินาที)
    pub connection_elapsed_time: u32,
}

/// โครงสร้างข้อมูลที่ใช้เก็บหมายเลข IP ชุดแบบ IPv6 (ขนาด 16 ไบต์ตรงกับ C-API)
#[repr(C)]
#[derive(Clone, Copy)]
union IpV6Data {
    /// บล็อกที่อยู่ IPv6 แบ่งออกเป็น 8 ส่วน (16 บิตต่อส่วน)
    segments: [u16; 8],
    /// ไบต์ข้อมูลดิบ (16 ไบต์) สำหรับการแสดงผล/สกัดข้อมูล
    bytes: [u8; 16],
}

/// รวมการเก็บข้อมูล Peer Address เชื่อมระหว่าง IPv4 กับ IPv6
/// ผ่าน Union แบบ `ManuallyDrop` เพื่อลดขนาดและตรงกับ layout ของ C-API
#[repr(C)]
#[derive(Clone, Copy)]
union PeerAddresssData {
    v4: u32,
    v6: std::mem::ManuallyDrop<IpV6Data>,
}

/// ที่อยู่การเชื่อมต่อของผู้ใช้ (Peer Address) สำหรับอ้างอิง Network Node ของ open.mp
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeerAddress {
    /// ระบุว่าเป็นที่อยู่ IPv6 (True) หรือ IPv4 (False)
    ipv6: bool,
    data: PeerAddresssData,
}

impl PartialEq for PeerAddress {
    fn eq(&self, other: &Self) -> bool {
        if self.ipv6 != other.ipv6 {
            return false;
        }
        // SAFETY: `self.ipv6` and `other.ipv6` match, so both read the active union variant.
        unsafe {
            if self.ipv6 {
                self.data.v6.bytes == other.data.v6.bytes
            } else {
                self.data.v4 == other.data.v4
            }
        }
    }
}

impl Debug for PeerAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut s = f.debug_struct("PeerAddress");
        s.field("ipv6", &self.ipv6);
        // SAFETY: reads only the union variant indicated by `self.ipv6`.
        if self.ipv6 {
            s.field("v6", &Ipv6Addr::from(unsafe { self.data.v6.bytes }));
        } else {
            s.field("v4", &Ipv4Addr::from(unsafe { self.data.v4.to_be() }));
        }
        s.finish()
    }
}

impl Display for PeerAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.ipv6 {
            write!(f, "{}", Ipv6Addr::from(unsafe { self.data.v6.bytes }))
        } else {
            write!(f, "{}", Ipv4Addr::from(unsafe { self.data.v4.to_be() }))
        }
    }
}

/// หมายเลขไอดีและตำแหน่งเชื่อมต่อของลูกข่าย (Peer Network ID)
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct NetworkID {
    /// ที่อยู่ไอพีของผู้เล่น (Peer Address)
    pub address: PeerAddress,
    /// หมายเลขพอร์ตการเชื่อมต่อ (Port)
    pub port: u16,
}

impl Display for NetworkID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.address, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::{IpV6Data, PeerAddress, PeerAddresssData, PeerDisconnectReason};
    use num_traits::FromPrimitive;

    #[test]
    fn ipv6_data_size_matches_c_abi() {
        assert_eq!(std::mem::size_of::<IpV6Data>(), 16);
    }

    #[test]
    fn peer_address_eq_respects_tag() {
        let v4 = PeerAddress {
            ipv6: false,
            data: PeerAddresssData { v4: 0x0100_007F },
        };
        let v6 = PeerAddress {
            ipv6: true,
            data: PeerAddresssData {
                v6: std::mem::ManuallyDrop::new(IpV6Data { bytes: [0; 16] }),
            },
        };
        assert_ne!(v4, v6);
        assert_eq!(v4, v4);
        assert_eq!(v6, v6);
    }

    #[test]
    fn peer_disconnect_reason_from_invalid_defaults() {
        assert_eq!(
            PeerDisconnectReason::from_i32(999).unwrap_or_default(),
            PeerDisconnectReason::PeerDisconnectReasonTimeout
        );
    }
}
