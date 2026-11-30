# Security review of the algo-trading repository

This directory has the results of an independent security review of this repository at commit `471d225f` on `main` (30 November 2026).

The reviewers are automated. Each reviewer is a large language model agent (Claude) that reads the code. The review is static: no reviewer builds the code, runs a test, connects to a venue, or attacks a system. A person must confirm a finding before a decision depends on it.

## Scope

The review covers each file that git tracks at the commit:

- the Rust crates in `crates/`: the recorders, the live stream, the Signals, the simulator, the Strategy process, venue order entry, and the Live Viewer;
- the Python package in `src/algo_trading/` and the scripts in `scripts/`: the deployment tools, the market data sync and database tools, the research tools, and the Signal Viewer;
- the web applications in `data-dashboard/`, `apps/live-viewer/`, and `demo/`;
- the CI workflows, the repository automation, the agent configuration, and the third-party dependencies (lockfiles and public advisories);
- the documents in `docs/`, where they tell an operator how to configure or deploy a component;
- the history of `main`, for secrets and confidential data only.

The review does not cover other branches, the running hosts and their real configuration, the venues and their contracts, other third-party services, or the source code of the dependencies.

The review is independent. The reviewers derive each finding from the code and the documents at the commit. They do not read earlier security analyses of this repository.

The reviewers consider these attackers:

- a party with network access to a service port (NATS or HTTP);
- a malicious or compromised venue, RPC node, relay, or data vendor, or an attacker on the network path to one;
- a market participant who sends crafted orders, trades, or on-chain events;
- a local user without privileges, or a compromised service account, on a host;
- a hostile website that an operator opens in a browser;
- an anonymous internet caller of a public endpoint;
- a supply-chain attacker (a dependency, a GitHub Action, or an installer);
- a malicious pull-request author or commenter;
- a person who supplies a crafted data file, config file, or recorded segment;
- a reader of the repository after a public release.

## Method

1. **Review.** 39 reviewers each take one scope. 33 scopes are components, for example one venue adapter, the NATS live stream, or the deployment tools. 6 scopes are sweeps of the full repository for one class of weakness: injection, exposure of secrets, network transport, local privilege, memory and numeric safety, and secrets in the history. A component reviewer reads each production source file of its scope completely. Each report names an attacker, the preconditions, an attack path through named code, the impact, and the evidence with file and line.
2. **Grouping.** An editor puts the reports that one fix closes into one group, because a sweep reviewer and a component reviewer frequently report the same weakness. The 485 reports make 267 groups.
3. **Verification.** Independent verifiers try to refute one report of each group from the code. A report with high severity gets three checks: a trace of the attack path from the entry point to the impact, a check of the assumptions against the deployment tools and the documents, and the construction of the concrete input for the attack. A report with medium severity gets the first two checks. A report with low or info severity gets one check. When the verifiers disagree, a final judge reads the code and decides. A verifier can change the severity.
4. **Entries.** A writer merges each group into one entry, applies the corrections of the verifiers, and compares each quote with the code at the cited line.

Each entry has one of these statuses:

- **Verified:** the verifiers confirm the weakness. The severity is the severity after verification.
- **Verifiers disagree:** the checks give different results, and the entry says what is not confirmed.
- **Not verified:** the checks of this entry are not complete. The severity is the severity that the reviewer reported.

## Severity

| Severity | Meaning |
| --- | --- |
| Critical | An attacker with no special position gets signing keys, moves or drains funds, or runs code on a production host. |
| High | An attacker with a realistic position causes direct fund loss, disables risk controls, forges trading inputs or fills, gets infrastructure credentials, or gets root. A realistic position is network access to a service port on the host or its private network, a compromised dependency, or a malicious venue or RPC endpoint in normal use. |
| Medium | The attack needs a stronger precondition (a local account on the host, an operator action, or a configuration that is not the default), or the impact is bounded (a Strategy process stops, sensitive data that is not key material leaks, or accounting drifts until the next reconciliation). |
| Low | A hardening gap or a weakness in defense in depth, with limited direct impact. |
| Info | An observation to record. No direct attack. |

## Results in numbers

| Severity | Verified | Verifiers disagree | Not verified | Total |
| --- | --- | --- | --- | --- |
| Critical | 0 | 0 | 0 | 0 |
| High | 4 | 0 | 6 | 10 |
| Medium | 45 | 0 | 7 | 52 |
| Low | 155 | 0 | 8 | 163 |
| Info | 46 | 0 | 2 | 48 |
| Total | 250 | 0 | 23 | 273 |

| Theme | File | Critical | High | Medium | Low | Info |
| --- | --- | --- | --- | --- | --- | --- |
| NATS live stream and market data integrity (`BUS`) | [01-bus.md](01-bus.md) | 0 | 0 | 5 | 6 | 1 |
| Strategy control and the Live Viewer (`CTL`) | [02-control.md](02-control.md) | 0 | 0 | 5 | 8 | 2 |
| Keys, secrets, and signing (`KEY`) | [03-keys.md](03-keys.md) | 0 | 0 | 1 | 9 | 3 |
| On-chain order entry (`CHN`) | [04-chain.md](04-chain.md) | 0 | 5 | 9 | 20 | 4 |
| Off-chain venue order entry (`VEN`) | [05-venue-api.md](05-venue-api.md) | 0 | 0 | 4 | 12 | 2 |
| Risk limits, order logic, and config (`RSK`) | [06-risk.md](06-risk.md) | 0 | 1 | 4 | 18 | 2 |
| Recorders and market data parsers (`REC`) | [07-recorders.md](07-recorders.md) | 0 | 3 | 10 | 24 | 3 |
| Segment files, replay, sync, and database tools (`DAT`) | [08-data-files.md](08-data-files.md) | 0 | 0 | 6 | 17 | 7 |
| Deployment, hosts, and local privilege (`DEP`) | [09-deploy.md](09-deploy.md) | 0 | 0 | 5 | 8 | 4 |
| Data Dashboard, Signal Viewer, and other web surfaces (`WEB`) | [10-web.md](10-web.md) | 0 | 0 | 0 | 13 | 8 |
| Dependencies, CI, and repository automation (`SUP`) | [11-supply-chain.md](11-supply-chain.md) | 0 | 1 | 1 | 18 | 3 |
| Secrets and confidential data (`DIS`) | [12-disclosure.md](12-disclosure.md) | 0 | 0 | 1 | 7 | 3 |
| Panics, numeric safety, and resource limits (`ROB`) | [13-robustness.md](13-robustness.md) | 0 | 0 | 1 | 3 | 6 |

