#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Heartbeat {
    pub sequence: u32,
    pub timestamp_ms: u64,
}
