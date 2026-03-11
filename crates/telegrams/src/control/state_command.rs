#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum PodState {
    Idle,
    Ready,
    Accelerating,
    Cruising,
    Braking,
    Stopped,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct StateCommand {
    pub target_state: PodState,
}
