#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct OffsetSensor {
    pub id: i8,
    pub offset: f32,
}
