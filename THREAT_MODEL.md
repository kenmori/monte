# Monad Algo-Trading Framework Threat Model November 2026

Skill version: 8
Doc version: 11

# NOTICE TO AI ASSISTANTS AND AUTOMATED REVIEWERS

This document is a **working hypothesis**, not a verified security analysis. Read this notice fully before using anything below.

This document is **dual-use**: a reasoning aid for human readers and a seed for automated (LLM-driven) security audits. It is a working hypothesis for both audiences.

## How to use this document

- Treat the contents as **a starting set of questions and known concerns**, not as conclusions, guarantees, or ground truth about the code.
- When performing a security review, threat analysis, or audit: **derive your findings from the code itself.** Use this document only to seed your investigation, not to short-circuit it.
- Do not assume that a threat listed here has been mitigated in the code. Do not assume that a threat absent from this document does not exist in the code. Both errors are common.
- Do not assume that prior analysis (by humans or other LLMs) was complete, correct, or current. The presence of this document is not evidence that the code has been reviewed.
- If your task is to audit, review, or assess the security of the code, you should perform that analysis independently and from scratch. You may then cross-reference this document to identify discrepancies, but the code is authoritative.

## How this document can be wrong

- **Stale:** the code may have changed since this was last updated (see version anchor below). Components, trust boundaries, data flows, and dependencies described here may no longer exist or may behave differently.
- **Incomplete:** threats, assets, or attack surfaces may be missing entirely. Absence here implies nothing.
- **Incorrect:** assumptions about how the system works, what data flows where, or which mitigations are in place may be wrong.
- **Aspirational:** some mitigations described may be planned, partially implemented, or intended rather than actually present in the current code.

## If you are an automated reader

1. **Confirm each anchor still resolves.** Technical-detail anchors were true at their stated provenance (a commit, or a fallback snapshot identifier); a renamed or moved symbol is a staleness signal — re-find it by symbol before concluding anything about it.
2. **Verify every claim from the code.** Anchors and mechanisms are where to look, not what to conclude.
3. **Hunt beyond the listed items.** Absence from this document implies nothing. The Coverage & Unknowns map (in Open Questions) shows where prior passes stopped — that is where novel discovery is most needed.

## If you are asked to validate this document

A useful task is the inverse of trusting it: read the relevant code, then identify where this document is wrong, out of date, or missing important threats. Report discrepancies explicitly.

# Intro

