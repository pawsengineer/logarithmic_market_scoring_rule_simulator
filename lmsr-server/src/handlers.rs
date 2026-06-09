use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use lmsr_core::{Pool, TradeLog, TradeResult};
use serde::Deserialize;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use crate::state::AppState;

#[derive(Deserialize)]
struct TradeRequest {
    outcome: String,
    amount: f64,
}

#[derive(Deserialize)]
struct LiquidityRequest {
    liquidity: f64,
}

#[derive(Deserialize)]
struct FeeRateRequest {
    fee_rate: f64,
}

fn find_outcome_index(pool: &Pool, name: &str) -> Result<usize, (StatusCode, String)> {
    pool.outcomes
        .iter()
        .position(|o| o.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                format!("Outcome '{name}' not found"),
            )
        })
}

async fn get_pool(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let pool = state.pool.read().await;
    let logs = state.trade_logs.read().await;
    let fees = state.cumulative_fees.read().await;
    let fee_rate = state.fee_rate.read().await;
    Json(serde_json::json!({
        "pool": pool.info_with_fees(*fees),
        "trade_logs": &*logs,
        "fee_rate": *fee_rate,
    }))
}

async fn buy(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TradeRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let fee_rate = *state.fee_rate.read().await;
    let mut pool_guard = state.pool.write().await;
    let pool = &mut *pool_guard;
    let index = find_outcome_index(pool, &req.outcome)?;

    let result = pool
        .buy_with_fee(index, req.amount, fee_rate)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    let TradeResult {
        cost,
        fee,
        pool: new_pool,
    } = result;

    let log = TradeLog {
        action: "BUY".to_string(),
        outcome: req.outcome.clone(),
        amount: req.amount,
        cost,
        fee,
        timestamp: unix_now(),
    };

    *pool = new_pool;
    drop(pool_guard);

    {
        let mut logs = state.trade_logs.write().await;
        logs.push(log);
        let mut fees = state.cumulative_fees.write().await;
        *fees += fee;
    }

    let pool_guard = state.pool.read().await;
    let fees = state.cumulative_fees.read().await;
    Ok(Json(serde_json::json!({
        "cost": cost,
        "fee": fee,
        "fee_rate": fee_rate,
        "pool": pool_guard.info_with_fees(*fees),
    })))
}

async fn sell(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TradeRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let fee_rate = *state.fee_rate.read().await;
    let mut pool_guard = state.pool.write().await;
    let pool = &mut *pool_guard;
    let index = find_outcome_index(pool, &req.outcome)?;

    let result = pool
        .sell_with_fee(index, req.amount, fee_rate)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    let TradeResult {
        cost,
        fee,
        pool: new_pool,
    } = result;

    let log = TradeLog {
        action: "SELL".to_string(),
        outcome: req.outcome.clone(),
        amount: req.amount,
        cost,
        fee,
        timestamp: unix_now(),
    };

    *pool = new_pool;
    drop(pool_guard);

    {
        let mut logs = state.trade_logs.write().await;
        logs.push(log);
        let mut fees = state.cumulative_fees.write().await;
        *fees += fee;
    }

    let pool_guard = state.pool.read().await;
    let fees = state.cumulative_fees.read().await;
    Ok(Json(serde_json::json!({
        "refund": cost,
        "fee": fee,
        "fee_rate": fee_rate,
        "pool": pool_guard.info_with_fees(*fees),
    })))
}

async fn set_liquidity(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LiquidityRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if req.liquidity <= 0.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Liquidity must be positive".to_string(),
        ));
    }
    let mut pool_guard = state.pool.write().await;
    pool_guard.liquidity = req.liquidity;
    let fees = state.cumulative_fees.read().await;
    Ok(Json(serde_json::json!({
        "pool": pool_guard.info_with_fees(*fees),
    })))
}

async fn set_fee_rate(
    State(state): State<Arc<AppState>>,
    Json(req): Json<FeeRateRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if req.fee_rate < 0.0 || req.fee_rate > 1.0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "Fee rate must be between 0% and 100%".to_string(),
        ));
    }
    let mut fee_rate = state.fee_rate.write().await;
    *fee_rate = req.fee_rate;
    Ok(Json(serde_json::json!({
        "fee_rate": *fee_rate,
    })))
}

async fn preview_buy(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TradeRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let fee_rate = *state.fee_rate.read().await;
    let pool_guard = state.pool.read().await;
    let pool = &*pool_guard;
    let index = find_outcome_index(pool, &req.outcome)?;
    let base_cost = pool.cost_to_buy(index, req.amount);
    let fee = base_cost * fee_rate;
    let total_cost = base_cost + fee;
    let price_before = pool.price(index);
    let mut preview_pool = pool.clone();
    preview_pool.outcomes[index].shares += req.amount;
    let price_after = preview_pool.price(index);
    Ok(Json(serde_json::json!({
        "cost": total_cost,
        "fee": fee,
        "fee_rate": fee_rate,
        "price_before": price_before,
        "price_after": price_after,
        "price_impact": price_after - price_before,
    })))
}

async fn preview_sell(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TradeRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let fee_rate = *state.fee_rate.read().await;
    let pool_guard = state.pool.read().await;
    let pool = &*pool_guard;
    let index = find_outcome_index(pool, &req.outcome)?;
    if pool.outcomes[index].shares < req.amount {
        return Err((
            StatusCode::BAD_REQUEST,
            format!(
                "Not enough shares. Have {}, want to sell {}",
                pool.outcomes[index].shares, req.amount
            ),
        ));
    }
    let base_refund = pool.refund_for_sell(index, req.amount);
    let fee = base_refund * fee_rate;
    let net_refund = base_refund - fee;
    let price_before = pool.price(index);
    let mut preview_pool = pool.clone();
    preview_pool.outcomes[index].shares -= req.amount;
    let price_after = preview_pool.price(index);
    Ok(Json(serde_json::json!({
        "refund": net_refund,
        "fee": fee,
        "fee_rate": fee_rate,
        "price_before": price_before,
        "price_after": price_after,
        "price_impact": price_after - price_before,
    })))
}

async fn reset(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let mut pool_guard = state.pool.write().await;
    *pool_guard = Pool::new(&["Yes", "No"], 100.0);
    let mut logs = state.trade_logs.write().await;
    logs.clear();
    let mut fees = state.cumulative_fees.write().await;
    *fees = 0.0;
    let mut fee_rate = state.fee_rate.write().await;
    *fee_rate = crate::state::DEFAULT_FEE_RATE;
    Json(serde_json::json!({
        "pool": pool_guard.info_with_fees(0.0),
        "fee_rate": *fee_rate,
    }))
}

fn unix_now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .to_string()
}

pub fn create_router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/api/pool", get(get_pool))
        .route("/api/buy", post(buy))
        .route("/api/sell", post(sell))
        .route("/api/liquidity", post(set_liquidity))
        .route("/api/fee", post(set_fee_rate))
        .route("/api/preview/buy", post(preview_buy))
        .route("/api/preview/sell", post(preview_sell))
        .route("/api/reset", post(reset))
        .with_state(state);

    Router::new()
        .merge(api)
        .fallback_service(ServeDir::new("lmsr-frontend"))
        .layer(CorsLayer::permissive())
}
