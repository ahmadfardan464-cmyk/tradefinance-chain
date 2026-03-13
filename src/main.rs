use axum::{
    Router, routing::{get, post, put}, Json, extract::{State, Path},
    http::StatusCode,
};
use serde::Deserialize;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::{DateTime, Utc};
use uuid::Uuid;

mod models;
mod services;
mod db;
mod contracts;
mod bank;
mod kyc;
mod notification;

use models::{*, CreateLCRequest, CreateInvoiceRequest, FundInvoiceRequest};
use services::TradeFinanceService;
use db::Database;

#[derive(Clone)]
struct AppState {
    service: Arc<Mutex<TradeFinanceService>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();
    
    println!("🦎 TradeFinance-Chain v0.1.0");
    println!("Tier 2 Trade Finance for SME\n");
    
    // Initialize database
    let db = Database::new("./data/tradefinance.db").await?;
    println!("✅ Database connected");
    
    let service = TradeFinanceService::new(db);
    let app_state = AppState {
        service: Arc::new(Mutex::new(service)),
    };
    
    let app = Router::new()
        // Health
        .route("/api/health", get(health))
        
        // Letter of Credit
        .route("/api/lc", post(create_lc))
        .route("/api/lc", get(list_lcs))
        .route("/api/lc/:id", get(get_lc))
        .route("/api/lc/:id/issue", put(issue_lc))
        .route("/api/lc/:id/accept", put(accept_lc))
        
        // Invoice
        .route("/api/invoices", post(create_invoice))
        .route("/api/invoices", get(list_invoices))
        .route("/api/invoices/:id", get(get_invoice))
        .route("/api/invoices/:id/fund", post(fund_invoice))
        .route("/api/invoices/:id/pay", put(pay_invoice))
        
        // Users
        .route("/api/users", post(create_user))
        .route("/api/users/:id", get(get_user))
        
        // Dashboard
        .route("/api/dashboard/stats", get(get_stats))
        
        // Multi-bank
        .route("/api/banks", get(list_banks))
        .route("/api/banks/:id/balance", get(get_bank_balance))
        .route("/api/banks/:id/transfer", post(bank_transfer))
        
        // KYC
        .route("/api/kyc/submit", post(submit_kyc))
        .route("/api/kyc/:id/status", get(get_kyc_status))
        .route("/api/kyc/:id/approve", put(approve_kyc))
        
        // Notifications
        .route("/api/notifications/send", post(send_notification))
        
        .with_state(app_state);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], 4000));
    println!("🌐 API server on http://{}", addr);
    println!("\nEndpoints:");
    println!("  POST /api/lc - Create LC");
    println!("  POST /api/invoices - Create Invoice");
    println!("  GET  /api/dashboard/stats - Stats\n");
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}

// Health check
async fn health() -> Json<&'static str> {
    Json("✅ TradeFinance-Chain healthy")
}

