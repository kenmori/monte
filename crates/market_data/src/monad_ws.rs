//! Monad WebSocket feed.
//!
//! Ported from `kuru-mm-rust/src/lib/monad-ws-feed`. Subscribes to Monad's
//! custom `monadLogs` and `monadNewHeads` JSON-RPC subscriptions, runs N
//! redundant connections per URL, deduplicates events across them, and yields
//! batches of `MonadWsEvent`s as a `Stream`.
//!
//! Two ports vs the kuru-mm-rust original worth flagging:
//!
//! 1. **No `alloy` dependency.** The kuru-mm-rust code uses
//!    `alloy::rpc::types::{Filter, Header, Log}` and
//!    `alloy::primitives::FixedBytes`. This port avoids the alloy dependency
//!    entirely by parsing payloads as plain serde structs and using hex
//!    `String`s for fields the original held as `FixedBytes<32>`. The on-disk
//!    Avro contract for vault events (Phase 3b) is the canonical format; this
//!    in-memory shape is purely transport.
//! 2. **No `async-stream` / `lru` dependencies.** The original used the
//!    `async-stream` `stream! { … }` macro and the `lru` crate. This port uses
//!    `futures_util::stream::unfold` plus a small inline `BoundedLruSet`
//!    backed by `HashMap` + `VecDeque` (semantically identical for our usage:
//!    insertion-only dedup with FIFO eviction at capacity).
//!
//! Phase 3 status: this module has no production consumer yet. Phase 3b
//! introduces `crates/market_data/src/kuru_vault.rs`, which subscribes through
//! this feed for vault events.

use anyhow::Result;
use futures_util::{FutureExt, SinkExt, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_tungstenite::{
    connect_async,
    tungstenite::{Bytes, Message},
};
use tracing::{debug, error, warn};

/// Monad block commitment state, used as a per-event commitment indicator and
/// as a subscription filter.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BlockCommitState {
    #[serde(alias = "proposed")]
    Proposed,
    #[serde(alias = "voted")]
    Voted,
    #[serde(alias = "finalized")]
    Finalized,
    #[serde(alias = "verified")]
    Verified,
}

/// Wraps a payload (`WsLog` or `WsHeader`) with the Monad-specific block id and
/// commit state. The `#[serde(flatten)]` mirrors the kuru-mm-rust shape so the
/// `monadLogs` / `monadNewHeads` JSON deserializes directly into this struct.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonadNotification<T> {
    pub block_id: String,
    pub commit_state: BlockCommitState,
    #[serde(flatten)]
    pub data: T,
}

/// Raw log payload from `monadLogs`. Hex-encoded strings throughout — parse via
/// `crate::evm_rpc::parse_hex_u64` when numeric access is needed.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WsLog {
    #[serde(default)]
    pub address: Option<String>,
    pub topics: Vec<String>,
    pub data: String,
    pub block_number: String,
    pub transaction_index: String,
    pub log_index: String,
    pub transaction_hash: String,
    #[serde(default)]
    pub block_hash: Option<String>,
    #[serde(default)]
    pub block_timestamp: Option<String>,
    #[serde(default)]
    pub removed: Option<bool>,
}

/// Block header payload from `monadNewHeads`. Only the small subset required by
/// the dedup key and downstream consumers is decoded.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WsHeader {
    pub number: String,
    pub hash: String,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub parent_hash: Option<String>,
}

pub type MonadLog = MonadNotification<WsLog>;
pub type MonadNewHead = MonadNotification<WsHeader>;

#[derive(Debug, Clone)]
pub enum MonadWsEvent {
    NewHead(MonadNewHead),
    Log(MonadLog),
}

/// A subscription filter for `eth_subscribe("monadLogs", filter)`. Serializes
/// to the JSON shape Monad RPC expects (addresses as `address`, OR-of-AND
/// topic positions as `topics`).
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<Vec<String>>,
    /// Outer Vec is topic position (topic0, topic1, …); inner Vec is the OR
    /// set at that position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<Vec<String>>>,
}

