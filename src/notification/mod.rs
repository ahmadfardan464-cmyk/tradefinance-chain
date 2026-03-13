//! Notification Module (Simplified)
//! Tanpa HTTP calls untuk menghindari dependency issues

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

pub struct NotificationManager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: String,
    pub user_id: String,
    pub notification_type: String,
    pub subject: String,
    pub message: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl NotificationManager {
    pub fn new() -> Self {
        NotificationManager
    }
    
    pub fn create_notification(&self, user_id: &str, subject: &str, message: &str) -> Notification {
        Notification {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            notification_type: "telegram".to_string(),
            subject: subject.to_string(),
            message: message.to_string(),
            status: "pending".to_string(),
            created_at: Utc::now(),
        }
    }
}
