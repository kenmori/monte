pub use algo_mm_actors::StrategyMode;
pub mod engine;
pub mod runner;
pub mod runtime;
pub mod state;

use algo_mm_core::{InstrumentId, SignalId};
pub use algo_mm_engine::*;
pub use engine::*;
pub use runner::*;
pub use runtime::*;
pub use state::*;
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum StrategyBuildError {
    MissingField {
        owner: String,
        field: &'static str,
    },
    InvalidNumericField {
        owner: String,
        field: &'static str,
    },
    UnknownActorType {
        owner: String,
        actor_type: String,
    },
    UnknownValuationSignal {
        owner: String,
        valuation: SignalId,
    },
    InvalidTickSize {
        instrument: InstrumentId,
        tick_size: f64,
    },
    UnknownPortfolio {
        owner: String,
        portfolio_key: String,
    },
    UnsupportedQuoteLevelCount {
        owner: String,
        count: usize,
    },
}

impl fmt::Display for StrategyBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingField { owner, field } => {
                write!(f, "{owner}.{field}: missing required field")
            }
            Self::InvalidNumericField { owner, field } => {
                write!(f, "{owner}.{field}: must be a finite number")
            }
            Self::UnknownActorType { owner, actor_type } => {
                write!(f, "{owner}.type: unknown actor type {actor_type}")
            }
            Self::UnknownValuationSignal { owner, valuation } => {
                write!(f, "{owner}.valuation: unknown signal {valuation}")
            }
            Self::InvalidTickSize {
                instrument,
                tick_size,
            } => {
                write!(
                    f,
                    "{instrument}: tick size must be positive and finite, got {tick_size}"
                )
            }
            Self::UnknownPortfolio {
                owner,
                portfolio_key,
            } => {
                write!(
                    f,
                    "{owner}.portfolio_key: no portfolio registered under {portfolio_key}"
                )
            }
            Self::UnsupportedQuoteLevelCount { owner, count } => {
                write!(
                    f,
                    "{owner}.quote_levels: scaffold currently supports exactly 1 level per actor, got {count}; declare additional actors with the same portfolio_key for multi-level"
                )
            }
        }
    }
}

impl std::error::Error for StrategyBuildError {}

#[cfg(test)]
mod tests;