impl LogFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_addresses<I, S>(mut self, addresses: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.address = Some(addresses.into_iter().map(Into::into).collect());
        self
    }

    pub fn with_topic0<I, S>(mut self, topic0s: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let topic0: Vec<String> = topic0s.into_iter().map(Into::into).collect();
        match &mut self.topics {
            Some(topics) if topics.is_empty() => topics.push(topic0),
            Some(topics) => topics[0] = topic0,
            None => self.topics = Some(vec![topic0]),
        }
        self
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct LogKey {
    block_id: String,
    tx_hash: String,
    log_index: String,
    commit_state: BlockCommitState,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct NewHeadKey {
    block_number: String,
    commit_state: BlockCommitState,
}

/// Bounded insertion-only set with FIFO eviction. Used as a dedup cache for
/// logs and new heads. Insertion returns `true` iff the key was not already
/// present (the standard `lru::LruCache::put` semantics for our use case).
///
/// Equivalent to `lru::LruCache<K, ()>` for this access pattern; inlined to
/// avoid an external dependency.
struct BoundedLruSet<K: Eq + Hash + Clone> {
    set: HashMap<K, ()>,
    order: VecDeque<K>,
    capacity: usize,
}

impl<K: Eq + Hash + Clone> BoundedLruSet<K> {
    fn new(capacity: usize) -> Self {
        debug_assert!(capacity > 0);
        Self {
            set: HashMap::with_capacity(capacity.min(1024)),
            order: VecDeque::new(),
            capacity,
        }
    }

    /// Returns `true` if the key was not already present (i.e. this insertion
    /// represents a new observation, not a duplicate).
    fn insert(&mut self, key: K) -> bool {
        if self.set.contains_key(&key) {
            return false;
        }
        if self.set.len() >= self.capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.set.remove(&evicted);
            }
        }
        self.order.push_back(key.clone());
        self.set.insert(key, ());
        true
    }
}

/// Configuration + connection orchestrator for the Monad WebSocket feed.
///
/// Typical use:
/// ```ignore
/// let mut feed = MonadWsFeed::new(vec![ws_url], 2);
/// feed.add_filter(LogFilter::new().with_addresses([vault_addr]).with_topic0([deposit_sig]));
/// feed.add_commitment(BlockCommitState::Finalized);
/// let mut stream = Box::pin(feed.into_event_stream());
/// while let Some(events) = stream.next().await { /* … */ }
/// ```
pub struct MonadWsFeed {
    ws_urls: Vec<String>,
    reconnect_delay: Duration,
    filters: Vec<LogFilter>,
    commitments: Option<Vec<BlockCommitState>>,
    connection_count: usize,
    subscribe_to_logs: bool,
    subscribe_to_newheads: bool,
}

impl MonadWsFeed {
    pub fn new(ws_urls: Vec<String>, connection_count: usize) -> Self {
        Self {
            ws_urls,
            reconnect_delay: Duration::from_secs(2),
            filters: Vec::new(),
            commitments: None,
            connection_count: connection_count.max(1),
            subscribe_to_logs: false,
            subscribe_to_newheads: false,
        }
    }

    pub fn with_reconnect_delay(mut self, delay: Duration) -> Self {
        self.reconnect_delay = delay;
        self
    }

    pub fn add_filter(&mut self, filter: LogFilter) {
        self.filters.push(filter);
        self.subscribe_to_logs = true;
    }

    pub fn add_commitment(&mut self, commitment: BlockCommitState) {
        match self.commitments.as_mut() {
            Some(commitments) if !commitments.contains(&commitment) => {
                commitments.push(commitment);
            }
            Some(_) => {}
            None => self.commitments = Some(vec![commitment]),
        }
    }

