//! `ReferencePrice` signal — exposes an externally-fed reference price (e.g. a
//! Binance / Coinbase / Hyperliquid CEX midpoint) as a strategy-DAG signal.
//!
//! Parameters:
//! - `instrument`: the instrument whose reference price this signal tracks.
//! - `source`: a short identifier of the feed source (e.g. `"binance"`, `"coinbase"`).
//!
//! Behavior:
//! - No book or trade subscriptions; not dependency-driven.
//! - Starts invalid; becomes valid only once driven by an external tick.
//!
//! Phase 2 status: the signal is registered in `SignalRegistry::with_builtins()`
//! so strategy configs can reference it, but it is not yet driven by any input.
//! Phase 7 (reference market feeds) ports `cefi-feeds` and wires
//! `ReferencePriceTick`s through the engine into this signal via
//! `ValuationRuntime::on_reference_price`.

use algo_mm_config::SignalConfig;
use algo_mm_core::{InstrumentId, ReferencePriceTick, SignalId};

use crate::{
    BuildError, MutableSignalState, Signal, SignalUpdate, SignalValue, required_id,
    required_string_param,
};

#[derive(Clone, Debug)]
#[allow(dead_code)] // `instrument` / `source` are read by Phase 7 routing.
pub(crate) struct ReferencePriceSignal {
    id: SignalId,
    instrument: InstrumentId,
    source: String,
    value: SignalValue,
    is_valid: bool,
    dependencies: Vec<SignalId>,
}

impl ReferencePriceSignal {
    /// Apply an externally-sourced tick. Returns the `SignalUpdate` indicating
    /// whether value or validity changed, mirroring the convention of other
    /// signal callbacks. Called by `ValuationRuntime::on_reference_price`
    /// (added in Phase 7) once routing is wired.
    #[allow(dead_code)] // Wired in Phase 7.
    pub(crate) fn apply_tick(&mut self, tick: &ReferencePriceTick) -> SignalUpdate {
        if tick.instrument != self.instrument {
            return SignalUpdate::none();
        }
        if !tick.is_valid || !tick.price.is_finite() || tick.price <= 0.0 {
            return self.set_number_and_validity(None);
        }
        self.set_number_and_validity(Some(tick.price))
    }
}

impl Signal for ReferencePriceSignal {
    fn id(&self) -> &SignalId {
        &self.id
    }

    fn dependencies(&self) -> &[SignalId] {
        &self.dependencies
    }

    fn value(&self) -> SignalValue {
        self.value.clone()
    }

    fn is_valid(&self) -> bool {
        self.is_valid
    }
}

impl MutableSignalState for ReferencePriceSignal {
    fn value_mut(&mut self) -> &mut SignalValue {
        &mut self.value
    }

    fn valid_mut(&mut self) -> &mut bool {
        &mut self.is_valid
    }
}

pub(crate) fn build_reference_price_signal(
    config: &SignalConfig,
) -> Result<Box<dyn Signal>, BuildError> {
    Ok(Box::new(ReferencePriceSignal {
        id: required_id(config)?,
        instrument: required_string_param(config, "instrument")?.into(),
        source: required_string_param(config, "source")?,
        value: SignalValue::default(),
        is_valid: false,
        dependencies: Vec::new(),
    }))
}

// Inline per CLAUDE.md test-placement rule: tests reach the `pub(crate)`
// `ReferencePriceSignal::apply_tick` method, which is intentionally internal
// until Phase 7 wires `ValuationRuntime::on_reference_price`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::SignalRegistry;
    use algo_mm_config::SignalConfig;
    use algo_mm_core::Timestamp;
    use serde_json::{Map, Value};

    fn config(id: &str, instrument: &str, source: &str) -> SignalConfig {
        let mut params = Map::new();
        params.insert("instrument".to_owned(), Value::String(instrument.to_owned()));
        params.insert("source".to_owned(), Value::String(source.to_owned()));
        SignalConfig {
            id: Some(SignalId::from(id)),
            signal_type: Some("ReferencePrice".to_owned()),
            params,
        }
    }

    fn tick(instrument: &str, price: f64, is_valid: bool) -> ReferencePriceTick {
        ReferencePriceTick {
            timestamp: 0 as Timestamp,
            instrument: InstrumentId::from(instrument),
            source: "binance".to_owned(),
            price,
            is_valid,
        }
    }

    #[test]
    fn reference_price_builds_from_config() {
        let registry = SignalRegistry::with_builtins();
        let signal = registry
            .build(&config("ReferencePrice:bin_btc", "BIN.BTCUSDT", "binance"))
            .expect("build");
        assert_eq!(signal.id().as_str(), "ReferencePrice:bin_btc");
        assert!(!signal.is_valid());
    }

    #[test]
    fn reference_price_starts_invalid_until_tick_applied() {
        let mut signal = ReferencePriceSignal {
            id: SignalId::from("ReferencePrice:bin_btc"),
            instrument: InstrumentId::from("BIN.BTCUSDT"),
            source: "binance".to_owned(),
            value: SignalValue::default(),
            is_valid: false,
            dependencies: Vec::new(),
        };
        assert!(!signal.is_valid());

        let update = signal.apply_tick(&tick("BIN.BTCUSDT", 50_000.0, true));
        assert!(update.value_dirty);
        assert!(update.validity_changed);
        assert!(signal.is_valid());
        assert_eq!(signal.value().as_f64(), Some(50_000.0));
    }

    #[test]
    fn reference_price_invalid_tick_invalidates_signal() {
        let mut signal = ReferencePriceSignal {
            id: SignalId::from("ReferencePrice:bin_btc"),
            instrument: InstrumentId::from("BIN.BTCUSDT"),
            source: "binance".to_owned(),
            value: SignalValue::default(),
            is_valid: false,
            dependencies: Vec::new(),
        };
        // Bring it to valid.
        signal.apply_tick(&tick("BIN.BTCUSDT", 50_000.0, true));
        // Now an invalid tick should drop validity.
        let update = signal.apply_tick(&tick("BIN.BTCUSDT", 50_000.0, false));
        assert!(update.validity_changed);
        assert!(!signal.is_valid());
    }

    #[test]
    fn reference_price_ignores_tick_for_other_instrument() {
        let mut signal = ReferencePriceSignal {
            id: SignalId::from("ReferencePrice:bin_btc"),
            instrument: InstrumentId::from("BIN.BTCUSDT"),
            source: "binance".to_owned(),
            value: SignalValue::default(),
            is_valid: false,
            dependencies: Vec::new(),
        };
        let update = signal.apply_tick(&tick("BIN.ETHUSDT", 3_000.0, true));
        assert!(!update.value_dirty);
        assert!(!update.validity_changed);
        assert!(!signal.is_valid());
    }
}
