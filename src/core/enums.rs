#[derive(Debug, Clone, Default)]
pub enum Verdict {
    BUY, // We need to buy the asset
    SELL,
    HALT,
    FLATTEN,
    #[default]
    NEUTRAL,
    OK,
}
