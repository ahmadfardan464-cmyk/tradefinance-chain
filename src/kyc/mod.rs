//! KYC Module (Simplified)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KYCRecord {
    pub user_id: String,
    pub status: String,
    pub submitted_at: String,
}

pub struct KYCManager;

impl KYCManager {
    pub fn new() -> Self {
        KYCManager
    }
    
    pub async fn submit_kyc(&self,
        user_id: &str,
    ) -> anyhow::Result<KYCRecord> {
        Ok(KYCRecord {
            user_id: user_id.to_string(),
            status: "pending".to_string(),
            submitted_at: chrono::Utc::now().to_rfc3339(),
        })
    }
}
