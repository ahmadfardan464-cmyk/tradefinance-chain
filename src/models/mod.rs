use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

// Letter of Credit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LetterOfCredit {
    pub id: String,
    pub lc_number: String,
    pub applicant_id: String,
    pub applicant_name: String,
    pub beneficiary_id: String,
    pub beneficiary_name: String,
    pub issuing_bank_id: String,
    pub issuing_bank_name: String,
    pub advising_bank_id: Option<String>,
    pub amount: f64,
    pub currency: String,
    pub expiry_date: DateTime<Utc>,
    pub description: String,
    pub status: LCStatus,
    pub created_at: DateTime<Utc>,
    pub issued_at: Option<DateTime<Utc>>,
    pub documents_hash: Option<String>,
    pub shipping_doc_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LCStatus {
    Draft,
    PendingApproval,
    Issued,
    DocumentsPresented,
    Accepted,
    Rejected,
    Closed,
}

// Invoice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: String,
    pub invoice_number: String,
    pub issuer_id: String,
    pub issuer_name: String,
    pub payer_id: String,
    pub payer_name: String,
    pub amount: f64,
    pub currency: String,
    pub due_date: DateTime<Utc>,
    pub issue_date: DateTime<Utc>,
    pub status: InvoiceStatus,
    pub tokenized: bool,
    pub token_id: Option<String>,
    pub funded_by: Option<String>,
    pub funded_at: Option<DateTime<Utc>>,
    pub paid_at: Option<DateTime<Utc>>,
    pub document_url: Option<String>,
    pub trade_description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Created,
    Tokenized,
    Funded,
    Paid,
    Overdue,
    Defaulted,
}

// User
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub user_type: UserType,
    pub company_name: String,
    pub company_reg_number: String,
    pub wallet_address: Option<String>,
    pub kyc_verified: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserType {
    Exporter,
    Importer,
    Bank,
    Investor,
    Auditor,
}

// Dashboard Stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_lcs: i64,
    pub total_lcs_value: f64,
    pub active_lcs: i64,
    pub total_invoices: i64,
    pub total_invoices_value: f64,
    pub tokenized_invoices: i64,
    pub funded_invoices: i64,
    pub total_users: i64,
    pub volume_30d: f64,
}

// Request DTOs
#[derive(Debug, Clone, Deserialize)]
pub struct CreateLCRequest {
    pub applicant_id: String,
    pub beneficiary_id: String,
    pub issuing_bank_id: String,
    pub advising_bank_id: Option<String>,
    pub amount: f64,
    pub currency: String,
    pub expiry_date: DateTime<Utc>,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateInvoiceRequest {
    pub issuer_id: String,
    pub payer_id: String,
    pub amount: f64,
    pub currency: String,
    pub due_date: DateTime<Utc>,
    pub trade_description: String,
    pub document_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FundInvoiceRequest {
    pub investor_id: String,
    pub investment_amount: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
    pub user_type: UserType,
    pub company_name: String,
    pub company_reg_number: String,
}
