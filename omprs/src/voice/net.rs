//! ระบบการจัดการ Network แบบ Lock-free สำหรับ sampvoice ช่วยรองรับคนจำนวนมากเกินหลักพัน
use dashmap::DashMap;
use lazy_static::lazy_static;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::net::UdpSocket;

pub use omprs_core::events::Events;
pub use omprs_core::players::Player;
pub use omprs_core::runtime::run_on_main_thread;

use crate::voice::packets::{
    ControlPacketHeader,  VoicePacketHeader, VoicePacketType, calc_crc32c_hash,
};
use crate::voice::streams::STREAM_POOL;

/// ขนาดซองจดหมาย Voice Packet ที่ใหญ่สุดที่อนุญาตให้ส่งเข้ามาได้
const MAX_VOICE_PACKET_SIZE: usize = 1400;

/// หมายเลขประจำตัวของ Packet คอนโทรลของ RakNet
const RAKNET_CONTROL_PACKET_ID: i32 = 222;

// โครงสร้างข้อมูลเก็บสเตทส่วนกลางตลอดอายุการทำงานของเซิร์ฟเวอร์
lazy_static! {
    pub static ref SV_STATE: Arc<SvState> = Arc::new(SvState::new());
}

/// ข้อมูลสถานะและฐานข้อมูลใน Ram แบบ Lock-Free (DashMap) คล่องตัวกว่า RwLock
pub struct SvState {
    /// บ่งบอกว่า Background Worker กำลังรันอยู่หรือไม่
    pub is_running: AtomicBool,
    /// จับคู่ Server Key แฝงไปหาเลขผู้เล่น (Player ID)
    pub key_to_player: DashMap<u32, u16>,
    /// จับคู่เลขผู้เล่นกับ IP/Port จริง (เพื่อส่งเสียงย้อนกลับ)
    pub player_to_addr: DashMap<u16, SocketAddr>,
    /// สถานะว่าผู้เล่นพร้อมไมค์หรือหลุด
    pub player_status: DashMap<u16, bool>,
}

impl SvState {
    pub fn new() -> Self {
        Self {
            is_running: AtomicBool::new(false),
            key_to_player: DashMap::new(),
            player_to_addr: DashMap::new(),
            player_status: DashMap::new(),
        }
    }
}

/// เรียกครั้งแรกตอนเซิร์ฟเวอร์ GameMode `main()` ติดเครื่อง
pub fn init(port: u16) {
    if SV_STATE.is_running.swap(true, Ordering::SeqCst) {
        log::warn!("[sv:net] ระบบไลบรารีสเตทสั่งวิ่งไว้อยู่แล้ว..");
        return;
    }

    log::info!("[sv:net] กำลังเสก tokio UDP worker ขึ้นมารับไมค์ที่พอร์ต {}", port);

    let state = SV_STATE.clone();

    // ดึง Thread ว่างใน tokio มารันการรับเข้าแพ็กเก็ต UDP ขนานกับลูป Gamemode แบบไม่มีสกัดขา
    crate::run_async!(async move {
        let bind_addr = format!("0.0.0.0:{}", port);
        let socket = match UdpSocket::bind(&bind_addr).await {
            Ok(s) => s,
            Err(e) => {
                log::error!("[sv:net] พอร์ต UDP สำหรับไมค์ไม่ว่างหรือติดปัญหา: {}", e);
                state.is_running.store(false, Ordering::SeqCst);
                return;
            }
        };

        log::info!("[sv:net] พร้อมทำงาน! ฟัง UDP อยู่ที่วง {}", bind_addr);

        let socket = Arc::new(socket);
        let mut buf = [0u8; MAX_VOICE_PACKET_SIZE];

        while state.is_running.load(Ordering::SeqCst) {
            match socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    // หากโดนยิงขยะเข้ามาที่ขนาดเล็กกว่า Header เราทิ้งทั้งหมด ตัดลูปป้องกันการโดน Flood
                    if len < VoicePacketHeader::header_size() {
                        continue;
                    }

                    // ปั้นส่งเข้าไปยังระบบจัดการ Packet (ทำงานแบบ Async)
                    handle_incoming_voice_packet(&buf[..len], addr, &state, &socket).await;
                }
                Err(e) => {
                    log::warn!("[sv:net] UDP recv_from error: {}", e);
                }
            }
        }
    });

    // รัน Timer สำหรับอัปเดตระยะ 3D ของ Local Stream เป็นระยะๆ บน Main Thread
    crate::run_async!(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(500));
        loop {
            interval.tick().await;

            // สั่งตรวจสอบข้อมูลเกม (FFI) จาก Main Thread อย่างปลอดภัยโดยไม่บล็อก Network Thread
            omprs_core::runtime::run_on_main_thread(|| {
                crate::voice::streams::STREAM_POOL.process_tick();
            });
        }
    });

    // อีเวนต์ RakNet ย้ายไปให้ GameMode เรียกเองผ่าน handle_control_packet เพื่อลดปัญหาชนกับเซิร์ฟเวอร์หลัก
}

