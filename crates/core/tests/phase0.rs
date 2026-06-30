//! Phase 0 smoke tests for the `VenueId` newtype and `PositionSnapshot` stub.
//! Public-API-only; lives in `tests/` per the CLAUDE.md test-placement rule.

use algo_mm_core::{InstrumentId, PositionSnapshot, VenueId};

#[test]
fn venue_id_constructs_and_displays() {
    let v = VenueId::new("kuru");
    assert_eq!(v.as_str(), "kuru");
    assert_eq!(format!("{}", v), "kuru");
    assert_eq!(v, VenueId::from("kuru"));
}

#[test]
fn position_snapshot_constructs() {
    let p = PositionSnapshot {
        timestamp: 0,
        instrument: InstrumentId::new("KURU.MONUSDC"),
        net_quantity: -1.5,
    };
    assert_eq!(p.net_quantity, -1.5);
}
