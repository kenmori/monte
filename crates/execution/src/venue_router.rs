use crate::{
    CancelOrderRequest, ExecutionError, ExecutionVenue, ModifyOrderRequest, OrderEvent,
    Reconciliation, SubmitOrderRequest, VenueExecutionAdapter, VenueHealthEvent,
};
use algo_mm_core::{InstrumentId, VenueId};
use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;

pub struct VenueRouter {
    venues: BTreeMap<VenueId, Box<dyn VenueExecutionAdapter>>,
    instrument_to_venue: BTreeMap<InstrumentId, VenueId>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VenueRouterError {
    DuplicateVenue(VenueId),
    InstrumentAlreadyMapped {
        instrument: InstrumentId,
        existing: VenueId,
    },
}

impl fmt::Display for VenueRouterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateVenue(venue) => {
                write!(f, "venue {venue} already registered")
            }
            Self::InstrumentAlreadyMapped {
                instrument,
                existing,
            } => write!(
                f,
                "instrument {instrument} already mapped to venue {existing}"
            ),
        }
    }
}

impl std::error::Error for VenueRouterError {}

impl VenueRouter {
    pub fn new() -> Self {
        Self {
            venues: BTreeMap::new(),
            instrument_to_venue: BTreeMap::new(),
        }
    }

    pub fn register(
        &mut self,
        venue_id: VenueId,
        adapter: Box<dyn VenueExecutionAdapter>,
    ) -> Result<(), VenueRouterError> {
        if self.venues.contains_key(&venue_id) {
            return Err(VenueRouterError::DuplicateVenue(venue_id));
        }
        for instrument in adapter.instruments() {
            if let Some(existing) = self.instrument_to_venue.get(instrument) {
                return Err(VenueRouterError::InstrumentAlreadyMapped {
                    instrument: instrument.clone(),
                    existing: existing.clone(),
                });
            }
        }
        let instruments: Vec<InstrumentId> = adapter.instruments().to_vec();
        for instrument in instruments {
            self.instrument_to_venue
                .insert(instrument, venue_id.clone());
        }
        self.venues.insert(venue_id, adapter);
        Ok(())
    }

    pub fn adapter<A: VenueExecutionAdapter + 'static>(&self, venue_id: &VenueId) -> Option<&A> {
        let any_ref: &dyn Any = self.venues.get(venue_id)?.as_ref();
        any_ref.downcast_ref::<A>()
    }

    pub fn adapter_mut<A: VenueExecutionAdapter + 'static>(
        &mut self,
        venue_id: &VenueId,
    ) -> Option<&mut A> {
        let any_mut: &mut dyn Any = self.venues.get_mut(venue_id)?.as_mut();
        any_mut.downcast_mut::<A>()
    }

    pub fn venue_for_instrument(&self, instrument: &InstrumentId) -> Option<&VenueId> {
        self.instrument_to_venue.get(instrument)
    }

    pub fn venue_ids(&self) -> impl Iterator<Item = &VenueId> {
        self.venues.keys()
    }

    pub fn cancel_all_everywhere(
        &mut self,
        reason: &str,
    ) -> Vec<(VenueId, Result<(), ExecutionError>)> {
        self.venues
            .iter_mut()
            .map(|(id, v)| (id.clone(), v.cancel_all(reason)))
            .collect()
    }

    pub fn poll_health_all(&mut self) -> Vec<VenueHealthEvent> {
        self.venues
            .values_mut()
            .flat_map(|v| v.poll_health())
            .collect()
    }

    pub fn reconcile_all(&mut self) -> Vec<(VenueId, Result<Reconciliation, ExecutionError>)> {
        self.venues
            .iter_mut()
            .map(|(id, v)| (id.clone(), v.reconcile()))
            .collect()
    }
}

impl Default for VenueRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutionVenue for VenueRouter {
    fn submit(&mut self, request: SubmitOrderRequest) -> Result<(), ExecutionError> {
        let venue_id = self
            .instrument_to_venue
            .get(&request.instrument)
            .ok_or_else(|| {
                ExecutionError::new(format!(
                    "no venue registered for instrument {}",
                    request.instrument
                ))
            })?
            .clone();
        self.venues
            .get_mut(&venue_id)
            .expect("venue map invariant: every mapped instrument has a registered venue")
            .submit(request)
    }

    fn modify(&mut self, request: ModifyOrderRequest) -> Result<(), ExecutionError> {
        let venue_id = self
            .instrument_to_venue
            .get(&request.instrument)
            .ok_or_else(|| {
                ExecutionError::new(format!(
                    "no venue registered for instrument {}",
                    request.instrument
                ))
            })?
            .clone();
        self.venues
            .get_mut(&venue_id)
            .expect("venue map invariant: every mapped instrument has a registered venue")
            .modify(request)
    }

    fn cancel(&mut self, request: CancelOrderRequest) -> Result<(), ExecutionError> {
        let venue_id = self
            .instrument_to_venue
            .get(&request.instrument)
            .ok_or_else(|| {
                ExecutionError::new(format!(
                    "no venue registered for instrument {}",
                    request.instrument
                ))
            })?
            .clone();
        self.venues
            .get_mut(&venue_id)
            .expect("venue map invariant: every mapped instrument has a registered venue")
            .cancel(request)
    }

