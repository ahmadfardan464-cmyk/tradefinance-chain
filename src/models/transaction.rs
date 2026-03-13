use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub from: String,
    pub to: String,
    pub amount: f64,
    pub currency: String,
    pub tx_type: TransactionType,
    pub status: TransactionStatus,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub executed_at: Option<DateTime<Utc>>,
    pub metadata: TransactionMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionType {
    LCPayment,
    InvoiceFunding,
    InvoiceRepayment,
    FeePayment,
    Refund,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TransactionStatus {
    Pending,
    Processing,
    Completed,
    Failed,
    Reversed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionMetadata {
    pub related_lc: Option<String>,
    pub related_invoice: Option<String>,
    pub bank_reference: Option<String>,
    pub smart_contract_tx: Option<String>,
}

impl Transaction {
    pub fn new(
        from: &str,
        to: &str,
        amount: f64,
        currency: &str,
        tx_type: TransactionType,
        description: &str,
    ) -> Self {
        Transaction {
            id: Uuid::new_v4().to_string(),
            from: from.to_string(),
            to: to.to_string(),
            amount,
            currency: currency.to_string(),
            tx_type,
            status: TransactionStatus::Pending,
            description: description.to_string(),
            created_at: Utc::now(),
            executed_at: None,
            metadata: TransactionMetadata {
                related_lc: None,
                related_invoice: None,
                bank_reference: None,
                smart_contract_tx: None,
            },
        }
    }
}
