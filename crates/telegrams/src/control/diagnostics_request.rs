#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum DiagnosticsTarget {
    All,
    Propulsion,
    Levitation,
    Thermal,
    Powertrain,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct DiagnosticsRequest {
    pub target: DiagnosticsTarget,
}
