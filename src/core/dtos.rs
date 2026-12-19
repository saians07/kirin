use rust_decimal::Decimal;

use crate::core::enums::{Reason, Verdict};

#[derive(Debug, Clone, Default)]
pub struct TradingContext {
    pub symbol: String,
    pub market_id: String,
    pub balance_amount: Decimal,
    pub config: Option<TradingConfig>,
    pub position: Option<Position>,
    pub market: Option<MarketSnapshot>,
}

#[derive(Debug, Clone, Default)]
pub struct TradingConfig {
    pub is_halted: bool,
    pub is_flattened: bool,
    pub max_values: Decimal, // limit of the asset's value able to be transacted
    pub min_transaction: Decimal, // the minimal amount to be sent (avoid lot size block)
}

#[derive(Debug, Clone, Default)]
pub struct Position {
    pub bought_amount: Decimal,  // includes the one on limit sell order
    pub ordered_amount: Decimal, // the one on limit buy order
}

#[derive(Debug, Clone, Default)]
pub struct MarketSnapshot {
    pub close: Vec<Decimal>,
    pub low: Vec<Decimal>,
    pub high: Vec<Decimal>,
    pub open: Vec<Decimal>,
    pub asks: Vec<Decimal>,
    pub bids: Vec<Decimal>,
}

#[derive(Debug, Clone, Default)]
pub struct Signal {
    pub verdict: Verdict,
    pub reason: Reason,
}

#[derive(Debug, Clone, Default)]
pub struct Orders {
    pub pair: String,
    pub composition: OrderComposition,
}

#[derive(Debug, Clone, Default)]
pub struct OrderComposition {
    pub amount: Vec<Decimal>,
    pub scales: Vec<f64>,
    pub prices: Vec<Decimal>,
}

impl TradingContext {
    pub fn new(symbol: String, market_id: String, balance_amount: Decimal) -> Self {
        Self {
            symbol,
            market_id,
            balance_amount,
            ..Default::default()
        }
    }

    pub fn add_config(mut self, config: TradingConfig) -> Self {
        self.config = Some(config);
        self
    }

    pub fn add_position(mut self, position: Position) -> Self {
        self.position = Some(position);
        self
    }

    pub fn add_market(mut self, market: MarketSnapshot) -> Self {
        self.market = Some(market);
        self
    }
}
