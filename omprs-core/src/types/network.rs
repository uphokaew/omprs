//! Network statistics, peer addresses, and disconnect reason types.
//!
//! C-ABI structs exposing per-peer and server-wide network metrics,
//! IPv4/IPv6 peer addresses, and disconnect reasons.

use std::{
    fmt::{Debug, Display},
    net::{Ipv4Addr, Ipv6Addr},
};

/// Reason why a client disconnected from the server.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug, num_derive::FromPrimitive, Default)]
pub enum PeerDisconnectReason {
    /// Connection timed out.
    #[default]
    PeerDisconnectReasonTimeout,
    /// Client quit normally.
    PeerDisconnectReasonQuit,
    /// Client was kicked or banned.
    PeerDisconnectReasonKicked,
    /// Custom/unused legacy disconnect reason.
    PeerDisconnectReasonCustom,
    /// Gamemode ended.
    PeerDisconnectReasonModeEnd,
}

/// Per-player or server-wide network statistics snapshot.
/// Includes packetloss percentage, retries, and bandwidth (BPS).
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct NetworkStats {
    /// Connection start timestamp in milliseconds.
    pub connection_start_time: u32,
    /// Total size of queued outgoing network messages.
    pub message_send_buffer: u32,
    /// Total number of messages sent.
    pub messages_sent: u32,
    /// Total bytes sent.
    pub total_bytes_sent: u32,
    /// Total ACK packets sent.
    pub acknowlegements_sent: u32,
    /// Number of pending outgoing ACKs.
    pub acknowlegements_pending: u32,
    /// Messages currently queued for retransmission.
    pub messages_on_resend_queue: u32,
    /// Total resent messages.
    pub message_resends: u32,
    /// Total bytes resent.
    pub messages_total_bytes_resent: u32,
    /// Packet loss percentage.
    pub packetloss: f32,
    /// Total messages received.
    pub messages_received: u32,
    /// Messages received per second.
    pub messages_received_per_second: u32,
    /// Total bytes received.
    pub bytes_received: u32,
    /// Total ACK packets received.
    pub acknowlegements_received: u32,
    /// Duplicate ACK packets received.
    pub duplicate_acknowlegements_received: u32,
    /// Total connection bandwidth in bits per second.
    pub bits_per_second: f64,
    /// Current outgoing bandwidth in bits per second.
    pub bps_sent: f64,
    /// Current incoming bandwidth in bits per second.
    pub bps_received: f64,
    /// Per-peer flag indicating whether the connection is active.
    pub is_active: bool,
    /// Connection encryption/protocol mode.
    pub connect_mode: i32,
    /// Elapsed connection duration in milliseconds.
    pub connection_elapsed_time: u32,
}

/// 16-byte IPv6 address matching the open.mp C-API layout.
#[repr(C)]
#[derive(Clone, Copy)]
union IpV6Data {
    /// Eight 16-bit IPv6 address segments.
    segments: [u16; 8],
    /// Raw 16-byte representation.
    bytes: [u8; 16],
}

/// C-ABI union storing either an IPv4 or IPv6 address.
/// Uses `ManuallyDrop` to match the C-API layout exactly.
#[repr(C)]
#[derive(Clone, Copy)]
union PeerAddresssData {
    v4: u32,
    v6: std::mem::ManuallyDrop<IpV6Data>,
}

/// Peer IP address (IPv4 or IPv6) for an open.mp network endpoint.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PeerAddress {
    /// `true` when the address holds IPv6 data, `false` for IPv4.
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

/// Network endpoint identifying a peer by address and port.
#[repr(C)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub struct NetworkID {
    /// Peer IP address.
    pub address: PeerAddress,
    /// Peer UDP port.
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
