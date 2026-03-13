use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Health {
    pub service: &'static str,
    pub status: &'static str,
    pub timestamp: chrono::DateTime<Utc>,
}

pub fn health() -> Health {
    Health {
        service: "connection-manager",
        status: "ok",
        timestamp: Utc::now(),
    }
}

pub fn correlation_id() -> Uuid {
    Uuid::new_v4()
}
