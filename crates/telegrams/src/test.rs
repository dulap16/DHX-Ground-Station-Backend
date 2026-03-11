use std::fmt;
#[derive(serde::Serialize, serde::Deserialize)]

pub struct Test {
    pub index: i32,
    pub message: String,
}

impl fmt::Display for Test {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Test {{ index: {}, message: {} }}", self.index, self.message)
    }   
}