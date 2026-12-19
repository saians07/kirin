/*
 * Check whether trading is allowed or not.
 * Trading might not be allowed to do the followings:
 *  - Not enough balance
 *  - Trading values for the coins has been used up
 */

use argus::errors::error::ArgusErr;
use async_trait::async_trait;

use crate::{
    core::{
        dtos::{Signal, TradingContext},
        enums::{Reason, Verdict},
    },
    strategies::core::Strategy,
};

pub struct TradeGuard;

#[async_trait]
impl Strategy for TradeGuard {
    async fn evaluate(&self, ctx: TradingContext) -> Result<Signal, ArgusErr> {
        let Some(pos) = ctx.position else {
            return Err(ArgusErr::BADREQUEST);
        };

        Ok(Signal {
            verdict: Verdict::OK,
            reason: Reason::None,
        })
    }

    fn name(&self) -> &str {
        "Trading Guard"
    }
}
