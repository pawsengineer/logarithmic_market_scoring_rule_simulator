use lmsr_core::{Pool, TradeLog};
use std::sync::Arc;
use tokio::sync::RwLock;

pub const DEFAULT_FEE_RATE: f64 = 0.025; // 2.5%

pub struct AppState {
    pub pool: RwLock<Pool>,
    pub trade_logs: RwLock<Vec<TradeLog>>,
    pub cumulative_fees: RwLock<f64>,
    pub fee_rate: RwLock<f64>,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            pool: RwLock::new(Pool::new(&["Yes", "No"], 100.0)),
            trade_logs: RwLock::new(Vec::new()),
            cumulative_fees: RwLock::new(0.0),
            fee_rate: RwLock::new(DEFAULT_FEE_RATE),
        })
    }
}