/// การจัดการ Packet UDP เสียง (Voice Data)
async fn handle_incoming_voice_packet(
    data: &[u8],
    addr: SocketAddr,
    state: &Arc<SvState>,
    socket: &Arc<UdpSocket>,
) {
    // โหลดข้อมูลแปลง Header ระวังเรื่อง Pointers Alignment บน Rust
    let header = unsafe { std::ptr::read_unaligned(data.as_ptr() as *const VoicePacketHeader) };

    // ถ้าแพ็กเก็ตโดนยิงมาสั้นกว่าความยาวปลอม (โดนตัดตอน หรือส่งมาก่อกวน)
    if data.len() < header.full_size() {
        return;
    }

    // ถอดรหัสหาสายลายเซ็น (Hash) ตรวจว่าไม่ใช่แพ็กเก็ตปลอมแปลกปลอม
    let calculated_hash = calc_crc32c_hash(&data[4..header.full_size()], 0);
    if header.hash != calculated_hash {
        log::debug!("[sv:net] แฮชไม่ตรง ป้องกันแพ็กเก็ตแหกตาจาก {}", addr);
        return;
    }

    // หากตัวผู้เล่น Server Key ในแมพ ไม่มีตัวตน
    let player_id = {
        let header_svrkey = { header.svrkey };
        match state.key_to_player.get(&header_svrkey) {
            Some(entry) => *entry,
            None => return,
        }
    };

    // จำที่อยู่ล่าสุดไว้ส่งแพ็กเก็ตเสียงตอนที่มีคนพูดส่งกลับ
    state.player_to_addr.insert(player_id, addr);

    match header.packet as u8 {
        p if p == VoicePacketType::KeepAlive as u8 => {
            // แพ็กเก็ตส่งมาตอดต่ออายุเชื่อมต่อ แค่จำ SocketAddr อย่างเดียวก็พอ
        }
        p if p == VoicePacketType::VoicePacket as u8 => {
            // ดึงท่อเสียงที่ผู้เล่นกำลังพูดใส่
            let stream_id = header.stream;

            if let Some(stream) = STREAM_POOL.get_stream(stream_id) {
                // ตรวจสอบความปลอดภัย: ผู้เล่นมีสิทธิ์ในไมค์ท่อนี้หรือไม่ (ป้องกันคนแฮกแพ็กเก็ตคุยข้ามห้อง)
                if !stream.can_speak(player_id) {
                    return;
                }

                // สแกนหาคนฟังทั้งหมดในท่อเสียงนี้
                for listener_ref in stream.listeners.iter() {
                    let listener_id = *listener_ref;

                    // เราไม่จำเป็นต้องด่าเสียงอัดเข้าหูตัวเอง
                    if listener_id == player_id {
                        continue;
                    }

                    // ค้นหาช่องทาง UDP Address ของปลายทาง
                    if let Some(target_addr_ref) = state.player_to_addr.get(&listener_id) {
                        let target_addr = *target_addr_ref;

                        // ฟอร์เวิร์ด (Forward) ก้อน Byte เสียง ส่งตรงไปยัง IP ผู้เล่นเป้าหมาย
                        // เราส่งแบบ Asynchronous โดยไม่รอบล็อก
                        let send_socket = socket.clone();
                        let payload = data.to_vec(); // clone ก้อน byte เล็กน้อยเพื่อให้ memory สะอาดใน Async
                        crate::run_async!(async move {
                            let _ = send_socket.send_to(&payload, target_addr).await;
                        });
                    }
                }
            }
        }
        _ => {}
    }
}

/// ฟังก์ชันประมวลผล Control Packet สำหรับให้ระบบหลักเรียกชดเชยเมื่อมี Packet เข้ามา (ใน on_receive_packet ของ GameMode)
pub fn handle_control_packet(player: &Player, id: i32, data_ptr: *mut u8, data_len: i32) -> bool {
    // หากไม่ใช่ 222 ปล่อยผ่านให้ปรกติ
    if id != RAKNET_CONTROL_PACKET_ID {
        return true;
    }

    if !SV_STATE.is_running.load(Ordering::SeqCst) {
        return true;
    }

    // ลบขยะทิ้งเพื่อให้ C++ ไม่ต้องทำอะไรเพิ่ม
    if data_ptr.is_null() || data_len <= 0 {
        return false;
    }

    unsafe {
        let bytes = std::slice::from_raw_parts(data_ptr, data_len as usize);

        // ถอดรหัส ControlPacketHeader (4 ไบต์)
        if bytes.len() >= ControlPacketHeader::header_size() {
            let header = std::ptr::read_unaligned(bytes.as_ptr() as *const ControlPacketHeader);

            // ป้องกันการแครชถ้าส่ง Payload ยาวยิ่งกว่า Packet จริง
            if bytes.len() >= header.full_size() {
                let header_packet = { header.packet }; // เอาเข้า local binding กัน Error C-packed unaligned ptr

                log::debug!(
                    "[sv:net] ตรวจพบ ControlPacket (ID: {}) จากเพลเยอร์ {:?}",
                    header_packet,
                    player.get_id()
                );

                // ถอดรหัสประเภทของโค้ดสั่งการ (Control Packet) ที่มาจากฝั่ง Client
                // ส่วนใหญ่ Client จะรับอย่างเดียวจาก Server ยกเว้นบางแพ็กเก็ต
                log::debug!(
                    "[sv:net] ได้รับ ControlPacket (ID: {}) ที่ไม่ได้จัดการจากผู้เล่น",
                    header_packet
                );
            }
        }
    }

    false
}
