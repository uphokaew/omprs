pub mod events;
pub mod functions;
pub use functions::load_functions;

// #[must_use]
// /// ส่งข้อมูล RakNet Packet แบบดิบ (Byte Array) ไปยังผู้เล่นทุกคนในเซิร์ฟเวอร์
// pub fn broadcast_packet(data: &[u8], channel: i32, skip_player_id: i32) -> bool {
//     functions::Core_BroadcastPacket(
//         data.as_ptr() as usize,
//         data.len() as i32,
//         channel,
//         skip_player_id,
//     )
// }

// #[must_use]
// /// ส่งข้อมูล RakNet RPC แบบดิบ (Byte Array) ไปยังผู้เล่นทุกคนในเซิร์ฟเวอร์
// pub fn broadcast_rpc(id: i32, data: &[u8], channel: i32, skip_player_id: i32) -> bool {
//     functions::Core_BroadcastRPC(
//         id,
//         data.as_ptr() as usize,
//         data.len() as i32,
//         channel,
//         skip_player_id,
//     )
// }
