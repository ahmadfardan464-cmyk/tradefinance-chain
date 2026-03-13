// Smart Contract untuk Digital Letter of Credit
// TradeFi-Chain v1.0

use ink::{
    contract, 
    env, 
    storage::Mapping,
};
use scale::{Decode, Encode};

#[derive(Debug, Clone, Encode, Decode, PartialEq)]
#[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
pub enum LCStatus {
    Created,
    Issued,
    DocumentsPresented,
    Accepted,
    Rejected,
    Closed,
}

#[derive(Debug, Clone, Encode, Decode, PartialEq)]
#[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
pub struct LetterOfCredit {
    lc_id: u128,
    applicant: AccountId,
    beneficiary: AccountId,
    issuing_bank: AccountId,
    advising_bank: Option<AccountId>,
    amount: Balance,
    currency: String,
    expiry_date: u64,
    description: String,
    status: LCStatus,
    created_at: u64,
    documents_hash: Option<String>,
}

#[derive(Debug, Clone, Encode, Decode)]
#[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
pub struct Invoice {
    invoice_id: u128,
    issuer: AccountId,
    payer: AccountId,
    amount: Balance,
    due_date: u64,
    status: InvoiceStatus,
    tokenized: bool,
    token_id: Option<u128>,
}

#[derive(Debug, Clone, Encode, Decode, PartialEq)]
#[cfg_attr(feature = "std", derive(scale_info::TypeInfo))]
pub enum InvoiceStatus {
    Created,
    Tokenized,
    Funded,
    Paid,
    Defaulted,
}

#[ink::contract]
mod tradefinance {
    use super::*;
    
    #[ink(storage)]
    pub struct TradeFinance {
        next_lc_id: u128,
        next_invoice_id: u128,
        lcs: Mapping<u128, LetterOfCredit>,
        invoices: Mapping<u128, Invoice>,
        user_lcs: Mapping<AccountId, Vec<u128>>,
        user_invoices: Mapping<AccountId, Vec<u128>>,
    }
    
    #[ink(event)]
    pub struct LCCreated {
        #[ink(topic)]
        lc_id: u128,
        applicant: AccountId,
        beneficiary: AccountId,
        amount: Balance,
    }
    
    #[ink(event)]
    pub struct InvoiceTokenized {
        #[ink(topic)]
        invoice_id: u128,
        issuer: AccountId,
        amount: Balance,
    }
    
    impl TradeFinance {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                next_lc_id: 1,
                next_invoice_id: 1,
                lcs: Mapping::new(),
                invoices: Mapping::new(),
                user_lcs: Mapping::new(),
                user_invoices: Mapping::new(),
            }
        }
        
        #[ink(message)]
        pub fn create_lc(
            &mut self,
            beneficiary: AccountId,
            amount: Balance,
            currency: String,
            expiry_date: u64,
            description: String,
        ) -> u128 {
            let applicant = self.env().caller();
            let lc_id = self.next_lc_id;
            self.next_lc_id += 1;
            
            let lc = LetterOfCredit {
                lc_id,
                applicant,
                beneficiary,
                issuing_bank: applicant, // Simplified
                advising_bank: None,
                amount,
                currency,
                expiry_date,
                description,
                status: LCStatus::Created,
                created_at: self.env().block_timestamp(),
                documents_hash: None,
            };
            
            self.lcs.insert(lc_id, &lc);
            
            let mut applicant_lcs = self.user_lcs.get(applicant).unwrap_or_default();
            applicant_lcs.push(lc_id);
            self.user_lcs.insert(applicant, &applicant_lcs);
            
            self.env().emit_event(LCCreated {
                lc_id,
                applicant,
                beneficiary,
                amount,
            });
            
            lc_id
        }
        
        #[ink(message)]
        pub fn get_lc(&self, lc_id: u128
        ) -> Option<LetterOfCredit> {
            self.lcs.get(lc_id)
        }
        
        #[ink(message)]
        pub fn tokenize_invoice(
            &mut self,
            payer: AccountId,
            amount: Balance,
            due_date: u64,
        ) -> u128 {
            let issuer = self.env().caller();
            let invoice_id = self.next_invoice_id;
            self.next_invoice_id += 1;
            
            let invoice = Invoice {
                invoice_id,
                issuer,
                payer,
                amount,
                due_date,
                status: InvoiceStatus::Tokenized,
                tokenized: true,
                token_id: Some(invoice_id),
            };
            
            self.invoices.insert(invoice_id, &invoice);
            
            let mut issuer_invoices = self.user_invoices.get(issuer).unwrap_or_default();
            issuer_invoices.push(invoice_id);
            self.user_invoices.insert(issuer, &issuer_invoices);
            
            self.env().emit_event(InvoiceTokenized {
                invoice_id,
                issuer,
                amount,
            });
            
            invoice_id
        }
        
        #[ink(message)]
        pub fn get_invoice(&self, invoice_id: u128
        ) -> Option<Invoice> {
            self.invoices.get(invoice_id)
        }
        
        #[ink(message)]
        pub fn get_user_lcs(&self, user: AccountId
        ) -> Vec<u128> {
            self.user_lcs.get(user).unwrap_or_default()
        }
    }
}
