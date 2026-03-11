#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct BarcodeSensor {
    pub sensor_id: i8,
    pub position: f32,
    pub velocity: u8,
}