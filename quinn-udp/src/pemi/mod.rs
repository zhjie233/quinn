#![allow(unused, unreachable_pub)]

use std::time;

/// use first 8 bytes + last 8 bytes of UDP payload as packet id
/// return hex string
pub fn packet_id(pkt: &[u8]) -> String {
    let mut id = String::new();
    for i in 0..8 {
        id.push_str(&format!("{:02x}", pkt[i]));
    }
    for i in 0..8 {
        id.push_str(&format!("{:02x}", pkt[pkt.len() - 8 + i]));
    }
    id
}

#[derive(Debug)]
pub struct PeerTime {
    start_time: time::SystemTime,
}
impl PeerTime {
    pub fn new(start_time: &f64) -> Self {
        Self {
            start_time: time::SystemTime::UNIX_EPOCH
                + std::time::Duration::from_secs_f64(*start_time),
        }
    }

    pub fn elapsed(&self) -> time::Duration {
        let now = time::SystemTime::now();
        now.duration_since(self.start_time).unwrap()
    }
}