    fn poll(&mut self) -> Vec<OrderEvent> {
        self.venues
            .values_mut()
            .flat_map(|v| v.poll())
            .collect()
    }
}

// Inline per CLAUDE.md test-placement rule: tests need the private `FakeAdapter`
// mock, which exists only to drive the router and should not join this crate's
// public API.
#[cfg(test)]
mod tests {
    use super::*;
    use algo_mm_core::{ClientOrderId, OrderType, Side, TimeInForce, VenueOrderId};
    use std::collections::VecDeque;

    struct FakeAdapter {
        venue_id: VenueId,
        instruments: Vec<InstrumentId>,
        submits: Vec<SubmitOrderRequest>,
        cancels: Vec<CancelOrderRequest>,
        cancel_all_calls: Vec<String>,
        events: VecDeque<OrderEvent>,
        health: Vec<VenueHealthEvent>,
        reconciles: usize,
    }

    impl FakeAdapter {
        fn new(venue_id: &str, instruments: &[&str]) -> Self {
            Self {
                venue_id: VenueId::new(venue_id),
                instruments: instruments.iter().map(|s| InstrumentId::new(*s)).collect(),
                submits: Vec::new(),
                cancels: Vec::new(),
                cancel_all_calls: Vec::new(),
                events: VecDeque::new(),
                health: Vec::new(),
                reconciles: 0,
            }
        }

        fn push_event(&mut self, event: OrderEvent) {
            self.events.push_back(event);
        }

        fn push_health(&mut self, ev: VenueHealthEvent) {
            self.health.push(ev);
        }
    }

    impl ExecutionVenue for FakeAdapter {
        fn submit(&mut self, request: SubmitOrderRequest) -> Result<(), ExecutionError> {
            self.submits.push(request);
            Ok(())
        }

        fn cancel(&mut self, request: CancelOrderRequest) -> Result<(), ExecutionError> {
            self.cancels.push(request);
            Ok(())
        }

        fn poll(&mut self) -> Vec<OrderEvent> {
            self.events.drain(..).collect()
        }
    }

    impl VenueExecutionAdapter for FakeAdapter {
        fn venue_id(&self) -> &VenueId {
            &self.venue_id
        }
        fn instruments(&self) -> &[InstrumentId] {
            &self.instruments
        }
        fn cancel_all(&mut self, reason: &str) -> Result<(), ExecutionError> {
            self.cancel_all_calls.push(reason.to_owned());
            Ok(())
        }
        fn reconcile(&mut self) -> Result<Reconciliation, ExecutionError> {
            self.reconciles += 1;
            Ok(Reconciliation {
                timestamp: 0,
                venue_id: self.venue_id.clone(),
                open_orders: vec![],
                position: None,
            })
        }
        fn poll_health(&mut self) -> Vec<VenueHealthEvent> {
            std::mem::take(&mut self.health)
        }
    }

    fn submit_for(instrument: &str) -> SubmitOrderRequest {
        SubmitOrderRequest {
            timestamp: 0,
            client_order_id: ClientOrderId::new("Strategy:s|Quoter:q|buy|1"),
            actor_id: algo_mm_core::ActorId::new("Quoter:q"),
            instrument: InstrumentId::new(instrument),
            side: Side::Buy,
            order_type: OrderType::Limit,
            time_in_force: TimeInForce::Gtc,
            price: 100.0,
            quantity: 1.0,
        }
    }

    fn cancel_for(instrument: &str) -> CancelOrderRequest {
        CancelOrderRequest {
            timestamp: 0,
            client_order_id: ClientOrderId::new("Strategy:s|Quoter:q|buy|1"),
            venue_order_id: Some(VenueOrderId::new("v1")),
            actor_id: algo_mm_core::ActorId::new("Quoter:q"),
            instrument: InstrumentId::new(instrument),
            side: Side::Buy,
        }
    }

    #[test]
    fn dispatch_routes_submit_by_instrument() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();
        router
            .register(
                VenueId::new("b"),
                Box::new(FakeAdapter::new("b", &["B.SYM"])),
            )
            .unwrap();

        router.submit(submit_for("A.SYM")).unwrap();
        router.submit(submit_for("B.SYM")).unwrap();

