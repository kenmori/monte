# NATS live stream and market data integrity

This file has the findings with the prefix `BUS` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [BUS-01](#bus-01) | Medium | Verified | One crafted envelope causes a panic in the strategy process, and the process exits without the shutdown cancels |
| [BUS-02](#bus-02) | Medium | Verified | The NATS server of the default deployment has no authentication: each local process can send strategy control commands, publish on the live stream, and read strategy telemetry |
| [BUS-03](#bus-03) | Medium | Verified | The strategy process applies live stream envelopes without an origin check, so a forged envelope sets books, KURU2 fills, and KURU2 order state |
| [BUS-04](#bus-04) | Medium | Verified | The strategy process does not bind an envelope to its NATS subject, and the Engine does not bind an update to the instrument of its envelope |
| [BUS-05](#bus-05) | Medium | Verified | The strategy process keeps each instrument name from an envelope for the life of the process, with no length limit and no count limit |
| [BUS-06](#bus-06) | Medium | Not verified | One NATS message with a crafted reply subject makes the NatsClient read fail, and each strategy process that subscribes to the subject stops |
| [BUS-07](#bus-07) | Low | Verified | One envelope with a very large publisher_sequence stops gap detection for a Feed |
| [BUS-08](#bus-08) | Low | Verified | The NATS client sets no limit on the message size or the line length that the server gives, and the handshake has no total time limit |
| [BUS-09](#bus-09) | Low | Verified | The strategy process reads NATS_URL before it loads secrets.env, and the services generator gives no private per-unit place for NATS credentials |
| [BUS-10](#bus-10) | Low | Verified | Timed safety events run only when no bytes wait on the NATS socket |
| [BUS-11](#bus-11) | Low | Verified | NATS clients do not authenticate the server and send their credentials in cleartext to each listener on the port |
| [BUS-12](#bus-12) | Low | Verified | The live stream publisher does not check the server payload limit, so one envelope above 8 MB can break the recorder connection each minute |
| [BUS-13](#bus-13) | Info | Verified | The NATS monitoring endpoint gives connection names, user names, and subjects to each local user |

<a id="bus-01"></a>
### BUS-01 · Medium · One crafted envelope causes a panic in the strategy process, and the process exits without the shutdown cancels

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Envelope parser (crates/market_data/src/live_consume.rs); MarketDataPacket and MarketDataEngine (crates/engine); Live loop of the strategy process (crates/runtime/src/bin/algo_mm_bot/live.rs); KURU2 client and on-chain order entry worker drop paths (crates/venues/src/kuru/mod.rs, crates/venues/src/evm/live.rs); LiveViewer NATS worker (crates/live_viewer/src/nats.rs)
- Locations: `crates/engine/src/market_data_engine.rs:780`, `crates/engine/src/market_data_engine.rs:1449`, `crates/engine/src/market_data.rs:1102`, `crates/market_data/src/live_consume.rs:753`, `crates/market_data/src/live_consume.rs:734`, `crates/runtime/src/bin/algo_mm_bot/live.rs:165`, `crates/venues/src/kuru/mod.rs:879`, `crates/live_viewer/src/nats.rs:282`

Two inputs from the live stream reach a `panic!` or an `assert!` on the main thread of the strategy process: an update for an instrument that has no Feed, and an envelope whose updates have different timestamps. The process has no `catch_unwind` and no panic hook, so the graceful shutdown does not run. Resting orders on KURU2, and on the venues whose worker has no cancel at queue close, stay on the book until an operator acts. The default NATS server config has no authorization, so one message from a local process is sufficient.

**Attacker.** A local user or local process on a prod host that is not the service user: an operator account, a different local account or daemon, or a workstation process that uses an SSH forward of the NATS port. With NATS authorization on, the attacker is a party that has the credentials of a recorder identity. A defective recorder, or an operator who uses a wildcard `--subject` pattern, causes the same result without an attacker.

**Preconditions.** The strategy process runs with `--live` or `--shadow-live`. The sender can publish one message on a market data subject that the strategy process subscribes to. The default NATS server config listens on 127.0.0.1 and has no authorization block (src/algo_trading/deployment/nats_server.py:14).

**Attack path.**

1. The attacker connects to the NATS server on the prod host without credentials.
2. Path A: the attacker publishes, on a subscribed subject, an envelope that names a venue with base-unit quantities, an instrument that has no Feed in the strategy, and one flat update. An envelope for a subscribed instrument that contains one whole `MarketDataUpdate` with a different header instrument has the same effect.
3. `parse_market_data_envelope` accepts the envelope. The instrument comes from the payload (crates/market_data/src/live_consume.rs:636-638), and `quantity_multiplier` returns 1 for each instrument of a base-unit venue (crates/market_data/src/instrument_metadata.rs:176-177).
4. `LiveRuntime::on_envelope` has no check that a Feed exists for the instrument (crates/runtime/src/bin/algo_mm_bot/live.rs:771-817). `StrategyEngine::on_market_data_packet` calls `on_packet_signal_notifications` (crates/strategy/src/engine.rs:301). `apply_update` calls `feed_index` (crates/engine/src/market_data_engine.rs:780), and `feed_index` panics (crates/engine/src/market_data_engine.rs:1447-1450).
5. Path B: the attacker publishes an envelope that names a venue that is not on-chain and has two whole `MarketDataUpdate` entries with different header timestamps. `venue_envelope` sets one timestamp only for an on-chain instrument (crates/market_data/src/live_consume.rs:734-740). `MarketDataPacket::new` fails its assertion (crates/engine/src/market_data.rs:1102-1105) in the parser (crates/market_data/src/live_consume.rs:753).
6. The panic unwinds the main thread (crates/runtime/src/bin/algo_mm_bot.rs:106-107). The repository has no `catch_unwind` and no panic hook, so `graceful_shutdown` (crates/runtime/src/bin/algo_mm_bot/live.rs:332) does not run.
7. The drop of the KURU2 client sends only `Shutdown` to its send worker (crates/venues/src/kuru/mod.rs:877-880). The on-chain order entry worker for Crystal and Perpl returns when its queue closes (crates/venues/src/evm/live.rs:157). No cancel is sent.
8. The strategy unit has `Restart=no` (docs/operations/users-and-permissions.md:89). The attacker can send the message again after each start.

**Impact.** One message stops a live strategy. The shutdown cancels and the KURU2 Relay sweep do not run. KURU2 orders, and Crystal and Perpl orders, stay resting at their last prices, and no process moves or cancels them until an operator starts the strategy process again. Other traders can fill these orders at old prices. The Hyperliquid, HelloTrade, and Lighter workers cancel their open orders in the drop path during the unwind, so this part of the impact does not apply to them. In the LiveViewer, Path B or a whole update with a different header instrument ends the NATS worker thread (crates/live_viewer/src/nats.rs:282; crates/live_viewer/src/apply.rs:26), and the LiveViewer continues with books that do not change. In the default state the same attacker can also stop a strategy with a control request (docs/operations/nats-server.md:99-100). The new impact is thus the stop without the shutdown cancels, and the crash from a wildcard subject or a defective recorder.

**Evidence.**

- `crates/engine/src/market_data_engine.rs:780`: `let instrument = self.feed_index(&update.header.instrument);` The Engine looks up the Feed from the header instrument of each update. No step before this call drops an update for an instrument with no Feed.
- `crates/engine/src/market_data_engine.rs:1449`: `panic!("market data feed {instrument} must be constructed at startup")` The lookup panics when the instrument has no Feed.
- `crates/engine/src/market_data.rs:1103`: `updates.iter().all(|update| update.timestamp() == timestamp),` The packet constructor asserts that all updates have the same timestamp (the assert starts at line 1102).
- `crates/market_data/src/live_consume.rs:753`: `Some(MarketDataPacket::new(parsed_updates))` The envelope parser calls the asserting constructor on input from the live stream. Line 734 (`if onchain {`) sets one timestamp only for on-chain instruments.
- `crates/venues/src/kuru/mod.rs:879`: `let _ = self.command_tx.try_send(KuruAsyncSendCommand::Shutdown);` The drop of the KURU2 client stops the send worker. It sends no cancel.
- `crates/venues/src/evm/live.rs:157`: `Err(RecvTimeoutError::Disconnected) => return,` The on-chain order entry worker returns when its queue closes. It sends no cancel.

**Existing mitigations.** The live loop counts an envelope that does not parse as a bad envelope and continues (crates/runtime/src/bin/algo_mm_bot/live.rs:204-210), but a panic does not use this path. The default subscriptions are exact subjects, one for each Feed, so recorders do not send these envelopes in normal operation. The default NATS server listens only on 127.0.0.1, and NATS authorization is available but optional (docs/operations/nats-server.md:115). `WorkerVenue::drop` closes the command queue and joins the worker (crates/venues/src/worker.rs:391-397), and the Hyperliquid, HelloTrade, and Lighter workers then cancel their open orders (crates/venues/src/hyperliquid/live.rs:194-198). The LiveViewer drops an envelope whose instrument has no engine (crates/live_viewer/src/nats.rs:284), so the flat-update form of Path A does not affect it. The next start of the strategy process cancels the resting orders of the account.

**Recommendation.** In `LiveRuntime::on_envelope`, drop each envelope whose packet has an update for an instrument with no Feed, and count it as a bad envelope. In `venue_envelope`, return an error for a whole update whose header instrument is different from the envelope instrument, and for updates with different timestamps. Give `MarketDataPacket` a constructor that returns an error, and use it at crates/market_data/src/live_consume.rs:753. Make `feed_index` return an error on the live path. Put the loop of `run_live` in `catch_unwind`, or install a panic hook, and run the shutdown cancels and the KURU2 sweep before the process exits. Make `Worker::run` in crates/venues/src/evm/live.rs and the drop of `KuruAsyncExecutionClient` cancel open orders when the queue closes. Restart the LiveViewer `nats_worker` thread when it ends. Add tests: a wildcard subject with an instrument that is not a Feed, and an envelope with two whole updates that have different timestamps.

**Verification.** Two verifiers examined the weakness and both confirmed the two panic paths and the missing panic handler at severity medium. They corrected three points: the flat-update form of Path A does not make the LiveViewer panic, the applicable local attacker is not the service user, and the orders that stay resting are those of KURU2 and of a venue with no cancel in its drop path. The Crystal and Perpl statement comes from reports that have no verdict; the writer of this entry confirmed the worker return at crates/venues/src/evm/live.rs:157.

<a id="bus-02"></a>
### BUS-02 · Medium · The NATS server of the default deployment has no authentication: each local process can send strategy control commands, publish on the live stream, and read strategy telemetry

- Severity: Medium. Status: Verified. Category: authentication.
- Components: NATS server setup in the deployment helper (src/algo_trading/deployment/nats_server.py); Strategy control listener in the strategy process (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs); Live stream consumer in the strategy process (crates/runtime/src/bin/algo_mm_bot/live.rs); Strategy telemetry publisher (crates/runtime/src/bin/algo_mm_bot/strategy_control/snapshot.rs); Operations documentation (docs/operations/nats-server.md)
- Locations: `src/algo_trading/deployment/nats_server.py:14`, `src/algo_trading/deployment/hosts.py:577`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:417`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:213`, `crates/strategy/src/state.rs:383`, `crates/runtime/src/bin/algo_mm_bot/live.rs:165`, `docs/operations/nats-server.md:115`, `docs/core-workflow/live-viewer/development.md:58`

The deployment helper writes a NATS server config that has no authorization block. The strategy process applies each control command that parses and does not identify the sender. Thus each process that can connect to 127.0.0.1:4222 can change the strategy mode, set the drawdown limits to off, publish envelopes on the live stream, and read all strategy telemetry. The documentation states this condition and says that production does not require authentication yet, and external developers will copy this default after the public release.

**Attacker.** A local account on a prod host that is not the service user and not root. The most realistic case is an operator account: a member of the service group with SSH login, no sudo, and read access only by the documented model. A different local account or daemon on the host is the same case. A process on a workstation that has the documented SSH forward of port 4222 has the same access. A process of the service user is not in scope, because that user can already read the signing key file.

**Preconditions.** The host uses the NATS config that the deployment helper writes (install_services is set), and the operator did not add an authorization block by hand. The attacker can open a TCP connection to 127.0.0.1:4222 on the prod host or to a forwarded copy of that port. No credential is necessary. No optional component is necessary.

**Attack path.**

1. The bootstrap adds nats_server_command when install_services is set (src/algo_trading/deployment/hosts.py:577). The command writes NATS_SERVER_CONF to /etc/nats-server.conf while the file is the stock package file (src/algo_trading/deployment/nats_server.py:13-15, 40-42). The config has a host, a port, a payload limit, and a monitoring address. It has no authorization block.
2. The attacker connects to 127.0.0.1:4222 and sends CONNECT without credentials. The server accepts the connection.
3. The attacker subscribes to the strategy status subjects. Each status snapshot gives the strategy ID and the control subject (crates/runtime/src/bin/algo_mm_bot/strategy_control/snapshot.rs:157-161), with the wallets, the strategy mode, positions, and PnL (snapshot.rs:52-58).
4. The attacker publishes a JSON command on the control subject, for example set_mode with the mode Normal, or set_drawdown_params with 0 for the two limits. The control listener parses the payload into a StrategyControlCommand and calls dispatch_control (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:417-419). No code examines an identity, a signature, or a token.
5. drain_controls takes the command from the queue in the live loop and calls apply_control_command (crates/runtime/src/bin/algo_mm_bot/live.rs:464-470). SetMode sets the mode with no condition on the current mode (strategy_control.rs:201-206). SetDrawdownParams writes the two limits (strategy_control.rs:213-214). validate_drawdown_params refuses only a value that is not finite or is below 0 (strategy_control.rs:490), thus 0 passes.
6. threshold_enabled is false for 0 (crates/strategy/src/state.rs:383-385). The drawdown check applies a limit only when threshold_enabled is true (state.rs:191-203). The strategy then trades with no drawdown limit. ResetHighWaterMark sets the high-water mark to the current PnL (strategy_control.rs:217-222).
7. Other path: the attacker publishes envelopes on the market data subjects as a recorder. The live loop parses each payload and gives the envelope to the runtime (live.rs:165-177). The consumer has no publisher authentication. For KURU2, the strategy process makes passive fills from trades in market data packets (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:382-413).

**Impact.** The attacker starts a strategy that the operator holds in Stopped mode, stops a strategy that trades, removes the drawdown limits, and resets the high-water mark. A stop from the operator has no lasting effect, because the attacker can send Normal again. The attacker can also publish forged market data, so that a strategy quotes on false prices, and for KURU2 on a false position. A strategy that trades without its loss limits or on false inputs can lose funds. The attacker reads positions, PnL, open orders, fair values, balances, and the link between each wallet address and its strategy. This is confidential information about production trading. The damage has limits: the attacker cannot sign or send orders directly, and a control command cannot change position limits or order sizes. The path gives an operator account a write capability that the documented file permissions deny (docs/operations/users-and-permissions.md:6-8).

**Evidence.**

- `src/algo_trading/deployment/nats_server.py:14`: `"host: 127.0.0.1\nport: 4222\nmax_payload: 8MB\nhttp: 127.0.0.1:8222\n"` This line is the full NATS server config that the deployment helper writes. It has no authorization block.
- `docs/operations/nats-server.md:99`: `Without it, any process on the host can publish on the live stream as a` The documentation states the condition. The sentence continues on line 100: "recorder, or send a strategy a control request."
- `docs/operations/nats-server.md:115`: `- **Production does not require it yet.** Turning it on needs every unit's` The documentation records that authentication is optional in production.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:417`: `let response = match serde_json::from_slice::<StrategyControlCommand>(&message.payload)` The control listener parses the payload and dispatches the command on line 419. It does not check the sender.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:214`: `engine.strategy.state.drawdown_params.drawdown_shutdown = *drawdown_shutdown;` A control command writes the drawdown limits. The value 0 passes the validation on line 490 and disables the limit (crates/strategy/src/state.rs:383-385).
- `docs/core-workflow/live-viewer/development.md:58`: `ssh -N -L 4222:127.0.0.1:4222 prod` The development document forwards the production NATS port to a workstation. Each local process on that workstation then has the same access.

**Existing mitigations.** The helper binds the client port and the monitoring port to 127.0.0.1 (src/algo_trading/deployment/nats_server.py:14), so a remote party without a tunnel cannot connect. The documentation gives an optional authorization block with one user for each identity and subject permissions (docs/operations/nats-server.md:119-165), and each client in the repository can send credentials from its NATS URL. A control command can set only three modes and finite limits that are not negative (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:474-500). A strategy process starts in Stopped mode by default (crates/runtime/src/bin/algo_mm_bot.rs:238), but one set_mode command ends that state. These controls do not stop a local account, and a control request has no authentication of its own (docs/architecture/prod-strategy-architecture.md:562).

**Recommendation.** Make authentication the default. Change NATS_SERVER_CONF and nats_server_command in src/algo_trading/deployment/nats_server.py to write an authorization block with one user for each recorder, each strategy process, and the viewer server, with the publish and subscribe lists from docs/operations/nats-server.md, and with no no_auth_user. Make the unit generator in src/algo_trading/deployment/services.py write one EnvironmentFile for each unit, with owner root and mode 0600, for its NATS URL. All units run as one OS user (docs/operations/nats-server.md:224-227), thus also give the strategy processes a separate OS user, or the per-unit credentials do not hold after a compromise of that user. Make a strategy process in --live mode refuse a NATS server that accepts CONNECT without credentials, unless the operator sets an explicit flag. Use a read-only NATS identity for the SSH forward in docs/core-workflow/live-viewer/development.md. Turn on authentication on the production hosts and remove the statement at docs/operations/nats-server.md:115 before the public release. NATS authorization alone does not close the local path through the viewer server, which holds the control identity and accepts a request with no login; that weakness needs its own fix.

**Verification.** Five verifier examinations across four member findings confirmed the weakness, and each rated the control path medium (the telemetry read path alone is low). The verifiers made these corrections: a process of the service user gets nothing new, position limits and order sizes stay in force, and the condition is a documented default that the owners must change. The verifiers did not trace the claim that fast mode changes use gas on on-chain venues, and no verifier traced the forged KURU2 fill path to its end, so this entry states only what the cited code shows.

<a id="bus-03"></a>
### BUS-03 · Medium · The strategy process applies live stream envelopes without an origin check, so a forged envelope sets books, KURU2 fills, and KURU2 order state

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Live stream consumer in the strategy process (crates/runtime/src/bin/algo_mm_bot.rs, crates/runtime/src/bin/algo_mm_bot/live.rs); Envelope parser (crates/market_data/src/live_consume.rs); KURU2 maker fill matching (crates/runtime/src/lib.rs); KURU2 cancel guard (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs); NATS server config that the deployment tool writes (src/algo_trading/deployment/nats_server.py)
- Locations: `crates/runtime/src/bin/algo_mm_bot.rs:1688`, `crates/runtime/src/bin/algo_mm_bot.rs:1724`, `crates/runtime/src/bin/algo_mm_bot/live.rs:165`, `crates/runtime/src/lib.rs:156`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:248`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:304`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:412`, `crates/runtime/src/bin/algo_mm_bot.rs:2014`

The strategy process does not bind an envelope to a recorder, to its NATS subject, or to a publisher session. An envelope with no `publisher_sequence` gets no gap check, no session check, and no log line. A party that can publish on a market data subject can thus replace a book, make a KURU2 maker fill, and remove a KURU2 order from the local order records. The default NATS server config has no authorization, so each local process on the prod host is such a party.

**Attacker.** A local user or local process on a prod host that is not the service user: an operator account, a different local account or daemon, or a workstation process that uses an SSH forward of the NATS port. With NATS authorization on, the attacker is a party that has the credentials of a recorder identity. A compromised process of the service user is not a useful case, because that user already reads the signing key.

**Preconditions.** The attacker can publish on a market data subject that the strategy process subscribes to. The default NATS server config listens on 127.0.0.1 and has no authorization block (src/algo_trading/deployment/nats_server.py:14), so a local process is sufficient. For the fill path and the order state path, the strategy trades KURU2 and has a resting order, and the attacker knows its venue order ID. The live stream and the chain show this ID.

**Attack path.**

1. The attacker connects to the NATS server on the prod host without credentials.
2. The attacker publishes an envelope on a subject that the strategy process reads. The envelope has no `publisher_sequence` field, so `FeedSequences::observe` returns at its first line (crates/runtime/src/bin/algo_mm_bot.rs:1688). An envelope with a sequence at or below the last one also returns with no report (crates/runtime/src/bin/algo_mm_bot.rs:1724).
3. `run_live` parses only the payload (crates/runtime/src/bin/algo_mm_bot/live.rs:165). The instrument comes from the payload (crates/market_data/src/live_consume.rs:636-638). The subject appears only in an error text (crates/runtime/src/bin/algo_mm_bot/live.rs:207-208).
4. `LiveRuntime::on_envelope` resets the silent-feed timer for the instrument (crates/runtime/src/bin/algo_mm_bot/live.rs:802-806) and applies the packet.
5. Book forgery on a level venue: `without_seeded_recorder_snapshots` returns the packet unchanged (crates/runtime/src/bin/algo_mm_bot.rs:2014-2015), so one forged book snapshot replaces the book. The real recorder replaces the forged book at its next message, so the attacker publishes continuously. Signals and Actors use the forged book, and the strategy sends orders at prices that the attacker selects.
6. Book forgery on an order-by-order venue: an envelope with a new `publisher_session_id` puts the Feed in `reseeding` (crates/runtime/src/bin/algo_mm_bot.rs:1709-1711). The next recorder-typed book snapshot then replaces the book (crates/runtime/src/bin/algo_mm_bot.rs:2020-2023). The only sign is one log line about a changed publisher session.
7. KURU2 fill: the attacker sends a KURU2 trade update that names the venue order ID of a resting order. `process_kuru_market_data_order_fills` runs (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:412). `kuru2_fill_order` matches by instrument and venue order ID only (crates/runtime/src/lib.rs:156-157). `Kuru2PassiveFill::new` copies price, quantity, and fee from the update (crates/runtime/src/lib.rs:187-189). `apply_fill` checks the side and the remaining quantity, not the price (crates/execution/src/transitions.rs:157-168). The strategy applies the fill to position and PnL (crates/strategy/src/engine.rs:766-769).
8. KURU2 order state: the attacker sends an order update with `order_qty_after` 0 for an order of the strategy. `apply_market_data_packet` removes the ID from `live_venue_order_ids` (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:248). `suppress_absent_cancel` then sends no cancel for that order and answers it as `Expired` (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:304-306, 323-327). `cancel`, `send_batch`, and `cancel_all` all use this guard (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:354, 368, 390), so the shutdown cancels are also suppressed.
9. A counterparty that the attacker controls trades against the wrong quotes, or against the orders that the strategy no longer tracks.

**Impact.** The strategy quotes around a book that the attacker controls. The order sizes and the position limits of the strategy limit the loss for each cycle, and the attacker can repeat the cycle. A forged fill that passes the side and quantity checks moves position and PnL by a price and a fee that the attacker selects. A forged fill that fails these checks returns an error, and the strategy process stops with a graceful shutdown. A forged removal leaves real KURU2 orders on the venue that the strategy does not manage. With direct order entry, no shutdown sweep removes them (crates/venues/src/kuru/mod.rs:893-894). The verifiers found no automatic comparison of the KURU2 position with the account while the strategy runs, so the error stays until a restart. Each forged envelope also resets the silent-feed timer, so a Feed with a stopped recorder does not become stale. In the default state the same attacker can also send a control request to the strategy (docs/operations/nats-server.md:99-100). Thus the drawdown limit is not an independent control against this attacker, and the new impact of this weakness is price, fill, and position forgery.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:1688`: `let sequence = envelope.publisher_sequence?;` An envelope with no publisher sequence leaves the function before the gap check and the session check. No log line is written.
- `crates/runtime/src/bin/algo_mm_bot.rs:1724`: `false if sequence <= last_sequence => return None,` A repeated or lower sequence in a known session also passes with no report.
- `crates/runtime/src/lib.rs:157`: `&& order.venue_order_id.as_ref() == Some(venue_order_id)` A KURU2 maker fill is matched to an order by instrument (line 156) and venue order ID only.
- `crates/runtime/src/lib.rs:187`: `price: trade.price,` The fill price comes from the live stream update. Lines 188-189 copy the quantity and the fee in the same way.
- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:248`: `self.live_venue_order_ids.remove(&venue_order_id);` An order update with a quantity of 0 removes the order from the local set. The cancel guard at lines 304-306 then answers each cancel locally.
- `docs/operations/nats-server.md:99`: `Without it, any process on the host can publish on the live stream as a` The documentation states that the default server lets each local process publish as a recorder. Line 115 says that production does not require authentication.

**Existing mitigations.** The default NATS server config listens only on 127.0.0.1 (src/algo_trading/deployment/nats_server.py:14). NATS authorization with subject permissions for each user is available, but it is optional (docs/operations/nats-server.md:115). The stale, gapped, silent, and crossed checks hold a Feed invalid for faults, not for forgery. `apply_fill` limits a fill to the side and the remaining quantity of the order and ignores a repeated fill ID (crates/execution/src/transitions.rs:139-168). A seeded order-by-order Feed drops a venue book snapshot and takes a full book only from a new publisher session, and the session change is logged (crates/runtime/src/bin/algo_mm_bot.rs:1732-1743). The documentation accepts the forged session risk until NATS authentication is on (docs/architecture/feed-validity.md:308-311). The strategy status shows wallet balances to the operator, but no code compares them with the tracked position.

**Recommendation.** Make `NATS_SERVER_CONF` in src/algo_trading/deployment/nats_server.py contain an authorization block with one user for each unit, and give publish permission on `md.<venue>.>` only to the recorder of that venue. Make the strategy process refuse `--live` with a NATS URL that has no credentials. In `FeedSequences::observe`, hold the Feed when `publisher_sequence` or `publisher_session_id` is absent on an envelope for an instrument that has a Feed. In `run_live`, compare `message.subject` with the subject that the envelope instrument and channel give, and count a mismatch as a bad envelope. In `kuru2_market_data_order_fill`, require the maker account of the trade update to equal the account of the strategy, and confirm the fill on chain with the receipt of its `transaction_hash`, or compare the position with the account balance at intervals. In `suppress_absent_cancel`, do not let a live stream update alone answer a cancel: send the cancel and use the venue reply, at least for the shutdown cancels.

**Verification.** Two verifiers examined the weakness and both confirmed each step at severity medium. They corrected the attacker (a compromised service user already reads the signing key, so the applicable attacker is a different local account or process), added that a forged fill that fails the side or quantity check causes a graceful shutdown, and added that the attacker must publish continuously to keep a forged level book. The statement that no running comparison of the KURU2 position with the account exists has medium confidence, because the verifier did not read each venue module.

<a id="bus-04"></a>
### BUS-04 · Medium · The strategy process does not bind an envelope to its NATS subject, and the Engine does not bind an update to the instrument of its envelope

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Live stream consumer (crates/market_data/src/live_consume.rs); Live loop of the strategy process (crates/runtime/src/bin/algo_mm_bot/live.rs); MarketDataEngine (crates/engine/src/market_data_engine.rs); KURU2 maker fill derivation (crates/runtime/src/lib.rs)
- Locations: `crates/runtime/src/bin/algo_mm_bot/live.rs:165`, `crates/market_data/src/live_consume.rs:636`, `crates/market_data/src/live_consume.rs:683`, `crates/engine/src/market_data_engine.rs:780`, `crates/engine/src/market_data_engine.rs:972`, `crates/runtime/src/lib.rs:156`, `crates/runtime/src/bin/algo_mm_bot.rs:1688`, `docs/operations/nats-server.md:134`

The live loop parses only the payload of a NATS message and takes the venue and the instrument from the payload header. A whole MarketDataUpdate in the envelope keeps its own header instrument, and the Engine applies it to the Feed that this header names. Thus a publisher on one subscribed subject can change the Feed of each other instrument that the Strategy reads, and can forge KURU2 maker fills. The NATS publish permissions for each venue in the documentation do not contain such a publisher.

**Attacker.** A party that can publish on one live stream subject that a strategy process reads. With NATS authentication on, this is the holder of the NATS identity of one recorder (a leaked credential or a defective recorder). With NATS authentication off, this is each local process on the host.

**Preconditions.** The strategy process subscribes to a minimum of one subject on which the attacker can publish. For a forged fill, the Strategy trades on KURU2 and the attacker knows the venue order ID of a resting order, which is public on chain and on the live stream. NATS listens on 127.0.0.1 in the documented config, so the attacker needs a process on the host or a recorder credential.

**Attack path.**

1. The attacker publishes an envelope on a subject that its identity can use, for example a subject below md.binance.> (docs/operations/nats-server.md:134).
2. The envelope header names a different venue and instrument, or the updates array contains a whole MarketDataUpdate whose header names a different instrument, for example the KURU2 instrument of the Strategy. The envelope has no publisher_sequence.
3. run_live gives only message.payload to parse_market_data_envelope (crates/runtime/src/bin/algo_mm_bot/live.rs:165). It uses message.subject only in the parse error message (live.rs:208).
4. venue_envelope takes the exchange and the instrument from the payload header (crates/market_data/src/live_consume.rs:636-638) and keeps each whole update unchanged (live_consume.rs:683).
5. FeedSequences::observe returns at once when the envelope has no publisher_sequence (crates/runtime/src/bin/algo_mm_bot.rs:1688). No gap hold and no session change line occur.
6. MarketDataEngine::apply_update selects the Feed from update.header.instrument (crates/engine/src/market_data_engine.rs:780). The update changes the book of the other venue.
7. For a KURU2 venue, the packet goes to process_kuru_market_data_order_fills (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:412). kuru2_fill_order matches a forged trade to an order by instrument and venue order ID only (crates/runtime/src/lib.rs:155-158). Kuru2PassiveFill::new takes the timestamp, price, quantity, and fee from the update (crates/runtime/src/lib.rs:184-189).
8. The order manager applies the fill when the side agrees and the quantity is not above the remaining quantity (crates/execution/src/transitions.rs:157-168). The Strategy then changes its position (crates/strategy/src/engine.rs:766-769).
9. Second path: a whole book snapshot has a snapshot.instrument that is different from its header instrument. apply_book_snapshot builds the Feed with the name and the Signal subscriptions of snapshot.instrument (crates/engine/src/market_data_engine.rs:972-982, crates/signals/src/lib.rs:368) and stores it at the index of the header instrument (market_data_engine.rs:987).

**Impact.** The attacker forges the book of each Feed that the Strategy reads, so the Strategy quotes from false prices. On KURU2 the attacker forges maker fills at a price of its choice, up to the remaining quantity of each resting order. The position and the PnL of the Strategy become incorrect, and KURU2 spot has no chain read that corrects them (docs/venues/order-entry/kuru2.md:82 and 91). A snapshot with a different inner instrument stops the Signal updates of the real instrument while the Feed slot stays valid, until the next real snapshot for that Feed. An update whose header names an instrument that has no Feed makes the strategy process panic (crates/engine/src/market_data_engine.rs:1447-1450). With NATS authentication off, the same attacker can publish on each subject directly, so the missing binding adds no new capability in that state.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/live.rs:165`: `match parse_market_data_envelope(&message.payload) {` The live loop parses the payload only. The subject is used only in the error message at live.rs:208.
- `crates/market_data/src/live_consume.rs:638`: `let instrument = canonical_instrument(&exchange, &raw_instrument);` The envelope instrument comes from the payload header fields read at lines 636-637. No code compares it with the NATS subject.
- `crates/market_data/src/live_consume.rs:683`: `WireUpdate::Update(update) => vec![*update],` A whole MarketDataUpdate keeps its own header. No code compares it with meta.instrument.
- `crates/engine/src/market_data_engine.rs:780`: `let instrument = self.feed_index(&update.header.instrument);` The Engine selects the Feed from the header of the update.
- `crates/runtime/src/lib.rs:156`: `&order.instrument == update.instrument()` A KURU2 maker fill matches an order by instrument and venue order ID (line 157) only.
- `crates/runtime/src/bin/algo_mm_bot.rs:1688`: `let sequence = envelope.publisher_sequence?;` An envelope without a publisher sequence gets no gap or session tracking.

**Existing mitigations.** NATS listens on 127.0.0.1 in the documented config (docs/operations/nats-server.md:54). NATS authentication with a publish list for each identity is available, but production does not require it (docs/operations/nats-server.md:115). docs/architecture/feed-validity.md:308-311 accepts the risk of a forged session while NATS authentication is off. All units run as the same OS user, which can read the credential file of each other unit (docs/operations/nats-server.md:223-227). Thus a compromised recorder process can already read each NATS credential, and subject binding contains only a leaked credential or a defective recorder. A seeded order-by-order Feed drops a venue book snapshot (crates/runtime/src/bin/algo_mm_bot.rs:2027-2043). The order manager refuses a fill with the wrong side or with a quantity above the remaining quantity (crates/execution/src/transitions.rs:157-168). The fill price has no check.

**Recommendation.** In run_live, calculate the expected subject from the exchange, instrument, and channel of the parsed envelope and compare it with message.subject. Drop and count an envelope that does not agree. In venue_envelope, at the WireUpdate::Update arm, reject an update whose header.instrument is not meta.instrument. In MarketDataEngine::apply_book_snapshot, return an error when snapshot.instrument is not the instrument of the slot. These checks also remove the panic in feed_index for an unknown instrument. Accept KURU2 maker fills only from envelopes that arrive on the subject of the KURU2 instrument, and add a second source such as a receipt or an RPC read. Hold a Feed invalid when an envelope has no publisher_sequence, after a check that each supported recorder publishes one.

**Verification.** Two verifiers examined the weakness in the code and both confirmed it at medium. They added these limits: the missing binding adds nothing while NATS authentication is off, the one OS user for all units reduces the value of the binding to a leaked credential or a defective recorder, a forged fill must agree with the side and the remaining quantity of the order, and the Signal detach lasts only until the next real snapshot. One verifier rates the case with authentication on, taken alone, as low.

<a id="bus-05"></a>
### BUS-05 · Medium · The strategy process keeps each instrument name from an envelope for the life of the process, with no length limit and no count limit

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: ID interner (crates/core/src/lib.rs); Live stream consumer (crates/market_data/src/live_consume.rs); Live loop bookkeeping: FeedSequences and ShadowLiveStats (crates/runtime/src/bin/algo_mm_bot.rs); LiveViewer server (crates/live_viewer)
- Locations: `crates/core/src/lib.rs:69`, `crates/market_data/src/live_consume.rs:652`, `crates/market_data/src/live_consume.rs:665`, `crates/runtime/src/bin/algo_mm_bot.rs:1693`, `crates/runtime/src/bin/algo_mm_bot.rs:2205`, `crates/runtime/src/bin/algo_mm_bot/live.rs:167`, `crates/live_viewer/src/nats.rs:118`, `docs/operations/users-and-permissions.md:89`

venue_envelope builds an InstrumentId from the instrument string in the payload header, and the interner keeps each different string until the process ends. The live loop also adds one map entry for each new envelope instrument before it checks that the Strategy reads that instrument. A publisher on a subscribed subject can thus make the memory of a strategy process grow without limit. The strategy unit has no memory limit and does not start again, so a kill by the kernel can leave orders resting on the venue.

**Attacker.** A party that can publish on a live stream subject that a strategy process reads. With NATS authentication off, this is each local process on the host. With NATS authentication on, this is the holder of the NATS identity of a recorder for a venue that the Strategy reads.

**Preconditions.** The attacker can publish many envelopes on a subscribed subject. The documented NATS server config permits a payload of 8 MB (docs/operations/nats-server.md:56). NATS listens on 127.0.0.1, so the attacker needs a process on the host or a recorder credential.

**Attack path.**

1. The attacker publishes envelopes with an exchange, an instrument string that is new in each message, a publisher_sequence, a timestamp, and an empty updates array. In the fast variant, each instrument string is megabytes long.
2. venue_envelope builds an InstrumentId from the header string (crates/market_data/src/live_consume.rs:652 and 665). No length limit and no comparison with the configured Feeds occur before this.
3. InstrumentId uses interned_id (crates/core/src/lib.rs:171). interned_id puts each new string in a static set and never removes it (crates/core/src/lib.rs:69-84).
4. The empty updates array gives an envelope with no packet (crates/market_data/src/live_consume.rs:675-677). The Engine does not see the envelope, so no later check rejects the unknown instrument.
5. The live loop calls stats.record_meta (crates/runtime/src/bin/algo_mm_bot/live.rs:167), which stores a String copy of the instrument (crates/runtime/src/bin/algo_mm_bot.rs:2205-2206). FeedSequences::observe inserts an entry for the new instrument (algo_mm_bot.rs:1693). The check that the Strategy reads the instrument comes later (algo_mm_bot.rs:1747).
6. Each loop pass reads all FeedSequences entries (algo_mm_bot.rs:1773 and 1788), and the status line joins all stored instruments (algo_mm_bot.rs:2235-2240). Memory and loop time grow with each message.
7. When memory grows quickly, the kernel can kill the strategy process. A kill by the kernel runs no shutdown cancel, and the unit has Restart=no (docs/operations/users-and-permissions.md:89).

**Impact.** A strategy process can stop by a kernel kill with no graceful shutdown. Its resting orders then stay on the venue with no management, and the unit does not start again. This result is possible, not sure: with many short names the loop becomes slow first, and the stale Feed hold or a NATS read error can then stop quoting with cancels (crates/runtime/src/bin/algo_mm_bot/live.rs:288-298). The growth can also cause memory pressure for other processes on the host, because the strategy unit template has no MemoryMax. The same attacker position already permits forged market data, so the added impact is the stop without cancels and the host memory pressure. The LiveViewer has the same weakness at a low level: its discovery connection and each GET /events request intern instrument names (crates/live_viewer/src/nats.rs:102 and 118), and the result is a restart of the LiveViewer only.

**Evidence.**

- `crates/core/src/lib.rs:82`: `ids.insert(Arc::clone(&id));` The interner keeps each new string. No code removes an entry. The comment at lines 66-68 says that each value is kept for the life of the process.
- `crates/core/src/lib.rs:171`: `id_type!(InstrumentId, canonical_id, interned_id);` InstrumentId is an interned type.
- `crates/market_data/src/live_consume.rs:665`: `instrument: InstrumentId::from(instrument.as_str()),` The instrument string comes from the payload header (lines 636-638) with no length limit and no allowlist.
- `crates/runtime/src/bin/algo_mm_bot.rs:1693`: `self.feeds.insert(` FeedSequences::observe adds an entry for each new envelope instrument. The check for a configured Feed is at line 1747.
- `crates/runtime/src/bin/algo_mm_bot.rs:2206`: `.insert(meta.instrument.to_string(), timestamp);` record_meta stores a second copy of the instrument string for each envelope with a timestamp.
- `docs/operations/users-and-permissions.md:89`: `Restart=no` The strategy unit template does not start again after a kill, and it has no MemoryMax line.

**Existing mitigations.** NATS listens on 127.0.0.1 in the documented config, and NATS authentication is available but not required. The NATS server max_payload of 8 MB limits one message. Order IDs use allocated_id and are not interned (crates/core/src/lib.rs:176-178). FeedSilence::heard ignores an instrument that has no Feed (crates/runtime/src/bin/algo_mm_bot/feed_silence.rs:86). PermissionDenials shows a bounded map for the same type of input (crates/market_data/src/live_consume/permissions.rs:85), but these maps do not use that pattern. The LiveViewer unit has MemoryMax and Restart=always (src/algo_trading/deployment/services.py:450 and 458), and ladder_instruments limits one request to 256 names with parts of at most 64 characters (crates/live_viewer/src/http.rs:424-446).

**Recommendation.** In run_live, drop an envelope whose instrument is not a configured Feed of the Strategy, or does not agree with message.subject, before stats.record_meta and FeedSequences::observe. In venue_envelope and envelope_instrument, apply a length limit and a character check to the exchange, instrument, and feed_id header fields before the code builds an InstrumentId. Do not give wire strings to interned_id, or give the interner a maximum size. Add MemoryMax to the strategy unit template in docs/operations/users-and-permissions.md, together with a step that cancels resting orders after an abnormal exit.

**Verification.** Two verifiers examined the weakness in the code and both confirmed the growth at medium, with changes. They corrected the impact: the kernel kill without cancels is a possible result that no run confirmed, the effect on other processes is memory pressure only, and the LiveViewer part is low. They also noted that the fallback report map in the parser is a separate map that does not grow in the empty updates path.

<a id="bus-06"></a>
### BUS-06 · Medium · One NATS message with a crafted reply subject makes the NatsClient read fail, and each strategy process that subscribes to the subject stops

- Severity: Medium (as reported). Status: Not verified. Category: denial-of-service.
- Components: NatsClient protocol line parser (crates/market_data/src/live_consume.rs) and the live loop of the strategy process (crates/runtime/src/bin/algo_mm_bot/live.rs)
- Locations: `crates/market_data/src/live_consume.rs:263`, `crates/market_data/src/live_consume.rs:266`, `crates/market_data/src/live_consume.rs:354`, `crates/market_data/src/live_consume.rs:358`, `crates/runtime/src/bin/algo_mm_bot/live.rs:154`, `crates/runtime/src/bin/algo_mm_bot/live.rs:307`, `crates/runtime/src/bin/algo_mm_bot/live.rs:292`

**Attacker.** A party that can publish on a NATS subject that a consumer reads. With the default deployment (no NATS authentication) this is each local process on the host. With authentication this is an identity that has publish permission on the subject, for example a compromised recorder identity.

**Preconditions.** A strategy process runs with the live stream (live or shadow-live). The attacker has a NATS connection. nats-server accepts the bytes: I read the nats-server source for v2.10.7, v2.10.27, and v2.12.0 and did not run a server.

**Attack path.**

1. The attacker sends `PUB <live stream subject> <reply> 0` where the reply subject contains a vertical tab (0x0B), a form feed (0x0C), a no-break space (0xC2 0xA0), or a byte that is not valid UTF-8 (0xFF).
2. nats-server processPub splits the PUB arguments on space and tab only. It checks the subject only for a pedantic client and does not check the reply. msgHeader copies the reply bytes into the MSG line for each subscriber.
3. In the strategy process, next_message_inner reads the line with read_line (live_consume.rs:263). A byte that is not valid UTF-8 gives an InvalidData error, which the function returns (live_consume.rs:266).
4. For a Unicode space, read_message splits the line with split_whitespace (live_consume.rs:354). The reply becomes two parts, the part count is 6, and the function fails with `invalid NATS MSG line` (live_consume.rs:358-359).
5. The live loop receives the error from next_live_message and calls stop_after_feed_error (live.rs:154). The process does a graceful shutdown and exits with an error (live.rs:307-311).

**Impact.** One message stops each strategy process that reads the subject. The process cancels its orders and exits. The strategy unit uses Restart=no (docs/operations/users-and-permissions.md:89), so it stays down until an operator starts it. The attacker can repeat the message after each start. The same attacker has stronger attacks in the index (nats-bus-2, nats-bus-3, sweep-memory-numeric-1), so the added risk is small. But a fix that validates envelopes does not close this path, because the failure occurs before the payload is read. The LiveViewer and the strategy control listener reconnect after the same error.

**Evidence.**

- `crates/market_data/src/live_consume.rs:263`: `` `let bytes = match self.reader.read_line(&mut self.pending_line) {` and :266 `Err(error) => return Err(error).context("failed to read NATS protocol line"),` crates/market_data/src/live_consume.rs:354 `let parts = line.split_whitespace().collect::<Vec<_>>();` and :358-359 `if parts.len() != 4 && parts.len() != 5 {` `bail!("invalid NATS MSG line: {line}");` crates/runtime/src/bin/algo_mm_bot/live.rs:154 `Err(error) => return Err(stop_after_feed_error(&mut runtime, &mut stats, error)),` crates/runtime/src/bin/algo_mm_bot/live.rs:307 `eprintln!("live fatal error ({reason}): {error}; attempting graceful shutdown");` Contrast: an envelope that does not parse is only counted and logged (live.rs:205 `stats.bad_envelopes += 1;`). nats-server server/client.go, processPub (same text in v2.10.7, v2.10.27, v2.12.0): `case ' ', '\t':` is the only separator, `c.pa.reply = args[1]`, and the only content check is `if c.opts.Pedantic && !IsValidLiteralSubject(bytesToString(c.pa.subject))`. msgHeader does `mh = append(mh, reply...)`. Related findings: sweep-memory-numeric-1 and nats-bus-3 (panic from a crafted envelope), sweep-network-13 and sweep-memory-numeric-5 (line length and payload size). They do not include this parse path. ``

**Existing mitigations.** The installed NATS server listens on 127.0.0.1 (src/algo_trading/deployment/nats_server.py:14). NATS authentication with publish permissions for each identity is available but optional (docs/operations/nats-server.md:121). The stop is a graceful shutdown that cancels orders (live.rs:311). A wrong part count cannot change the payload size that the client reads, because 6 parts always fail.

**Recommendation.** Read protocol lines as bytes, not as UTF-8 text. Split a MSG line on ASCII space and tab only, as the server does. Treat the subject and the reply as opaque tokens. If a MSG line has a valid size but a subject or reply that the client does not accept, read and discard the payload and count the message as a bad envelope. Do not end the connection.

**Verification.** No verifier examined this report. 2 reviewers reported it independently.

<a id="bus-07"></a>
### BUS-07 · Low · One envelope with a very large publisher_sequence stops gap detection for a Feed

- Severity: Low. Status: Verified. Category: input-validation.
- Components: FeedSequences::observe (crates/runtime/src/bin/algo_mm_bot.rs); live loop (crates/runtime/src/bin/algo_mm_bot/live.rs)
- Locations: `crates/runtime/src/bin/algo_mm_bot.rs:1717`, `crates/runtime/src/bin/algo_mm_bot.rs:1724`, `crates/runtime/src/bin/algo_mm_bot.rs:1752`, `crates/runtime/src/bin/algo_mm_bot/live.rs:785`, `crates/runtime/src/bin/algo_mm_bot.rs:1134`

FeedSequences::observe keeps the largest publisher_sequence that it sees for a session and sets no limit on a forward jump. One envelope with the current publisher_session_id, the instrument of the Feed, and the maximum u64 sequence causes one gap report and one 10 second hold. After that, each recorder envelope of the same session has a smaller sequence and returns with no gap check, so the strategy process does not detect lost envelopes on that Feed.

**Impact.** Gap detection is off for the Feed until the recorder starts a new session or the strategy process restarts. A lost update in that period leaves a wrong book with no hold and no cancel from the gap control. A party that can publish on the Feed subject can also send false book updates directly, which is a larger impact; this weakness adds only that one envelope makes the effect stay.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:1717`: `false => last_sequence.max(sequence),` Within one session, the stored sequence moves to the largest value seen. No limit applies to the jump.
- `crates/runtime/src/bin/algo_mm_bot.rs:1724`: `false if sequence <= last_sequence => return None,` Each later envelope with a smaller sequence returns before the gap check.

**Recommendation.** In FeedSequences::observe (crates/runtime/src/bin/algo_mm_bot.rs:1715-1726), do not let one envelope move last_sequence forward by more than a fixed limit. When the jump is above the limit, hold the Feed, report it, mark the instrument for a re-seed, and accept the new sequence only when the subsequent envelopes continue from it. Also give the publish permission on each Feed subject only to the NATS identity of its recorder.

**Verification.** One verifier examined the weakness and confirmed it at severity low, with the two quoted lines correct and the two call sites in production code. The verifier added the live call site at live.rs:785, stated that the effect also ends when the strategy process restarts, and stated that the forged envelope must name the instrument of the Feed. The writer of this entry corrected the lines of the hold to algo_mm_bot.rs:1752-1753.

<a id="bus-08"></a>
### BUS-08 · Low · The NATS client sets no limit on the message size or the line length that the server gives, and the handshake has no total time limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: NATS client (crates/market_data/src/live_consume.rs); NATS handshake (crates/market_data/src/nats_auth.rs); NATS publisher (crates/market_data/src/live_publish/nats.rs)
- Locations: `crates/market_data/src/live_consume.rs:371`, `crates/market_data/src/live_consume.rs:263`, `crates/market_data/src/live_consume.rs:102`, `crates/market_data/src/live_consume.rs:331`, `crates/market_data/src/nats_auth.rs:335`, `crates/market_data/src/live_publish/nats.rs:373`, `crates/market_data/src/live_consume.rs:482`, `crates/market_data/src/live_consume.rs:89`

NatsClient::read_message allocates a buffer of the size that the MSG line gives, and each protocol line read uses read_line with no length limit. NatsClient::connect reads the INFO line with no read timeout, and nats_auth::await_connect_accepted has a timeout for each read but no total deadline. A party that controls the server end of the connection can thus stop a strategy process, a recorder, or the LiveViewer, make it use all memory, or block its start-up.

**Impact.** A very large MSG size causes a capacity-overflow panic or an allocation failure, and the process stops. A size that the allocator accepts, or a line with no line end, fills memory as the attacker sends bytes. A listener that accepts the connection and sends nothing blocks NatsClient::connect at the INFO line read with no limit. A listener that sends +OK or PING lines inside each read timeout keeps await_connect_accepted in its loop, so a recorder or a strategy process does not complete its start-up. The same attacker can already send false market data or no data, so the added impact is a stopped process or a blocked start-up.

**Evidence.**

- `crates/market_data/src/live_consume.rs:371`: `let mut payload = vec![0_u8; size];` The size comes from the MSG line (parsed as usize at lines 368-370). No maximum applies before the allocation.
- `crates/market_data/src/live_consume.rs:263`: `let bytes = match self.reader.read_line(&mut self.pending_line) {` The protocol line read has no length limit. The same pattern is at live_consume.rs:331, live_consume.rs:482, nats_auth.rs:335, and live_publish/nats.rs:373.

**Recommendation.** In NatsClient::read_message (crates/market_data/src/live_consume.rs:368-371), refuse a size above a fixed constant that agrees with the server max_payload (8 MB plus a margin) before the allocation. Replace each read_line call on the NATS stream (next_message_inner, read_info_line, the line read at live_consume.rs:482, nats_auth::await_connect_accepted, and connect_nats in live_publish/nats.rs) with a read that stops at a fixed line length, for example through Read::take. In NatsClient::connect, use TcpStream::connect_timeout and set a read timeout before read_info_line. Give nats_auth::await_connect_accepted a total deadline, not only a timeout for each read.

**Verification.** One verifier examined one of the two members and confirmed each code fact at severity low; the other member has no verdict, and the code supports its statements about the allocation and the line reads. The verifier corrected two details: a very large size stops the process immediately while an accepted size fills memory only as bytes arrive, and the wait with no limit is the INFO line read and the await_connect_accepted loop, not the TCP connect. The writer of this entry corrected the line of the read_info_line call to live_consume.rs:102.

<a id="bus-09"></a>
### BUS-09 · Low · The strategy process reads NATS_URL before it loads secrets.env, and the services generator gives no private per-unit place for NATS credentials

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: algo_mm_bot CLI argument parsing and secrets loading order; services generator (src/algo_trading/deployment/services.py); deployment staging (src/algo_trading/deployment/staging.py); operations docs (nats-server.md, users-and-permissions.md)
- Locations: `crates/runtime/src/bin/algo_mm_bot.rs:120`, `crates/runtime/src/bin/algo_mm_bot.rs:230`, `src/algo_trading/deployment/services.py:431`, `src/algo_trading/deployment/services.py:398`, `src/algo_trading/deployment/staging.py:291`, `src/algo_trading/deployment/staging.py:279`, `src/algo_trading/deployment/nats_server.py:41`, `docs/operations/users-and-permissions.md:57`

The strategy process reads NATS_URL in CliArgs::parse before it loads the --secrets-env file, so a NATS_URL in the private secrets.env file has no effect on the NATS connection. The services generator writes viewer_service.nats_url and each recorder extra_env value as an Environment= line in a unit file that the staging step installs with mode 0644. When an operator turns NATS authorization on and puts a URL with credentials in one of these places or in --nats-url, a local user without privileges can read the NATS identity.

**Impact.** A local user gets a NATS identity, for example the LiveViewer identity that can publish strategy control requests. Because all units share one environment file and one OS user, one compromised unit reads the credentials of each identity. A strategy process can also connect with no identity while the operator thinks that secrets.env supplies one.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:230`: `let mut nats_label = env::var("NATS_URL")` CliArgs::parse reads the variable. run calls parse at line 120 and calls load_secrets_env only at line 122.
- `src/algo_trading/deployment/services.py:431`: `f"Environment=NATS_URL={viewer.nats_url}",` The generator writes the URL into the unit. staging.py:291 installs units with mode 0644.

**Recommendation.** In run (crates/runtime/src/bin/algo_mm_bot.rs:119-123), load the --secrets-env file before the code reads NATS_URL, or resolve the NATS address after load_secrets_env. In viewer_unit and recorder_unit (src/algo_trading/deployment/services.py), refuse a nats_url or extra_env value that has credentials, and write a per-unit EnvironmentFile= with mode 0600 or use the systemd LoadCredential setting. In nats_server_command (src/algo_trading/deployment/nats_server.py:41), set the owner and mode of the server config to root and the NATS group with 0640. Run recorders, strategies, and the LiveViewer as different OS users when the identities must be separate.

**Verification.** One verifier examined one member and confirmed each code fact with severity low. The verifier corrected three points: the shared environment file has mode 0640 and is not readable by a local user outside the service group, the documented unit has no credentials, and the server config file keeps the mode of the stock package file and holds only hashes. The other three members have no verdict; the writer of this entry confirmed their code citations.

<a id="bus-10"></a>
### BUS-10 · Low · Timed safety events run only when no bytes wait on the NATS socket

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: live main loop (crates/runtime/src/bin/algo_mm_bot/live.rs); shadow live loop (crates/runtime/src/bin/algo_mm_bot.rs); NatsClient::has_pending_data (crates/market_data/src/live_consume.rs)
- Locations: `crates/runtime/src/bin/algo_mm_bot/live.rs:106`, `crates/runtime/src/bin/algo_mm_bot/live.rs:932`, `crates/runtime/src/bin/algo_mm_bot.rs:584`, `crates/market_data/src/live_consume.rs:238`, `crates/market_data/src/live_consume.rs:435`

The live loop and the shadow loop run a due timed event only when has_pending_data reports no byte in the read buffer or on the socket, and no limit on the delay exists. on_timed_event is the only caller of hold_silent_feeds, of the clock tick, and of the deadline cycle. A publisher that keeps bytes pending on a subscribed subject delays the silent-feed hold and the time-based signals until the flood stops; with bad envelopes no packet cycle runs, so the trading hours boundary also waits.

**Impact.** The silent-feed hold, the clock ticks, and the deadline cycles wait for the time of the flood. A feed whose recorder stopped does not become held, so the strategy can continue to quote against a book that does not change. A party with this position can already forge market data, which is the larger impact.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/live.rs:106`: `let event_runs = live_event_due(runtime.next_timed_event_ns(), now)` Lines 107-108 add the condition that has_pending_data is false. The shadow loop has the same gate at algo_mm_bot.rs:584-587.
- `crates/runtime/src/bin/algo_mm_bot/live.rs:932`: `let mut cycles = self.hold_silent_feeds(now)?;` on_timed_event is the only production caller. The doc comment at lines 928-930 says that the loop calls it only when no packet waits.

**Recommendation.** In run_live (crates/runtime/src/bin/algo_mm_bot/live.rs:106-110) and in the shadow loop (crates/runtime/src/bin/algo_mm_bot.rs:584-587), put a limit on the delay: run a due timed event after a fixed number of messages or a fixed time past its due time, also when has_pending_data is true.

**Verification.** One verifier examined the weakness and confirmed all code facts and severity low. The verifier added that a flood of bad envelopes runs no packet cycle, so the trading hours boundary also waits, while a burst of real envelopes delays only the clock ticks and the silent-feed hold of other feeds.

<a id="bus-11"></a>
### BUS-11 · Low · NATS clients do not authenticate the server and send their credentials in cleartext to each listener on the port

- Severity: Low. Status: Verified. Category: network-transport.
- Components: NATS client handshake (crates/market_data/src/nats_auth.rs); NatsClient::connect (crates/market_data/src/live_consume.rs); recorder publisher connect_nats (crates/market_data/src/live_publish/nats.rs); strategy control listener; generated NATS server config and units
- Locations: `crates/market_data/src/nats_auth.rs:310`, `crates/market_data/src/nats_auth.rs:266`, `crates/market_data/src/live_consume.rs:104`, `crates/market_data/src/live_publish/nats.rs:379`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:376`, `src/algo_trading/deployment/nats_server.py:14`, `src/algo_trading/deployment/services.py:423`, `docs/operations/nats-server.md:109`

The built-in NATS client opens a plain TCP connection, refuses only a server that reports tls_required, and then sends CONNECT with the user and password in cleartext. Port 4222 is not a privileged port, so a local user who binds it while the NATS server does not listen gets the credentials of each client that connects again, and can send forged control commands and envelopes to those clients. A URL with credentials for a host that is not loopback sends the credentials in cleartext on the network.

**Impact.** The attacker gets the NATS credentials of each unit that connects, which include the LiveViewer identity that publishes control requests. The control listener, the status publisher, the recorders, and the viewer server connect again automatically, so the attacker can send control commands and can give forged envelopes to a strategy that starts. The monitoring port 8222 is also not privileged, so the attacker can give a false answer to the connz check in the restart procedure.

**Evidence.**

- `crates/market_data/src/nats_auth.rs:310`: `if info.tls_required {` This is the only refusal in read_server_info. Each other server gets CONNECT with the credentials (nats_auth.rs:263-270).
- `crates/market_data/src/live_consume.rs:104`: `client.write_line(&nats_auth::connect_line(client_name, auth.as_ref()))?;` The client sends the credentials on a plain TcpStream (line 89) directly after it reads the INFO line.

**Recommendation.** Move the NATS listener in NATS_SERVER_CONF (src/algo_trading/deployment/nats_server.py:14) to a port below 1024 and give the nats-server unit AmbientCapabilities=CAP_NET_BIND_SERVICE; change the default address of the clients to agree. Change Wants= to Requires= for nats-server.service in the generated units (src/algo_trading/deployment/services.py:423). In split_nats_addr or parse_nats_url (crates/market_data/src/nats_auth.rs), refuse credentials for a host that is not a loopback address unless an explicit option permits it. For traffic that leaves the host, add TLS with certificate verification or NKey authentication to the client. Correct the statement in docs/operations/nats-server.md:109-111 that plaintext on loopback gives nothing to an attacker who does not already have the host.

**Verification.** One verifier examined one member and confirmed the code facts with severity low; the verifier said that the severity becomes medium when the owners rely on NATS authorization as a control. The verifier added the automatic reconnect of the control listener, the status publisher, and the viewer server, and the false connz answer on port 8222. The three other members have no verdict; the variant in which the name localhost resolves to ::1 is not confirmed and is not in this entry.

<a id="bus-12"></a>
### BUS-12 · Low · The live stream publisher does not check the server payload limit, so one envelope above 8 MB can break the recorder connection each minute

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: live stream publisher (crates/market_data/src/live_publish/nats.rs, live_publish.rs); on-chain live sink (crates/market_data/src/onchain/live.rs); NATS INFO parser (crates/market_data/src/nats_auth.rs); generated NATS server config
- Locations: `crates/market_data/src/live_publish/nats.rs:191`, `crates/market_data/src/live_publish/nats.rs:214`, `crates/market_data/src/live_publish.rs:360`, `crates/market_data/src/nats_auth.rs:293`, `crates/market_data/src/onchain/live.rs:104`, `src/algo_trading/deployment/nats_server.py:14`

The publisher writes a PUB frame of each length when its backlog is empty, and read_server_info does not read max_payload from the INFO line. The on-chain recorder publishes the full order-by-order book snapshot of a market as one envelope each minute, with no depth limit and no split. If a market participant rests enough orders to make that envelope larger than the server limit of 8 MB, the server is expected to close the recorder connection, the publisher drops its backlog, and each strategy on the markets of that recorder sees a publisher sequence gap, cancels its open orders, and holds the feed.

**Impact.** Strategies on that venue cancel and quote again each minute, with gas cost on an on-chain venue. The snapshot loop publishes all markets of the recorder one after the other, so the envelopes of the markets that follow the large one are also lost while the publisher connects again. A strategy process that starts cannot seed the feed of the large market. The effect is a bounded denial of service in the safe direction (cancel and hold).

**Evidence.**

- `crates/market_data/src/live_publish/nats.rs:191`: `let sent = send_nonblocking(socket, bytes)?;` With an empty backlog the publisher sends a frame of each size. The byte limit at line 193 applies only when a backlog exists.
- `crates/market_data/src/onchain/live.rs:104`: `self.publisher.publish_envelope(meta, updates);` Line 103 increments the publisher sequence first, so a dropped envelope leaves a hole that the consumer reads as a gap.

**Recommendation.** In read_server_info (crates/market_data/src/nats_auth.rs:293), read max_payload from the INFO line and give it to the publisher. In the publisher write path (crates/market_data/src/live_publish/nats.rs:185), refuse an envelope above the limit before the send and count it in a visible counter. In the on-chain live sink, publish a large book snapshot as a sequence of envelopes that the consumer joins, or set a depth limit for the live snapshot.

**Verification.** One verifier examined the weakness and confirmed all code facts and severity low with medium confidence. The verifier added that the envelopes of the markets after the large one are also lost, and said that two points are not shown by the repository: the server close on a payload above max_payload is NATS server behavior, and the cost to rest about 100000 orders is not known.

<a id="bus-13"></a>
### BUS-13 · Info · The NATS monitoring endpoint gives connection names, user names, and subjects to each local user

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: NATS server config from the deployment helper; docs/operations/nats-server.md
- Locations: `src/algo_trading/deployment/nats_server.py:14`, `docs/operations/nats-server.md:68`, `docs/operations/nats-server.md:187`

The deployment helper enables the nats-server monitoring endpoint on 127.0.0.1:8222 with no authentication. Each local user on the host can read the connection names, the authorized NATS user names, and the subjects, which contain the strategy subject tokens and the instruments. The endpoint is read-only, shows no message payloads, and the documentation accepts this exposure.

**Impact.** A local user learns which strategies run, which instruments each strategy reads, and the NATS user names. This stays true after NATS authorization is on. The attacker gets no key material and cannot change the server state.

**Evidence.**

- `src/algo_trading/deployment/nats_server.py:14`: `"host: 127.0.0.1\nport: 4222\nmax_payload: 8MB\nhttp: 127.0.0.1:8222\n"` The default server config enables the monitoring endpoint on the loopback address.
- `docs/operations/nats-server.md:70`: `Anyone with a shell on the host can read it.` The documentation records the exposure as an accepted decision.

**Recommendation.** Keep the decision in docs/operations/nats-server.md, or remove the `http: 127.0.0.1:8222` line from NATS_SERVER_CONF in src/algo_trading/deployment/nats_server.py and enable it only when an operator needs it. Add a sentence to the documentation that tells operators not to forward port 8222 to a workstation.

**Verification.** One verifier examined the weakness and confirmed it at severity info with no corrections. The writer of this entry confirmed the cited lines in the helper and the documentation.
