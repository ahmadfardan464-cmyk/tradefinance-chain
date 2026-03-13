//! Bank Module (Simplified)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankAccount {
    pub account_number: String,
    pub balance: f64,
}

pub struct BankIntegration;

impl BankIntegration {
    pub fn new(_url: &str, _key: &str) -> Self {
        BankIntegration
    }
    
    pub async fn get_balance(&self,
        _account: &str,
    ) -> anyhow::Result<BankAccount> {
        Ok(BankAccount {
            account_number: "****1234".to_string(),
            balance: 1000000.0,
        })
    }
}
