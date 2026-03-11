#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum PodState {
    Idle,
    Sync,
    Boot,
    HighVoltageActive,
    Demo,
    Emergency,
    Maintenance,
    Movement,
    Levitation,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct StateCommand {
    pub target_state: PodState,
}
