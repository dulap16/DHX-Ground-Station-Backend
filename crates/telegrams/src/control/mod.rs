pub mod state_command;
pub mod diagnostics_request;
pub mod emergency_brake;
pub mod heartbeat;

use state_command::StateCommand;
use diagnostics_request::DiagnosticsRequest;
use emergency_brake::EmergencyBrake;
use heartbeat::Heartbeat;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "command", content = "payload")]
pub enum CommandTelegram {
    Precharge,
    Discharge,
    State(StateCommand),
    Diagnostics(DiagnosticsRequest),
    EmergencyBrake(EmergencyBrake),
    Heartbeat(Heartbeat),
}