// Create LC
async fn create_lc(
    State(state): State<AppState>,
    Json(req): Json<CreateLCRequest>,
) -> Result<Json<LetterOfCredit>, StatusCode> {
    let service = state.service.lock().await;
    match service.create_lc(req).await {
        Ok(lc) => Ok(Json(lc)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// List LCs
async fn list_lcs(
    State(state): State<AppState>,
) -> Result<Json<Vec<LetterOfCredit>>, StatusCode> {
    let service = state.service.lock().await;
    match service.list_lcs().await {
        Ok(lcs) => Ok(Json(lcs)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Get LC
async fn get_lc(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<LetterOfCredit>, StatusCode> {
    let service = state.service.lock().await;
    match service.get_lc(&id).await {
        Ok(Some(lc)) => Ok(Json(lc)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Issue LC
async fn issue_lc(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<LetterOfCredit>, StatusCode> {
    let mut service = state.service.lock().await;
    match service.issue_lc(&id).await {
        Ok(lc) => Ok(Json(lc)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Accept LC
async fn accept_lc(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<LetterOfCredit>, StatusCode> {
    let mut service = state.service.lock().await;
    match service.accept_lc(&id).await {
        Ok(lc) => Ok(Json(lc)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Create Invoice
async fn create_invoice(
    State(state): State<AppState>,
    Json(req): Json<CreateInvoiceRequest>,
) -> Result<Json<Invoice>, StatusCode> {
    let service = state.service.lock().await;
    match service.create_invoice(req).await {
        Ok(invoice) => Ok(Json(invoice)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// List Invoices
async fn list_invoices(
    State(state): State<AppState>,
) -> Result<Json<Vec<Invoice>>, StatusCode> {
    let service = state.service.lock().await;
    match service.list_invoices().await {
        Ok(invoices) => Ok(Json(invoices)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Get Invoice
async fn get_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Invoice>, StatusCode> {
    let service = state.service.lock().await;
    match service.get_invoice(&id).await {
        Ok(Some(inv)) => Ok(Json(inv)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Fund Invoice
async fn fund_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<FundInvoiceRequest>,
) -> Result<Json<Invoice>, StatusCode> {
    let mut service = state.service.lock().await;
    match service.fund_invoice(&id, req).await {
        Ok(inv) => Ok(Json(inv)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Pay Invoice
async fn pay_invoice(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Invoice>, StatusCode> {
    let mut service = state.service.lock().await;
    match service.pay_invoice(&id).await {
        Ok(inv) => Ok(Json(inv)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Create User
async fn create_user(
    State(state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<User>, StatusCode> {
    let service = state.service.lock().await;
    match service.create_user(req).await {
        Ok(user) => Ok(Json(user)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Get User
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, StatusCode> {
    let service = state.service.lock().await;
    match service.get_user(&id).await {
        Ok(Some(user)) => Ok(Json(user)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Dashboard Stats
async fn get_stats(
    State(state): State<AppState>,
) -> Result<Json<DashboardStats>, StatusCode> {
    let service = state.service.lock().await;
    match service.get_stats().await {
        Ok(stats) => Ok(Json(stats)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// Multi-Bank Routes
async fn list_banks() -> Json<Vec<&'static str>> {
    Json(vec![
        "BCA",
        "Mandiri",
        "BRI",
        "BNI",
        "CIMB",
        "Danamon",
        "Panin",
        "Permata",
    ])
}

async fn get_bank_balance(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let balance = serde_json::json!({
        "bank_id": id,
        "account_number": "***1234",
        "available_balance": 1000000.0,
        "currency": "USD",
        "status": "active"
    });
    Ok(Json(balance))
}

async fn bank_transfer(
    Path(id): Path<String>,
    Json(req): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let response = serde_json::json!({
        "bank_id": id,
        "transfer_id": format!("TX-{}", uuid::Uuid::new_v4()),
        "status": "completed",
        "amount": req.get("amount").unwrap_or(&serde_json::json!(0.0)),
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "reference": req.get("reference").unwrap_or(&serde_json::json!(null)),
    });
    Ok(Json(response))
}

// KYC Routes
async fn submit_kyc(
    Json(req): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let response = serde_json::json!({
        "kyc_id": format!("KYC-{}", uuid::Uuid::new_v4()),
        "user_id": req.get("user_id"),
        "status": "under_review",
        "risk_level": "low",
        "submitted_at": chrono::Utc::now().to_rfc3339(),
        "estimated_completion": "2-3 business days",
    });
    Ok(Json(response))
}

async fn get_kyc_status(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let response = serde_json::json!({
        "kyc_id": id,
        "status": "approved",
        "risk_level": "low",
        "verified_at": chrono::Utc::now().to_rfc3339(),
        "expiry_date": (chrono::Utc::now() + chrono::Duration::days(365)).to_rfc3339(),
    });
    Ok(Json(response))
}

async fn approve_kyc(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let response = serde_json::json!({
        "kyc_id": id,
        "status": "approved",
        "approved_by": "System Admin",
        "approved_at": chrono::Utc::now().to_rfc3339(),
    });
    Ok(Json(response))
}

// Notification Routes
async fn send_notification(
    Json(req): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    // Simplified - in production would send to Telegram
    let message = req.get("message").and_then(|m| m.as_str()).unwrap_or("Notification");
    println!("📱 Notification: {}", message);
    
    let response = serde_json::json!({
        "notification_id": format!("NOTIF-{}", uuid::Uuid::new_v4()),
        "status": "queued",
        "channel": req.get("channel").unwrap_or(&serde_json::json!("telegram")),
        "message": message,
        "queued_at": chrono::Utc::now().to_rfc3339(),
    });
    Ok(Json(response))
}
