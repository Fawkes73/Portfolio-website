use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCommand {
    pub id: Uuid,
    pub action: String,
}

pub fn service_name() -> &'static str {
    "notification-service"
}