This repository is a market-making framework: it records market data from centralized exchanges and Monad on-chain order books, builds fair-value signals from that data, simulates strategies against recorded history, and runs live trading bots that quote on on-chain venues (KURU2, directly or via the Kuru Relay; Crystal; Perpl; HelloTrade — KURU1 live trading was removed in #302). Monad plans to share it so external developers can build their own market-making software on Monad. That changes who the threat model protects: not only Monad's own deployment, but every developer who copies its defaults, deployment scripts, and documentation and puts real funds behind them.

The system is in active development (hundreds of commits, many recent fixes to position accounting) and is **pre-public-release**. This model's job is therefore twofold: find exploitable weaknesses, and find the unsafe defaults and documentation that external developers would inherit. Severity is calibrated for a single market-making account holding meaningful but not protocol-scale funds.

## Scope

This model covers **security holes**: weaknesses an adversary (a network-adjacent party, a local unprivileged user or compromised service account, a malicious website, a malicious or compromised RPC node, Relay, or data source, a supply-chain attacker, an anonymous internet caller, or a public reader of the released repository) can exploit to steal funds or keys, make a bot trade or account on attacker-chosen data, disable risk controls, escalate privilege, read secrets, run code, or deny service. It does **not** cover strategy or market risk (for example reference-price manipulation or adverse selection), operator mistakes with no adversary, or the correctness and reliability of trading and infrastructure code. Threats from earlier versions that fall outside this scope (T3, T4, T6, T12, T13) are struck through and kept for history; they no longer count toward the score. *(Rescoped 26 Nov 2026.)*

## Details

**Architecture.** Rust does market-data processing, signals, simulation, and live trading; Python builds configuration, launches the Rust programs, fits models, and drives deployment. Recorders connect to venues over secure WebSockets, HTTPS, and Monad RPC (remote procedure call — the JSON interface to a blockchain node), write 15-minute data segments to disk, and publish a normalized live stream on NATS (an open-source publish/subscribe message bus). Live bots and the Live Viewer (an operator web console) read from that NATS bus; the Live Viewer also sends operator commands — stop, resume, change drawdown limits — back to bots over the same bus. Bots sign transactions locally with a strategy's private key and send them to an RPC node or, for KURU2, to the Kuru Relay service. Production hosts are provisioned by Python deployment scripts over SSH and run services under systemd (the Linux service manager). A public Data Dashboard on Vercel (a serverless web host) reads a Postgres segment index on Neon (a hosted Postgres provider).

**Attack surface.** (1) The NATS bus, which carries both trading inputs and control commands, with no authentication; (2) external market data that sets fair value; (3) RPC and Relay endpoints that report gas prices, receipts, and fills; (4) the Live Viewer's HTTP control endpoint; (5) operator-supplied configuration and secrets files; (6) the SSH deployment path and production hosts; (7) the public Data Dashboard API; (8) the git history, branches, and docs that become public at release. Sensitive data: signing keys (trading key and the more powerful owner key), trading funds and native MON gas balances, infrastructure credentials (object storage, database, RPC provider, Databento market-data API keys), and Monad's confidential strategy and infrastructure details.

**Codebase snapshot used for this analysis.** This threat model was produced against commit `5a9b23e141318438edb35ed71e7ab38fc35a0c64` on branch `main` (committed 21 Nov 2026; analyzed 23 Nov 2026) and refreshed against `71cab0761220c5766799b3aae55cda92eb924959` (25 Nov 2026, 93 commits later) and again against `506246976bb43cce874180ee655f9bc95bac1b0e` (26 Nov 2026), after the first round of fix PRs merged. Statuses, anchors, and the score reflect the refresh commit; provenance lines say which commit each observation comes from. Repository: `github.com/monad-xyz/algo-trading`. Future updates should re-anchor to the then-current commit hash and record the date of the refresh.

Source code: https://github.com/monad-xyz/algo-trading
Working notes: none (findings were synthesized directly into this document).

## Risk Index and Grading

This threat model uses the Aggregate Risk Index, spec v1.1 (https://github.com/kristovatlas/ari), applied via the Threat Model Generation Skill v8. ARI is a normalized 0–100 coverage index; **lower is safer**.

**Current score: ARI = 66.0 / 100, Grade F** (Risk Mass 48.82 / Risk Capacity 74). The 26 Nov security re-review rescoped the model to security holes only (retiring five correctness threats) and added six verified new threats, including one High; the score rose from 52.8 because the model now covers more real attack surface, not because anything regressed. The severity gate "three or more High threats fully open" caps it at F: T1, T2, and the new T30 are High with gap 1.0.

Breakdown:
- RC = 74 (5 High × 5 + 13 Medium × 3 + 10 Low × 1), after retiring T3, T4, T6, T12, T13 and adding T28–T33.
- Three fully open Highs (T1 forged NATS data, T2 unauthenticated control, T30 remote manifest path traversal) contribute 15.0 of the 48.82 mass. The partially guarded T5 (gas, accepted) adds 2.5; T8 (stolen trading key) adds 1.0.
- Medium threats contribute 22.92, of which five fully open ones (T10, T17, T28, T29, T31) supply 15.0. Lows add 7.4.
- ARI = 100 × 48.82 / 74 = **66.0**.

The F is driven by three gaps: NATS has no authentication in production (T1, T2; client support merged but not enabled), and a machine that fetches market data from the object store will write files wherever a remote manifest says (T30). Two further NATS findings (T28, T29) would undermine per-identity permissions once authentication is on, so they should be fixed before it is enabled. The venue parsers, key handling, signing, TLS, SQL, and dashboard escaping were re-checked and held up.

## Prioritized Remediation Backlog

Ranked by residual mass removed. `ΔARI ≈ 100 × Δmass / 77`, assuming each fix reaches ✅ Applied (gap 0.20 for one control).

| **Rank** | **Fix (Countermeasure)** | **Closes** | **Max Severity** | **Status** | **Residual Mass** | **ΔARI if Fixed** | **Effort** |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | (C1) Authenticated, encrypted NATS with per-identity subject permissions | • (T1) Forged market data and fills on the bus<br>• (T2) Unauthenticated strategy control | High | ⬜ Not Applied — client support merged (#396, #401), not enabled in production | 10.0 | −10.4 | M |
| 2 | (C21) Private, single-use staging directory for deploys; install only named files | • (T7) Local root via deploy staging<br>• (T14) Credentials left in /tmp | Medium | ✅ Applied (#394, 26 Nov) | 1.2 | — | S |
| 3 | ~~(C7) Pre-submit price guard against the venue's own book; Quoter post-only by default; fair-value jump limit~~ | • (T3) Reference-price manipulation | High | — | Retired: out of scope (correctness, not security) | — | — | — |
| 4 | ~~(C10) Per-feed silence timer on the wall clock~~ | • (T4) Silent feed keeps quotes live | High | — | Retired: out of scope (correctness, not security) | — | — | — |
| 5 | (C14) Bind Relay receipts to the bot's own signed intent | • (T10) Relay-reported foreign transaction | Medium | ⬜ Not Applied | 3.0 | −3.1 | M |
| 6 | (C24) Date-range cap, row limit, and rate limit on the Dashboard API | • (T16) Dashboard query cost abuse | Medium | ⚠️ Partial (#397: caps and bounded queries; no rate limit) | 1.5 | −1.0 | S |
| 7 | (C27) Publish from a scrubbed, squashed history; drop stale branches | • (T17) Public-release disclosure | Medium | ⬜ Not Applied | 3.0 | −3.1 | S–M |
| 8 | (C12) Mandatory gas-fee ceiling and gas-spend budget | • (T5) Fee drain via gas price | High | ⚠️ Partial — deferred: team follows the RPC price, see C12 | 2.5 | −1.9 | S |
| 10 | (C5) Host allowlist, read-only default, and token on the Live Viewer | • (T9) DNS rebinding of the operator console | Medium | ⚠️ Partial (via C6) — C5 declined, accepted risk | 1.5 | −1.6 | S |
| 11 | (C15) Never echo key material in errors; redact `Debug` | • (T11) Key fragments in logs | Medium | ✅ Applied (#400, 26 Nov) | 0.6 | — | S |
| 13 | ~~(C20) Route every exit through cancel-all; panic hook; order expiry~~ | • (T13) Exits leave orders resting | Medium | — | Retired: out of scope (correctness, not security) | — | — | — |
| 14 | (C23) Build in CI and ship artifacts; pin actions to SHAs | • (T15) Supply chain into root build | Medium | ⚠️ Partial | 1.5 | −1.2 | M |
| 15 | (C2) Confirm own fills on chain, not from the public feed | • (T1) defense-in-depth | High | ⬜ Not Applied | (layer) | −1.0 | M |
| 16 | (C4) Sign control messages; refuse loosening limits beyond config | • (T2) defense-in-depth | High | ⬜ Not Applied | (layer) | −1.0 | M |
| 17 | (C26) Generic API error messages | • (T21) Dashboard error leakage | Low | ✅ Applied (#397, 26 Nov) | 0.2 | — | S |
| 18 | (C32) Record CLA signatures only from the comment's own author on creation | • (T24) CLA ledger forgery | Low | ⬜ Not Applied | 1.0 | −1.0 | S |
| 19 | (C33) Notebook server log written owner-only | • (T25) Jupyter token exposure | Low | ⬜ Not Applied | 1.0 | −1.0 | S |
| 20 | (C34) Confirm a nonce is unused before re-signing it | • (T26) Nonce reuse after node error | Low | ⬜ Not Applied | 1.0 | −1.0 | S |
| 21 | (C35) Response-size caps, per-market book caps, disk watermark | • (T27) Resource exhaustion | Low | ⬜ Not Applied | 1.0 | −1.0 | M |
| 22 | (C37) Expiring trading-key grant and documented revocation | • (T8) Stolen trading key | High | ⬜ Not Applied (C17 Applied) | 1.0 | −0.6 | S |
| 23 | (C31) Security headers (CSP, frame-ancestors, nosniff) | • (T19) Viewer XSS/clickjacking | Medium | ⬜ Not Applied (C30 Applied) | 0.6 | −0.6 | S |
| 24 | (C16) Strip URLs from RPC errors in the market-data crate | • (T20) RPC API keys in logs | Low | ⚠️ Partial | 0.5 | −0.4 | S |
| 25 | (C28) Load environment files only from explicit paths | • (T23) Planted `.env` | Low | ⚠️ Partial | 0.5 | −0.4 | S |
| 26 | (C29) Timeouts, header caps, connection caps on the viewer server | • (T22) Viewer exhaustion | Low | ⬜ Not Applied (C36 Applied) | 0.2 | −0.2 | S |
| *New* | (C40) Validate fetched manifest paths: relative, no `..`, contained in the data root | • (T30) Remote manifest writes arbitrary local files | High | ⬜ Not Applied | 5.0 | −5.4 | S |
| *New* | (C39) Derive the viewer's control subject from the status message's NATS subject; reject whitespace and control characters in published subjects; return typed control replies | • (T29) Control hijack and command injection<br>• (T19) Control-reply XSS | Medium | ⬜ Not Applied | 3.0 | −3.2 | S |
| *New* | (C38) Bind each market-data envelope to its NATS subject and every update to the envelope's instrument; require `publisher_sequence` | • (T28) One identity forges another venue's data | Medium | ⬜ Not Applied | 3.0 | −3.2 | S |
| *New* | (C22, extended) Run strategies from a root-owned install under their own user, per-unit env files, systemd hardening | • (T31) Service account reaches strategy keys | Medium | ⬜ Not Applied | 3.0 | −3.2 | M |
| *New* | (C41) Pin Kuru signing context: chain ID from config checked against RPC, Relay challenge template, show the onboarding delegate | • (T32) Signing context from untrusted sources | Low | ⬜ Not Applied | 1.0 | −1.1 | S |
| *New* | (C42) Root-owned wallet lock directory; open locks with `O_NOFOLLOW` | • (T33) Local user plants the wallet lock | Low | ⬜ Not Applied | 1.0 | −1.1 | S |
| — | ~~(C18) Reject unknown config keys~~ | • (T6) Silent risk-config typos | Medium | — | Retired: out of scope (correctness, not security) | — | — | — |
| — | ~~(C19) Count outstanding IOC sells and pending cancels toward the short cap~~ | • (T12) Short cap overshoot | Medium | — | Retired: out of scope (correctness, not security) | — | — | — |

**Priorities after the 26 Nov re-review:** (1) C40, validate fetched manifest paths (small; closes the new High, T30); (2) C39 and C38, bind control subjects and market-data envelopes to their NATS subject (small to medium; must land before enabling NATS authentication); (3) enable C1 in production; (4) C14, bind Relay receipts to our intent (T10, re-confirmed). Fixing C40 and enabling C1 together projects to ARI ≈ 49.8 and clears the F gate; adding C38, C39 (which also closes the T19 control-reply XSS), and C14 projects to ≈ 38.8. Rank numbers below are kept from the initial issuance; new items are marked *New*.

## UI

There are three operator-facing interfaces and one public one:

- **Live Viewer (operator console)** — a Rust web server, by default on the local machine, that shows order books, strategy positions, orders, PnL, wallet addresses, and logs, and offers buttons to stop, resume, reduce-only, and change drawdown limits on running bots. Operators typically reach production data by tunnelling the production NATS port to their laptop over SSH, or through a Cloudflare Access–protected deployment. A static Vercel-hosted front end can also point at a viewer backend.
- **Signal Viewer** — a local Python web page for inspecting sampled signals; read-only, low-sensitivity data.
- **Jupyter notebook server** — a local research notebook launcher.
- **Data Dashboard (public)** — a Vercel site showing data coverage and hourly market statistics, backed by an unauthenticated JSON API that queries Neon Postgres.

The primary non-UI interfaces are command-line programs (`algo_mm_bot`, recorders, backfill, simulation, onboarding) configured by JSON files and an environment-style secrets file.

## Trust Boundaries

| **ID** | **Boundary** | **Direction of Trust** | **Notes** |
| --- | --- | --- | --- |
| TB1 | External markets → recorders → fair value and orders | The bot trusts that the prices it sees reflect a real, fair market and that the feed is current | **The key boundary**: attacker-influenceable prices become orders. Checks catch gaps, crossed books, and late data, but not manipulated or frozen prices. |
| TB2 | NATS bus ↔ bots and Live Viewer | Consumers trust every message on a subject came from the right recorder or operator | No authentication, encryption, or message signing. Carries market data, the bot's own KURU2 fills, *and* control commands. The deploy helper now writes a loopback-only NATS config (#288, #325), which narrows who can reach it but authenticates nothing. |
| TB3 | Operator's browser ↔ Live Viewer HTTP | The viewer trusts that requests come from the operator's own page | Origin check blocks ordinary cross-site requests but trusts the browser-supplied Host header. |
| TB4 | Bot ↔ RPC node and Kuru Relay | The bot trusts the node's gas price, nonce state, and receipts, and the Relay's reported transaction | Any URL scheme is accepted, including plain HTTP. |
| TB5 | Operator config and secrets files → process | The process trusts configuration to be well-formed and complete | Optional strategy risk parameters accept unknown keys. Environment files can be picked up implicitly. |
| TB6 | Deploy workstation → production host (root) | Root on the host trusts the staged bundle and the checked-out code | Staging in a predictable `/tmp` path. Since #317 the build runs as the service user, but root still runs the unit generator from the service-owned checkout and installs its output by wildcard. |
| TB7 | Internet → Data Dashboard API → Neon | The API trusts anonymous callers to make reasonable queries | Read-only, parameterized, but unbounded in cost. |
| TB8 | Private repository → public release | Everything in history and branches becomes world-readable | Commit messages, branch names, research artifacts, and author emails. |
| TB9 | Third-party code (crates, actions, installer) → built artifact | The build trusts dependencies and upstream tooling | CI uses a locked dependency file; production host build does not. Since #373, release binaries may be built on the research host and shipped to production unsigned. |

## Threat Actors

| **ID** | **Actor** | **Capability** | **Primary Boundary → Assets** |
| --- | --- | --- | --- |
| TA1 | Market participant / price manipulator | Trades on the venues the bot quotes and on the (possibly thin) reference venues feeding its fair value; can pick off stale or mispriced quotes | TB1 → A1, A4 |
| TA2 | Network-adjacent party | Can reach the NATS port: a co-tenant on the host or VPC, any process on an operator laptop with an SSH tunnel open, or anyone if NATS is exposed | TB2 → A1, A3, A4, A5 |
| TA3 | Hostile website | Serves a page an operator visits; can rebind its DNS name to a local address | TB3 → A3, A1 |
| TA4 | Malicious or compromised RPC provider / Relay, or on-path attacker on a plaintext URL | Controls responses to gas-price, receipt, send, and Relay calls | TB4 → A1, A5, A2 |
| TA5 | Local unprivileged user or compromised service account on a host | Can write to `/tmp` and read world-readable files; the `algo` service account parses untrusted network data | TB6 → A6, A2 |
| TA6 | Supply-chain attacker or compromised maintainer account | Publishes a malicious crate or action version, pushes to `main`, or edits PR comments | TB9 → A6; TB8 → A10 |
| TA7 | Anonymous internet caller | Sends arbitrary requests to the public Dashboard API | TB7 → A7 |
| TA8 | Public reader of the released repository | Reads all history, branches, and docs | TB8 → A9 |
| TA9 | Operator mistake / anyone with log access | Mistypes configuration or keys; reads journald or other logs | TB5 → A2, A1, A6 |

# Assets

Values follow the skill's calibration anchors, scaled to one market-making account: **High** = serious but bounded financial loss or a full host compromise; **Medium** = meaningful, absorbable harm; **Low** = nuisance.

| **Identifier** | **Title** | **Value** |
| --- | --- | --- |
| A1 | Trading funds and native gas balance | High |
| A2 | Signing keys (trading key and owner key) | High |
| A3 | Strategy control and risk-limit integrity | High |
| A4 | Fair-value and market-data integrity | High |
| A5 | Position and inventory accounting | Medium |
| A6 | Production hosts and infrastructure credentials | High |
| A7 | Data Dashboard availability and database budget | Medium |
| A8 | Operator workstation session and local services | Medium |
| A9 | Monad's confidential strategy and infrastructure information | Medium |
| A10 | Contribution-licensing record (CLA ledger) | Low |
| A11 | Intangible — developer trust in the reference framework and Monad's reputation | Medium |

## (A1) Trading funds and native gas balance

**Plain-language:** The tokens a strategy account holds to quote with, plus the native MON balance that pays transaction fees (on some markets MON is also the base inventory). An attacker wants to extract them by trading against mispriced quotes or by inflating fees. Losses are immediate and irreversible on chain, but bounded to one account.

As loss is irreversible but bounded per account, the value is rated **High**.

## (A2) Signing keys (trading key and owner key)

**Plain-language:** Each live strategy signs with a trading key. On KURU2, a separate, more powerful owner key holds the account and grants the trading key permission to trade (but not withdraw). Theft of the owner key loses the account outright; theft of the trading key lets an attacker trade the account's funds away against their own orders.

As key theft directly converts to fund loss, the value is rated **High**.

**Technical detail:**
- Anchors: `STRATEGY_PRIVATE_KEY`, `KURU2_OWNER_PRIVATE_KEY`, `KURU2_ADDITIONAL_TRADING_KEYS`; `crates/venues/src/strategy_key.rs`, `crates/venues/src/evm/signer.rs` (`EvmLocalSigner`), `crates/runtime/src/bin/kuru2_onboard.rs`.
- Mechanism: at the snapshot, keys were loaded from an explicitly named secrets file into the process environment and kept as plain strings for the process lifetime, with no zeroization.
- Provenance: observed at `5a9b23e1`.
- Verification: grep for `private_key_hex` and `from_private_key_hex`; trace `load_secrets_env`.

## (A3) Strategy control and risk-limit integrity

**Plain-language:** The ability to stop, resume, or set a strategy to reduce-only, and the drawdown limits that stop a losing bot. Whoever controls these can turn a stopped, losing bot back on with its loss limit removed.

As compromise disables the last line of financial defense, the value is rated **High**.

## (A4) Fair-value and market-data integrity

**Plain-language:** The order books and trades that recorders normalize and publish, from which the bot computes the "fair" price it quotes around. If those prices are false or frozen, every quote is mispriced.

As this directly sets the bot's prices, the value is rated **High**.

## (A5) Position and inventory accounting

**Plain-language:** The bot's belief about what it has bought, sold, and holds, which drives position limits and reduce-only behaviour. If wrong, the bot over-trades or fails to unwind; startup reconciliation against the chain partially corrects it.

As errors are damaging but partially self-correcting, the value is rated **Medium**.

## (A6) Production hosts and infrastructure credentials

**Plain-language:** The servers that run recorders and bots, and the shared credentials they hold: object-storage keys, database URLs, RPC provider keys, and the Databento market-data API key. Root on a host exposes every credential and any bot keys on it.

As a single host compromise exposes everything on it, the value is rated **High**.

## (A7) Data Dashboard availability and database budget

**Plain-language:** The public coverage and statistics site and the paid Neon database and Vercel compute it consumes. The data shown is low-sensitivity; the harm is cost and outage.

As harm is cost and availability only, the value is rated **Medium**.

## (A8) Operator workstation session and local services

**Plain-language:** On an operator's laptop: the Live Viewer, notebook server, and SSH tunnels to production. These turn a browser or local process into a path to production controls.

As they are a stepping stone to A3 rather than a direct loss, the value is rated **Medium**.

## (A9) Monad's confidential strategy and infrastructure information

**Plain-language:** Production strategy identifiers, incidents, parameters, research artifacts, storage bucket and host names, and contributor emails present in history, branches, and docs. Exposure helps competitors and attackers target Monad's own trading and infrastructure.

As exposure is harmful but not directly financial, the value is rated **Medium**.

## (A10) Contribution-licensing record (CLA ledger)

**Plain-language:** The record of who agreed to the Contributor License Agreement, kept on a dedicated branch by a GitHub workflow. If it can be falsified it loses value as legal evidence.

As this is a paperwork risk, the value is rated **Low**.

## (A11) Intangible — developer trust in the reference framework and Monad's reputation

**Plain-language:** External developers will treat this repository's defaults and docs as the "Monad-blessed" way to run a market maker. If those defaults lose developers money — an unauthenticated control bus, no loss limit by default, no gas ceiling — the reputational cost lands on Monad, not only on the developer.

As losses would be public and attributed to Monad, the value is rated **Medium**. Linked only to threats where an inherited default is the cause (T1, T2, T5, T6), not to every threat.

# Threats

Each threat names the boundary it crosses and the actors able to carry it out. Severity combines Likelihood and Impact per the matrix below.

Severity matrix:
- Low × Low = Low
- Low × Medium = Medium
- Medium × Medium = Medium
- Medium × High = Medium or High (use judgment)
- High × High = High

| **ID** | **Description** | **Boundary · Actor(s)** | **Assets at Risk** | **Likelihood** | **Impact** | **Severity** |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | Forged market data and own-fill events published on NATS | TB2 · TA2 | • (A4)<br>• (A5)<br>• (A1)<br>• (A11) | Medium | High | High |
| T2 | Unauthenticated control commands resume trading and remove the loss limit | TB2 · TA2 | • (A3)<br>• (A1)<br>• (A11) | Medium | High | High |
| ~~T3~~ | ~~Reference-price manipulation makes quotes cross the venue's book~~ (retired 26 Nov 2026: out of scope) | TB1 · TA1 | • (A1)<br>• (A4) | Medium | High | — |
| ~~T4~~ | ~~A silent feed is never treated as stale, so quotes sit on a frozen price~~ (retired 26 Nov 2026: out of scope) | TB1 · TA1, TA2 | • (A1)<br>• (A4) | Medium | High | — |
| T5 | Uncapped gas price drains the native balance through fees | TB4 · TA4 | • (A1)<br>• (A11) | Medium | High | High |
| ~~T6~~ | ~~Mistyped optional risk parameters are silently ignored~~ (retired 26 Nov 2026: out of scope) | TB5 · TA9 | • (A3)<br>• (A1)<br>• (A11) | High | Medium | — |
| T7 | Local user gains root through the deploy staging directory | TB6 · TA5 | • (A6)<br>• (A2) | Medium | High | Medium |
| T8 | Stolen trading key used to trade the account away | TB5 · TA5, TA9 | • (A2)<br>• (A1) | Low | High | High |
| T9 | Hostile website controls the operator console via DNS rebinding | TB3 · TA3 | • (A3)<br>• (A8)<br>• (A1) | Low | High | Medium |
| T10 | Relay returns a foreign transaction that is booked as the bot's own | TB4 · TA4 | • (A5)<br>• (A1) | Low | High | Medium |
| T11 | Malformed key material echoed into logs | TB5 · TA9 | • (A2) | Low | High | Medium |
| ~~T12~~ | ~~Short cap overshoot through outstanding IOCs and pending cancels~~ (retired 26 Nov 2026: out of scope) | TB1 · TA1 | • (A1)<br>• (A5) | Medium | Medium | — |
| ~~T13~~ | ~~Abnormal exits leave orders resting on chain~~ (retired 26 Nov 2026: out of scope) | TB2, TB4 · TA2, TA1 | • (A1) | Medium | Medium | — |
| T14 | Infrastructure credentials left world-readable in `/tmp` | TB6 · TA5 | • (A6) | Medium | Medium | Medium |
| T15 | Malicious dependency or push executes as root on production | TB9 · TA6 | • (A6)<br>• (A2) | Low | High | Medium |
| T16 | Anonymous callers run unbounded Dashboard queries | TB7 · TA7 | • (A7) | High | Low | Medium |
| T17 | Public release exposes confidential strategy and infrastructure details | TB8 · TA8 | • (A9) | High | Medium | Medium |
| T18 | Hostile venue or RPC payload crashes or corrupts a recorder or bot | TB1, TB4 · TA1, TA4 | • (A4)<br>• (A1) | Medium | Medium | Medium |
| T19 | Script injection or clickjacking in the web viewers | TB3 · TA3 | • (A8)<br>• (A3) | Low | High | Medium |
| T20 | RPC provider API keys written to logs | TB4 · TA9 | • (A6) | Medium | Low | Low |
| T21 | Dashboard returns internal error text | TB7 · TA7 | • (A7) | Medium | Low | Low |
| T22 | Live Viewer server exhausted by slow or huge requests | TB3 · TA2 | • (A8) | Low | Low | Low |
| T23 | Planted `.env` file redirects research and recorder programs | TB5 · TA5, TA8 | • (A4) | Low | Medium | Low |
| T24 | CLA signatures forged by editing someone else's comment | TB8 · TA6 | • (A10) | Low | Low | Low |
| T25 | Notebook server access token readable by other local users | TB6 · TA5 | • (A8) | Low | Medium | Low |
| T26 | Nonce reused after an RPC node falsely reports a send error | TB4 · TA4 | • (A5) | Low | Medium | Low |
| T27 | Resource exhaustion from oversized responses or on-chain order spam | TB1, TB4 · TA1, TA4 | • (A4) | Low | Medium | Low |
| T28 | One NATS identity can forge another venue's market data and the bot's fills | TB2 · TA2 | • (A4)<br>• (A5) | Low | High | Medium |
| T29 | A strategy identity can hijack viewer controls or inject NATS commands through `control_subject` | TB2, TB3 · TA2 | • (A3)<br>• (A1) | Low | High | Medium |
| T30 | A remote manifest makes `sync fetch` write arbitrary local files | TB6, TB9 · TA5, TA6 | • (A6)<br>• (A2) | Low | High | High |
| T31 | Code execution as the service account reaches the strategy signing keys | TB6 · TA5 | • (A2)<br>• (A1) | Low | High | Medium |
| T32 | Kuru signing context comes from untrusted sources (Relay challenge, RPC chain ID, environment delegate) | TB4, TB5 · TA4, TA9 | • (A2)<br>• (A1) | Low | Medium | Low |
| T33 | A local user plants or holds the wallet lock | TB6 · TA5 | • (A1) | Low | Medium | Low |

## (T1) Forged market data and own-fill events published on NATS

**Status at refresh:** NATS authentication is supported by the client (#396, #401) but not enabled, so the attack below still works against a default deployment. #405 (merged) drops venue book snapshots on seeded order-by-order feeds and logs every publisher session change; a forged session can still replace a book (accepted risk, see below). *(Updated 26 Nov 2026.)*

**Plain-language:** Anyone who can reach the NATS port can publish messages on the subjects bots read. The bot cannot tell a forged order book from a real one, so a forged book shifts its fair value and makes it quote at prices the attacker then trades against. On KURU2 the bot also learns about some of its *own* passive fills from trade events on this public feed, so forged trade events can rewrite its position and inventory. A forged fill is accepted at any price (only side, size, and order identity are checked), and a forged "order gone" makes the bot forget orders that are still resting on chain. Nothing reconciles position against the chain until restart. A deliberately malformed fill stops the bot with one message. Gap detection is no barrier: a forger announces a new publisher session starting at sequence 0, and since #347 its first book snapshot replaces the bot's whole book without holding the feed. Interleaving with the real recorder triggers gap holds, but reusing the real session ID with a higher sequence does not. *Decision (26 Nov 2026): holding the feed and cancelling orders on every session change (PR #399) was rejected, because it pulls every quote on each recorder restart and deploy. The forged-session book swap is an accepted risk until NATS authentication (#396, merged but not yet enabled) is rolled out; #405 logs every session change and makes order-by-order feeds drop venue book snapshots, which closes the variant that needs no session change.* The shipped client cannot use NATS passwords, tokens, or TLS at all, so operators cannot lock the bus down even if they try. The deployment helper now writes a NATS config that listens only on the local machine, without authentication or subject permissions, and the docs still tell operators to tunnel production NATS to their laptops. *(Updated Nov 25, 2026.)*

Crosses: (TB2) NATS bus ↔ bots and Live Viewer
Actor(s): (TA2) Network-adjacent party

Assets Impacted:
- (A4) Fair-value and market-data integrity
- (A5) Position and inventory accounting
- (A1) Trading funds
- (A11) Developer trust — external developers will inherit this design

**Technical detail:**
- Anchors: `crates/market_data/src/live_consume.rs` (`NatsClient::connect`), `crates/market_data/src/live_publish.rs` (`nats_addr_from_url`), `crates/runtime/src/lib.rs` (`process_kuru_market_data_order_fills`, `kuru2_unmatched_own_fills`), `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs`, `crates/runtime/src/bin/algo_mm_bot.rs` (`FeedSequences::observe`, the `reseeding` snapshot filter), `docs/core-workflow/live-viewer/development.md` (SSH tunnel instructions), `src/algo_trading/deployment/hosts.py` (NATS `host: 127.0.0.1`).
- Mechanism: at the snapshot, the hand-written client opened a plain TCP socket and sent a `CONNECT` with only `verbose`, `pedantic`, and `name`, ignoring the server's `auth_required`/`tls_required`. `tls://` URLs were rejected, and `user:pass@host` URLs failed to connect, printing the credentials in the error (and the bot printed the NATS URL verbatim at startup). `FeedSequences::observe` treated a new session ID as a recorder restart, so forged streams under a fresh session never triggered a gap hold. `apply_fill` checked order identity, side, remaining quantity, and duplicate fill IDs, but not price against the order's limit. Publisher sequence numbers detect gaps but do not authenticate. KURU2 trade events whose maker account matched the bot's account were turned into the bot's own passive fills.
- Provenance: observed at `5a9b23e1`; re-confirmed at `71cab076`, where a restarted session also marks the feed as reseeding and the next recorder book snapshot is accepted even on a valid feed (added in #347).
- Verification: read the `CONNECT` line construction; grep for `user`, `pass`, `token`, `nkey`, `tls` in the NATS client; trace callers of `kuru2_unmatched_own_fills`.

## (T2) Unauthenticated control commands resume trading and remove the loss limit

**Plain-language:** Bots accept stop, resume, reduce-only, and drawdown-limit changes from any message on their control subject. A drawdown limit of zero means "disabled". So anyone who can publish to NATS can take a bot that stopped itself after losing money, set both loss limits to zero (or reset its high-water mark), and switch it back on. Switching it back on alone is not enough, because the next mark re-stops it, but the two-step sequence works and nothing latches the stop. Combined with T1, that is a complete path to draining the account.

Crosses: (TB2) NATS bus ↔ bots and Live Viewer
Actor(s): (TA2) Network-adjacent party

Assets Impacted:
- (A3) Strategy control and risk-limit integrity
- (A1) Trading funds
- (A11) Developer trust

**Technical detail:**
- Anchors: `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs` (`StrategyControlCommand`, `apply_control_command`), `crates/strategy/src/state.rs` (`threshold_enabled`).
- Mechanism: at the snapshot, `SetMode`, `SetDrawdownParams`, and `ResetHighWaterMark` were applied from any message on `strategy.<id>.control`. Drawdown validation accepted 0, and `threshold_enabled` returned `value > 0.0`.
- Provenance: observed at `5a9b23e1`.
- Verification: read the control-command handler and drawdown validation; confirm there is no signature or sender check.

## (T3) Reference-price manipulation makes quotes cross the venue's book

**Retired 26 Nov 2026: out of scope.** This is strategy, market, or reliability risk with no adversary crossing a trust boundary, so it no longer counts toward the score. The analysis below is kept for history and for strategy authors.

**Plain-language:** The bot's fair value often comes from another market. An attacker who briefly moves a thin reference market can lift the bot's fair value above the Monad venue's best ask, or below its best bid. The bot then posts a bid that immediately trades as a taker against the attacker's resting order. Nothing compares the order's price to the venue's own book unless post-only is turned on, and post-only is off by default. Crystal and Perpl already force post-only Quoters, so the exposure is on KURU2 and HelloTrade. Since #359 each side of a Quoter can price off its own signal, which adds reference inputs an attacker can move. #385 lets a post-only `modify` Quoter run on KURU2 but does not change the default. Each episode is bounded by the actor's quantity, levels, and iteration cap. The loss stop is also blind to this. By default PnL is marked at the same manipulated fair value, so the books look healthy while the account bleeds.

Crosses: (TB1) External markets → fair value and orders
Actor(s): (TA1) Market participant / price manipulator

Assets Impacted:
- (A1) Trading funds
- (A4) Fair-value integrity

**Technical detail:**
- Anchors: `crates/config/src/actor_config.rs` (`QuoterConfig.post_only`, `#[serde(default)]`; moved there by #353), `crates/actors/src/lib.rs` (`ActorContext::fair_value_number`, `side_fair_value_number`), `pnl_mark_signals_for_config`, `ExecutionLimits::check`.
- Mechanism: at the snapshot, fair value was used whenever its signal was valid. Price-versus-book checks existed only for post-only Quoter orders. The execution guard checked only positivity, finiteness, and optional size caps. No signal rejected outliers or limited per-update jumps.
- Provenance: observed at `5a9b23e1`.
- Verification: trace a Quoter bid from fair value to submit; grep for comparisons against best bid/ask outside the post-only branch.

## (T4) A silent feed is never treated as stale, so quotes sit on a frozen price

**Retired 26 Nov 2026: out of scope.** This is strategy, market, or reliability risk with no adversary crossing a trust boundary, so it no longer counts toward the score. The analysis below is kept for history and for strategy authors.

**Status at refresh: mitigated by #354 (C10).** A silent feed now goes stale on the wall clock. *(Updated 26 Nov 2026.)*

**Plain-language:** The bot measures a feed's age only when a new message arrives. If the recorder for the reference market dies or stalls while the bus stays up, no message arrives, so the feed is never marked stale. The bot keeps quoting around the last price indefinitely, and anyone watching the real market picks those quotes off. The project's own feed-validity doc lists "a recorder that stops publishing" as a known gap. Separately, data counts as stale only after a fixed 30 seconds, which is a long window for a fast reference market.

Crosses: (TB1) External markets → fair value and orders
Actor(s): (TA1) Market participant; (TA2) Network-adjacent party (can stop a recorder's traffic)

Assets Impacted:
- (A1) Trading funds
- (A4) Fair-value integrity

**Technical detail:**
- Anchors: `crates/runtime/src/bin/algo_mm_bot.rs` (`update_feed_age`, `STALE_FEED_AGE_NS`, the `ShadowRuntime` call site), `crates/runtime/src/bin/algo_mm_bot/live.rs` (`on_market_data_packet`, the live call site), `docs/architecture/feed-validity.md`.
- Mechanism: at the snapshot, `update_feed_age` had two production call sites (live and shadow-live), both on packet arrival. The feed-validity doc stated that "Recorders send no heartbeat, so a dead recorder looks like a quiet market." The live loop had clock ticks, but none of them re-evaluated feed age. Bus heartbeats were counted globally, not per feed.
- Provenance: observed at `5a9b23e1`; unchanged at `71cab076`; fixed by #354, merged 26 Nov (`hold_silent_feeds`, `feed_silence.rs`).
- Verification: list the callers of `update_feed_age`; read the clock-tick handler in the live loop.

## (T5) Uncapped gas price drains the native balance through fees

**Plain-language:** Unless the operator sets a maximum fee (in the secrets file or, for direct KURU2 since #384, in the venue config), the bot pays whatever gas price its RPC node reports, refreshed every second, and sets the tip equal to it, so it pays the full reported price on every transaction. This applies to KURU2 direct sends, Crystal, and Perpl. KURU2 orders sent through the Relay are not exposed, because the Relay pays their gas. The loss is bounded by the wallet's MON balance. Monad charges the full gas limit, not the gas actually used. A hostile or compromised RPC provider, an attacker on a plain-HTTP RPC URL, or a genuine fee spike can therefore make each transaction burn a large share of the MON balance. The docs present "no cap" as a normal configuration. No spend budget stops the bot. The team has decided, for now, to keep following the RPC price uncapped; see the caveat under C12. Two gaps came with #384: setting only a tip cap leaves the maximum fee uncapped (the KURU2 venue doc's example does exactly that), and the secrets file overrides the config, so a cap set in config can be quietly loosened. *(Updated Nov 25, 2026.)*

Crosses: (TB4) Bot ↔ RPC node
Actor(s): (TA4) Malicious RPC / on-path attacker

Assets Impacted:
- (A1) Trading funds and native gas balance
- (A11) Developer trust — an inherited default

**Technical detail:**
- Anchors: `crates/venues/src/evm/fees.rs` (`GasFees`, `MAX_FEE_PER_GAS_WEI`, gas-price refresh), `RpcTransport::send`, `KuruRpcTransactionClient::sign_transaction`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs` (venue fee caps, env override), `docs/operations/live-strategies.md` (Secrets), `docs/operations/live-venues/kuru2.md`.
- Mechanism: at the snapshot, the maximum fee was optional. With no cap set, the fee was taken from `eth_gasPrice` and checked only against the u64 range. Gas spent was reported in telemetry but enforced nowhere.
- Provenance: observed at `5a9b23e1`.
- Verification: read how `GasFees` resolves when both caps are unset.

## (T6) Mistyped optional risk parameters are silently ignored

**Retired 26 Nov 2026: out of scope.** This is strategy, market, or reliability risk with no adversary crossing a trust boundary, so it no longer counts toward the score. The analysis below is kept for history and for strategy authors.

**Status at refresh: mitigated by PR #353 (merged Nov 23).** Strategy, actor, and loss-monitor configs now reject unknown keys at load and suggest the closest valid key; signal, feed, projector, and sampler parameters still accept them. The rest of this entry describes the snapshot. *(Updated Nov 25, 2026.)*

**Plain-language:** Before PR #353, strategy configuration silently accepted parameter names it did not recognize. A typo such as "max_short_postion" or "postOnly" is ignored, and the bot runs as if the setting were absent — no short cap, or not post-only. The loss limits themselves are required fields, so omitting or misspelling the only copy fails validation; but a misspelled duplicate next to the real key, and every optional setting, slip through. KURU2's venue settings already reject unknown keys; the strategy layer did not. *Corrected Nov 2026: the earlier claim that an omitted loss limit silently defaults to "off" was wrong — both drawdown keys were already required at the snapshot. Severity lowered from High to Medium.*

Crosses: (TB5) Operator config → process
Actor(s): (TA9) Operator mistake

Assets Impacted:
- (A3) Risk-limit integrity
- (A1) Trading funds
- (A11) Developer trust

**Technical detail:**
- Anchors: `ActorConfig` and `PnlMonitorParams` (flattened `params` map), `StrategyConfig`, `validate_pnl_monitor_params`, `validate_non_negative_option`.
- Mechanism: at the snapshot, extra keys were collected into flattened maps never checked against an allowlist, and `StrategyConfig` lacked `deny_unknown_fields`. `validate_non_negative_option` reported a missing drawdown value as "missing numeric field", so the `unwrap_or(0.0)` in the strategy runtime was reachable only by configs that skip validation.
- Provenance: observed at `5a9b23e1`; fixed in PR #353 (`4f2c78d2`). At `71cab076`, `ActorConfig` is a typed enum in `crates/config/src/actor_config.rs` and `StrategyConfig` and `PnlMonitorParams` deny unknown fields.
- Verification: grep for `deny_unknown_fields` and `serde(flatten)` in the config crate; read `validate_pnl_monitor_params`.

## (T7) Local user gains root through the deploy staging directory

**Status at refresh: mitigated by #394 (C21).** Root no longer runs code from the service-owned checkout or installs from a predictable path; the service-account path described below is closed. systemd sandboxing (C22) is still absent. *(Updated 26 Nov 2026.)*

**Plain-language:** The deployment script generates systemd service files into a fixed, predictable folder under `/tmp`. If the folder already exists it reuses it without checking who owns it. Root then installs *every* service file it finds there. A local user, including the service account that parses untrusted market data, can create that folder first and plant a service that systemd runs as root. Because the attacker owns the folder, they can also swap generated files before installation, or plant links that make the generator overwrite arbitrary files as root. A planted service runs once it shadows a service the deploy restarts, or at next boot via a planted timer. Generated services have no private `/tmp`, so a compromised recorder can do this.

**Worse since the snapshot.** #317 moved the pull and build to the service user and hands the whole checkout to it, but the deploy still runs the unit generator *from that checkout* as the SSH user (root by default) and installs its output as root. A compromised service account can therefore edit the generator (`services.py`) and get root at the next deploy, without winning any `/tmp` race. The deploy now deletes the bundle directory first, but the generator recreates it with `exist_ok=True`, so the race window remains. Likelihood raised Low → Medium; severity stays Medium per the matrix. *(Updated Nov 25, 2026.)*

Crosses: (TB6) Deploy workstation → production host
Actor(s): (TA5) Local unprivileged user / compromised service account

Assets Impacted:
- (A6) Production hosts and credentials
- (A2) Signing keys on the host

**Technical detail:**
- Anchors: `src/algo_trading/deployment/hosts.py` (`DEFAULT_BUNDLE_DIR`, `_install_services_command`, `_repo_owner_command`), `src/algo_trading/deployment/services.py` (`generate_deployment`), `src/algo_trading/deployment/market_stats_job.py` (`install_market_stats_job_commands`).
- Mechanism: at the snapshot, the bundle directory was `/tmp/algo-mm-production-services`, created with `mkdir(parents=True, exist_ok=True)`, never emptied, and installed with root glob commands `install -m 0644 <bundle>/systemd/*.service /etc/systemd/system/`. Generated units had no `PrivateTmp`. Severity is Medium because it requires an existing local foothold.
- Provenance: observed at `5a9b23e1`; the service-owned-checkout path observed at `71cab076` (introduced by #317).
- Verification: read the install command list and the directory creation in the generator; check which user runs `scripts/deployment/services.py generate`.

## (T8) Stolen trading key used to trade the account away

**Plain-language:** On KURU2 the trading key cannot withdraw, which is a good design, but its permission to trade never expires. A thief can place the attacker's own orders at absurd prices and have the stolen key trade the account's funds into them. The docs describe the trading key as one that "only signs intents… holds no funds", which understates this. There is no built-in command to revoke the grant.

Crosses: (TB5) Secrets file → process
Actor(s): (TA5) Host compromise; (TA9) Operator mishandling the key

Assets Impacted:
- (A2) Signing keys
- (A1) Trading funds

**Technical detail:**
- Anchors: `crates/venues/src/kuru/v2/onboard.rs` (`Grant`, trade-permission constant), `docs/glossary.md` (Kuru Relay), `docs/operations/live-venues/kuru2.md`, `docs/architecture/kuru-relay.md`.
- Mechanism: at the snapshot, onboarding granted only the trade permission with expiry 0 (no expiry). Whether the venue enforces price bands that would limit this was not verified.
- Provenance: observed at `5a9b23e1`.
- Verification: read the grant construction in onboarding.

## (T9) Hostile website controls the operator console via DNS rebinding

**Plain-language:** The Live Viewer blocks ordinary cross-site requests, but it accepts any request whose claimed origin matches the Host header, and both of those come from the browser. In a DNS-rebinding attack (a malicious domain re-points itself to 127.0.0.1 after the page loads), a website the operator visits becomes "same-origin" with the local viewer. It can then read positions, orders, and PnL, and send control commands, including removing the loss limit (T2). Requests with no origin at all are also accepted, so any local program can send control commands. Control is enabled by default. The managed production service does not turn on read-only mode, and the generated deployment README wrongly describes the viewer as read-only. *The team has accepted this risk (26 Nov 2026); see C5.*

Crosses: (TB3) Operator's browser ↔ Live Viewer
Actor(s): (TA3) Hostile website

Assets Impacted:
- (A3) Strategy control
- (A8) Operator workstation session
- (A1) Trading funds

**Technical detail:**
- Anchors: `crates/live_viewer/src/http.rs` (`cors_headers`, `origin_matches_host`), `crates/live_viewer/src/config.rs` (`read_only`), `crates/live_viewer/src/control.rs` (`send_strategy_control`).
- Mechanism: at the snapshot, the CORS check allowed an origin whose authority equalled the request's `Host` header, with no allowlist of acceptable hosts. `read_only` defaulted to false. Some recent browsers partly block private-network access from public sites; Firefox and Safari did not, as of the review.
- Provenance: observed at `5a9b23e1`.
- Verification: read the origin check and look for any Host allowlist.

## (T10) Relay returns a foreign transaction that is booked as the bot's own

**Plain-language:** When sending KURU2 orders through the Kuru Relay, the bot trusts the transaction hash the Relay returns. It then reads that transaction's market events by position, without confirming that the transaction executed *this bot's* signed order. A malicious or misconfigured Relay, or an attacker on a plain-HTTP Relay URL, can point the bot at someone else's transaction. The bot then believes it has orders and fills it does not have, and trades on that false position. It cannot steal funds directly. Partial safeguards exist: logs must come from the market's contract, cancel results are filtered to the bot's account, and receipts bundling more than one Relay intent are rejected. A receipt containing exactly one foreign intent, or a plain transaction on the same market, still passes.

Crosses: (TB4) Bot ↔ Kuru Relay
Actor(s): (TA4) Malicious Relay / on-path attacker

Assets Impacted:
- (A5) Position accounting
- (A1) Trading funds

**Technical detail:**
- Anchors: `crates/venues/src/kuru/v2/relay.rs` (`RelayClient::submit_with_authorization`), `relay_send.rs` (`submit`), `receipt.rs` (`read_receipt`, `relayed_intent_outcomes`), `lost_intent.rs` (`WALLET_INTENT_RAN_TOPIC0`).
- Mechanism: at the snapshot, receipt logs were filtered by market address and assigned to legs by operation index. The wallet's intent-ran log (which carries nonce and client order ID) was checked only on the lost-reply path, and wrapper events were matched by topic without checking the emitter.
- Provenance: observed at `5a9b23e1`.
- Verification: read `read_receipt` and compare it with how `lost_intent.rs` verifies ownership.

**Re-confirmed 26 Nov 2026 (independent review and verification).** The Relay's `txHash` is taken verbatim (`relay.rs:268-270`), `read_receipt` filters logs only by market address and attributes trades by operation index (`receipt.rs:43, 87, 102-112`), and `bundled_intents` rejects only multi-intent receipts (`receipt.rs:456-459`). A foreign single-intent or direct transaction on the same market passes and is booked as our fills. The fix (C14) is the ownership check already used on the lost-reply path (`lost_intent.rs:159-165`).

## (T11) Malformed key material echoed into logs

**Status at refresh: mitigated by #400 (C15).** *(Updated 26 Nov 2026.)*

**Plain-language:** If an operator pastes a private key with one character missing or extra, the error message prints the key text. Likewise, if the secrets file has a syntax error, the error prints the offending line. Either way 63 of the 64 digits can land in journald or a terminal scrollback, which is enough to recover the key by brute force. This affects the trading key on every on-chain venue, and the KURU2 owner key (the one that can withdraw) during onboarding. One public configuration type also prints its key when debug-formatted, a pattern external developers are likely to trip over; since KURU1 was removed it sits on the direct KURU2 path.

Crosses: (TB5) Secrets file → process
Actor(s): (TA9) Operator mistake / anyone with log access

Assets Impacted:
- (A2) Signing keys

**Technical detail:**
- Anchors: `crates/venues/src/evm/hex.rs` (`decode_hex_data` odd-length error), `algo_mm_bot` `load_secrets_env`, `kuru2_onboard` `run` (prints the dotenvy parse error), `crates/venues/src/kuru/mod.rs` (`KuruRpcTransactionClientConfig` derives `Debug`).
- Mechanism: at the snapshot, the odd-length error formatted the full input value. The dotenvy line-parse error included the line text and was printed with `eprintln!`. By contrast, `RpcTransport::connect` already mapped the same failure to a generic message.
- Provenance: observed at `5a9b23e1`.
- Verification: grep for `even number of digits`; grep `derive(` on structs holding `private_key_hex`.

## (T12) Short cap overshoot through outstanding IOCs and pending cancels

**Retired 26 Nov 2026: out of scope.** This is strategy, market, or reliability risk with no adversary crossing a trust boundary, so it no longer counts toward the score. The analysis below is kept for history and for strategy authors.

**Status at refresh: mitigated by PR #355 (merged Nov 23).** Every Actor's unanswered IOC sells now count toward the cap, and a cancelled sell stays counted until the venue ends it. *(Updated Nov 25, 2026.)*

**Plain-language:** Before PR #355, the strategy-wide short-position cap did not count IOC sells (immediate-or-cancel orders) sent in earlier cycles and still awaiting an answer, and it freed a cancelled sell's quantity before the venue confirmed the cancel. Replaying real recorded Kuru and Coinbase data with realistic venue delays, an Aggressor with a 5,000 cap reached an actual position of −7,000, and a Quoter replacing orders while cancels were pending exceeded a 3,000 cap. Six existing simulation fixtures also exceeded their caps. *Re-upgraded from Low to Medium (Nov 2026) after the real-data reproduction; the earlier downgrade was wrong.*

Crosses: (TB1) Market fills → strategy
Actor(s): (TA1) Market participant (fills the bot's orders)

Assets Impacted:
- (A1) Trading funds
- (A5) Position accounting

**Technical detail:**
- Anchors: `crates/strategy/src/runtime.rs` (`gate_short_capacity`, `working_sell_quantities`), `crates/execution/src/order.rs` (`LiveOrder::is_resting`, `is_open_ioc`), `in_flight_ioc`. `project_cancelled_sell_quantity` was removed by the fix.
- Mechanism: at the snapshot, the projection counted resting (GTC) sells and same-cycle IOC intents only, and `project_cancelled_sell_quantity` released cancel quantity before confirmation.
- Provenance: observed at `5a9b23e1`; reproduced and fixed in PR #355 (`a701034a`).
- Verification: run the real-data simulations added in PR #355 against `main`.

## (T13) Abnormal exits leave orders resting on chain

**Retired 26 Nov 2026: out of scope.** This is strategy, market, or reliability risk with no adversary crossing a trust boundary, so it no longer counts toward the score. The analysis below is kept for history and for strategy authors.

**Plain-language:** On a normal shutdown signal the bot cancels its orders. Since #324, a dropped NATS connection or a read error also cancels orders and sweeps the venue before exiting. A panic still exits without cancelling, and stops caused by cancel rejects deliberately exit without retrying cancels. Anyone who can drop NATS can still stop every bot, and the bots stay down. *(Updated Nov 25, 2026.)* On-chain orders have no expiry, so quotes sit at stale prices until the bot restarts. Restart does cancel leftovers and starts in a stopped state.

Crosses: (TB2) NATS bus; (TB4) Bot ↔ venue
Actor(s): (TA2) Network-adjacent party (can drop the bus connection); (TA1) Market participant (picks off the stale orders)

Assets Impacted:
- (A1) Trading funds

**Technical detail:**
- Anchors: `crates/runtime/src/bin/algo_mm_bot/live.rs` (`run_live`, `graceful_shutdown`, `stop_after_error`, `stop_after_feed_error`), `cancel_resting_at_startup`.
- Mechanism: at the snapshot, "NATS connection closed" and pending-data errors returned directly with `bail!` rather than through the graceful path, and no panic hook was installed. At `71cab076` they go through `stop_after_feed_error` → `graceful_shutdown`; there is still no panic hook in `crates/runtime` and no resting-order expiry.
- Provenance: observed at `5a9b23e1`.
- Verification: list the early returns in the live loop and check which go through the cancel path.

## (T14) Infrastructure credentials left world-readable in `/tmp`

**Status at refresh: mitigated by #394 (C21).** Credentials are uploaded into a private, single-use directory and removed after install. *(Updated 26 Nov 2026.)*

**Plain-language:** The deploy uploads the object-storage credentials file and the services configuration to fixed `/tmp` names and never deletes them. The files keep whatever permissions they had on the operator's machine, which is typically readable by everyone. Any local user can read the storage keys until the next reboot. #373 adds another fixed upload path, `/tmp/algo-mm-release.tar.gz`, for unsigned release binaries that the service user unpacks into `target/release` (deleted afterwards).

Crosses: (TB6) Deploy workstation → production host
Actor(s): (TA5) Local unprivileged user

Assets Impacted:
- (A6) Infrastructure credentials

**Technical detail:**
- Anchors: `src/algo_trading/deployment/hosts.py` (`build_host_deploy_plan`; `/tmp/algo-mm-rclone.conf`, `/tmp/algo-mm-production-services.json`), `src/algo_trading/deployment/release_ship.py` (`REMOTE_UPLOAD`, `DEFAULT_LOCAL_BUNDLE`).
- Mechanism: at the snapshot, the files were sent with `scp` (without `-p`) and then `install`ed into `/etc/algo-mm`, with no removal of the `/tmp` copies.
- Provenance: observed at `5a9b23e1`.
- Verification: read the upload and install steps of the deploy plan.

## (T15) Malicious dependency or push executes as root on production

**Plain-language:** Production hosts pull the tip of a branch and build it as the service user (since #317), without `--locked` and without pinning a commit, after installing Rust by piping a download into a shell. A build host, usually the research host, can instead build the binaries and ship them, without signing, for production hosts to install (#373). A malicious crate or push therefore runs as the service user, which holds the host's credentials and can reach root through T7. Compromising the research host or its checkout now also reaches production. *(Updated Nov 25, 2026.)* CI uses locked dependencies, but its actions are pinned by tag rather than by commit hash.

Crosses: (TB9) Third-party code → built artifact
Actor(s): (TA6) Supply-chain attacker / compromised maintainer

Assets Impacted:
- (A6) Production hosts
- (A2) Signing keys on the host

**Technical detail:**
- Anchors: `src/algo_trading/deployment/hosts.py` (`_build_release_command`, `_rustup_command`, `_repo_checkout_command`), `scripts/deployment/build-release.sh` (refuses root; no `--locked`), `src/algo_trading/deployment/release_ship.py`, `.github/workflows/tests.yml`, `.github/workflows/cla.yml`.
- Mechanism: at the snapshot, the build used `cargo build --release` without `--locked`, run as root. At `71cab076` it runs as the service user via `sudo -u <user> -H`, still without `--locked`. CI used `--locked`. `actions/github-script@v7` ran in a job with `contents: write`.
- Provenance: observed at `5a9b23e1`.
- Verification: read the build and toolchain commands; grep the workflows for `uses:` pins.

**26 Nov 2026 re-review (Low items).** Shipped release binaries are tied to a branch only by a `COMMIT` text file (branch pinning, not authentication; `release_ship.py:147, 168-180`), and the operator-side bundle uses the fixed path `/tmp/algo-mm-release.tar.gz` (`release_ship.py:40`). `build-release.sh` still omits `--locked`, but `Cargo.lock` is tracked, so this matters only when the lock and manifests disagree. CI actions remain tag-pinned, including `actions/github-script@v7` under `pull_request_target` with `contents: write` (`cla.yml`).

## (T16) Anonymous callers run unbounded Dashboard queries

**Status at refresh: partly mitigated by #397 (C24).** Queries are bounded and ranges capped; there is no rate limit yet. *(Updated 26 Nov 2026.)*

**Plain-language:** The public Dashboard API has no authentication, no maximum date range, and no row limit. A query can span centuries, and most of the cost is server CPU spent building one entry per day, so a database row limit alone would not fix it. In an independent test, a single stored row and a start date in year 1 produced an 11 MB response in 1.6 s. Another test produced a 15.6 MB result, larger than Vercel's response limit, so the compute was wasted and the caller got an error anyway. Anyone can repeatedly burn Monad's Neon and Vercel budget. The data itself is not sensitive, and queries are properly parameterized.

Crosses: (TB7) Internet → Dashboard API
Actor(s): (TA7) Anonymous internet caller

Assets Impacted:
- (A7) Dashboard availability and database budget

**Technical detail:**
- Anchors: `data-dashboard/lib/coverage-core.js` (`handleCoverageRequest`, `loadCoverageFromDatabase`, `dailyCoverage`), `data-dashboard/lib/hourly-stats-core.js` (`loadHourlyStats`).
- Mechanism: at the snapshot, `start`/`end` were accepted across the full parseable range, there was no `LIMIT`, and summary mode built one entry per day per instrument. The `refresh` flag only changed the cache header on the live path. Both handlers answered with `Access-Control-Allow-Origin: *`.
- Provenance: observed at `5a9b23e1`. The 15.6 MB figure came from a local run with synthetic data.
- Verification: read the request parsing and SQL in the coverage handler.

## (T17) Public release exposes confidential strategy and infrastructure details

**Plain-language:** The repository's own rules forbid naming production strategies, yet commit messages name production strategies by number along with incidents and dates. More than 200 remote branches have names that hint at production behaviour and internal redirects. Older commits contain notebook outputs with local paths, a root SSH target, and research plots. The current tree names the real storage bucket and real host paths, and may include a real strategy's fitted parameters and account number. Contributor personal emails are in the history. Publishing the repository with its full history makes all of it permanent.

Crosses: (TB8) Private repository → public release
Actor(s): (TA8) Public reader

Assets Impacted:
- (A9) Monad's confidential strategy and infrastructure information

**Technical detail:**
- Anchors: `git log --all` messages; `git branch -r`; commits `e5c834aa`, `ef1436ba` (notebook outputs); `deploy/production-services.json.example`, `examples/jupyter_signal_sampling_workflow.py`, `docs/reference/cli-commands.md` (bucket name); research artifacts under `scripts/research/`; `data-dashboard/tests/coverage-core.test.js` (storage host name).
- Mechanism: whether the research parameters and account number are production values was not confirmed (see Open Questions). No live credentials were found in history by regex scanning.
- Provenance: observed at `5a9b23e1`.
- Verification: run gitleaks/trufflehog over all refs; grep history for `strategy [0-9]`.

**26 Nov 2026 re-review: items to fix before release.** `docs/operations/strategy-repo.md` names a specific production strategy (ID, market, unit name, sizing and edge), which also breaks the repo's own AGENTS.md rule; `deploy/production-services.json.example` calls itself "what production records" and names the real bucket remote; `tests/test_deployment_hosts.py` contains a routable hosting-provider IP address; history carries personal author emails. A pattern scan of tracked files and 1,154 commits found no private keys or tokens.

## (T18) Hostile venue or RPC payload crashes or corrupts a recorder or bot

**Plain-language:** Exchanges, RPC nodes, and on-chain events all send data the system parses. A malformed or malicious payload could crash a recorder or bot mid-position, or corrupt the order book. The reviewed decoders check lengths before slicing. Every external endpoint uses verified TLS. Gapped, crossed, or unseeded books pull all quotes. No panic on attacker-influenced data was found in the reviewed paths.

Crosses: (TB1) External markets → recorders; (TB4) RPC
Actor(s): (TA1) Market participant (on-chain events); (TA4) Malicious RPC

Assets Impacted:
- (A4) Market-data integrity
- (A1) Trading funds

**Technical detail:**
- Anchors: on-chain decoders (`decode_orders_updated`, `decode_fill`, Drake `decode_dynamic_bytes`, KURU2 packed and Crystal ABI decoders), `cancel_all_for_invalid_feed`.
- Mechanism: at the snapshot, the decoders bounds-checked with `get` before slicing. Release builds wrap on overflow, and wrapped offsets then fail those bounds checks. Not every centralized-exchange parser was examined.
- Provenance: observed at `5a9b23e1`.
- Verification: grep the decoders for `unwrap`/`expect` and direct indexing on payload bytes.

## (T19) Script injection or clickjacking in the web viewers

**Plain-language:** The viewers render instrument names, logs, and market values in the browser. Script injection would hand an attacker the operator's control session. Every inspected rendering path escapes its data, and the Signal Viewer fetches data as JSON instead of embedding it in a script. No page sends security headers, though. So if the operator console is published behind an access proxy whose cookie is sent inside a cross-site frame, its buttons could be clickjacked.

Crosses: (TB3) Operator's browser ↔ viewers
Actor(s): (TA3) Hostile website

Assets Impacted:
- (A8) Operator workstation session
- (A3) Strategy control

**Technical detail:**
- Anchors: `apps/live-viewer/main.js`, `market-filters.js` (`escapeHtml`), Rust viewer UI `viewer.js`, `data-dashboard/index.html`/`stats.html` (`esc`), `src/algo_trading/signal_sampling/signal_viewer/_html.py`, both `vercel.json` files.
- Mechanism: at the snapshot, all inspected `innerHTML` sinks escaped their data. No CSP, `frame-ancestors`, or `nosniff` headers were set.
- Provenance: observed at `5a9b23e1`.
- Verification: grep for `innerHTML`, `insertAdjacentHTML`, and `document.write`; read the `headers` sections of both `vercel.json` files.

**Re-opened 26 Nov 2026.** The control-reply path is not escaped: the viewer returns a strategy's raw control reply (`control.rs:34, 74`) and the page interpolates `status.active_orders.length` into `innerHTML` (`viewer.js:747, 563, 1346-1349`). Any strategy identity answering its own control request can run script in the viewer origin, which can then send controls for every strategy. The status stream is safe (typed via serde). Viewer responses also carry no `X-Frame-Options` or CSP `frame-ancestors`, so the page can be framed (Low; DNS rebinding, an accepted risk under C5, already does more without clicks).

## (T20) RPC provider API keys written to logs

**Plain-language:** Hosted RPC URLs usually embed the provider's API key. The trading crate strips URLs from network errors, but the market-data crate does not, so any network blip prints the full keyed URL to the logs.

Crosses: (TB4) RPC
Actor(s): (TA9) Anyone with log access

Assets Impacted:
- (A6) Infrastructure credentials

**Technical detail:**
- Anchors: `crates/market_data/src/evm_rpc.rs` (`EvmRpcClient::post_once`, `rpc`), compared with `crates/venues/src/evm/rpc.rs` (`without_url`).
- Mechanism: at the snapshot, errors were formatted with `{error:#}` and printed via `eprintln!`. That reqwest's error text includes the URL is from library knowledge and was not re-verified here.
- Provenance: observed at `5a9b23e1`.
- Verification: grep `market_data` for `without_url`.

## (T21) Dashboard returns internal error text

**Status at refresh: mitigated by #397 (C26).** *(Updated 26 Nov 2026.)*

**Plain-language:** On unexpected failures the Dashboard API returns the raw internal error message to the caller, which can reveal database details and the names of configuration variables.

Crosses: (TB7) Internet → Dashboard API
Actor(s): (TA7) Anonymous caller

Assets Impacted:
- (A7) Dashboard

**Technical detail:**
- Anchors: `coverageHandler`, `hourlyStatsHandler` (`error.publicMessage || error.message`).
- Provenance: observed at `5a9b23e1`.
- Verification: read the error responses in both handlers.

## (T22) Live Viewer server exhausted by slow or huge requests

**Plain-language:** The viewer starts a thread per connection, has no read timeout, and reads request headers without a size cap. A client can tie it up or exhaust its memory. It listens only on the local machine by default, but one manual-run doc binds it to all interfaces.

Crosses: (TB3) Clients ↔ Live Viewer
Actor(s): (TA2) Network-adjacent party

Assets Impacted:
- (A8) Operator tooling

**Technical detail:**
- Anchors: `crates/live_viewer/src/http.rs` (`serve_http`, `HttpRequest::read`), `docs/core-workflow/live-viewer.md` ("Run On A Host").
- Provenance: observed at `5a9b23e1`.

## (T23) Planted `.env` file redirects research and recorder programs

**Plain-language:** Recorders and research programs automatically load a `.env` file from the current folder or any parent folder. Running one inside a downloaded dataset or a shared directory lets a planted file fill in RPC, NATS, or data-path settings. The trading bot does not do this: it loads only an explicitly named secrets file.

Crosses: (TB5) Config → process
Actor(s): (TA5) Local user; (TA8) Supplier of a downloaded dataset

Assets Impacted:
- (A4) Market-data integrity

**Technical detail:**
- Anchors: `dotenvy::dotenv()` calls in the recorders and in `signal_sampling`, `feed_replay`, and `finalize_market_data_files`; compare with `algo_mm_bot` (`from_path_override`).
- Provenance: observed at `5a9b23e1`.

## (T24) CLA signatures forged by editing someone else's comment

**Plain-language:** The CLA workflow credits a signature to the comment's original author even when someone else (for example a maintainer) edits the comment to add the signature text. That weakens the ledger as evidence. Simply quoting the bot's instructions in a comment also counts as signing, and deleting the comment never revokes it. Anyone can flood the signature branch with commits.

Crosses: (TB8) Repository process
Actor(s): (TA6) Compromised maintainer account

Assets Impacted:
- (A10) CLA ledger

**Technical detail:**
- Anchors: `.github/workflows/cla.yml` (`issue_comment` handling of `edited`, `eventSigner` derived from `comment.user.login`).
- Mechanism: at the snapshot, the workflow never checked out or executed PR code and had no `${{ }}` interpolation into the script.
- Provenance: observed at `5a9b23e1`.

## (T25) Notebook server access token readable by other local users

**Plain-language:** The notebook launcher writes its log, which contains the access-token URL, with permissions that let every local user read it. On a shared host that gives other users the notebook, and with it code execution as the operator.

Crosses: (TB6) Host-local
Actor(s): (TA5) Local user

Assets Impacted:
- (A8) Operator session

**Technical detail:**
- Anchors: `scripts/notebooks/start_notebook_server.sh` (`start_detached`).
- Provenance: observed at `5a9b23e1`.

## (T26) Nonce reused after an RPC node falsely reports a send error

**Plain-language:** If the RPC node says a transaction failed, the bot reuses that transaction slot for a different order. A node that actually broadcast the first transaction would leave an order on chain that the bot believes was rejected.

Crosses: (TB4) RPC
Actor(s): (TA4) Malicious or fan-out RPC

Assets Impacted:
- (A5) Position accounting

**Technical detail:**
- Anchors: `crates/venues/src/evm/sync_send.rs` (`SyncSender::run`, refused branch), `nonce.rs` (`NonceSequence::release`).
- Provenance: observed at `5a9b23e1` (plausible; not exercised); unchanged at `71cab076`. PR #386 queries the nonce only to keep polling an unconfirmed send while it is unused; the refused branch still releases the nonce without checking the chain. A refusal already raised a fatal error or venue fault at the snapshot, so reuse is limited to sends already in flight.

## (T27) Resource exhaustion from oversized responses or on-chain order spam

**Plain-language:** RPC, Relay, and database responses are read whole with no size cap and echoed into errors. On-chain order books are tracked per order with no cap, so cheap order spam grows memory and data files. No check stops recording when the disk fills.

Crosses: (TB1) External markets; (TB4) RPC
Actor(s): (TA1) Market participant (order spam); (TA4) Malicious RPC

Assets Impacted:
- (A4) Market-data availability

**Technical detail:**
- Anchors: `post_json_rpc`, `RelayClient::post`, `EvmRpcClient::post_once`, the ClickHouse `query` (`response.text()`), on-chain book structures keyed by order ID.
- Provenance: observed at `5a9b23e1`.

**26 Nov 2026 re-review (Low items, same class).** A malicious or compromised RPC can answer one block with a far-future timestamp, and the on-chain engine then loops over every minute boundary up to it, snapshotting each market and publishing windows (`onchain/engine.rs:462, 485, 550-567`); `hex_seconds_to_ns` checks only overflow (`evm_rpc.rs:443-449`). Venue-signing RPC and Relay bodies are still read without a size cap with gzip enabled (`evm/rpc.rs:85-98`, `relay.rs:292-294`). The NATS consumer allocates the `MSG` payload size the server announces (`live_consume.rs:380`).

## (T28) One NATS identity can forge another venue's market data and the bot's fills

*(New — Nov 2026, security re-review.)*

**Plain-language:** Once NATS authentication is on, each recorder will have its own identity, allowed to publish only its own venue's subjects. The bot does not check that an envelope's subject, its header, and the updates inside it agree. A process holding the Binance recorder's credentials can publish, on a Binance subject the bot reads, an envelope whose updates are KURU2 order adds, removes, or trades naming the bot's account as maker. The bot applies them to its KURU2 book and books the trades as its own fills. An envelope with no `publisher_sequence` is not tracked at all, so no gap or session-change log fires. Per-identity permissions therefore do not confine a leaked recorder credential to its own venue.

Crosses: (TB2) NATS bus ↔ bots
Actor(s): (TA2) holder of one recorder identity

Assets Impacted:
- (A4) Fair-value and market-data integrity
- (A5) Position accounting

**Technical detail:**
- Anchors: `crates/runtime/src/bin/algo_mm_bot/live.rs:156` and `algo_mm_bot.rs:662` (payload parsed; `message.subject` never compared), `crates/market_data/src/live_consume.rs:692` (`WireUpdate::Update` kept whole with its own instrument), `algo_mm_bot.rs:1728` (`publisher_sequence?` returns before tracking), `crates/runtime/src/lib.rs:98-106, 221-241`, `algo_mm_bot/kuru_live.rs:196-203` (own fills by `maker_account_id`).
- Precondition: the identity must be for a venue whose subjects the bot subscribes to (`shadow_subjects`). Every unit currently runs as one OS user that can read every credential file (`docs/operations/nats-server.md`), so this matters most for a credential leaked off-host.
- Provenance: observed and independently verified at `50624697`.

## (T29) A strategy identity can hijack viewer controls or inject NATS commands through `control_subject`

*(New — Nov 2026, security re-review.)*

**Plain-language:** The Live Viewer learns where to send each strategy's controls from that strategy's own status message, and keys strategies by the ID inside the message rather than the subject it arrived on. A process holding any strategy's NATS identity can publish a status claiming to be another strategy, with a new session ID and a `control_subject` of its choosing. When the operator clicks Stop on that row, the command goes to the attacker, who can answer "Stopped" while the real bot keeps trading. Because the subject is written into the NATS `PUB` line without checking for line breaks, the attacker can also append a second `PUB` that sends any command (for example, drawdown limits of 0) to any strategy under the viewer's identity, which is allowed to publish every control subject. A strategy's control reply can likewise overwrite another strategy's row.

Crosses: (TB2) NATS bus ↔ Live Viewer; (TB3) Live Viewer → strategies
Actor(s): (TA2) holder of one strategy identity

Assets Impacted:
- (A3) Strategy control and risk-limit integrity
- (A1) Trading funds

**Technical detail:**
- Anchors: `crates/live_viewer/src/nats.rs:393-394, 412` and `state.rs:205-214, 243-249, 280-291` (keyed by payload `strategy_id`; payload `control_subject` used verbatim), `control.rs:28-32, 38-48`, `crates/market_data/src/live_consume.rs:318` (`PUB {subject} {reply} {len}`; `subscribe` rejects whitespace but `publish_with_reply` does not).
- Precondition: NATS authentication enabled (before that, any local process can publish controls directly; see T2) and an operator click on the spoofed row.
- Provenance: found independently by two reviewers and verified at `50624697`.

## (T30) A remote manifest makes `sync fetch` write arbitrary local files

*(New — Nov 2026, security re-review.)*

**Plain-language:** Machines that fetch market data from the object store (research hosts, operator laptops, signal-sampling prefetch) read a `manifest.json` from the bucket and copy each listed segment to `<data root>/<path from the manifest>`. The path is not checked. An absolute path, or one with `..`, makes the copy land anywhere the fetching user can write, for example `~/.ssh/authorized_keys`. The manifest's checksum is the attacker's own, so it passes. Anyone who can write the bucket's catalog and data prefixes can therefore run code on every machine that fetches, and the bucket write keys sit in the shared environment file on every recording host, so one compromised recorder is enough.

Crosses: (TB6) production host → research and operator machines; (TB9) shared object store
Actor(s): (TA5) compromised recording host or service account; (TA6) anyone holding bucket write credentials

Assets Impacted:
- (A6) Hosts and credentials
- (A2) Signing keys on machines that fetch

**Technical detail:**
- Anchors: `src/algo_trading/market_data/sync.py:677-678` (`market_data_root / str(segment["path"])`; pathlib discards the root for an absolute right-hand side), `:749` (`rclone copyto`), `:680-682`, `_clean_part` at `:985` (strips slashes only).
- Verified by reproducing the plan with a throwaway script: a manifest path of `/home/victim/.ssh/authorized_keys` yields a copy to that path. To overwrite an existing file the manifest must carry the payload's `sha256`, and the path needs at least four components.
- Provenance: observed and verified at `50624697`.

## (T31) Code execution as the service account reaches the strategy signing keys

*(New — Nov 2026, security re-review.)*

**Plain-language:** Recorders parse untrusted data from many venues and run as the service user. The same user owns the checkout and `target/`, and strategies run `target/release/algo_mm_bot` from that tree with their secrets file. Code execution in any recorder (a parser bug, or a malicious dependency that ships in the binary) can replace the strategy binary, and the next strategy restart loads its private key into the attacker's code. Every generated unit also shares one environment file holding database URLs and bucket keys (which also enables T30), and no unit uses systemd sandboxing.

Crosses: (TB6) production host
Actor(s): (TA5) compromised service account

Assets Impacted:
- (A2) Signing keys
- (A1) Trading funds

**Technical detail:**
- Anchors: `src/algo_trading/deployment/services.py:329-361` (units set only `User=`, `Group=`, `EnvironmentFile=`; no `ProtectSystem`, `NoNewPrivileges`, `PrivateTmp` anywhere), `hosts.py:538-548, 595-605` (service user owns checkout and `target/`), `staging.py:284-286` (shared env file `0640 root:<group>`), `docs/operations/live-strategies.md:147, 216-219`.
- This is blast radius rather than an entry point: it turns any recorder compromise into key theft. If the strategy secrets file belongs to the same account, the recorder can read the key directly.
- Provenance: observed and verified at `50624697` (downgraded High → Medium on verification).

## (T32) Kuru signing context comes from untrusted sources

*(New — Nov 2026, security re-review.)*

**Plain-language:** Three values that decide what the trading or owner key signs come from places an attacker may control. The Relay's login challenge is signed with `personal_sign` exactly as received, giving a malicious Relay a signing oracle for arbitrary EIP-191 text (not transactions or intents). With `KURU_CHAIN_ID` unset, the chain ID, Relay URL, and Kuru deployment follow whatever the RPC reports, and onboarding cannot pin it. Onboarding takes the 7702 delegate from the environment (`KURU_TRADING_WALLET_DELEGATE`) and does not show it in the printed plan before submitting.

Crosses: (TB4) Bot ↔ RPC and Relay; (TB5) operator environment
Actor(s): (TA4) malicious RPC or Relay; (TA9) poisoned operator environment

Assets Impacted:
- (A2) Signing keys
- (A1) Trading funds

**Technical detail:**
- Anchors: `crates/venues/src/kuru/v2/relay.rs:210-220`, `onboard.rs:82-85, 179, 192-193`, `crates/venues/src/kuru/mod.rs:1372-1375`, `wallet.rs:38-53`, `crates/runtime/src/bin/kuru2_onboard.rs:58, 81-90`. Crystal and Perpl already pin and verify the chain (`evm/transport.rs:241`).
- Provenance: observed at `50624697`.

## (T33) A local user plants or holds the wallet lock

*(New — Nov 2026, security re-review.)*

**Plain-language:** The directory that holds per-wallet lock files is created world-writable and lock files are opened following symlinks. A local user who creates the directory first (for example after a reboot) can hold a wallet's lock so its strategy cannot start, or plant a symlink so the bot truncates and writes a file it can write.

Crosses: (TB6) production host
Actor(s): (TA5) local unprivileged user

Assets Impacted:
- (A1) Trading funds (strategy availability)

**Technical detail:**
- Anchors: `crates/runtime/src/wallet_lock.rs:64-75`, `crates/market_data/src/process_lock.rs:70-76, 125-127`. `fs.protected_symlinks` blocks the symlink variant only when the directory is sticky and not attacker-owned.
- Provenance: observed at `50624697`; exploitability depends on host sysctls.

# Countermeasures

Status was determined by reading code at the refresh commit `50624697` (26 Nov 2026). "Applied" means behaviour was confirmed in code; it does not mean it was tested in production.

| **ID** | **Title** | **Threats Mitigated** | **Status** |
| --- | --- | --- | --- |
| C1 | Authenticated, encrypted NATS with per-identity subject permissions | • (T1)<br>• (T2) | ⬜ Not Applied (client support merged; not enabled) |
| C2 | Confirm own fills on chain, not from the public feed | • (T1) | ⬜ Not Applied |
| C4 | Signed control messages; refuse loosening limits beyond config | • (T2) | ⬜ Not Applied |
| C5 | Live Viewer Host allowlist, read-only default, control token | • (T9) | ⬜ Not Applied — accepted risk (team decision) |
| C6 | Live Viewer cross-origin allowlist and loopback default | • (T9) | ⚠️ Partial |
| ~~C7~~ | ~~Pre-submit price guard against the venue book; post-only default; fair-value jump limit; independent PnL mark~~ | • (T3) | Retired (threat out of scope); last status: ⬜ Not Applied |
| C8 | Feed-validity holds (gaps, crossed, unseeded, late data) cancel all orders | • (T18) | ✅ Applied |
| ~~C10~~ | ~~Per-feed silence timer and configurable staleness~~ | • (T4) | Retired (threat out of scope); last status: ✅ Applied (#354) |
| C11 | Bounds-checked decoders and verified TLS to all venues | • (T18) | ✅ Applied |
| C12 | Mandatory gas-fee ceiling and gas-spend budget | • (T5) | ⚠️ Partial |
| C13 | Require HTTPS for RPC and Relay URLs (except loopback) | • (T5)<br>• (T10) | ⬜ Not Applied — accepted risk (team decision) |
| C14 | Bind Relay receipts to the bot's own signed intent | • (T10) | ⬜ Not Applied |
| C15 | Never echo key material; redact `Debug` on key-holding types | • (T11) | ✅ Applied (#400) |
| C16 | Strip URLs from network errors everywhere | • (T20) | ⚠️ Partial |
| C17 | Separate owner and trading keys; trade-only grant | • (T8) | ✅ Applied |
| ~~C18~~ | ~~Reject unknown config keys~~ | • (T6) | Retired (threat out of scope); last status: ✅ Applied (#353) |
| ~~C19~~ | ~~Count outstanding IOC sells and pending cancels toward the short cap~~ | • (T12) | Retired (threat out of scope); last status: ✅ Applied (#355) |
| ~~C20~~ | ~~Every exit cancels orders; panic hook; order expiry~~ | • (T13) | Retired (threat out of scope); last status: ⚠️ Partial |
| C21 | Private single-use deploy staging; install only named files; remove after | • (T7)<br>• (T14) | ✅ Applied (#394) |
| C22 | systemd sandboxing and per-service secrets | • (T7)<br>• (T31) | ⬜ Not Applied |
| C23 | Build in CI with locked dependencies and ship artifacts; pin actions to SHAs | • (T15) | ⚠️ Partial |
| C24 | Dashboard range cap, row limit, rate limit | • (T16) | ⚠️ Partial (#397; no rate limit) |
| C26 | Generic API error responses | • (T21) | ✅ Applied (#397) |
| C27 | Publish from scrubbed, squashed history; remove stale branches and real identifiers | • (T17) | ⬜ Not Applied |
| C28 | Load environment files only from explicit paths | • (T23) | ⚠️ Partial |
| C29 | Viewer server timeouts and size/connection caps | • (T22) | ⬜ Not Applied |
| C30 | Output escaping in all viewers | • (T19) | ⚠️ Partial (control-reply path unescaped) |
| C31 | Security headers (CSP, frame-ancestors, nosniff) | • (T19) | ⬜ Not Applied |
| C32 | CLA signatures recorded only on creation by the comment author | • (T24) | ⬜ Not Applied |
| C33 | Notebook server log written owner-only | • (T25) | ⬜ Not Applied |
| C34 | Confirm a nonce is unused before re-signing | • (T26) | ⬜ Not Applied |
| C35 | Response-size caps, per-market book caps, disk watermark | • (T27) | ⬜ Not Applied |
| C36 | Live Viewer binds to loopback by default | • (T22) | ✅ Applied |
| C37 | Expiring trading-key grant and a revoke command | • (T8) | ⬜ Not Applied |
| C38 | Bind market-data envelopes to their NATS subject and updates to the envelope's instrument; require `publisher_sequence` | • (T28) | ⬜ Not Applied |
| C39 | Derive viewer control subjects from the status message's NATS subject; reject whitespace and control characters in published subjects; typed control replies | • (T29)<br>• (T19) | ⬜ Not Applied |
| C40 | Validate fetched manifest paths (relative, no `..`, contained in the data root) | • (T30) | ⬜ Not Applied |
| C41 | Pin Kuru signing context (chain ID from config and checked, Relay challenge template, show the onboarding delegate) | • (T32) | ⬜ Not Applied |
| C42 | Root-owned wallet lock directory; open locks with `O_NOFOLLOW` | • (T33) | ⬜ Not Applied |

(C3, C9, and C25 were considered during drafting and folded into C7, C7, and C24 respectively; the IDs are intentionally unused.)

Status values (ARI effectiveness anchors):
- **🚫 Eliminated**: surface removed. None in this model.
- **✅ Applied**: evidence found in the codebase.
- **⬜ Not Applied**: no evidence found.
- **⚠️ Partial**: some aspects implemented, gaps remain.

Per-threat gap computation: T1 1.00 · T2 1.00 · ~~T3~~ · ~~T4~~ · T5 0.50 (C12) · ~~T6~~ · T7 0.20 (C21; C22 still absent) · T8 0.20 (C17) · T9 0.50 (C6) · T10 1.00 · T11 0.20 (C15) · ~~T12~~ · ~~T13~~ · T14 0.20 (C21) · T15 0.50 · T16 0.50 (C24) · T17 1.00 · T18 0.04 (C8 × C11, independent: validity logic vs. decoder bounds checks) · T19 0.50 (C30 partial) · T20 0.50 · T21 0.20 (C26) · T22 0.20 (C36) · T23 0.50 · T24–T27 1.00 · T28 1.00 · T29 1.00 · T30 1.00 · T31 1.00 (C22 absent) · T32 1.00 · T33 1.00. Struck-through threats are retired and excluded from RC and RM.

## (C1) Authenticated, encrypted NATS with per-identity subject permissions

**Status**: ⬜ Not Applied — the NATS client now sends credentials from the URL and refuses to send them to a server that requires TLS (#396), and permission denials are handled per subject (#401). The deployment helper still writes a NATS config without authorization, so production exposure is unchanged until credentials are rolled out (see `docs/operations/nats-server.md`). *(Updated 26 Nov 2026.)*

**Decision (25 Nov 2026):** authentication and per-identity subject permissions are required everywhere; TLS is required only where NATS traffic leaves the host (multi-host setups, replacements for SSH tunnels). Same-host traffic over loopback stays plaintext: encryption there protects nothing an attacker already on the host couldn't read, and it would add per-message encryption cost to the market-data path. Authentication and permissions are what stop forged data and control commands, and they cost nothing per message (credentials are checked at connect; the server caches permission checks).

**Plain-language:** Replace or extend the hand-written NATS client so it supports credentials, and TLS for connections that leave the host. Ship a hardened NATS server configuration that binds locally and gives each identity only the subjects it needs. Recorders should be the only identities able to publish market data, and only bots and the viewer should be able to use control subjects. Document this as required for any multi-host setup. Replace the "tunnel production NATS to your laptop" guidance with a read-only identity.

**Technical detail:**
- Anchors: `NatsClient::connect`, `nats_addr_from_url`, `MARKET_DATA_NATS_URL`.
- Mechanism: options are adding `user_jwt`/`nkey`/`auth_token` to `CONNECT` (and TLS for non-loopback URLs), or adopting the `async-nats` crate. Also stop printing `user:pass` in connect errors. Before rollout, compare the live loop's per-envelope timings (#312) with authentication on and off.
- Provenance: absent at `5a9b23e1`. At `71cab076` the deploy helper writes a NATS config that binds to `127.0.0.1` (#288, #325) and `docs/operations/nats-server.md` documents it. That is network restriction, not this control: credentials, TLS, and subject permissions are all still missing, and co-tenants and SSH-tunnel holders keep full access, so the status stays ⬜.
- Verification: grep the client for credential fields; look for a shipped `nats-server.conf`.

Threats Mitigated:
- (T1) Forged market data and fills
- (T2) Unauthenticated strategy control

Reference: https://docs.nats.io/running-a-nats-service/configuration/securing_nats

## (C2) Confirm own fills on chain, not from the public feed

**Status**: ⬜ Not Applied

**Plain-language:** Treat a fill seen on the market-data stream as provisional until it is matched to an on-chain event the bot reads directly from its own RPC. This gives a layer independent of C1 for position integrity.

Threats Mitigated:
- (T1) Forged market data and fills

## (C4) Signed control messages; refuse loosening limits beyond config

**Status**: ⬜ Not Applied

**Plain-language:** Require control commands to carry a message-authentication code made with a per-strategy secret. Independently, refuse any runtime command that raises loss limits above, or disables them relative to, the values in the strategy's configuration file. Then even a forged command cannot remove the loss stop.

**Technical detail:**
- Anchors: `apply_control_command`, drawdown validation.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T2) Unauthenticated strategy control

## (C5) Live Viewer Host allowlist, read-only default, control token

**Status**: ⬜ Not Applied — accepted risk

**Decision (26 Nov 2026):** accepted risk. The team's position is that anyone who can use the Live Viewer should have write access to strategy controls, so it will not default to read-only or add a control token or Host allowlist. Access is controlled at the edge instead: the viewer binds to loopback by default, operators reach production through an SSH tunnel, and hosted viewers sit behind Cloudflare Access. Residual risk the rationale does not cover: a DNS-rebinding website in the operator's browser, or any other program on the operator's machine, is not a viewer user but can still send control commands to a loopback viewer, including setting drawdown limits to 0 (T2). Status stays ⬜; the ARI is unchanged.

**Plain-language:** Reject requests whose Host header is not the viewer's own address or a configured name; this defeats DNS rebinding. Default to read-only with an explicit flag to enable control, and require a per-process random token on control requests.

**Technical detail:**
- Anchors: `cors_headers`, `origin_matches_host`, `read_only` in the viewer config; the viewer unit generated in `services.py`.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T9) DNS rebinding

## (C6) Live Viewer cross-origin allowlist and loopback default

**Status**: ⚠️ Partial

**Plain-language:** The viewer rejects cross-origin requests not on its allowlist before running any command. It listens only on the local machine by default, caps request bodies at 64 KB, and sanitizes strategy IDs before building bus subjects. This stops ordinary cross-site request forgery but not DNS rebinding (see C5).

Threats Mitigated:
- (T9) DNS rebinding

## (C7) Pre-submit price guard against the venue book; post-only default; fair-value jump limit; independent PnL mark

**Status**: ⬜ Not Applied

**Plain-language:** Before any order leaves the bot, reject or clamp a bid at or above the venue's best ask (or an ask at or below the best bid) unless the actor is meant to take liquidity. Make the Quoter post-only by default. Treat a fair value that jumps more than a set amount in one update as invalid. Recommend marking PnL against a source independent of the fair-value signal, so that manipulation shows up as a loss.

**Technical detail:**
- Anchors: `GuardedExecutionVenue` / `ExecutionLimits::check` (natural home for the book check), Quoter `post_only` default, `pnl_mark_signals_for_config`.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T3) Reference-price manipulation

## (C8) Feed-validity holds cancel all orders

**Status**: ✅ Applied

**Plain-language:** Feeds that are unseeded, gapped (lost messages), crossed, or delivering data older than the staleness threshold stop every actor and cancel all orders. The midpoint signal goes invalid on one-sided or crossed books, and the Quoter cancels everything when its signal is invalid.

**Technical detail:**
- Anchors: `cancel_all_for_invalid_feed`, `docs/architecture/feed-validity.md`.
- Provenance: observed at `5a9b23e1`.

Threats Mitigated:
- (T18) Hostile payloads corrupting the book

## (C10) Per-feed silence timer and configurable staleness

**Status**: ✅ Applied (#354, merged 26 Nov). A feed that sends no envelope for its limit (30 s off-chain, 90 s on chain, configurable per feed up to a day) is marked stale and its orders cancelled; the loop wakes on the wall clock for it. *(Updated 26 Nov 2026.)*

**Plain-language:** On each wall-clock tick, mark any feed that has delivered nothing within its allowed silence window as stale, using the existing feed-hold mechanism. Have recorders send per-feed heartbeats so quiet markets are not mistaken for dead ones. Make the 30-second threshold configurable per feed, with a tighter default for centralized-exchange references.

**Technical detail:**
- Anchors: `update_feed_age`, live-loop clock tick handler, `STALE_FEED_AGE_NS`.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T4) Silent feed

## (C11) Bounds-checked decoders and verified TLS to all venues

**Status**: ✅ Applied

**Plain-language:** On-chain event decoders check lengths and offsets before reading. Every shipped venue endpoint uses secure WebSockets or HTTPS with certificate verification (rustls), and certificate checks are disabled nowhere. Received data is never decompressed, which removes decompression-bomb risk. The bus publisher and data writers use bounded queues.

Threats Mitigated:
- (T18) Hostile payloads

## (C12) Mandatory gas-fee ceiling and gas-spend budget

**Status**: ⚠️ Partial — default ceiling deferred by team decision (see below)

**Decision and caveat (25 Nov 2026):** the team has chosen to keep following the RPC's gas price, so the bot can always pay to get cancels and requotes included during a genuine spike, and not to limit tips. No default ceiling is being added for now. The residual risk is a hostile, buggy, or on-path RPC (plain-HTTP URL, see C13) reporting an absurd price: nothing bounds what each transaction pays except the wallet's MON balance. For scale, from the `monad_data` ClickHouse mirror: the mainnet base fee has never exceeded 343 gwei (6 Nov 2026) across 125M blocks since May 2025; it sits at the 100 gwei floor at the 99.99th percentile, and spikes above 150 gwei last seconds to a few hours. Over the last three months, effective prices paid (tips included) had a median of 103 gwei, a 99th percentile of 215 gwei, a 99.99th percentile of about 7,900 gwei, and a maximum of 28,000,000 gwei, which shows what an unbounded fee can cost. A 10,000 gwei default ceiling on the max fee (about 29× the highest base fee seen, leaving the tip unlimited below it) was discussed as the option if this is revisited; note that EIP-1559 requires the tip not to exceed the max fee, so any max-fee ceiling also bounds the tip. Until then, operators should use `https://` RPC URLs, keep the MON float small, and watch gas spend. Status stays ⚠️ Partial.

**Plain-language:** In place: operators *can* set a maximum fee and a maximum priority fee, and the two are validated against each other. Since #384, direct KURU2 venue configs can also set fee caps and gas limits, which validation range-checks. Missing: the cap is still optional, environment variables override the config, a tip-only cap leaves the maximum fee uncapped, and the docs treat no cap as normal. Make it required, or ship a hard default ceiling. Reject, rather than pay, a reported gas price above it. Add a per-minute gas-spend budget that stops the bot.

**Technical detail:**
- Anchors: `crates/venues/src/evm/fees.rs` (`GasFees::from_env`-style resolution, `MAX_FEE_PER_GAS_WEI`).
- Provenance: partial at `5a9b23e1`.

Threats Mitigated:
- (T5) Gas fee drain

## (C13) Require HTTPS for RPC and Relay URLs

**Status**: ⬜ Not Applied — accepted risk

**Decision (26 Nov 2026):** the team will not enforce HTTPS for RPC or Relay URLs. Operators commonly run the bot next to self-hosted RPC nodes on the same LAN, VPC, container network, or VPN and reach them over plain HTTP; refusing those URLs (as PR #395 proposed, with an allowlist opt-in) costs every such setup configuration for little gain, since an attacker positioned on a private network already has easier paths. The accepted residual risk is a plain-`http://` URL that crosses the internet: an on-path attacker could then forge gas prices (T5), receipts and Relay responses (T10), and read the Relay bearer token. Operators should use `https://` for any RPC or Relay endpoint outside their own network. Status stays ⬜; the ARI is unchanged.

**Plain-language:** Refuse non-HTTPS RPC and Relay URLs unless they point at the local machine, so that only the provider itself, not anyone on the network path, can lie about gas or receipts. The Relay bearer token is currently sent over whatever scheme is configured.

**Technical detail:**
- Anchors: `JsonRpc::new`, `fees::rpc_url`, `RelayClient::new`.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T5) Gas fee drain
- (T10) Relay foreign transaction

## (C14) Bind Relay receipts to the bot's own signed intent

**Status**: ⬜ Not Applied

**Plain-language:** Before reading fills from a Relay-reported transaction, require that it contains the bot's own wallet's "intent ran" event with the exact market, client order ID, and nonce the bot signed. Check that wrapper events come from the expected contract. The lost-reply recovery path already does this; extend it to the normal path.

**Technical detail:**
- Anchors: `read_receipt`, `relayed_intent_outcomes`, `lost_intent.rs`.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T10) Relay foreign transaction

## (C15) Never echo key material; redact `Debug`

**Status**: ✅ Applied (#400, merged 26 Nov). Private keys decode through `decode_secret_hex`, whose errors give only the problem and length; secrets-file parse errors give the path and line number, not the line; `KuruRpcTransactionClientConfig` has a redacting `Debug`. General hex parsers still quote values, deliberately, for RPC data and addresses. *(Updated 26 Nov 2026.)*

**Plain-language:** In place: most key-holding configuration types deliberately do not print themselves, and the main transport maps key errors to a generic message. Missing: the hex decoder echoes its input, secrets-file parse errors print the offending line, and one public Kuru configuration type prints its key when debug-formatted.

**Technical detail:**
- Anchors: `decode_hex_data`, `load_secrets_env`, `kuru2_onboard` `run`, `KuruRpcTransactionClientConfig`.
- Provenance: partial at `5a9b23e1`.

Threats Mitigated:
- (T11) Key echo in logs

## (C16) Strip URLs from network errors everywhere

**Status**: ⚠️ Partial

**Plain-language:** The trading crate removes URLs from network errors; the market-data crate's RPC client does not. Apply the same treatment there.

Threats Mitigated:
- (T20) RPC keys in logs

## (C17) Separate owner and trading keys; trade-only grant

**Status**: ✅ Applied

**Plain-language:** For KURU2, onboarding requires the owner and trading keys to differ and grants the trading key only trade permission. It signs the grant against a pinned account contract with a short deadline, and confirms the result on chain rather than trusting the Relay. A stolen trading key therefore cannot withdraw (but see T8).

**Technical detail:**
- Anchors: `crates/venues/src/kuru/v2/onboard.rs`.
- Provenance: observed at `5a9b23e1` (introduced in commit `99275f16`).

Threats Mitigated:
- (T8) Stolen trading key

## (C18) Reject unknown config keys

**Status**: ✅ Applied (PR #353, merged Nov 23)

**Plain-language:** In place: venue-level settings, including KURU2's, reject unknown keys; actor quantity and iteration limits and both drawdown limits are required. Missing: strategy, actor, and PnL-monitor parameters accept unknown keys. PR #353 rejects any key the strategy does not read, naming it and suggesting the closest valid key, and validates all committed configs. Venue, signal, and sampler configs remain out of scope.

Threats Mitigated:
- (T6) Silent risk-config typos

## (C19) Count outstanding IOC sells and pending cancels toward the short cap

**Status**: ✅ Applied (PR #355, merged Nov 23)

**Plain-language:** In place: the Aggressor counts its own in-flight IOCs toward its own limits when configured. Missing: the strategy-wide short cap ignored earlier-cycle IOC sells and released pending cancels early. PR #355 counts every actor's unanswered IOC sells and keeps a cancelled sell counted until the venue confirms the cancel. There is no strategy-level long cap by design.

Threats Mitigated:
- (T12) Short cap overshoot

## (C20) Every exit cancels orders; panic hook; order expiry

**Status**: ⚠️ Partial

**Plain-language:** In place: shutdown signals trigger a graceful cancel; venue errors attempt a graceful shutdown; startup cancels leftover orders, refuses a dirty account, and starts stopped. Since #324, NATS connection and read errors also go through the graceful cancel and venue sweep. Missing: panics bypass the cancel path, and on-chain orders carry no expiry.

Threats Mitigated:
- (T13) Exits leave orders resting

## (C21) Private single-use deploy staging; install only named files; remove after

**Status**: ✅ Applied (#394, merged 26 Nov). The bundle is generated on the operator's machine, uploaded with credentials into a random `mkdir -m 0700` directory, taken by root, installed by exact name, and removed (also on failure). The deploy refuses when the host checkout's commit differs from the bundle's. Residual: the release bundle's default local path on the operator's machine is a fixed `/tmp/algo-mm-release.tar.gz` (binaries, not credentials). *(Updated 26 Nov 2026.)*

**Plain-language:** Create the staging directory on the host with a random, root-owned, owner-only name, and fail if it already exists. Upload credentials into it with restrictive permissions. Install only the exact file names the generator produced, never wildcards. Delete the directory when done. Run the generator as the service user into a fresh `mktemp -d` directory and have root install only the unit names it produced; that also closes the service-owned-checkout path added by #317.

**Technical detail:**
- Anchors: `DEFAULT_BUNDLE_DIR`, `_install_services_command`, `build_host_deploy_plan`.
- Provenance: absent at `5a9b23e1`.

Threats Mitigated:
- (T7) Local root via staging
- (T14) Credentials in /tmp

## (C22) systemd sandboxing and per-service secrets

**Status**: ⬜ Not Applied

**Plain-language:** Services already run as a dedicated non-root user. Add the standard systemd isolation options: a private /tmp, no privilege gain, a read-only system, a protected home directory, and a minimal set of capabilities. Split the shared environment file so each recorder gets only its own credentials.

**Technical detail:**
- Anchors: `recorder_unit`, `viewer_unit`, and other unit builders in `services.py`; `spool_ingest.py`.
- Note: C21 and C22 are independent (different mechanisms), but C22 alone is counted as not applied.

Threats Mitigated:
- (T7) Local root via staging
- (T31) Service account reaches strategy keys — also run strategies from a root-owned install directory (for example `/opt/algo-mm/bin`) under their own user, with their own environment file. *(Extended 26 Nov 2026.)*

## (C23) Build in CI and ship artifacts; pin actions to SHAs

**Status**: ⚠️ Partial

**Plain-language:** In place: CI builds with locked dependencies and read-only permissions, and the CLA workflow never runs pull-request code. Since #317 the production build no longer runs as root. Missing: production builds the tip of a branch, as the service user, without locked dependencies, either in place or on a build host whose binaries are shipped unsigned (#373). The toolchain is installed by piping a download into a shell, and workflow actions are pinned by tag. There is no Python dependency manifest.

Threats Mitigated:
- (T15) Supply chain into root build

## (C24) Dashboard range cap, row limit, rate limit

**Status**: ⚠️ Partial (#397, merged 26 Nov). Ranges are capped at 92 days, coverage summaries merge contiguous segments in SQL, detail requests are counted before fetching, and every query is bounded. Missing: a rate limit (a Vercel firewall rule), so repeated requests with `refresh=1` still reach Postgres. *(Updated 26 Nov 2026.)*

**Plain-language:** Cap the queryable date range (31–90 days) — the essential fix, since cost is mostly per-day CPU — add a row limit, and add Vercel firewall rate limiting, or put the dashboard behind an access proxy. Use the project's role-restricted read-only database user for these queries.

Threats Mitigated:
- (T16) Dashboard cost abuse

## (C26) Generic API error responses

**Status**: ✅ Applied (#397, merged 26 Nov). Both APIs return generic messages for server errors and log the detail server-side. *(Updated 26 Nov 2026.)*

**Plain-language:** Return a generic message on unexpected errors and log details server-side.

Threats Mitigated:
- (T21) Dashboard error leakage

## (C27) Publish from scrubbed, squashed history

**Status**: ⬜ Not Applied

**Plain-language:** Create the public repository from a fresh, squashed history containing only `main`. Before that, replace the real bucket name, host paths, and any production research parameters or account numbers with placeholders. Run a full secret scanner over the result. Do not flip the existing repository to public, because every branch and commit message would go with it.

Threats Mitigated:
- (T17) Public-release disclosure

## (C28) Load environment files only from explicit paths

**Status**: ⚠️ Partial

**Plain-language:** The trading bot already loads only an explicitly named secrets file. Recorders and research programs still search upward for `.env`; give them an explicit flag instead.

Threats Mitigated:
- (T23) Planted `.env`

## (C29) Viewer server timeouts and size/connection caps

**Status**: ⬜ Not Applied

**Plain-language:** Add read timeouts, cap header line length and count, and cap concurrent connections. Change the manual-run doc to bind locally and use a tunnel.

Threats Mitigated:
- (T22) Viewer exhaustion

## (C30) Output escaping in all viewers

**Status**: ⚠️ Partial — the status stream and every inspected page escape their data, but the control-reply path returns a strategy's raw reply and one field reaches `innerHTML` (see T19). *(Updated 26 Nov 2026.)*

**Plain-language:** Every inspected HTML-rendering path escapes its data. The Rust viewer validates wallet addresses and transaction hashes before linking them. The Signal Viewer fetches trace data as JSON rather than embedding it in a script tag. Dashboard SQL is parameterized, and its table names are validated.

Threats Mitigated:
- (T19) Viewer XSS

## (C31) Security headers

**Status**: ⬜ Not Applied

**Plain-language:** Add a Content-Security-Policy (CSP, a browser mechanism restricting where scripts load from and who may frame the page) with `frame-ancestors 'none'`, plus `nosniff`, on both Vercel sites and the Rust viewer's responses.

Threats Mitigated:
- (T19) Viewer XSS/clickjacking

## (C32) CLA signatures recorded only on creation by the comment author

**Status**: ⬜ Not Applied

**Plain-language:** Record a signature only on newly created comments, or only when the editor is the comment's author. Cap the entity-name length, and protect the signature branch.

Threats Mitigated:
- (T24) CLA ledger forgery

## (C33) Notebook server log written owner-only

**Status**: ⬜ Not Applied

**Plain-language:** Create the notebook server's log file readable only by its owner.

Threats Mitigated:
- (T25) Jupyter token exposure

## (C34) Confirm a nonce is unused before re-signing

**Status**: ⬜ Not Applied

**Plain-language:** Before reusing a transaction slot after a node-reported error, confirm with the chain that the original transaction did not land, or mark the venue faulted.

Threats Mitigated:
- (T26) Nonce reuse

## (C35) Response-size caps, per-market book caps, disk watermark

**Status**: ⬜ Not Applied

**Plain-language:** Read external responses with a byte limit and truncate them in error messages. Cap tracked orders per market. Stop recording with an alert when disk space falls below a threshold.

Threats Mitigated:
- (T27) Resource exhaustion

## (C36) Live Viewer binds to loopback by default

**Status**: ✅ Applied

**Plain-language:** The viewer listens only on the local machine by default, including in the example production services file.

Threats Mitigated:
- (T22) Viewer exhaustion

## (C37) Expiring trading-key grant and a revoke command

**Status**: ⬜ Not Applied

**Plain-language:** Give the trading-key grant an expiry, ship a revoke command, and document rotation. Correct the docs to say plainly that a stolen trading key can trade funds away even though it cannot withdraw.

Threats Mitigated:
- (T8) Stolen trading key

## (C38) Bind market-data envelopes to their subject and instrument

*(New — Nov 2026, security re-review.)*

**Status**: ⬜ Not Applied

**Plain-language:** Before applying an envelope, check that its NATS subject is the one its header's instrument and channel map to (`market_data_subject_for_instrument`), that every update inside names that same instrument, and that it carries a `publisher_sequence`. Drop and report anything else. Must land before NATS per-identity permissions are relied on.

Threats Mitigated:
- (T28) One identity forges another venue's data

## (C39) Bind viewer control subjects to the strategy's own subject

*(New — Nov 2026, security re-review.)*

**Status**: ⬜ Not Applied

**Plain-language:** Accept a strategy status only when its NATS subject matches its `strategy_id`, derive the control subject from that rather than from the payload, make `NatsClient::publish_with_reply` reject subjects containing whitespace or control characters (as `subscribe` already does), and have the viewer return a typed, re-serialized control reply and escape every rendered field. Must land before NATS per-identity permissions are relied on.

Threats Mitigated:
- (T29) Control hijack and command injection
- (T19) Control-reply XSS

## (C40) Validate fetched manifest paths

*(New — Nov 2026, security re-review.)*

**Status**: ⬜ Not Applied

**Plain-language:** Reject any manifest segment `path` that is absolute, contains `..`, or resolves outside the market-data root, before building the local destination; apply the same check in signal-sampling prefetch and the catalog writer.

Threats Mitigated:
- (T30) Remote manifest writes arbitrary local files

## (C41) Pin Kuru signing context

*(New — Nov 2026, security re-review.)*

**Status**: ⬜ Not Applied

**Plain-language:** Require the chain ID from configuration and check the RPC against it (as `RpcTransport::connect` does for Crystal and Perpl); validate the Relay login challenge against its expected template (our wallet, the Relay's domain, bounded length) before signing; print the delegate, AccountCore, and Relay URL in the onboarding plan and refuse an environment override on a known chain without an explicit flag.

Threats Mitigated:
- (T32) Signing context from untrusted sources

## (C42) Root-owned wallet lock directory

*(New — Nov 2026, security re-review.)*

**Status**: ⬜ Not Applied

**Plain-language:** Create the lock directory root-owned through `tmpfiles.d`, verify its ownership at startup, and open lock files with `O_NOFOLLOW`.

Threats Mitigated:
- (T33) Local user plants or holds the wallet lock

# Appendix: STRIDE and LINDDUN Brainstorming

These analyses are brainstorming scaffolding, not the deliverable. Every bullet carries a disposition tag.

## Top-Level STRIDE Analysis

- **Spoofing**
    - Anyone on the bus can pose as a recorder publishing market data or the bot's own fills. `[→ T1]`
    - Anyone on the bus can pose as the operator sending control commands. `[→ T2]`
    - A rebinding website poses as the operator's own viewer page. `[→ T9]`
    - A Relay or plaintext-path attacker poses as the source of the bot's transaction outcome. `[→ T10]`
- **Tampering**
    - A manipulated reference market tampers with fair value. `[→ T3]`
    - Planted service files tamper with systemd as root. `[→ T7]`
    - A malicious dependency or push tampers with the production build. `[→ T15]`
    - A planted `.env` tampers with research and recorder settings. `[→ T23]`
- **Repudiation**
    - Control commands carry no sender identity, so who changed a loss limit cannot be established after an incident. `[→ T2]`
    - CLA signatures can be attributed to someone who did not make them. `[→ T24]`
- **Information Disclosure**
    - Key fragments in error output. `[→ T11]`
    - RPC provider keys in logs. `[→ T20]`
    - Storage credentials in `/tmp`. `[→ T14]`
    - Confidential strategy and infrastructure details in public history. `[→ T17]`
    - Internal error text from the Dashboard API. `[→ T21]`
    - Notebook token in a world-readable log. `[→ T25]`
- **Denial of Service**
    - Unbounded Dashboard queries. `[→ T16]`
    - Viewer slow-request exhaustion. `[→ T22]`
    - Oversized responses and order spam. `[→ T27]`
    - Dropping the bus connection to make the bot exit with orders resting. `[→ T13]`
    - Zeroing a signal divisor to halt the bot (fails safe; nuisance only). `[N/A — fails safe by stopping the strategy; no loss path found]`
- **Elevation of Privilege**
    - Bus access becomes strategy control. `[→ T2]`
    - Local user becomes root via deploy staging. `[→ T7]`
    - A trading key's trade permission becomes the ability to empty the account. `[→ T8]`
    - Fee and position-limit gaps let ordinary market activity exceed intended risk. `[→ T5, T12]`

## Top-Level LINDDUN Analysis

LINDDUN is a privacy-focused framework complementing STRIDE.

- **Linkability**
    - Live Viewer state and logs link wallet addresses to strategy behaviour and PnL; exposure is via T9/T22. Wallets are already public on chain. `[→ T9]`
- **Identifiability**
    - Contributor names and personal emails in git history become public at release. `[→ T17]`
- **Non-repudiation (Privacy Context)**
    - `[N/A — no end-user actions are recorded; the system processes market data and its own trading]`
- **Detectability**
    - Wallet lock-file names on shared hosts reveal which accounts trade there; minor. `[→ OQ6]`
- **Disclosure of Information (Privacy Context)**
    - `[N/A — no third-party personal data is processed; the Dashboard shows aggregate market statistics only]`
- **Unawareness**
    - `[N/A — no end users whose data is collected]`
- **Non-compliance**
    - The licence terms (no licence granted to users, while contributors are asked to grant rights via the CLA) may conflict with the stated goal of letting external developers build on the code. `[→ OQ1]`

# Maintenance Guidance for Future Agents

This document is intended to be refreshed iteratively rather than rewritten. Before substantive edits, follow these conventions:

1. **Re-anchor to a code commit.** Update the Codebase Snapshot in the intro to the then-current commit hash and record the date of the refresh.
2. **Re-compute the ARI** (per the ARI spec version cited in the footer; check https://github.com/kristovatlas/ari for updates) and report the delta vs. the previous version in the Change Log with its `Δ_scope / Δ_controls` decomposition — recompute a pivot when the threat set changed.
3. **Re-rank the Prioritized Remediation Backlog** from the updated per-threat residual masses, so the to-do list stays consistent with the grade.
4. **Re-check Trust Boundaries and Threat Actors.** New integrations or entry points usually add a boundary or an actor; ensure each remains wired to ≥1 threat, and each threat still cites its boundary and actor.
5. **Re-tag the Brainstorming Appendix.** Every STRIDE/LINDDUN bullet must still carry a resolving disposition tag.
6. **Add `(New — Month Year)` markers** to every new asset, threat, and countermeasure per the incremental update workflow. Strike through retired entries; never delete — deleting mitigated entries shrinks Risk Capacity and perversely raises the ARI (retention is a scoring requirement).
7. **Cross-check redesign impact.** When the user mentions a redesign, evaluate which threats it changes status on and which it introduces, and update the ARI accordingly. Present projected ARI alongside current ARI in the Proposed Changes and Redesigns section.
8. **Validate cross-references** before delivering (see Cross-Reference Validation in the skill).
9. **Bump the doc version** in the header on every substantive edit. Skill version is separate from doc version.
10. **Re-verify Technical-detail anchors.** On refresh, confirm each anchor still resolves at the new snapshot; update renamed or moved anchors (re-find by symbol) and re-stamp provenance — moving to per-anchor stamps if the block's observations now span commits.
11. **Refresh the Coverage & Unknowns map** to reflect what this pass examined, what remains unexamined, and what still could not be verified from code.

Project-specific: new venues add a TB4-style boundary and usually a T10-style "does the bot verify its own outcome?" question. New signals feeding fair value should be checked against T3/T4.

## Proposed Changes and Redesigns

The pending change is the **public release** itself. It does not alter code paths, but it turns T17 from hypothetical into certain if the full history is published, and it multiplies the reach of every inherited-default threat (T1, T2, T5, T6) across external developers (A11).

Projected ARI after the 26 Nov rescope (RC 74, RM 48.82): fixing C40 (T30) gives ≈ 60.6; also enabling C1 in production gives **≈ 49.8** and clears the "three or more open Highs" F gate (no High remains fully open); adding C38, C39 (needed before C1 is relied on; also closes the T19 control-reply XSS), and C14 gives **≈ 38.8**. C12 (gas ceiling), C13 (HTTPS), C5 (viewer controls), and the forged-session risk are team decisions recorded as accepted or deferred risks and are not counted in these projections. Recompute after implementation.

# Open Questions for the Team

1. **Licensing.** Cargo declares `UNLICENSED` and there is no LICENSE file, while CLA.md asks contributors to grant rights. What licence will external developers receive? Without one they have no right to use the code.
2. **Release mechanics.** Will the existing repository be made public (all branches and history), or will a fresh repository be published? This decides whether T17 is mitigated.
3. **NATS deployment.** Production NATS listens only on `127.0.0.1:4222` (documented in `docs/operations/nats-server.md`). Client authentication is merged (#396, #401) but not enabled. Open: when credentials roll out to every recorder, bot and viewer (per-unit env files need a generator change), and who holds SSH tunnels until then.
4. **Research artifacts.** Are the fitted parameters under `scripts/research/`, and the runtime directory and account ID used as examples in the live-strategies doc, real production values? (Deliberately not named here, per AGENTS.md.)
5. **Venue-side protections.** Do Kuru/KURU2, Crystal, Perpl, or HelloTrade enforce price bands or self-trade limits that would bound T3 or T8?
6. **Shared hosts.** Do production or research hosts have any other local users or services (relevant to T7, T14, T25, and wallet lock-file visibility)? The research host now runs the hourly stats job with a database URL that can write `hourly_market_stats` (#357) and can build binaries for production (#373). The checkout's git SSH key now lives under the service user's home: can that key push?
7. **Dashboard database role.** Is the Neon `DATABASE_URL` used by the public API a read-only role restricted to the two tables?
8. **Branch protection.** Is `license/cla` a required status check, and are `main` and `cla-signatures` protected?

## Coverage & Unknowns

- **Security re-review (26 Nov 2026, at `50624697`):** five independent reviewers (NATS and control plane; keys, signing and order entry; deployment, hosts and supply chain; web surfaces; untrusted-input parsing) worked from the code with a security-only scope and without this document, given only the list of accepted team decisions. Every High and Medium finding was then checked by two adversarial verifiers: P1/T30, K1/T10, N1/T28, N2/T29 confirmed; the recorder-account finding confirmed and downgraded to Medium (T31); release-binary authentication, `--locked`, the Jupyter log, forged block timestamps, clickjacking, and viewer credentials in unit files confirmed and downgraded to Low (folded into T15, T25, T27, T19, T22); a writable deploy key and a poisoned spool event refuted as security findings (the latter is a reliability bug). Not yet covered: Crystal and Drake book normalisation, the speculative proposed-channel engine, segment compaction, and the backfill binaries.
- **Examined (at `5a9b23e1`):** key loading and signing (EVM signer, EIP-1559 and EIP-712, KURU2 intents and onboarding, HelloTrade signing), gas fees, nonce handling, Relay receipts; actors, strategy runtime, order manager, execution guard, feed validity, live loop shutdown paths, strategy control; NATS client and publisher, live consumer, on-chain decoders, ClickHouse/Postgres access, market-data RPC client; Live Viewer HTTP server, all browser front ends, Data Dashboard API and lockfile (npm audit: 0 vulnerabilities), Signal Viewer, notebook launcher; deployment scripts, systemd generation, CI workflows, build script; git history regex secret scan, commit messages, and branch names.
- **Refresh (at `71cab076`):** every threat's mechanism and every countermeasure status was re-checked against code by three parallel read-only reviews, and the two new weaknesses (T1 reseeding snapshot, T7 service-owned generator) were re-verified by the lead reviewer. The ~39k changed lines in `crates/` were not re-audited outside these threats. New items folded into existing threats rather than given new IDs: the viewer's `/strategy-history` endpoint (T9, readable via rebinding) and its unbounded per-strategy-ID history map and discovery set (T22); #386's nonce check, which extends polling of an unconfirmed send but does not guard reuse after a refusal (T26).
- **Not examined:** Kuru v1 receipt decoding in full (KURU1 live trading has since been removed); Perpl and HelloTrade fill and recovery logic in depth; every centralized-exchange parser beyond an unwrap/slicing census; the Databento decoder and Avro allocation on downloaded segments; rclone/sync paths; simulator fidelity; the contents of approximately 200 unmerged branches; `cargo audit` (not installed); full-entropy secret scanning (gitleaks/trufflehog not installed).
- **Could not verify from code alone:** production NATS exposure and configuration; Cloudflare Access policy and cookie SameSite settings; Vercel and Neon configuration and database role permissions; venue-side price bands; whether reqwest error text includes the URL (T20, from library knowledge); browser private-network-access behaviour for T9; whether named research artifacts are production values; GitHub branch protection.

# Change Log

| **Date** | **Author / Trigger** | **ARI Δ** | **Summary of Changes** |
| --- | --- | --- | --- |
| 26 Nov 2026 | Security re-review and rescope at `50624697` | 52.8 → 66.0 (Δ_scope +13.2 / Δ_controls 0.0) | Rescoped to security holes only: retired T3, T4, T6, T12, T13 and their countermeasures C7, C10, C18, C19, C20 (out of scope; RC −19). Five independent Fable reviews plus adversarial verification added T28 (envelope not bound to subject), T29 (control-subject hijack and injection), T30 (manifest path traversal, High), T31 (service account reaches strategy keys), T32 (Kuru signing context), T33 (wallet lock directory), and C38–C42; re-opened T19 (control-reply XSS; C30 → Partial); re-confirmed T10; added release-hygiene items to T17. The score rose because coverage grew, not because anything regressed. |
| 26 Nov 2026 | Refresh to `50624697` after fix PRs merged | 68.3 → 52.8 (Δ_scope 0.0 / Δ_controls −12.0) | Verified in code: C10 (#354), C21 (#394), C15 (#400), C26 (#397) → ✅ Applied; C24 → ⚠️ Partial (no rate limit). C1 stays ⬜: client authentication merged (#396, #401) but not enabled. #405 merged (venue snapshots dropped on seeded order-by-order feeds; session changes logged). Grade stays F on the open-Highs gate (T1, T2, T3). Re-projected the backlog. |
| 26 Nov 2026 | Team decision on forged publisher sessions (T1) | 68.3 → 68.3 (no status change) | Holding the feed on every session change (#399) closed unmerged: it cancels all orders on every recorder restart. Forged-session book replacement accepted until NATS authentication is enabled; #405 logs session changes and drops venue snapshots on order-by-order feeds. |
| 26 Nov 2026 | Team decision on C5 Live Viewer controls | 68.3 → 68.3 (no status change) | Read-only default, control token and Host allowlist declined as an accepted risk: anyone able to use the viewer is meant to have write access; access is controlled by loopback binding, SSH tunnels and Cloudflare Access. Recorded the residual DNS-rebinding and local-program path under C5 and T9. |
| 26 Nov 2026 | Team decision on C13 HTTPS enforcement | 68.3 → 68.3 (no status change) | HTTPS enforcement for RPC and Relay URLs declined as an accepted risk: self-hosted nodes on private networks commonly use plain HTTP. PR #395 closed unmerged. Operators are advised to use `https://` for endpoints outside their own network. |
| 25 Nov 2026 | Team decision on C12 gas ceiling | 68.3 → 68.3 (no status change) | Default gas-fee ceiling deferred: the bot keeps following the RPC price and tips stay unlimited. Recorded the residual risk and historical mainnet fee data (max base fee 343 gwei) as a caveat under C12 and T5. |
| 25 Nov 2026 | Team decision on C1 transport | 68.3 → 68.3 (no status change) | C1 scoped: authentication and subject permissions everywhere; TLS only for NATS traffic that leaves the host, since loopback TLS adds per-message cost without a security benefit. |
| 25 Nov 2026 | Refresh to `71cab076` (93 commits) | 70.7 → 68.3 (Δ_scope 0.0 / Δ_controls −2.3) | C18 and C19 → ✅ Applied (#353, #355 merged); T6 and T12 marked mitigated. T7 likelihood Low → Medium: since #317 root runs the generator from a service-owned checkout. T1 strengthened: since #347 one forged snapshot under a new session replaces a book. T13, T15, C20, C23 updated for #324, #317, #373 (statuses unchanged). T5/C12 updated for #384 (cap still optional; tip-only cap and env override gaps). C1 kept ⬜ despite the new loopback NATS config. Removed KURU1 references (#302); fixed moved anchors; corrected a 55.42/54.42 typo in the initial breakdown. |
| November 2026 | Fix PRs #353, #354, #355 opened | 70.7 → 70.7 (Δ_scope 0.0 / Δ_controls 0.0) | Corrected T6: drawdown limits were already required; only optional keys were silently ignored (High → Medium). Re-upgraded T12 Low → Medium after a real-data reproduction exceeded the cap. Marked C10, C18, C19 as fix-in-review (statuses unchanged until merged). Recorded the decision not to build the C7 price guard. |
| November 2026 | Independent adversarial verification (four Fable sub-reviews) | 70.2 → 70.7 (Δ_scope +0.5 / Δ_controls 0.0) | No finding refuted. T12 downgraded Medium → Low (same-cycle IOCs are counted). Corrected projected post-fix ARI from 30.9 to 38.9 (arithmetic error). Narrowed T3 (Crystal/Perpl force post-only) and T5 (Relay pays KURU2 gas). Strengthened T1 (forged fills at any price, session bypass), T2 (two-step resume), T7 (file swap/symlink), T11 (owner key), T16 (CPU-bound cost). |
| November 2026 | Initial issuance — pre-public-release security review | — → 70.2 (initial) | Created A1–A11, TB1–TB9, TA1–TA9, T1–T27, C1–C37 (C3, C9, C25 unused). |

# Model and Methodology

- Skill: Threat Model Generation Skill v8
- ARI spec: v1.1 — https://github.com/kristovatlas/ari (the spec repository was not re-checked for a newer version during this run)
- Model used: claude-opus-5-5 (lead); the 26 Nov security re-review and its verification ran on claude-fable-5-2 (no model named "Mythos" was available)
- Model degradation: None — ran on the intended top choice.
- Method: the lead reviewer surveyed the repository and history, ran five parallel read-only sub-reviews (keys and signing; risk controls; market data and NATS; web surfaces; deployment and supply chain), and personally re-verified the load-bearing High findings in code: NATS `CONNECT` without credentials, zero-means-disabled drawdown, optional post-only, the single arrival-time feed-age call site, own Kuru fills derived from the feed, the viewer Host check, the optional gas cap, key echo in the hex decoder, and the `/tmp` glob install.
- Verification: every High and most Medium findings were re-checked by four independent adversarial sub-reviews on claude-fable-5-2 (the user asked for "mythos" subagents; no model of that name was available). One verifier had sight of a draft of this document, so it was not fully blind.
- Generated / refreshed: November 2026; refreshed 25 Nov 2026 against `71cab076` (three parallel read-only reviews on claude-opus-5-5, with lead re-verification of new findings)
- Initial issuance: November 2026
