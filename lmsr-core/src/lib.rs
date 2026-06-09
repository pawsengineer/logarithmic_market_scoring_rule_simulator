use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub name: String,
    pub shares: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pool {
    pub outcomes: Vec<Outcome>,
    pub liquidity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeResult {
    pub cost: f64,
    pub fee: f64,
    pub pool: Pool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolInfo {
    pub pool: Pool,
    pub prices: Vec<f64>,
    pub max_loss: f64,
    pub total_cost: f64,
    pub cumulative_fees: f64,
    pub net_max_loss: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeLog {
    pub action: String,
    pub outcome: String,
    pub amount: f64,
    pub cost: f64,
    pub fee: f64,
    pub timestamp: String,
}

impl Pool {
    pub fn new(outcome_names: &[&str], liquidity: f64) -> Self {
        assert!(liquidity > 0.0, "Liquidity must be positive");
        Self {
            outcomes: outcome_names
                .iter()
                .map(|&name| Outcome {
                    name: name.to_string(),
                    shares: 0.0,
                })
                .collect(),
            liquidity,
        }
    }

    /// Cost function: C(q) = b * ln( Σ e^(qᵢ/b) )
    pub fn cost_function(&self) -> f64 {
        let b = self.liquidity;
        let sum: f64 = self.outcomes.iter().map(|o| (o.shares / b).exp()).sum();
        b * sum.ln()
    }

    /// Price of outcome i: pᵢ = e^(qᵢ/b) / Σ e^(qⱼ/b)
    pub fn price(&self, index: usize) -> f64 {
        let b = self.liquidity;
        let sum: f64 = self.outcomes.iter().map(|o| (o.shares / b).exp()).sum();
        (self.outcomes[index].shares / b).exp() / sum
    }

    /// All prices
    pub fn prices(&self) -> Vec<f64> {
        (0..self.outcomes.len()).map(|i| self.price(i)).collect()
    }

    /// Cost to buy `amount` shares of outcome at `index`
    pub fn cost_to_buy(&self, index: usize, amount: f64) -> f64 {
        let cost_before = self.cost_function();
        let mut new_pool = self.clone();
        new_pool.outcomes[index].shares += amount;
        new_pool.cost_function() - cost_before
    }

    /// Refund from selling `amount` shares of outcome at `index`
    pub fn refund_for_sell(&self, index: usize, amount: f64) -> f64 {
        let cost_before = self.cost_function();
        let mut new_pool = self.clone();
        new_pool.outcomes[index].shares -= amount;
        cost_before - new_pool.cost_function()
    }

    /// Max market maker loss: b * ln(n)
    pub fn max_loss(&self) -> f64 {
        self.liquidity * (self.outcomes.len() as f64).ln()
    }

    /// Buy shares with trading fee applied, returns TradeResult with cost + fee and updated pool
    pub fn buy_with_fee(
        &self,
        index: usize,
        amount: f64,
        fee_rate: f64,
    ) -> Result<TradeResult, String> {
        if amount <= 0.0 {
            return Err("Amount must be positive".to_string());
        }
        if index >= self.outcomes.len() {
            return Err("Invalid outcome index".to_string());
        }
        if !(0.0..=1.0).contains(&fee_rate) {
            return Err("Fee rate must be between 0 and 1".to_string());
        }
        if self.liquidity <= 0.0 {
            return Err("Liquidity must be positive".to_string());
        }
        let base_cost = self.cost_to_buy(index, amount);
        if !base_cost.is_finite() {
            return Err("Cost overflow: amount too large or liquidity too small".to_string());
        }
        let fee = base_cost * fee_rate;
        let total_cost = base_cost + fee;
        let mut new_pool = self.clone();
        new_pool.outcomes[index].shares += amount;
        Ok(TradeResult {
            cost: total_cost,
            fee,
            pool: new_pool,
        })
    }

    /// Sell shares with trading fee applied, returns TradeResult with refund + fee and updated pool
    pub fn sell_with_fee(
        &self,
        index: usize,
        amount: f64,
        fee_rate: f64,
    ) -> Result<TradeResult, String> {
        if amount <= 0.0 {
            return Err("Amount must be positive".to_string());
        }
        if index >= self.outcomes.len() {
            return Err("Invalid outcome index".to_string());
        }
        if !(0.0..=1.0).contains(&fee_rate) {
            return Err("Fee rate must be between 0 and 1".to_string());
        }
        if self.liquidity <= 0.0 {
            return Err("Liquidity must be positive".to_string());
        }
        if self.outcomes[index].shares < amount {
            return Err(format!(
                "Not enough shares. Have {}, want to sell {}",
                self.outcomes[index].shares, amount
            ));
        }
        let base_refund = self.refund_for_sell(index, amount);
        if !base_refund.is_finite() {
            return Err("Refund overflow: amount too large or liquidity too small".to_string());
        }
        let fee = base_refund * fee_rate;
        let net_refund = base_refund - fee;
        let mut new_pool = self.clone();
        new_pool.outcomes[index].shares -= amount;
        Ok(TradeResult {
            cost: net_refund,
            fee,
            pool: new_pool,
        })
    }

    pub fn info_with_fees(&self, cumulative_fees: f64) -> PoolInfo {
        PoolInfo {
            prices: self.prices(),
            max_loss: self.max_loss(),
            total_cost: self.cost_function(),
            cumulative_fees,
            net_max_loss: self.max_loss() - cumulative_fees,
            pool: self.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_pool() -> Pool {
        Pool::new(&["Yes", "No"], 100.0)
    }

    #[test]
    fn test_initial_prices_equal() {
        let pool = make_pool();
        let prices = pool.prices();
        assert!((prices[0] - 0.5).abs() < 1e-9);
        assert!((prices[1] - 0.5).abs() < 1e-9);
    }

    #[test]
    fn test_prices_sum_to_one() {
        let pool = make_pool();
        let sum: f64 = pool.prices().iter().sum();
        assert!((sum - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_buy_increases_price() {
        let pool = make_pool();
        let result = pool.buy_with_fee(0, 10.0, 0.0).unwrap();
        assert!(result.pool.price(0) > 0.5);
        assert!(result.pool.price(1) < 0.5);
        assert!(result.cost > 0.0);
    }

    #[test]
    fn test_sell_decreases_price() {
        let mut pool = make_pool();
        pool.outcomes[0].shares = 50.0;
        let price_before = pool.price(0);
        let result = pool.sell_with_fee(0, 10.0, 0.0).unwrap();
        assert!(result.pool.price(0) < price_before);
        assert!(result.cost > 0.0);
    }

    #[test]
    fn test_buy_then_sell_roundtrip() {
        let pool = make_pool();
        let buy = pool.buy_with_fee(0, 50.0, 0.0).unwrap();
        let sell = buy.pool.sell_with_fee(0, 50.0, 0.0).unwrap();
        // After roundtrip, shares return to 0
        assert!((sell.pool.outcomes[0].shares).abs() < 1e-9);
        // LMSR roundtrip is symmetric with zero fee
        assert!((sell.cost - buy.cost).abs() < 1e-9);
    }

    #[test]
    fn test_max_loss() {
        let pool = make_pool();
        let expected = 100.0 * 2.0_f64.ln();
        assert!((pool.max_loss() - expected).abs() < 1e-9);
    }

    #[test]
    fn test_cost_function_initial() {
        let pool = make_pool();
        // C(0,0) = b * ln(2) since e^0 = 1 for both
        let expected = 100.0 * 2.0_f64.ln();
        assert!((pool.cost_function() - expected).abs() < 1e-9);
    }

    #[test]
    fn test_sell_not_enough_shares() {
        let pool = make_pool();
        let result = pool.sell_with_fee(0, 10.0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_index() {
        let pool = make_pool();
        assert!(pool.buy_with_fee(5, 10.0, 0.0).is_err());
        assert!(pool.sell_with_fee(5, 10.0, 0.0).is_err());
    }

    #[test]
    fn test_negative_amount() {
        let pool = make_pool();
        assert!(pool.buy_with_fee(0, -1.0, 0.0).is_err());
        assert!(pool.sell_with_fee(0, -1.0, 0.0).is_err());
    }

    #[test]
    fn test_three_outcomes() {
        let pool = Pool::new(&["A", "B", "C"], 50.0);
        let prices = pool.prices();
        // All equal at start
        for p in &prices {
            assert!((p - 1.0 / 3.0).abs() < 1e-9);
        }
        let sum: f64 = prices.iter().sum();
        assert!((sum - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_fee_on_buy() {
        let pool = make_pool();
        let result = pool.buy_with_fee(0, 10.0, 0.015).unwrap();
        let base = pool.cost_to_buy(0, 10.0);
        let expected_fee = base * 0.015;
        assert!((result.fee - expected_fee).abs() < 1e-9);
        assert!((result.cost - (base + expected_fee)).abs() < 1e-9);
    }

    #[test]
    fn test_fee_on_sell() {
        let mut pool = make_pool();
        pool.outcomes[0].shares = 50.0;
        let result = pool.sell_with_fee(0, 10.0, 0.015).unwrap();
        let base = pool.refund_for_sell(0, 10.0);
        let expected_fee = base * 0.015;
        assert!((result.fee - expected_fee).abs() < 1e-9);
        assert!((result.cost - (base - expected_fee)).abs() < 1e-9);
    }

    #[test]
    fn test_info_with_fees() {
        let pool = make_pool();
        let info = pool.info_with_fees(5.0);
        let expected_max_loss = 100.0 * 2.0_f64.ln();
        assert!((info.max_loss - expected_max_loss).abs() < 1e-9);
        assert!((info.cumulative_fees - 5.0).abs() < 1e-9);
        assert!((info.net_max_loss - (expected_max_loss - 5.0)).abs() < 1e-9);
    }
}