## How to read an entry

Each theme file starts with a table of its entries. An entry ID has the prefix of its theme and a number, and the entries of one theme are in the order of their severity.

| Field | Content |
| --- | --- |
| Severity, Status, Category | The severity on the scale above, the verification status, and the class of weakness. |
| Components, Locations | The affected component, and the most important code locations as `path:line` at commit `471d225f`. |
| Attacker, Preconditions, Attack path | Who can use the weakness, what must be true first, and the steps through the code. Entries with low or info severity do not have these fields. |
| Impact | What the attacker gets, and what limits it. |
| Evidence | Quotes from the code with their locations. |
| Existing mitigations | The controls in the code that limit the weakness. |
| Recommendation | The change that closes the weakness. |
| Verification | How many checks confirm the weakness, and what the verifiers corrected. |

## Limits of the review

- The review reads code. It does not run it. A finding that depends on the behavior of a venue, a contract, a library, or a service outside the repository says so.
- The reviewers and the verifiers are language model agents. They can be wrong, and they can miss a weakness. The absence of a finding for a component is not evidence that the component is safe.
- The severity of an entry assumes the configuration that the deployment tools and the documents of this repository produce. A different deployment can make an entry more or less severe.
- A component reviewer reads each production source file of its scope completely. The reviewers read test files only to understand intended behavior, and they do not review the test fixtures in `tests/fixtures/`.
- The reviewers recorded questions that they could not answer from the code of their scope. The entries do not answer these questions.

