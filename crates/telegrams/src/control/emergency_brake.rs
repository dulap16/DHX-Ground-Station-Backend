#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct EmergencyBrake {
    pub reason: String,
}