    pub fn enable_newheads(&mut self) {
        self.subscribe_to_newheads = true;
    }

    fn commitment_states(&self) -> Vec<BlockCommitState> {
        self.commitments.clone().unwrap_or_else(|| {
            vec![
                BlockCommitState::Proposed,
                BlockCommitState::Voted,
                BlockCommitState::Finalized,
                BlockCommitState::Verified,
            ]
        })
    }

    /// Consume the feed and return an async stream of `Vec<MonadWsEvent>`
    /// batches. Each batch contains the new (post-dedup) events drained from
    /// the connection-pool mpsc since the last yield. The stream runs forever
    /// (reconnects on every connection failure); the only way it ends is if
    /// every spawned connection task panics or is aborted.
    pub fn into_event_stream(
        self,
    ) -> impl Stream<Item = Result<Vec<MonadWsEvent>>> + Send + 'static {
        let commitments = self.commitment_states();
        let MonadWsFeed {
            ws_urls,
            reconnect_delay,
            filters,
            commitments: _,
            connection_count,
            subscribe_to_logs,
            subscribe_to_newheads,
        } = self;

        assert!(
            subscribe_to_logs || subscribe_to_newheads,
            "MonadWsFeed: must call add_filter and/or enable_newheads before consuming"
        );
        if subscribe_to_logs {
            assert!(
                !filters.is_empty(),
                "MonadWsFeed: subscribe_to_logs set but no filters added"
            );
        }

        let (sender, receiver) = mpsc::unbounded_channel();
        let mut connection_id = 0usize;
        for ws_url in &ws_urls {
            for _ in 0..connection_count {
                connection_id += 1;
                tokio::spawn(connection_task(
                    connection_id,
                    ws_url.clone(),
                    filters.clone(),
                    commitments.clone(),
                    reconnect_delay,
                    subscribe_to_logs,
                    subscribe_to_newheads,
                    sender.clone(),
                ));
            }
        }
        drop(sender);

        let state = StreamState {
            receiver,
            log_dedup: BoundedLruSet::new(500_000),
            head_dedup: BoundedLruSet::new(500_000),
        };

        futures_util::stream::unfold(state, |mut state| async move {
            loop {
                let events = state.receiver.recv().await?;
                let mut buf = Vec::new();
                dedup_events(events, &mut state.log_dedup, &mut state.head_dedup, &mut buf);
                while let Ok(more) = state.receiver.try_recv() {
                    dedup_events(more, &mut state.log_dedup, &mut state.head_dedup, &mut buf);
                }
                if !buf.is_empty() {
                    return Some((Ok(buf), state));
                }
            }
        })
    }
}

struct StreamState {
    receiver: mpsc::UnboundedReceiver<Vec<MonadWsEvent>>,
    log_dedup: BoundedLruSet<LogKey>,
    head_dedup: BoundedLruSet<NewHeadKey>,
}