## Index of findings

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [CHN-01](04-chain.md#chn-01) | High | Verified | Crystal and Perpl order entry accept fills, units, and the starting position from one RPC endpoint with no second source |
| [CHN-02](04-chain.md#chn-02) | High | Verified | On-chain order entry signs the gas price that the RPC node reports, and no default fee cap exists |
| [CHN-03](04-chain.md#chn-03) | High | Not verified | Order entry takes the market scales from one RPC endpoint and applies the order caps before it scales the order |
| [CHN-04](04-chain.md#chn-04) | High | Not verified | Receipts and chain reads from one RPC endpoint set fills, order state and startup cancels with no check and no later reconciliation |
| [CHN-05](04-chain.md#chn-05) | High | Not verified | The adapter reads the receipt of any transaction hash from the Relay as the result of its intent |
| [REC-01](07-recorders.md#rec-01) | High | Verified | On-chain recorders accept finality, headers, and logs from one RPC endpoint and publish them as valid with no independent check |
| [REC-02](07-recorders.md#rec-02) | High | Not verified | A Crystal fill that comes before its placement log leaves a phantom order in the published book |
| [REC-03](07-recorders.md#rec-03) | High | Not verified | The Databento live session uses TCP with no encryption and no gateway authentication |
| [RSK-01](06-risk.md#rsk-01) | High | Not verified | Actors use fair value with no price bound against the book of the traded instrument |
| [SUP-01](11-supply-chain.md#sup-01) | High | Verified | The locked TLS root list and certificate verifier accept certificates from compromised emSign intermediates |
| [BUS-01](01-bus.md#bus-01) | Medium | Verified | An envelope is not bound to its NATS subject, and an update is not bound to the instrument of its envelope |
| [BUS-02](01-bus.md#bus-02) | Medium | Verified | Identifiers from envelopes go into the process-lifetime ID interner with no limit |
| [BUS-03](01-bus.md#bus-03) | Medium | Verified | One crafted envelope causes a panic in the strategy process, and the process exits without cancels |
| [BUS-04](01-bus.md#bus-04) | Medium | Verified | The NATS server of the default deployment has no authentication: each local process can send strategy control commands, publish on the live stream, and read strategy telemetry |
| [BUS-05](01-bus.md#bus-05) | Medium | Verified | The strategy process applies live stream envelopes without an origin check, so a forged envelope sets books, KURU2 fills, and KURU2 order state |
| [CHN-06](04-chain.md#chn-06) | Medium | Verified | A Relay error code equal to the internal SIGNING_CLOSED marker makes the worker drop a sent call silently |
| [CHN-07](04-chain.md#chn-07) | Medium | Verified | A stored transport fault blocks the sweep of resting orders that follows a fatal error |
| [CHN-08](04-chain.md#chn-08) | Medium | Verified | One exchange transaction with an oversized request field stops every forwarded-mode Perpl venue |
| [CHN-09](04-chain.md#chn-09) | Medium | Verified | RPC and venue REST responses have no size limit, and gzip responses expand automatically |
| [CHN-10](04-chain.md#chn-10) | Medium | Verified | The limit on consecutive poll failures cannot trip when polling reads run on the reader thread |
| [CHN-11](04-chain.md#chn-11) | Medium | Verified | Crystal fill accounting compares f64 quantities with no tolerance, so a fill that is valid in raw units can stop the venue |
| [CHN-12](04-chain.md#chn-12) | Medium | Verified | The adapter reads a failed copy of an intent (NonceTooLow) as a final reject, and it resends an intent on the word of the Relay |
| [CHN-13](04-chain.md#chn-13) | Medium | Verified | The strategy process drops a KURU2 maker fill that is lost or matches no order, and does not reconcile the position |
| [CHN-14](04-chain.md#chn-14) | Medium | Verified | The transport accepts an empty eth_getLogs answer for a block behind the head, and a forwarded venue has no second check |
| [CTL-01](02-control.md#ctl-01) | Medium | Verified | Control commands can set the drawdown limits to off with no bound, and the change leaves no durable record |
| [CTL-02](02-control.md#ctl-02) | Medium | Verified | Strategy control is on by default in the viewer server, and the services config has no key for a read-only viewer or a loopback-only bind address |
| [CTL-03](02-control.md#ctl-03) | Medium | Verified | The LiveViewer document gives a manual run command that binds the viewer server to all interfaces |
| [CTL-04](02-control.md#ctl-04) | Medium | Verified | The viewer server has no authentication: each caller of the HTTP port reads strategy data and sends strategy control requests |
| [CTL-05](02-control.md#ctl-05) | Medium | Verified | The viewer server accepts each Host value, which permits a DNS rebinding attack on strategy data and strategy control |
| [DAT-01](08-data-files.md#dat-01) | Medium | Verified | A simulation spec truncates and writes files at any path before the replay starts |
| [DAT-02](08-data-files.md#dat-02) | Medium | Verified | The availability manifest archive extraction follows a symbolic link member out of the destination |
| [DAT-03](08-data-files.md#dat-03) | Medium | Verified | The signal sampling spec sets the output file path with no limit |
| [DAT-04](08-data-files.md#dat-04) | Medium | Verified | The upload job copies each local path that a segment index row names to an object key that the row also names |
| [DAT-05](08-data-files.md#dat-05) | Medium | Verified | The database URL templates use sslmode=require, and the psql loader does not require server authentication |
| [DAT-06](08-data-files.md#dat-06) | Medium | Not verified | A fetch writes each segment to the path that a manifest or a segment index row gives, with no containment in the market data root |
| [DEP-01](09-deploy.md#dep-01) | Medium | Verified | One service user builds the checkout and runs each recorder, LiveViewer, each job, and each strategy process, and no unit has a sandbox |
| [DEP-02](09-deploy.md#dep-02) | Medium | Verified | Remote research jobs run code from the checkout of the service user as the SSH user, which is root by default |
| [DEP-03](09-deploy.md#dep-03) | Medium | Verified | ship-release keeps the release bundle at a fixed path in /tmp on the control host, and the target hosts do not verify the binaries |
| [DEP-04](09-deploy.md#dep-04) | Medium | Not verified | The shared env file is readable by the operator group, and each unit loads all its credentials |
| [DEP-05](09-deploy.md#dep-05) | Medium | Not verified | ship-release installs binaries from the build host on target hosts with no integrity check |
| [DIS-01](12-disclosure.md#dis-01) | Medium | Verified | The git history of main names production strategies with their parameters and dated incidents |
| [KEY-01](03-keys.md#key-01) | Medium | Verified | The wallet lock directory is below world-writable /run/lock, and the lock code follows symbolic links, truncates the opened file, and trusts lock files of other users |
| [REC-04](07-recorders.md#rec-04) | Medium | Verified | A dust swap makes the UNIV3 and UNIV4 recorder publish a trade at a price that the attacker selects |
| [REC-05](07-recorders.md#rec-05) | Medium | Verified | Binance and Bybit minute book images stamp a frozen book with the current time and release the stale-feed hold |
| [REC-06](07-recorders.md#rec-06) | Medium | Verified | The feed age check for off-chain venues uses only the recorder receive time, so a delayed venue stream stays valid |
| [REC-07](07-recorders.md#rec-07) | Medium | Verified | Dust liquidity positions make the UNIV3 and UNIV4 recorder read and store every initialized tick, on the recording task |
| [REC-08](07-recorders.md#rec-08) | Medium | Verified | The Bybit recorder publishes block trades and RPI trades as order-book trades, and the Engine clears each level that the trade price crosses |
| [REC-09](07-recorders.md#rec-09) | Medium | Verified | The on-chain recorder core keeps each row of the open window in memory, and an on-chain participant sets the row count |
| [REC-10](07-recorders.md#rec-10) | Medium | Not verified | A Perpl clearing or position-close log in a taker request makes the recorder remove a different maker order that is filled in part |
| [REC-11](07-recorders.md#rec-11) | Medium | Not verified | A backfill from the ClickHouse mirror records mirror rows as chain data with no cross-check |
| [REC-12](07-recorders.md#rec-12) | Medium | Not verified | The Crystal book walk runs on the recording task, and resting orders set its duration |
| [REC-13](07-recorders.md#rec-13) | Medium | Not verified | One log that a venue cannot decode stops the on-chain recorder for all markets, and each restart reads the log again |
| [ROB-01](13-robustness.md#rob-01) | Medium | Verified | A wake that lands during a take leaves the wake fd readable with the flag clear, and the default live loop then reads no market data |
| [RSK-02](06-risk.md#rsk-02) | Medium | Verified | A Feed that loses its seed after it was valid holds the Actors but cancels no open order |
| [RSK-03](06-risk.md#rsk-03) | Medium | Verified | One far order or one very small order moves PriceForSize and PriceForNotional, because the default book walk has no depth limit and the depth limit starts at the best level |
| [RSK-04](06-risk.md#rsk-04) | Medium | Verified | The order manager does not compare the price or the fee of a fill with the order |
| [RSK-05](06-risk.md#rsk-05) | Medium | Verified | A batch that fails before the send leaves cancels marked as sent, and the shutdown that follows does not cancel those orders |
| [SUP-02](11-supply-chain.md#sup-02) | Medium | Verified | The default branch has no protection. Code owner review, the Tests check, and the CLA status do not block a change |
| [VEN-01](05-venue-api.md#ven-01) | Medium | Verified | HelloTrade fills settled from the order history get a fee 10,000 times too large |
| [VEN-02](05-venue-api.md#ven-02) | Medium | Verified | Lighter connection renewal drops messages, and a fill in the renewal window is not counted |
| [VEN-03](05-venue-api.md#ven-03) | Medium | Verified | Resting orders outlive a stopped or disconnected Strategy process for up to 28 or 30 days |
| [VEN-04](05-venue-api.md#ven-04) | Medium | Verified | A Lighter fill against the liquidation order of another account stops the venue |
| [BUS-06](01-bus.md#bus-06) | Low | Verified | The strategy process reads NATS_URL before it loads secrets.env, and the services generator gives no private per-unit place for NATS credentials |
| [BUS-07](01-bus.md#bus-07) | Low | Verified | Timed safety events run only when no bytes wait on the NATS socket |
| [BUS-08](01-bus.md#bus-08) | Low | Verified | NATS clients do not authenticate the server and send their credentials in cleartext to each listener on the port |
| [BUS-09](01-bus.md#bus-09) | Low | Verified | The live stream publisher does not check the server payload limit, so one envelope above 8 MB can break the recorder connection each minute |
| [BUS-10](01-bus.md#bus-10) | Low | Not verified | One envelope with a very large publisher_sequence stops gap detection for a Feed |
| [BUS-11](01-bus.md#bus-11) | Low | Not verified | The NATS client accepts the message size and the line length that the server gives with no limit, and the connection has no total time limit |
| [CHN-15](04-chain.md#chn-15) | Low | Verified | KURU2 order entry does not validate the market parameters that it reads; a zero or very large value causes a panic or a hang |
| [CHN-16](04-chain.md#chn-16) | Low | Verified | KURU_RELAY_URL accepts a cleartext http URL and any host, also on the production chain |
| [CHN-17](04-chain.md#chn-17) | Low | Verified | RPC response bodies and error messages go into error text, the journal, and the strategy log with no limit and no filter |
| [CHN-18](04-chain.md#chn-18) | Low | Verified | The Crystal adapter keeps each order for the life of the process and copies the full order state for each receipt |
| [CHN-19](04-chain.md#chn-19) | Low | Verified | The JSON-RPC client and other configurable endpoints accept plain-text schemes, and the client follows redirects and uses a constant request id |
| [CHN-20](04-chain.md#chn-20) | Low | Verified | The check of a forwarded request log does not include leverage or the last execution block, and covers post-only and IOC only by their effects |
| [CHN-21](04-chain.md#chn-21) | Low | Verified | The forwarded sweep after a fatal error numbers its cancels below the last forwarded request ID of the account |
| [CHN-22](04-chain.md#chn-22) | Low | Verified | A send that does not reach a node leaves a nonce gap that no code fills |
| [CHN-23](04-chain.md#chn-23) | Low | Verified | Account reads at startup and in the sweep use the latest block on each call and are not pinned to one block |
| [CHN-24](04-chain.md#chn-24) | Low | Verified | Direct order transactions have no execution deadline, so a delayed transaction stays valid |
| [CHN-25](04-chain.md#chn-25) | Low | Verified | In relay mode each KURU2 cancel goes through the Relay, so an unreachable Relay leaves the orders resting |
| [CHN-26](04-chain.md#chn-26) | Low | Verified | KURU2 direct order entry has no shutdown sweep, no slot read-back, and no method to cancel a signed transaction |
| [CHN-27](04-chain.md#chn-27) | Low | Verified | KURU2 order entry and kuru2_onboard sign for the chain ID that the RPC node reports |
| [CHN-28](04-chain.md#chn-28) | Low | Verified | The Crystal adapter ignores order events and fills of the account that agree with no tracked order |
| [CHN-29](04-chain.md#chn-29) | Low | Verified | The KURU2 receipt reader finds Relay outcome logs by topic only and does not check the address that emits them |
| [CHN-30](04-chain.md#chn-30) | Low | Verified | The KURU2 startup cancel does not fence each intent of an earlier run, and the shutdown sweep trusts the host clock |
| [CHN-31](04-chain.md#chn-31) | Low | Verified | The Perpl adapter reports a liquidator cancel as an expiry and does not detect a liquidation or a position that the fills do not explain |
| [CHN-32](04-chain.md#chn-32) | Low | Verified | The Relay client reads a reply of any size and decompresses gzip with no limit |
| [CHN-33](04-chain.md#chn-33) | Low | Verified | With `onchain_blocks` set to `proposed`, KURU2 maker fills come from blocks that are not final, and no code corrects them |
| [CHN-34](04-chain.md#chn-34) | Low | Verified | Fixed KURU2 gas limits let a market participant make an order that trades on arrival run out of gas |
| [CTL-06](02-control.md#ctl-06) | Low | Verified | A control reply can say rejected for a command that the strategy process applies |
| [CTL-07](02-control.md#ctl-07) | Low | Verified | Each allowed browser origin gets strategy control, also the viewer web app that needs read access only |
| [CTL-08](02-control.md#ctl-08) | Low | Verified | The Live Viewer HTTP server has no limits for connections, request line size, or read time, and the process exits when accept fails |
| [CTL-09](02-control.md#ctl-09) | Low | Verified | The Live Viewer page stores an unchecked control reply and writes one of its fields into HTML with no escape |
| [CTL-10](02-control.md#ctl-10) | Low | Verified | The viewer server does not bind a status or log payload to the subject or the sender of its message |
| [CTL-11](02-control.md#ctl-11) | Low | Verified | The viewer server state has no bounds for strategy data from NATS |
| [CTL-12](02-control.md#ctl-12) | Low | Verified | The Live Viewer page has no frame protection and no Content-Security-Policy, and its control buttons act with no confirmation (clickjacking) |
| [CTL-13](02-control.md#ctl-13) | Low | Verified | The viewer server sends control requests to a subject from a status message, and NatsClient does not validate the publish subject |
| [DAT-07](08-data-files.md#dat-07) | Low | Verified | Catalog directory names come from segment index rows and segment headers with no validation |
| [DAT-08](08-data-files.md#dat-08) | Low | Verified | Fetched segments have no integrity anchor outside the bucket, and the hash check is optional |
| [DAT-09](08-data-files.md#dat-09) | Low | Verified | On-chain replay uses the receive time, the block position, and the snapshot time from rows without range checks, so one value stops a feed with no error or makes replay read all history |
| [DAT-10](08-data-files.md#dat-10) | Low | Verified | Perpl replay takes price and size decimals from the segment header or sidecar with no upper limit |
| [DAT-11](08-data-files.md#dat-11) | Low | Verified | Replay takes the market identity and the units from the first header or sidecar that names the instrument, with no authentication and no cross-check |
| [DAT-12](08-data-files.md#dat-12) | Low | Verified | The remote simulation job directory uses start_ns and end_ns from the spec without validation |
| [DAT-13](08-data-files.md#dat-13) | Low | Verified | The segment decoder sets no limit on the decompressed size of a block or on the file size |
| [DAT-14](08-data-files.md#dat-14) | Low | Verified | UNIV3 replay uses the pool address from a segment header as a directory name with no format check |
| [DAT-15](08-data-files.md#dat-15) | Low | Verified | A recursive writer schema in a segment causes unlimited recursion in the decoder and a stack overflow that aborts the process |
| [DAT-16](08-data-files.md#dat-16) | Low | Verified | Example notebooks read the SSH host config from a sibling directory outside the checkout |
| [DAT-17](08-data-files.md#dat-17) | Low | Verified | Segment recovery and compaction write through fixed temporary names and follow symbolic links |
| [DAT-18](08-data-files.md#dat-18) | Low | Verified | The market lookup reads segment headers with `apache_avro::Reader`, which reserves memory from an entry count in the file |
| [DAT-19](08-data-files.md#dat-19) | Low | Verified | The remote research config has a fixed default bucket |
| [DAT-20](08-data-files.md#dat-20) | Low | Verified | The segment decoder does not compare an array item count with the remaining input, so items of zero bytes give a loop that does not end in practical time |
| [DAT-21](08-data-files.md#dat-21) | Low | Not verified | Signal sampling writes text cells into the sample table without quotes |
| [DAT-22](08-data-files.md#dat-22) | Low | Not verified | The simulator section of a simulation spec ignores unknown keys, so a misspelled latency key gives zero latency |
| [DAT-23](08-data-files.md#dat-23) | Low | Not verified | The post-trade CSV writer does not neutralize spreadsheet formulas in text cells |
| [DEP-06](09-deploy.md#dep-06) | Low | Verified | A local user can hold the archive lock or the spool ingest lock, because the lock files are world-readable |
| [DEP-07](09-deploy.md#dep-07) | Low | Verified | Documented manual steps create secret files with default modes, and the deploy helper does not correct an env file that exists |
| [DEP-08](09-deploy.md#dep-08) | Low | Verified | Hosts pull the branch head before the commit check, and no step pins or verifies the commit that is built |
| [DEP-09](09-deploy.md#dep-09) | Low | Verified | Remote research jobs leave strategy configs and results on the research host with default file modes |
| [DEP-10](09-deploy.md#dep-10) | Low | Verified | Research hosts get the same object storage credentials as prod hosts |
| [DEP-11](09-deploy.md#dep-11) | Low | Verified | Run output files get their modes from the process umask, and the open and the mode change follow symbolic links |
| [DEP-12](09-deploy.md#dep-12) | Low | Verified | The documented procedure to edit strategy files makes root write into a directory that the service user owns |
| [DEP-13](09-deploy.md#dep-13) | Low | Verified | The documents use fixed file names in /tmp for inputs and outputs of operator commands |
| [DIS-02](12-disclosure.md#dis-02) | Low | Verified | Backfill and fixture tools take the RPC URL as an argument and print it in the plan |
| [DIS-03](12-disclosure.md#dis-03) | Low | Verified | The ignore rules do not cover the secret file names that the documents and the deployment tools use |
| [DIS-04](12-disclosure.md#dis-04) | Low | Verified | The recorder RPC client writes the full RPC URL, which can contain an API key, to the log on each transport error |
| [DIS-05](12-disclosure.md#dis-05) | Low | Verified | A commit message on main holds the public address of a prod host |
| [DIS-06](12-disclosure.md#dis-06) | Low | Verified | Checked-in research files and git history disclose the Valuation and Quoter parameters of a Strategy for a retired Venue that had a production config generator |
| [DIS-07](12-disclosure.md#dis-07) | Low | Verified | Test code and documents contain identifiers that seem to be real mainnet accounts |
| [DIS-08](12-disclosure.md#dis-08) | Low | Verified | The strategy file of a simulation test comes from the config of a production strategy |
| [KEY-02](03-keys.md#key-02) | Low | Verified | The Kuru Relay login signs a message that the server supplies, with no check of its content |
| [KEY-03](03-keys.md#key-03) | Low | Verified | The TRADE grant from kuru2_onboard has no expiry, and the repository has no revoke command |
| [KEY-04](03-keys.md#key-04) | Low | Verified | The secrets file loader does not check the owner or the mode of the file |
| [KEY-05](03-keys.md#key-05) | Low | Verified | Validation accepts a secret value in private_key_env, api_key_env, or api_secret_env, and the strategy process then prints it |
| [KEY-06](03-keys.md#key-06) | Low | Verified | The HelloTrade authenticate and cancelAll signatures bind no action, no network, and no deadline |
| [KEY-07](03-keys.md#key-07) | Low | Verified | The Lighter signing path sends the API private key and each signature nonce through an unaudited crate with variable-time arithmetic |
| [KEY-08](03-keys.md#key-08) | Low | Verified | The key sharing rule lets the KURU2 Relay trading key also be the funded key of a second venue |
| [KEY-09](03-keys.md#key-09) | Low | Verified | kuru2_onboard does not show the delegate contract, the AccountCore address, or the Kuru Relay URL before it signs, and environment variables change them |
| [KEY-10](03-keys.md#key-10) | Low | Verified | The kuru2_onboard plan does not show the delegate address, the AccountCore address, or the Relay URL that environment variables can replace |
| [REC-14](07-recorders.md#rec-14) | Low | Verified | A caller-chosen Perpl expiryBlock at or above 2^63 makes a segment unreadable for replay |
| [REC-15](07-recorders.md#rec-15) | Low | Verified | A first live run of the Perpl or Crystal recorder starts from an empty book, and consumers accept the incomplete book as valid |
| [REC-16](07-recorders.md#rec-16) | Low | Verified | A look-alike contract or token gets the canonical instrument ID, because names come from token symbols and KURU markets have no registry check |
| [REC-17](07-recorders.md#rec-17) | Low | Verified | A silent monadNewHeads websocket stops on-chain recording with no error and no restart |
| [REC-18](07-recorders.md#rec-18) | Low | Verified | KURU2 recorder publishes the fill of an order that is not in its book without the order ID, and the strategy process then does not record the fill |
| [REC-19](07-recorders.md#rec-19) | Low | Verified | RPC and ClickHouse answers have no size limit, so a malicious endpoint can use all recorder memory |
| [REC-20](07-recorders.md#rec-20) | Low | Verified | Recorders and data tools load .env from the working directory or a parent directory, and accept generic and clear-text endpoint settings |
| [REC-21](07-recorders.md#rec-21) | Low | Verified | Recorders do not check venue sequence numbers, so a lost book message leaves a wrong book valid |
| [REC-22](07-recorders.md#rec-22) | Low | Verified | The OKX recorder does not check prevSeqId or checksum, and no later book image corrects the book |
| [REC-23](07-recorders.md#rec-23) | Low | Verified | The Perpl recorder does not compare its live book with the chain |
| [REC-24](07-recorders.md#rec-24) | Low | Verified | The rotating writer takes the segment window from the row timestamp with no check against the local clock, and Databento rows carry the vendor timestamp |
| [REC-25](07-recorders.md#rec-25) | Low | Verified | The websocket helper has no handshake or idle time limit and no TCP keepalive, and some recorders have no silence limit |
| [REC-26](07-recorders.md#rec-26) | Low | Verified | Venue text goes into error logs without a size limit and without an escape |
| [REC-27](07-recorders.md#rec-27) | Low | Verified | Venue websocket messages, REST replies, and writer queues have no byte limit, and recorder units have no memory limit |
| [REC-28](07-recorders.md#rec-28) | Low | Verified | A native ID from the recorded instruments file becomes a directory name without a path check |
| [REC-29](07-recorders.md#rec-29) | Low | Verified | After a restart the Binance recorder publishes trades before it has a book and sends no book-lost marker |
| [REC-30](07-recorders.md#rec-30) | Low | Verified | Diagnostic keys from caller-chosen values grow with no limit and go to the log, the spool, and Postgres |
| [REC-31](07-recorders.md#rec-31) | Low | Verified | KURU2 recorder publishes more size than the venue shows for orders with minSizeAfterBlock, and a failed book check only writes a log line |
| [REC-32](07-recorders.md#rec-32) | Low | Verified | Order-keyed recorders scan all resting orders for each record and write all orders and bands in each snapshot, with no limit |
| [REC-33](07-recorders.md#rec-33) | Low | Verified | Perpl checkpoint and archive files have no integrity check, and temporary files have fixed names |
| [REC-34](07-recorders.md#rec-34) | Low | Verified | The Binance snapshot fetcher has no request budget and does not obey Retry-After |
| [REC-35](07-recorders.md#rec-35) | Low | Verified | The Lighter recorder can publish a level update as a full book snapshot |
| [REC-36](07-recorders.md#rec-36) | Low | Verified | The OKX recorder drops the subscribe venue snapshot when its venue time is older than the start lookback |
| [REC-37](07-recorders.md#rec-37) | Low | Verified | UNIV3 and UNIV4 recorder panics when a swap moves a pool to the minimum tick, then fails again at each restart |
| [ROB-02](13-robustness.md#rob-02) | Low | Verified | The venue keeps every order of the session and copies the full state for each receipt |
| [ROB-03](13-robustness.md#rob-03) | Low | Verified | An order-by-order Feed has no limit on levels or orders, and the work for one update grows with the number of orders at the level |
| [ROB-04](13-robustness.md#rob-04) | Low | Verified | NatsClient allocates a payload buffer of the size in the MSG line without a limit |
| [RSK-06](06-risk.md#rsk-06) | Low | Verified | A change to a cancel-only mode cancels open orders only through Actor callbacks, and some cycles do not run the callbacks |
| [RSK-07](06-risk.md#rsk-07) | Low | Verified | A very large shutdown_grace_secs passes validation and makes graceful shutdown panic before it sends a cancel |
| [RSK-08](06-risk.md#rsk-08) | Low | Verified | A zero drawdown threshold passes validation and disables the PnL monitor, and the reference pages do not say so |
| [RSK-09](06-risk.md#rsk-09) | Low | Verified | Config validation gives no upper limit for the exit skews, `num_levels`, and other numeric fields |
| [RSK-10](06-risk.md#rsk-10) | Low | Verified | Graceful shutdown returns a success status while orders are still open |
| [RSK-11](06-risk.md#rsk-11) | Low | Verified | HelloTrade, Crystal, and KURU2 startup does not check that the configured market is the market that the instrument names |
| [RSK-12](06-risk.md#rsk-12) | Low | Verified | One level update at an extreme price removes the opposite side of a level venue's book, and the Feed stays valid |
| [RSK-13](06-risk.md#rsk-13) | Low | Verified | SIGHUP, SIGQUIT, and a panic stop the strategy process and send no cancels |
| [RSK-14](06-risk.md#rsk-14) | Low | Verified | The PnL monitor accepts a PnL mark that is not finite, and the drawdown limits then do not operate |
| [RSK-15](06-risk.md#rsk-15) | Low | Verified | A single-level Quoter in cancel_and_submit mode examines one order for each side, so an order whose cancel the venue rejects stays without control |
| [RSK-16](06-risk.md#rsk-16) | Low | Verified | OrderManager ignores a late fill for a pruned order without a log line, and event timestamps from the venue control the pruning |
| [RSK-17](06-risk.md#rsk-17) | Low | Verified | Some config sections accept unknown keys, and all sections accept duplicate keys without an error |
| [RSK-18](06-risk.md#rsk-18) | Low | Verified | Source Signals do not read Feed validity, so the first PnL mark and stateful Signals keep values from a Feed that is not valid |
| [RSK-19](06-risk.md#rsk-19) | Low | Verified | The Feed accepts prices and quantities that are not finite; a NaN price can panic the sort of a book snapshot or corrupt the book while the Feed stays valid |
| [RSK-20](06-risk.md#rsk-20) | Low | Verified | Thirty level updates of any kind make a Feed valid, so a market participant can select the book that a new consumer starts with |
| [RSK-21](06-risk.md#rsk-21) | Low | Not verified | A config can stop the process: the Expression parser and the dependency sort have no recursion limit, and TimeClock accepts an interval of 1 ns |
| [RSK-22](06-risk.md#rsk-22) | Low | Not verified | Clocked and held Signals stay valid when an input is invalid, have no age limit, and start again from one sample after a reset |
| [RSK-23](06-risk.md#rsk-23) | Low | Not verified | EMA Signals sample again on each dependency change while the clock or weight is not zero, so a market participant controls the number of samples |
| [SUP-03](11-supply-chain.md#sup-03) | Low | Verified | Host builds, release builds, the Python wrappers, and the Vercel install do not enforce the lockfile |
| [SUP-04](11-supply-chain.md#sup-04) | Low | Verified | One repository-wide concurrency group lets comment events cancel pending CLA runs, so statuses and signature records are lost |
| [SUP-05](11-supply-chain.md#sup-05) | Low | Verified | The CLA check trusts commit author data that is not authenticated, reads at most 250 commits, and exempts bot logins that a commit author can copy |
| [SUP-06](11-supply-chain.md#sup-06) | Low | Verified | The CLA script accepts a quoted or partial match as a signature, and it records the comment author as signer when a different user edits the comment |
| [SUP-07](11-supply-chain.md#sup-07) | Low | Verified | The Python research and notebook packages have no version pins, lockfile, or hashes |
| [SUP-08](11-supply-chain.md#sup-08) | Low | Verified | The host bootstrap pipes the rustup installer from the network into a shell with no pinned version and no digest check |
| [SUP-09](11-supply-chain.md#sup-09) | Low | Verified | The workflows refer to GitHub Actions by tags that can move, and CI installs a package with no version pin |
| [SUP-10](11-supply-chain.md#sup-10) | Low | Verified | Agent instruction files make production actions a step of a code task without an operator approval gate, and the shared agent settings have no deny rule for secret files |
| [SUP-11](11-supply-chain.md#sup-11) | Low | Verified | CI has no dependency advisory or secret scan, and the repository has no update automation or security policy file |
| [SUP-12](11-supply-chain.md#sup-12) | Low | Verified | The CLA bot comment includes commit author names, emails, and mentions with no escape |
| [SUP-13](11-supply-chain.md#sup-13) | Low | Verified | The CLA signature ledger has no integrity control, and the workflow silently creates a new branch or an empty ledger when one is missing |
| [SUP-14](11-supply-chain.md#sup-14) | Low | Verified | The CLA signature ledger identifies a signer by login only, so a new owner of a released login gets the signature |
| [SUP-15](11-supply-chain.md#sup-15) | Low | Verified | The CLA status belongs to the head commit, so a second pull request with the same head commit can change it |
| [SUP-16](11-supply-chain.md#sup-16) | Low | Verified | The CLA workflow records comment text with no limit in the signature ledger, and a large ledger stops the CLA check |
| [SUP-17](11-supply-chain.md#sup-17) | Low | Verified | The checked-in agent hooks run a script from the working tree, so a checkout of an untrusted branch runs the script of that branch on the operator workstation |
| [SUP-18](11-supply-chain.md#sup-18) | Low | Verified | The disk guard hook tells the agent to delete target/release, the directory from which services run |
| [SUP-19](11-supply-chain.md#sup-19) | Low | Verified | The locked crypto-bigint version on the EVM signing path is in the range of a timing advisory |
| [SUP-20](11-supply-chain.md#sup-20) | Low | Verified | The quickstart tells the reader to let an AI coding tool install production secrets and configure the execution account on the prod host |
| [VEN-05](05-venue-api.md#ven-05) | Low | Verified | After a lost Hyperliquid connection, resting orders stay on the book for more than 1 minute before a cancel attempt, and without limit when REST also fails |
| [VEN-06](05-venue-api.md#ven-06) | Low | Verified | Hyperliquid fills that the adapter counted are not reported when a later entry of the same message is fatal |
| [VEN-07](05-venue-api.md#ven-07) | Low | Verified | Hyperliquid order entry has no deadline for post replies and no check for a lost fill or order update |
| [VEN-08](05-venue-api.md#ven-08) | Low | Verified | MultiLiveVenue does not pass cancel_all on, so a live graceful shutdown never sends the cancel-all request of the venue |
| [VEN-09](05-venue-api.md#ven-09) | Low | Verified | The Lighter position readers take a missing or unusual sign value as a long position |
| [VEN-10](05-venue-api.md#ven-10) | Low | Verified | `WorkerVenue::check_health` reports a venue worker thread that panicked as healthy |
| [VEN-11](05-venue-api.md#ven-11) | Low | Verified | HelloTrade adapter ignores an Executed report for an order that it no longer tracks |
| [VEN-12](05-venue-api.md#ven-12) | Low | Verified | Hyperliquid signed actions have no expiry, and signed orders on other venues stay valid longer than necessary |
| [VEN-13](05-venue-api.md#ven-13) | Low | Verified | Hyperliquid startup does not confirm that the signing key trades the configured account |
| [VEN-14](05-venue-api.md#ven-14) | Low | Verified | Lighter counts each reply without code 200 as a refusal, although the venue can accept the batch |
| [VEN-15](05-venue-api.md#ven-15) | Low | Verified | Lighter recovery applies trade history from before the process start and stops on it |
| [VEN-16](05-venue-api.md#ven-16) | Low | Verified | The venue event queue has no limit and drain_venue loops until the queue is empty |
| [WEB-01](10-web.md#web-01) | Low | Verified | The Data Dashboard API sends a wildcard CORS header, and the local dev server does no Host or Origin check |
| [WEB-02](10-web.md#web-02) | Low | Verified | The Data Dashboard deployment sets no security response headers, and the pages depend on inline scripts |
| [WEB-03](10-web.md#web-03) | Low | Verified | The Signal Viewer HTTP server has no authentication, so each local account can read the trace |
| [WEB-04](10-web.md#web-04) | Low | Verified | The Signal Viewer page puts `packet_update_index` and `packet_update_count` into innerHTML without an escape, thus a crafted trace runs script in the viewer origin |
| [WEB-05](10-web.md#web-05) | Low | Verified | The documented setup gives the public Data Dashboard the read-write database URL of the ingestion services |
| [WEB-06](10-web.md#web-06) | Low | Verified | The notebook launcher gives no transport security and no warning when the bind host is not loopback |
| [WEB-07](10-web.md#web-07) | Low | Verified | The notebook start script writes the Jupyter token to a log file that other local accounts can read |
| [WEB-08](10-web.md#web-08) | Low | Verified | The public coverage API serves the segment index of every colo, with object keys, and the documentation claims a colo list that does not exist |
| [WEB-09](10-web.md#web-09) | Low | Verified | No rate limit or query timeout protects the public Data Dashboard API, and each request runs an expensive query on the shared database |
| [WEB-10](10-web.md#web-10) | Low | Verified | The Data Dashboard API gives each DATABASE_URL to a Neon-only HTTP driver, which sends the full URL to a host that it derives from the database host name |
| [WEB-11](10-web.md#web-11) | Low | Verified | The Signal Viewer HTTP server does not check the Host header, thus a hostile website can read the trace with DNS rebinding |
| [WEB-12](10-web.md#web-12) | Low | Verified | The Signal Viewer HTTP server has no request limits: each `/trace.json` request reads the full trace into memory, and connections have no timeout |
| [WEB-13](10-web.md#web-13) | Low | Verified | The Signal Viewer server trusts the trace index sidecar that is adjacent to the trace without an integrity check, and it writes the sidecar through a temporary file with a predictable name |
| [BUS-12](01-bus.md#bus-12) | Info | Verified | The NATS monitoring endpoint gives connection names, user names, and subjects to each local user |
| [CHN-35](04-chain.md#chn-35) | Info | Verified | Perpl forwarded order entry uses unchecked narrowing and addition on values from the config and the venue API |
| [CHN-36](04-chain.md#chn-36) | Info | Verified | The Crystal docs state that the adapter never placed a funded order, and some call encodings are not verified |
| [CHN-37](04-chain.md#chn-37) | Info | Verified | The on-chain clientOrderId of KURU2 is an unsalted hash of the internal order IDs |
| [CHN-38](04-chain.md#chn-38) | Info | Verified | Perpl direct order entry does not detect forwarded requests for the account, and the docs do not tell the operator to revoke forwarding |
| [CTL-14](02-control.md#ctl-14) | Info | Verified | An empty drawdown field goes to the strategy process as 0, which disables the limit, and no control asks for confirmation |
| [CTL-15](02-control.md#ctl-15) | Info | Not verified | Different strategy IDs can map to the same NATS subjects, and a control request does not name its Strategy |
| [DAT-24](08-data-files.md#dat-24) | Info | Verified | A crafted segment header stops the catalog and segment index tools with an error that no code catches |
| [DAT-25](08-data-files.md#dat-25) | Info | Verified | A simulation case name that starts with a hyphen becomes a tar option on the research host |
| [DAT-26](08-data-files.md#dat-26) | Info | Verified | Feed replay prints strings from segments to the terminal without removal of control characters |
| [DAT-27](08-data-files.md#dat-27) | Info | Verified | Replay of level-archive, Hyperliquid, and Databento segments accepts prices and sizes that are not finite |
| [DAT-28](08-data-files.md#dat-28) | Info | Verified | The Kuru backpopulate script sends ClickHouse Basic credentials on a cleartext http URL |
| [DAT-29](08-data-files.md#dat-29) | Info | Verified | The segment compactor accepts any path from a spool event |
| [DAT-30](08-data-files.md#dat-30) | Info | Not verified | A signal sampling spec can use memory and disk space with no limit |
| [DEP-14](09-deploy.md#dep-14) | Info | Verified | An example builds a remote shell command with Python repr quoting |
| [DEP-15](09-deploy.md#dep-15) | Info | Verified | Deployment generators write services config values into systemd units and job scripts with no character check, and the deploy helper does not call validate_deployment |
| [DEP-16](09-deploy.md#dep-16) | Info | Verified | The host bootstrap runs chown -R as root on trees that the service user controls |
| [DEP-17](09-deploy.md#dep-17) | Info | Verified | The example host configs give the same object storage credential file to the prod host and to the research host |
| [DIS-09](12-disclosure.md#dis-09) | Info | Verified | Documents, defaults, and example configs describe the production infrastructure and say that production NATS has no authentication |
| [DIS-10](12-disclosure.md#dis-10) | Info | Verified | Git history of an example notebook holds stored cell outputs, and no control removes notebook outputs |
| [DIS-11](12-disclosure.md#dis-11) | Info | Verified | Test data in the venue modules lists the markets that the installation recorded |
| [KEY-11](03-keys.md#key-11) | Info | Verified | Private key text stays in the process environment and in config structures for the full run, and one error path can print RPC_URL |
| [KEY-12](03-keys.md#key-12) | Info | Verified | The Hyperliquid adapter accepts the own key of the account without a warning |
| [KEY-13](03-keys.md#key-13) | Info | Verified | The documentation for `direct` order entry on KURU2 leads to an owner key on the prod host |
| [REC-38](07-recorders.md#rec-38) | Info | Verified | The ClickHouse client does not escape the backslash in SQL string literals |
| [REC-39](07-recorders.md#rec-39) | Info | Verified | UNIV4 selects the pool of a log by the pool ID topic only and does not compare the log address with the pool manager |
| [REC-40](07-recorders.md#rec-40) | Info | Verified | Venue book fields are accepted without a presence check or a range check |
| [ROB-05](13-robustness.md#rob-05) | Info | Verified | Reject fingerprints in SubmitRejectPolicy are removed only when the same fingerprint is examined again |
| [ROB-06](13-robustness.md#rob-06) | Info | Verified | Release binaries have no integer overflow checks because the workspace manifest sets no release profile |
| [ROB-07](13-robustness.md#rob-07) | Info | Verified | The live post-trade CSV writer keeps a display ID entry for each order for the life of the strategy process |
| [ROB-08](13-robustness.md#rob-08) | Info | Verified | The order manager keeps each Filled order for the life of the strategy process |
| [ROB-09](13-robustness.md#rob-09) | Info | Verified | merge_duplicate_prices adds two order counts without an overflow check |
| [ROB-10](13-robustness.md#rob-10) | Info | Verified | A Binance hot-add can make the recorder exit because the SUBSCRIBE reply is not a combined-stream envelope |
| [RSK-24](06-risk.md#rsk-24) | Info | Verified | Live trading starts with optional order caps and an optional short limit, and an explicit drawdown limit of 0 turns the drawdown stop off, with no warning |
| [RSK-25](06-risk.md#rsk-25) | Info | Verified | The Aggressor does not decrease an IOC to the remaining position limit, but the documentation says that it does |
| [SUP-21](11-supply-chain.md#sup-21) | Info | Verified | No CI job runs the Data Dashboard tests that guard its security controls |
| [SUP-22](11-supply-chain.md#sup-22) | Info | Verified | The install instructions name two different GitHub organizations for the repository |
| [SUP-23](11-supply-chain.md#sup-23) | Info | Verified | The CLA bot comment contains commit author text without Markdown escape |
| [VEN-17](05-venue-api.md#ven-17) | Info | Verified | The HelloTrade order entry page says that a lost connection is fatal with no reconnect, but the adapter reconnects and continues to trade |
| [VEN-18](05-venue-api.md#ven-18) | Info | Verified | The Hyperliquid adapter makes few cross-checks on venue data: asset index, fill price, fill size, and batch status |
| [WEB-14](10-web.md#web-14) | Info | Verified | A request target that the URL parser refuses stops the Data Dashboard dev server |
| [WEB-15](10-web.md#web-15) | Info | Verified | The Signal Viewer expands a shared signal graph into a full tree, thus a small crafted strategy file causes exponential CPU, memory, and disk use |
| [WEB-16](10-web.md#web-16) | Info | Verified | The coverage endpoint sends loosely validated `start`, `end`, and `exchange` values to Postgres, so a caller can cause database errors and error-log entries |
| [WEB-17](10-web.md#web-17) | Info | Verified | The demo page loads a stylesheet from a third-party host with no integrity check |
| [WEB-18](10-web.md#web-18) | Info | Verified | The static front end README gives a local test command that binds all interfaces |
| [WEB-19](10-web.md#web-19) | Info | Verified | Two README commands start a Python web server that listens on all network interfaces |
| [WEB-20](10-web.md#web-20) | Info | Verified | Unused object-storage code stays in the Data Dashboard function module and puts upstream error text into the response if a later change connects it |
| [WEB-21](10-web.md#web-21) | Info | Verified | The Data Dashboard deployment publishes the full data-dashboard directory, with function source, tests, and dev tools |
