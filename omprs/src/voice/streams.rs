//! ระบบจำลองท่อเสียง (Voice Streams) แบบ Local, Global สำหรับกระจายแพ็กเก็ตเสียงให้ผู้เล่น
use dashmap::DashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// ประเภทของกระแสเสียง (Stream Type)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamType {
    Global,
    LocalPlayer,
    LocalVehicle,
    LocalObject,
}

use crate::voice::packets::{
    ControlPacketHeader, ControlPacketType, ControlStreamCreate, ControlStreamDelete,
};
use omprs_core::players::Player;

/// โครงสร้างพื้นฐานของท่อเสียงทุกประเภท
pub struct VoiceStream {
    /// รหัสประจำตัวของท่อเสียง (Stream ID)
    pub stream_id: u32,
    /// ประเภทของสตรีม
    pub stream_type: StreamType,
    /// สีบอกสตรีมในเกม
    pub color: u32,
    /// ชื่อของสตรีม
    pub name: String,
    /// เป้าหมายของ Local Stream เช่น รหัสผู้เล่นที่เป็นจุดกำเนิดเสียง (ถ้ามี)
    pub target_id: Option<u16>,
    /// สถานะว่าถูกลบไปแล้วหรือยัง
    pub is_deleted: AtomicBool,
    /// ระยะเสียงไกลสุด (สำหรับท่อ Local) เก็บแบบ AtomicU32 แปลงจาก f32
    pub distance: std::sync::atomic::AtomicU32,
    /// กลุ่มของเลขผู้ใช้ที่กำลังดักฟัง (Listen) อยู่ในท่อนี้ (ใช้ DashSet เพื่อความเร็วระดับ Lock-Free)
    pub listeners: DashSet<u16>,
    /// กลุ่มของคนที่ถือไมค์ (Speaker) พูดใส่ท่อนี้ได้
    pub speakers: DashSet<u16>,

    // เก็บ Buffer ของแพ็กเกตที่สร้างไว้แล้วเพื่อความเร็วในการส่งซ้ำ
    cached_attach_payload: Vec<u8>,
    cached_detach_payload: Vec<u8>,
}

impl VoiceStream {
    pub fn new(
        stream_id: u32,
        stream_type: StreamType,
        color: u32,
        name: String,
        target_id: Option<u16>,
    ) -> Self {
        // สร้าง Payload เตรียมไว้ล่วงหน้าเพื่อไม่ต้องสร้างใหม่ทุกครั้งที่ Attach
        let mut attach_payload = Vec::new();
        let mut name_bytes = name.as_bytes().to_vec();
        name_bytes.push(0); // Null-terminated C string

        if stream_type == StreamType::Global {
            let info = ControlStreamCreate {
                stream: stream_id as u16,
                distance: 0.0, // Global Streams usually have infinite distance or 0.0
            };
            attach_payload = ControlPacketHeader::build_payload(
                ControlPacketType::StreamCreate,
                &info,
                &name_bytes,
            );
        } else {
            // สำหรับ Local Streams ปัจจุบันไม่ได้สร้าง Packet เตรียมไว้เพราะส่งตามตำแหน่ง
            // แต่จะสร้าง Payload ว่างๆ ไปก่อน (สามารถอัปเดตต่อได้หากต้องส่ง CreateLStreamPacket ให้ Client)
        }

        let detach_info = ControlStreamDelete {
            stream: stream_id as u16,
        };
        let detach_payload =
            ControlPacketHeader::build_payload(ControlPacketType::StreamDelete, &detach_info, &[]);

        Self {
            stream_id,
            stream_type,
            color,
            name,
            target_id,
            is_deleted: AtomicBool::new(false),
            distance: std::sync::atomic::AtomicU32::new(50.0_f32.to_bits()), // ค่าเริ่มต้นคือระยะ 50 เมตร
            listeners: DashSet::new(),
            speakers: DashSet::new(),
            cached_attach_payload: attach_payload,
            cached_detach_payload: detach_payload,
        }
    }

    /// เพิ่มผู้ฟังเข้าท่อนี้
    pub fn attach_listener(&self, player_id: u16) -> bool {
        if self.listeners.insert(player_id) {
            // แจ้งให้ฝั่ง Client รู้ว่าเปิดท่อผ่าน UDP แล้ว
            if let Some(player) = Player::from_id(player_id as i32) {
                player.send_packet(&self.cached_attach_payload, 222, false);
            }
            true
        } else {
            false
        }
    }

    /// เอาผู้ฟังออกจากท่อนี้
    pub fn detach_listener(&self, player_id: u16) -> bool {
        if self.listeners.remove(&player_id).is_some() {
            if let Some(player) = Player::from_id(player_id as i32) {
                player.send_packet(&self.cached_detach_payload, 222, false);
            }
            true
        } else {
            false
        }
    }

    /// อนุญาตให้ผู้เล่นพูดในท่อนี้
    pub fn attach_speaker(&self, player_id: u16) {
        self.speakers.insert(player_id);
    }

    /// ลบสิทธิ์ผู้เล่นในการพูดในท่อนี้
    pub fn detach_speaker(&self, player_id: u16) {
        self.speakers.remove(&player_id);
    }