fn dedup_events(
    events: Vec<MonadWsEvent>,
    log_dedup: &mut BoundedLruSet<LogKey>,
    head_dedup: &mut BoundedLruSet<NewHeadKey>,
    buf: &mut Vec<MonadWsEvent>,
) {
    for event in events {
        match &event {
            MonadWsEvent::Log(log) => {
                let key = LogKey {
                    block_id: log.block_id.clone(),
                    tx_hash: log.data.transaction_hash.clone(),
                    log_index: log.data.log_index.clone(),
                    commit_state: log.commit_state,
                };
                if log_dedup.insert(key) {
                    debug!(
                        block_number = %log.data.block_number,
                        tx_hash = %log.data.transaction_hash,
                        log_index = %log.data.log_index,
                        commit_state = ?log.commit_state,
                        "monad_ws: log",
                    );
                    buf.push(event);
                }
            }
            MonadWsEvent::NewHead(head) => {
                let key = NewHeadKey {
                    block_number: head.data.number.clone(),
                    commit_state: head.commit_state,
                };
                if head_dedup.insert(key) {
                    buf.push(event);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn connection_task(
    connection_id: usize,
    ws_url: String,
    filters: Vec<LogFilter>,
    commitments: Vec<BlockCommitState>,
    reconnect_delay: Duration,
    subscribe_to_logs: bool,
    subscribe_to_newheads: bool,
    sender: mpsc::UnboundedSender<Vec<MonadWsEvent>>,
) {
    let mut request_id = (connection_id as u64) * 1000 + 1;

    loop {
        let (ws_stream, _) = match connect_async(&ws_url).await {
            Ok(conn) => conn,
            Err(err) => {
                error!(connection_id, %ws_url, error = %err, "monad_ws: connect failed");
                tokio::time::sleep(reconnect_delay).await;
                continue;
            }
        };

        let (mut write, mut read) = ws_stream.split();
        debug!(connection_id, %ws_url, "monad_ws: connected");

        let mut subscription_ok = true;

        if subscribe_to_logs {
            for filter in &filters {
                let msg = json!({
                    "jsonrpc": "2.0",
                    "id": request_id,
                    "method": "eth_subscribe",
                    "params": ["monadLogs", filter],
                });
                if let Err(err) = write.send(Message::Text(msg.to_string().into())).await {
                    error!(connection_id, error = %err, "monad_ws: send log subscription failed");
                    subscription_ok = false;
                    break;
                }
                request_id += 1;
            }
        }

        if subscribe_to_newheads && subscription_ok {
            let msg = json!({
                "jsonrpc": "2.0",
                "id": request_id,
                "method": "eth_subscribe",
                "params": ["monadNewHeads"],
            });
            if let Err(err) = write.send(Message::Text(msg.to_string().into())).await {
                error!(connection_id, error = %err, "monad_ws: send newheads subscription failed");
                subscription_ok = false;
            }
            request_id += 1;
        }

        if !subscription_ok {
            tokio::time::sleep(reconnect_delay).await;
            continue;
        }

        debug!(connection_id, "monad_ws: subscriptions sent");

        let mut buf = Vec::new();
        let mut ping_payloads: Vec<Bytes> = Vec::new();

        while let Some(msg) = read.next().await {
            match process_message(msg, connection_id, &commitments) {
                Ok((maybe_event, maybe_ping)) => {
                    if let Some(event) = maybe_event {
                        buf.push(event);
                    }
                    if let Some(data) = maybe_ping {
                        ping_payloads.push(data);
                    }
                }
                Err(()) => break,
            }

            // Drain any immediately-available messages without awaiting.
            while let Some(Some(msg)) = read.next().now_or_never() {
                match process_message(msg, connection_id, &commitments) {
                    Ok((maybe_event, maybe_ping)) => {
                        if let Some(event) = maybe_event {
                            buf.push(event);
                        }
                        if let Some(data) = maybe_ping {
                            ping_payloads.push(data);
                        }
                    }
                    Err(()) => break,
                }
            }

            if !buf.is_empty() && sender.send(std::mem::take(&mut buf)).is_err() {
                debug!(connection_id, "monad_ws: receiver dropped, task exiting");
                return;
            }

            for ping in std::mem::take(&mut ping_payloads) {
                if let Err(err) = write.send(Message::Pong(ping)).await {
                    error!(connection_id, error = %err, "monad_ws: pong failed");
                    break;
                }
            }
        }

        error!(connection_id, "monad_ws: disconnected, reconnecting");
        tokio::time::sleep(reconnect_delay).await;
    }
}

fn process_message(
    msg: Result<Message, tokio_tungstenite::tungstenite::Error>,
    connection_id: usize,
    commitments: &[BlockCommitState],
) -> Result<(Option<MonadWsEvent>, Option<Bytes>), ()> {
    let msg = match msg {
        Ok(msg) => msg,
        Err(err) => {
            error!(connection_id, error = %err, "monad_ws: ws error");
            return Err(());
        }
    };

    match msg {
        Message::Close(frame) => {
            error!(connection_id, ?frame, "monad_ws: close frame");
            Err(())
        }
        Message::Ping(data) => Ok((None, Some(data))),
        Message::Text(text) => Ok((parse_text_message(&text, connection_id, commitments), None)),
        _ => {
            warn!(connection_id, "monad_ws: non-text message ignored");
            Ok((None, None))
        }
    }
}

fn parse_text_message(
    text: &str,
    connection_id: usize,
    commitments: &[BlockCommitState],
) -> Option<MonadWsEvent> {
    let json_msg: serde_json::Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(_) => return None,
    };

    let Some(method) = json_msg.get("method") else {
        debug!(connection_id, %text, "monad_ws: subscription response");
        return None;
    };
    if method != "eth_subscription" {
        return None;
    }
    let result = json_msg.get("params").and_then(|p| p.get("result"))?;

    if let Ok(log) = serde_json::from_value::<MonadLog>(result.clone()) {
        if !commitments.contains(&log.commit_state) {
            return None;
        }
        return Some(MonadWsEvent::Log(log));
    }
    if let Ok(head) = serde_json::from_value::<MonadNewHead>(result.clone()) {
        if !commitments.contains(&head.commit_state) {
            return None;
        }
        return Some(MonadWsEvent::NewHead(head));
    }
    error!(connection_id, %result, "monad_ws: failed to decode MonadWsEvent");
    None
}

// Inline per CLAUDE.md test-placement rule: tests need the private
// `BoundedLruSet`, `LogFilter` serialization details, and the private
// `parse_text_message` / `dedup_events` helpers, all of which should not
// join this crate's public API.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_lru_set_returns_true_only_on_first_insertion() {
        let mut set: BoundedLruSet<u32> = BoundedLruSet::new(4);
        assert!(set.insert(1));
        assert!(set.insert(2));
        assert!(!set.insert(1));
        assert!(set.insert(3));
        assert!(!set.insert(2));
    }

    #[test]
    fn bounded_lru_set_evicts_in_insertion_order_at_capacity() {
        let mut set: BoundedLruSet<u32> = BoundedLruSet::new(3);
        // Insert {1, 2, 3}; order = [1, 2, 3].
        for k in 1..=3 {
            assert!(set.insert(k));
        }
        // Inserting 4 evicts 1; order = [2, 3, 4], set = {2, 3, 4}.
        assert!(set.insert(4));
        // 1 is no longer present, so re-inserting it is "new".
        assert!(set.insert(1));
        // 3 is still present (was at index 1 in the order before).
        assert!(!set.insert(3));
    }

    #[test]
    fn log_filter_serializes_with_camel_case_fields() {
        let filter = LogFilter::new()
            .with_addresses(["0xabc"])
            .with_topic0(["0xdeadbeef"]);
        let json = serde_json::to_value(&filter).unwrap();
        assert_eq!(json["address"], serde_json::json!(["0xabc"]));
        assert_eq!(json["topics"], serde_json::json!([["0xdeadbeef"]]));
    }

    #[test]
    fn log_filter_omits_unset_fields() {
        let filter = LogFilter::new().with_addresses(["0xabc"]);
        let json = serde_json::to_value(&filter).unwrap();
        assert!(json.get("topics").is_none());
    }

    #[test]
    fn block_commit_state_deserializes_from_lowercase_and_camel() {
        let proposed: BlockCommitState = serde_json::from_str("\"proposed\"").unwrap();
        assert_eq!(proposed, BlockCommitState::Proposed);
        let finalized: BlockCommitState = serde_json::from_str("\"Finalized\"").unwrap();
        assert_eq!(finalized, BlockCommitState::Finalized);
    }

    fn sample_log_text(commit_state: &str, log_index: &str, tx_hash: &str) -> String {
        // Mirrors a real Monad `monadLogs` notification frame.
        serde_json::json!({
            "jsonrpc": "2.0",
            "method": "eth_subscription",
            "params": {
                "subscription": "0xsub",
                "result": {
                    "blockId": "0xblock1",
                    "commitState": commit_state,
                    "address": "0xvault",
                    "topics": ["0xtopic0"],
                    "data": "0x00",
                    "blockNumber": "0x10",
                    "transactionIndex": "0x1",
                    "logIndex": log_index,
                    "transactionHash": tx_hash,
                    "blockHash": "0xbh",
                    "blockTimestamp": "0x65000000",
                    "removed": false
                }
            }
        })
        .to_string()
    }

    #[test]
    fn parse_text_message_decodes_log_and_filters_by_commit_state() {
        let text = sample_log_text("Finalized", "0x1", "0xtx1");
        let commitments = vec![BlockCommitState::Finalized];

        let event = parse_text_message(&text, 1, &commitments);
        match event {
            Some(MonadWsEvent::Log(log)) => {
                assert_eq!(log.commit_state, BlockCommitState::Finalized);
                assert_eq!(log.data.transaction_hash, "0xtx1");
            }
            other => panic!("expected Log, got {other:?}"),
        }

        // Same payload but Proposed should be filtered out when commitments = [Finalized].
        let text = sample_log_text("Proposed", "0x1", "0xtx1");
        assert!(parse_text_message(&text, 1, &commitments).is_none());
    }

    #[test]
    fn parse_text_message_ignores_subscription_acks_and_unrelated_methods() {
        let ack = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": "0xsubscription_id"
        })
        .to_string();
        let other = serde_json::json!({
            "jsonrpc": "2.0",
            "method": "eth_unknown",
            "params": {}
        })
        .to_string();
        let commitments = vec![BlockCommitState::Finalized];

        assert!(parse_text_message(&ack, 1, &commitments).is_none());
        assert!(parse_text_message(&other, 1, &commitments).is_none());
    }

    #[test]
    fn dedup_events_drops_duplicate_log_keys_across_calls() {
        let mut log_dedup: BoundedLruSet<LogKey> = BoundedLruSet::new(1024);
        let mut head_dedup: BoundedLruSet<NewHeadKey> = BoundedLruSet::new(1024);
        let log_text = sample_log_text("Finalized", "0x1", "0xtx1");
        let log_event = parse_text_message(&log_text, 1, &[BlockCommitState::Finalized])
            .expect("log event");

        let mut buf = Vec::new();
        dedup_events(vec![log_event.clone()], &mut log_dedup, &mut head_dedup, &mut buf);
        assert_eq!(buf.len(), 1);

        buf.clear();
        dedup_events(vec![log_event], &mut log_dedup, &mut head_dedup, &mut buf);
        assert!(buf.is_empty(), "duplicate log should be dropped");
    }

    #[test]
    fn dedup_events_treats_same_log_at_different_commit_states_as_distinct() {
        let mut log_dedup: BoundedLruSet<LogKey> = BoundedLruSet::new(1024);
        let mut head_dedup: BoundedLruSet<NewHeadKey> = BoundedLruSet::new(1024);

        let proposed = parse_text_message(
            &sample_log_text("Proposed", "0x1", "0xtx1"),
            1,
            &[BlockCommitState::Proposed, BlockCommitState::Finalized],
        )
        .expect("proposed log");
        let finalized = parse_text_message(
            &sample_log_text("Finalized", "0x1", "0xtx1"),
            1,
            &[BlockCommitState::Proposed, BlockCommitState::Finalized],
        )
        .expect("finalized log");

        let mut buf = Vec::new();
        dedup_events(vec![proposed, finalized], &mut log_dedup, &mut head_dedup, &mut buf);
        assert_eq!(buf.len(), 2, "different commit states must both pass dedup");
    }
}
