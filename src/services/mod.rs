use crate::models::*;
use crate::db::Database;
use anyhow::Result;
use uuid::Uuid;
use chrono::Utc;

pub struct TradeFinanceService {
    db: Database,
}

impl TradeFinanceService {
    pub fn new(db: Database) -> Self {
        TradeFinanceService { db }
    }
    
    pub async fn create_user(&self, req: CreateUserRequest) -> Result<User> {
        let user = User {
            id: Uuid::new_v4().to_string(),
            name: req.name,
            email: req.email,
            user_type: req.user_type,
            company_name: req.company_name,
            company_reg_number: req.company_reg_number,
            wallet_address: None,
            kyc_verified: false,
            created_at: Utc::now(),
        };
        
        self.db.create_user(&user).await?;
        Ok(user)
    }
    
    pub async fn get_user(&self, id: &str) -> Result<Option<User>> {
        self.db.get_user(id).await
    }
    
    pub async fn create_lc(&self, req: CreateLCRequest) -> Result<LetterOfCredit> {
        let applicant = self.db.get_user(&req.applicant_id).await?;
        let beneficiary = self.db.get_user(&req.beneficiary_id).await?;
        let issuing_bank = self.db.get_user(&req.issuing_bank_id).await?;
        
        let lc = LetterOfCredit {
            id: Uuid::new_v4().to_string(),
            lc_number: format!("LC-{}-{:04}", Utc::now().format("%Y%m%d"), rand::random::<u16>()),
            applicant_id: req.applicant_id,
            applicant_name: applicant.as_ref().map(|u| u.name.clone()).unwrap_or_default(),
            beneficiary_id: req.beneficiary_id,
            beneficiary_name: beneficiary.as_ref().map(|u| u.name.clone()).unwrap_or_default(),
            issuing_bank_id: req.issuing_bank_id,
            issuing_bank_name: issuing_bank.as_ref().map(|u| u.company_name.clone()).unwrap_or_default(),
            advising_bank_id: req.advising_bank_id,
            amount: req.amount,
            currency: req.currency,
            expiry_date: req.expiry_date,
            description: req.description,
            status: LCStatus::Draft,
            created_at: Utc::now(),
            issued_at: None,
            documents_hash: None,
            shipping_doc_url: None,
        };
        
        self.db.create_lc(&lc).await?;
        Ok(lc)
    }
    
    pub async fn list_lcs(&self) -> Result<Vec<LetterOfCredit>> {
        self.db.list_lcs().await
    }
    
    pub async fn get_lc(&self, id: &str) -> Result<Option<LetterOfCredit>> {
        self.db.get_lc(id).await
    }
    
    pub async fn issue_lc(&mut self, id: &str) -> Result<LetterOfCredit> {
        // Implementation would update status
        let lc = self.db.get_lc(id).await?.unwrap();
        Ok(lc)
    }
    
    pub async fn accept_lc(&mut self, id: &str) -> Result<LetterOfCredit> {
        // Implementation would update status
        let lc = self.db.get_lc(id).await?.unwrap();
        Ok(lc)
    }
    
    pub async fn create_invoice(&self, req: CreateInvoiceRequest) -> Result<Invoice> {
        let issuer = self.db.get_user(&req.issuer_id).await?;
        let payer = self.db.get_user(&req.payer_id).await?;
        
        let invoice = Invoice {
            id: Uuid::new_v4().to_string(),
            invoice_number: format!("INV-{}-{:04}", Utc::now().format("%Y%m%d"), rand::random::<u16>()),
            issuer_id: req.issuer_id,
            issuer_name: issuer.as_ref().map(|u| u.name.clone()).unwrap_or_default(),
            payer_id: req.payer_id,
            payer_name: payer.as_ref().map(|u| u.name.clone()).unwrap_or_default(),
            amount: req.amount,
            currency: req.currency,
            due_date: req.due_date,
            issue_date: Utc::now(),
            status: InvoiceStatus::Created,
            tokenized: false,
            token_id: None,
            funded_by: None,
            funded_at: None,
            paid_at: None,
            document_url: req.document_url,
            trade_description: req.trade_description,
        };
        
        self.db.create_invoice(&invoice).await?;
        Ok(invoice)
    }
    
    pub async fn list_invoices(&self) -> Result<Vec<Invoice>> {
        self.db.list_invoices().await
    }
    
    pub async fn get_invoice(&self, id: &str) -> Result<Option<Invoice>> {
        self.db.get_invoice(id).await
    }
    
    pub async fn fund_invoice(&mut self, id: &str, req: FundInvoiceRequest) -> Result<Invoice> {
        // Implementation would update invoice status
        let invoice = self.db.get_invoice(id).await?.unwrap();
        Ok(invoice)
    }
    
    pub async fn pay_invoice(&mut self, id: &str) -> Result<Invoice> {
        // Implementation would update invoice status
        let invoice = self.db.get_invoice(id).await?.unwrap();
        Ok(invoice)
    }
    
    pub async fn get_stats(&self) -> Result<DashboardStats> {
        // Simplified stats
        Ok(DashboardStats {
            total_lcs: 0,
            total_lcs_value: 0.0,
            active_lcs: 0,
            total_invoices: 0,
            total_invoices_value: 0.0,
            tokenized_invoices: 0,
            funded_invoices: 0,
            total_users: 0,
            volume_30d: 0.0,
        })
    }
}