    /// ตรวจสอบว่าผู้เล่นมีสิทธิ์ส่งเสียงเข้าท่อนี้หรือไม่
    pub fn can_speak(&self, player_id: u16) -> bool {
        self.speakers.contains(&player_id)
    }
}

// -----------------------------------------------------
// ตัวจัดการและรวบรวมท่อเสียงทั้งหมด (Stream Manager)
// -----------------------------------------------------
use dashmap::DashMap;
use lazy_static::lazy_static;

lazy_static! {
    /// ฐานข้อมูลเก็บท่อเสียงทั้งหมดในเซิร์ฟเวอร์
    pub static ref STREAM_POOL: Arc<StreamManager> = Arc::new(StreamManager::new());
}

pub struct StreamManager {
    /// ID ท่อเสียงตัวต่อไปที่จะเกิด (Auto-Increment)
    next_stream_id: AtomicI32,
    /// แหล่งเก็บท่อเสียงทั้งหมด อ้างอิงด้วย ID ท่อ
    streams: DashMap<u32, Arc<VoiceStream>>,
}

impl StreamManager {
    pub fn new() -> Self {
        Self {
            next_stream_id: AtomicI32::new(1),
            streams: DashMap::new(),
        }
    }

    /// สร้างท่อ Global
    pub fn create_global_stream(&self, color: u32, name: String) -> Arc<VoiceStream> {
        let id = self.next_stream_id.fetch_add(1, Ordering::SeqCst) as u32;
        let stream = Arc::new(VoiceStream::new(id, StreamType::Global, color, name, None));
        self.streams.insert(id, stream.clone());
        stream
    }

    /// สร้างท่อ Local (ระยะใกล้)
    pub fn create_local_stream(
        &self,
        stream_type: StreamType,
        distance: f32,
        color: u32,
        name: String,
        target_id: Option<u16>,
    ) -> Arc<VoiceStream> {
        let id = self.next_stream_id.fetch_add(1, Ordering::SeqCst) as u32;
        let stream = Arc::new(VoiceStream::new(id, stream_type, color, name, target_id));
        stream.distance.store(distance.to_bits(), Ordering::Relaxed);
        self.streams.insert(id, stream.clone());
        stream
    }

    /// ดึงข้อมูลท่อเสียงจากไอดี
    pub fn get_stream(&self, stream_id: u32) -> Option<Arc<VoiceStream>> {
        let r = self.streams.get(&stream_id);
        match r {
            Some(v) => Some(v.clone()),
            None => None,
        }
    }

    /// ผู้เล่นลุกออกจากเซิร์ฟเวอร์ ให้ดึงเขาทิ้งจากทุกท่อไปเลย
    pub fn remove_player_from_all(&self, player_id: u16) {
        for entry in self.streams.iter() {
            entry.value().detach_listener(player_id);
            entry.value().speakers.remove(&player_id);
        }
    }

    /// อัปเดตระยะและคำนวณการได้ยินของผู้เล่นใน Local Streams (เรียกใช้งานจาก Main Thread / GameMode Tick Timer)
    pub fn process_tick(&self) {
        // [OPTIMIZATION] แคชพิกัดของผู้เล่นทั้งหมดในรอบ Tick นี้เพื่อลดการเรียก FFI `Player::from_id` ซ้ำซ้อน O(N*M) ให้เหลือแค่ O(N)
        let mut player_positions = std::collections::HashMap::new();
        for status_entry in crate::voice::net::SV_STATE.player_status.iter() {
            let id = *status_entry.key();
            if let Some(player) = Player::from_id(id as i32) {
                player_positions.insert(id, player.get_pos());
            }
        }

        for entry in self.streams.iter() {
            let stream = entry.value();

            if stream.stream_type == StreamType::LocalPlayer {
                if let Some(target_id) = stream.target_id {
                    let max_dist =
                        f32::from_bits(stream.distance.load(std::sync::atomic::Ordering::Relaxed));

                    if let Some(&target_pos) = player_positions.get(&target_id) {
                        for status_entry in crate::voice::net::SV_STATE.player_status.iter() {
                            let other_id = *status_entry.key();
                            if other_id == target_id {
                                continue;
                            }

                            if let Some(&other_pos) = player_positions.get(&other_id) {
                                let dx = target_pos.x - other_pos.x;
                                let dy = target_pos.y - other_pos.y;
                                let dz = target_pos.z - other_pos.z;
                                let dist = (dx * dx + dy * dy + dz * dz).sqrt();

                                if dist <= max_dist {
                                    if !stream.listeners.contains(&other_id) {
                                        stream.attach_listener(other_id);
                                    }
                                } else {
                                    if stream.listeners.contains(&other_id) {
                                        stream.detach_listener(other_id);
                                    }
                                }
                            } else {
                                if stream.listeners.contains(&other_id) {
                                    stream.detach_listener(other_id);
                                }
                            }
                        }
                    } else {
                        // หากหา Target Player ไม่เจอ ค่อยล้างทิ้งหรือตรวจสอบใน Tick ถัดไป
                    }
                }
            } else if stream.stream_type == StreamType::LocalVehicle
                || stream.stream_type == StreamType::LocalObject
            {
                // TODO: คำนวณระยะของ Vehicle และ Object ในอนาคต
            }
        }
    }
}
