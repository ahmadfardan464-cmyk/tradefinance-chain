use crate::models::*;
use anyhow::Result;
use std::fs;
use std::path::Path;
use serde_json;
use std::sync::Mutex;

pub struct Database {
    data_dir: String,
    users: Mutex<Vec<User>>,
    lcs: Mutex<Vec<LetterOfCredit>>,
    invoices: Mutex<Vec<Invoice>>,
}

impl Database {
    pub async fn new(data_dir: &str) -> Result<Self> {
        fs::create_dir_all(data_dir)?;
        
        let db = Database {
            data_dir: data_dir.to_string(),
            users: Mutex::new(Vec::new()),
            lcs: Mutex::new(Vec::new()),
            invoices: Mutex::new(Vec::new()),
        };
        
        db.load().await?;
        Ok(db)
    }
    
    async fn load(&self) -> Result<()> {
        // Load users
        let users_path = format!("{}/users.json", self.data_dir);
        if Path::new(&users_path).exists() {
            let data = fs::read_to_string(&users_path)?;
            let users: Vec<User> = serde_json::from_str(&data)?;
            *self.users.lock().unwrap() = users;
        }
        
        // Load LCs
        let lcs_path = format!("{}/lcs.json", self.data_dir);
        if Path::new(&lcs_path).exists() {
            let data = fs::read_to_string(&lcs_path)?;
            let lcs: Vec<LetterOfCredit> = serde_json::from_str(&data)?;
            *self.lcs.lock().unwrap() = lcs;
        }
        
        // Load invoices
        let invoices_path = format!("{}/invoices.json", self.data_dir);
        if Path::new(&invoices_path).exists() {
            let data = fs::read_to_string(&invoices_path)?;
            let invoices: Vec<Invoice> = serde_json::from_str(&data)?;
            *self.invoices.lock().unwrap() = invoices;
        }
        
        Ok(())
    }
    
    async fn save(&self) -> Result<()> {
        // Save users
        let users_path = format!("{}/users.json", self.data_dir);
        let users = self.users.lock().unwrap();
        fs::write(users_path, serde_json::to_string_pretty(&*users)?)?;
        drop(users);
        
        // Save LCs
        let lcs_path = format!("{}/lcs.json", self.data_dir);
        let lcs = self.lcs.lock().unwrap();
        fs::write(lcs_path, serde_json::to_string_pretty(&*lcs)?)?;
        drop(lcs);
        
        // Save invoices
        let invoices_path = format!("{}/invoices.json", self.data_dir);
        let invoices = self.invoices.lock().unwrap();
        fs::write(invoices_path, serde_json::to_string_pretty(&*invoices)?)?;
        
        Ok(())
    }
    
    // User operations
    pub async fn create_user(&self, user: &User) -> Result<()> {
        self.users.lock().unwrap().push(user.clone());
        self.save().await
    }
    
    pub async fn get_user(&self, id: &str) -> Result<Option<User>> {
        let users = self.users.lock().unwrap();
        Ok(users.iter().find(|u| u.id == id).cloned())
    }
    
    // LC operations
    pub async fn create_lc(&self, lc: &LetterOfCredit) -> Result<()> {
        self.lcs.lock().unwrap().push(lc.clone());
        self.save().await
    }
    
    pub async fn get_lc(&self, id: &str) -> Result<Option<LetterOfCredit>> {
        let lcs = self.lcs.lock().unwrap();
        Ok(lcs.iter().find(|l| l.id == id).cloned())
    }
    
    pub async fn list_lcs(&self) -> Result<Vec<LetterOfCredit>> {
        Ok(self.lcs.lock().unwrap().clone())
    }
    
    // Invoice operations
    pub async fn create_invoice(&self, inv: &Invoice) -> Result<()> {
        self.invoices.lock().unwrap().push(inv.clone());
        self.save().await
    }
    
    pub async fn get_invoice(&self, id: &str) -> Result<Option<Invoice>> {
        let invoices = self.invoices.lock().unwrap();
        Ok(invoices.iter().find(|i| i.id == id).cloned())
    }
    
    pub async fn list_invoices(&self) -> Result<Vec<Invoice>> {
        Ok(self.invoices.lock().unwrap().clone())
    }
}
