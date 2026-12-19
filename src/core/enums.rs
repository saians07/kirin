#[derive(Debug, Clone, Default)]
pub enum Verdict {
    BUY, // We need to buy the asset
    SELL,
    HALT,
    FLATTEN,
    #[default]
    NEUTRAL,
    OK,
    NO,
}

#[derive(Debug, Clone, Default)]
pub enum Reason {
    #[default]
    None,
    InsufficientBalance {
        required: f64,
        available: f64,
    },
    AllocationExhausted,
}
