use argus::errors::error::ArgusErr;
use async_trait::async_trait;

use crate::core::dtos::Signal;

#[async_trait]
pub trait Strategy: Send + Sync {
    async fn evaluate(&self, strategy_name: &str) -> Result<Signal, ArgusErr>;
    fn name(&self) -> &str;
}
