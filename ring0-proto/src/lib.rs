use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Heartbeat {
    pub timestamp: u64,
    pub status: String,
}