        let a = router
            .adapter::<FakeAdapter>(&VenueId::new("a"))
            .expect("a registered");
        let b = router
            .adapter::<FakeAdapter>(&VenueId::new("b"))
            .expect("b registered");
        assert_eq!(a.submits.len(), 1);
        assert_eq!(a.submits[0].instrument.as_str(), "A.SYM");
        assert_eq!(b.submits.len(), 1);
        assert_eq!(b.submits[0].instrument.as_str(), "B.SYM");
    }

    #[test]
    fn dispatch_routes_cancel_by_instrument() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();
        router
            .register(
                VenueId::new("b"),
                Box::new(FakeAdapter::new("b", &["B.SYM"])),
            )
            .unwrap();

        router.cancel(cancel_for("B.SYM")).unwrap();

        assert_eq!(
            router
                .adapter::<FakeAdapter>(&VenueId::new("a"))
                .unwrap()
                .cancels
                .len(),
            0
        );
        assert_eq!(
            router
                .adapter::<FakeAdapter>(&VenueId::new("b"))
                .unwrap()
                .cancels
                .len(),
            1
        );
    }

    #[test]
    fn unknown_instrument_errors() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();

        let err = router.submit(submit_for("UNKNOWN.SYM")).unwrap_err();
        assert!(err.to_string().contains("no venue registered for instrument UNKNOWN.SYM"));
    }

    #[test]
    fn poll_drains_events_from_all_venues() {
        let mut a = FakeAdapter::new("a", &["A.SYM"]);
        a.push_event(OrderEvent::Accepted {
            timestamp: 1,
            client_order_id: ClientOrderId::new("c1"),
            venue_order_id: VenueOrderId::new("v1"),
        });
        let mut b = FakeAdapter::new("b", &["B.SYM"]);
        b.push_event(OrderEvent::Accepted {
            timestamp: 2,
            client_order_id: ClientOrderId::new("c2"),
            venue_order_id: VenueOrderId::new("v2"),
        });

        let mut router = VenueRouter::new();
        router.register(VenueId::new("a"), Box::new(a)).unwrap();
        router.register(VenueId::new("b"), Box::new(b)).unwrap();

        let events = router.poll();
        assert_eq!(events.len(), 2);
        assert!(router.poll().is_empty());
    }

    #[test]
    fn cancel_all_everywhere_hits_every_venue() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();
        router
            .register(
                VenueId::new("b"),
                Box::new(FakeAdapter::new("b", &["B.SYM"])),
            )
            .unwrap();

        let results = router.cancel_all_everywhere("shutdown");

        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|(_, r)| r.is_ok()));
        for venue_id in ["a", "b"] {
            let a = router
                .adapter::<FakeAdapter>(&VenueId::new(venue_id))
                .unwrap();
            assert_eq!(a.cancel_all_calls, vec!["shutdown".to_owned()]);
        }
    }

    #[test]
    fn poll_health_all_drains_per_venue_events() {
        let mut a = FakeAdapter::new("a", &["A.SYM"]);
        a.push_health(VenueHealthEvent::Disconnected {
            venue: VenueId::new("a"),
        });
        let mut b = FakeAdapter::new("b", &["B.SYM"]);
        b.push_health(VenueHealthEvent::Reconnected {
            venue: VenueId::new("b"),
        });

        let mut router = VenueRouter::new();
        router.register(VenueId::new("a"), Box::new(a)).unwrap();
        router.register(VenueId::new("b"), Box::new(b)).unwrap();

        let health = router.poll_health_all();
        assert_eq!(health.len(), 2);
    }

    #[test]
    fn reconcile_all_calls_every_venue() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();
        router
            .register(
                VenueId::new("b"),
                Box::new(FakeAdapter::new("b", &["B.SYM"])),
            )
            .unwrap();

        let results = router.reconcile_all();

        assert_eq!(results.len(), 2);
        for (_, r) in &results {
            assert!(r.is_ok());
        }
        assert_eq!(
            router
                .adapter::<FakeAdapter>(&VenueId::new("a"))
                .unwrap()
                .reconciles,
            1
        );
    }

    #[test]
    fn adapter_downcast_returns_concrete_type() {
        let mut router = VenueRouter::new();
        let adapter = FakeAdapter::new("a", &["A.SYM"]);
        router
            .register(VenueId::new("a"), Box::new(adapter))
            .unwrap();

        let a = router
            .adapter::<FakeAdapter>(&VenueId::new("a"))
            .expect("registered adapter");
        assert_eq!(a.venue_id.as_str(), "a");
        assert!(router.adapter::<FakeAdapter>(&VenueId::new("nope")).is_none());
    }

    #[test]
    fn duplicate_venue_id_errors() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();
        let err = router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A2.SYM"])),
            )
            .unwrap_err();
        assert_eq!(err, VenueRouterError::DuplicateVenue(VenueId::new("a")));
    }

    #[test]
    fn duplicate_instrument_mapping_errors() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["SHARED.SYM"])),
            )
            .unwrap();
        let err = router
            .register(
                VenueId::new("b"),
                Box::new(FakeAdapter::new("b", &["SHARED.SYM"])),
            )
            .unwrap_err();
        assert!(matches!(
            err,
            VenueRouterError::InstrumentAlreadyMapped { .. }
        ));
    }

    #[test]
    fn venue_for_instrument_returns_mapping() {
        let mut router = VenueRouter::new();
        router
            .register(
                VenueId::new("a"),
                Box::new(FakeAdapter::new("a", &["A.SYM"])),
            )
            .unwrap();

        assert_eq!(
            router.venue_for_instrument(&InstrumentId::new("A.SYM")),
            Some(&VenueId::new("a"))
        );
        assert_eq!(
            router.venue_for_instrument(&InstrumentId::new("nope")),
            None
        );
    }
}
