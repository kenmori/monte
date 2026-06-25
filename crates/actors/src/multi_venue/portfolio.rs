use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use algo_mm_core::InstrumentId;

pub type SharedPortfolio = Arc<RwLock<MultiVenuePortfolio>>;

#[derive(Clone, Debug, Default)]
pub struct MultiVenuePortfolio {
    raw_positions: HashMap<InstrumentId, f64>,
}

impl MultiVenuePortfolio {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shared() -> SharedPortfolio {
        Arc::new(RwLock::new(Self::default()))
    }

    pub fn with_initial_position(mut self, instrument: impl Into<InstrumentId>, position: f64) -> Self {
        self.raw_positions.insert(instrument.into(), position);
        self
    }

    pub fn venue_position(&self, instrument: &InstrumentId) -> f64 {
        self.raw_positions.get(instrument).copied().unwrap_or(0.0)
    }

    pub fn global_position(&self) -> f64 {
        self.raw_positions.values().sum()
    }

    pub fn apply_fill(&mut self, instrument: &InstrumentId, signed_base: f64) {
        *self.raw_positions.entry(instrument.clone()).or_insert(0.0) += signed_base;
    }
}
