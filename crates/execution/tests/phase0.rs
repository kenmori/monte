//! Phase 0 smoke tests for `Reconciliation` and `VenueHealthEvent`.
//! Public-API-only; lives in `tests/` per the CLAUDE.md test-placement rule.

use algo_mm_core::{ClientOrderId, VenueId};
use algo_mm_execution::{Reconciliation, VenueHealthEvent};

#[test]
fn reconciliation_constructs_with_all_fields() {
    let r = Reconciliation {
        timestamp: 0,
        venue_id: VenueId::new("kuru"),
        open_orders: vec![],
        position: None,
    };
    assert_eq!(r.venue_id, VenueId::new("kuru"));
    assert!(r.open_orders.is_empty());
    assert!(r.position.is_none());
}

#[test]
fn venue_health_event_variants_match() {
    let events = [
        VenueHealthEvent::Silent {
            venue: VenueId::new("k"),
            since: 0,
        },
        VenueHealthEvent::SilenceRecovered {
            venue: VenueId::new("k"),
        },
        VenueHealthEvent::RateLimited {
            venue: VenueId::new("k"),
            cooldown_until: 0,
        },
        VenueHealthEvent::PersistentRateLimit {
            venue: VenueId::new("k"),
            hits_in_window: 0,
        },
        VenueHealthEvent::StaleTargetDropped {
            venue: VenueId::new("k"),
            client_order_id: ClientOrderId::new("c"),
            age_ns: 0,
        },
        VenueHealthEvent::QueueBackup {
            venue: VenueId::new("k"),
            depth: 0,
        },
        VenueHealthEvent::Disconnected {
            venue: VenueId::new("k"),
        },
        VenueHealthEvent::Reconnected {
            venue: VenueId::new("k"),
        },
    ];
    assert_eq!(events.len(), 8);
}
