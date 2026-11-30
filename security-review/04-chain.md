# On-chain order entry

This file has the findings with the prefix `CHN` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [CHN-01](#chn-01) | High | Verified | Crystal and Perpl order entry accept fills, units, and the starting position from one RPC endpoint with no second source |
| [CHN-02](#chn-02) | High | Verified | On-chain order entry signs the gas price that the RPC node reports, and no default fee cap exists |
| [CHN-03](#chn-03) | High | Not verified | Order entry takes the market scales from one RPC endpoint and applies the order caps before it scales the order |
| [CHN-04](#chn-04) | High | Not verified | Receipts and chain reads from one RPC endpoint set fills, order state and startup cancels with no check and no later reconciliation |
| [CHN-05](#chn-05) | High | Not verified | The adapter reads the receipt of any transaction hash from the Relay as the result of its intent |
| [CHN-06](#chn-06) | Medium | Verified | A Relay error code equal to the internal SIGNING_CLOSED marker makes the worker drop a sent call silently |
| [CHN-07](#chn-07) | Medium | Verified | A stored transport fault blocks the sweep of resting orders that follows a fatal error |
| [CHN-08](#chn-08) | Medium | Verified | One exchange transaction with an oversized request field stops every forwarded-mode Perpl venue |
| [CHN-09](#chn-09) | Medium | Verified | RPC and venue REST responses have no size limit, and gzip responses expand automatically |
| [CHN-10](#chn-10) | Medium | Verified | The limit on consecutive poll failures cannot trip when polling reads run on the reader thread |
| [CHN-11](#chn-11) | Medium | Verified | Crystal fill accounting compares f64 quantities with no tolerance, so a fill that is valid in raw units can stop the venue |
| [CHN-12](#chn-12) | Medium | Verified | The adapter reads a failed copy of an intent (NonceTooLow) as a final reject, and it resends an intent on the word of the Relay |
| [CHN-13](#chn-13) | Medium | Verified | The strategy process drops a KURU2 maker fill that is lost or matches no order, and does not reconcile the position |
| [CHN-14](#chn-14) | Medium | Verified | The transport accepts an empty eth_getLogs answer for a block behind the head, and a forwarded venue has no second check |
| [CHN-15](#chn-15) | Low | Verified | KURU2 order entry does not validate the market parameters that it reads; a zero or very large value causes a panic or a hang |
| [CHN-16](#chn-16) | Low | Verified | KURU_RELAY_URL accepts a cleartext http URL and any host, also on the production chain |
| [CHN-17](#chn-17) | Low | Verified | RPC response bodies and error messages go into error text, the journal, and the strategy log with no limit and no filter |
| [CHN-18](#chn-18) | Low | Verified | The Crystal adapter keeps each order for the life of the process and copies the full order state for each receipt |
| [CHN-19](#chn-19) | Low | Verified | The JSON-RPC client and other configurable endpoints accept plain-text schemes, and the client follows redirects and uses a constant request id |
| [CHN-20](#chn-20) | Low | Verified | The check of a forwarded request log does not include leverage or the last execution block, and covers post-only and IOC only by their effects |
| [CHN-21](#chn-21) | Low | Verified | The forwarded sweep after a fatal error numbers its cancels below the last forwarded request ID of the account |
| [CHN-22](#chn-22) | Low | Verified | A send that does not reach a node leaves a nonce gap that no code fills |
| [CHN-23](#chn-23) | Low | Verified | Account reads at startup and in the sweep use the latest block on each call and are not pinned to one block |
| [CHN-24](#chn-24) | Low | Verified | Direct order transactions have no execution deadline, so a delayed transaction stays valid |
| [CHN-25](#chn-25) | Low | Verified | In relay mode each KURU2 cancel goes through the Relay, so an unreachable Relay leaves the orders resting |
| [CHN-26](#chn-26) | Low | Verified | KURU2 direct order entry has no shutdown sweep, no slot read-back, and no method to cancel a signed transaction |
| [CHN-27](#chn-27) | Low | Verified | KURU2 order entry and kuru2_onboard sign for the chain ID that the RPC node reports |
| [CHN-28](#chn-28) | Low | Verified | The Crystal adapter ignores order events and fills of the account that agree with no tracked order |
| [CHN-29](#chn-29) | Low | Verified | The KURU2 receipt reader finds Relay outcome logs by topic only and does not check the address that emits them |
| [CHN-30](#chn-30) | Low | Verified | The KURU2 startup cancel does not fence each intent of an earlier run, and the shutdown sweep trusts the host clock |
| [CHN-31](#chn-31) | Low | Verified | The Perpl adapter reports a liquidator cancel as an expiry and does not detect a liquidation or a position that the fills do not explain |
| [CHN-32](#chn-32) | Low | Verified | The Relay client reads a reply of any size and decompresses gzip with no limit |
| [CHN-33](#chn-33) | Low | Verified | With `onchain_blocks` set to `proposed`, KURU2 maker fills come from blocks that are not final, and no code corrects them |
| [CHN-34](#chn-34) | Low | Verified | Fixed KURU2 gas limits let a market participant make an order that trades on arrival run out of gas |
| [CHN-35](#chn-35) | Info | Verified | Perpl forwarded order entry uses unchecked narrowing and addition on values from the config and the venue API |
| [CHN-36](#chn-36) | Info | Verified | The Crystal docs state that the adapter never placed a funded order, and some call encodings are not verified |
| [CHN-37](#chn-37) | Info | Verified | The on-chain clientOrderId of KURU2 is an unsalted hash of the internal order IDs |
| [CHN-38](#chn-38) | Info | Verified | Perpl direct order entry does not detect forwarded requests for the account, and the docs do not tell the operator to revoke forwarding |

<a id="chn-01"></a>
### CHN-01 · High · Crystal and Perpl order entry accept fills, units, and the starting position from one RPC endpoint with no second source

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Components: Crystal order entry: on-chain transport, startup checks, and starting position
- Locations: `crates/venues/src/evm/transport.rs:637`, `crates/venues/src/evm/transport.rs:683`, `crates/venues/src/crystal/venue/reconcile.rs:170`, `crates/venues/src/crystal/venue/reconcile.rs:201`, `crates/venues/src/crystal/rpc.rs:133`, `crates/venues/src/crystal/rpc.rs:49`, `crates/venues/src/crystal/rpc.rs:171`, `crates/runtime/src/venue_position.rs:47`

**Attacker.** A malicious or compromised RPC endpoint. An attacker on the network path, if `RPC_URL` uses plain HTTP. The code does not check the URL scheme.

**Preconditions.** The strategy process uses the endpoint as `RPC_URL`. The design has only one endpoint, thus this is the normal condition.

**Attack path.**

1. `CrystalMarketParams::fetch` reads `getMarket` and each token `decimals()` through the endpoint (crates/venues/src/crystal/rpc.rs:41, crates/venues/src/crystal/rpc.rs:78). `connect` reads the same values again through the same endpoint and compares the two answers (crates/venues/src/crystal/rpc.rs:133). An endpoint that gives the same false values two times passes.
2. The endpoint reports base decimals plus 2 and a scale factor times 100. `raw_base` multiplies the order quantity by the false scale (crates/venues/src/crystal/abi.rs:76). `GuardedExecutionVenue::submit` checks `max_order_quantity` and `max_order_quote_notional` before this conversion (crates/execution/src/limits.rs:120). A sell order then rests with 100 times the checked quantity. `base()` divides each fill by the false scale (crates/venues/src/crystal/abi.rs:111), thus the strategy counts 1 percent of each sell fill.
3. The endpoint answers `addressToUserId` with zero, or `getAllOrdersByCloid` with an empty list. `resting_orders` returns no order, and startup sends no cancel (crates/venues/src/crystal/rpc.rs:171). The endpoint answers the balance call with a false amount. `venue_starting_positions` subtracts the target base quantity and gives the result to the strategy (crates/runtime/src/venue_position.rs:47, crates/runtime/src/venue_position.rs:108).
4. During trading, the endpoint adds a `Fill` log for a resting order to an `eth_getLogs` answer. The transport checks only the block hash and the transaction index of the log (crates/venues/src/evm/transport.rs:656). `apply` accepts the log when side, price, and size agree with the tracked order, and emits `Filled` (crates/venues/src/crystal/venue/reconcile.rs:174). The adapter stops tracking the order (crates/venues/src/crystal/venue/reconcile.rs:201), but the order stays on the book.
5. The endpoint can also remove a real `Fill` log, or change the `status` and the `logs` of a receipt (crates/venues/src/evm/transport.rs:679).

**Impact.** The strategy trades with a false position. False fills move its orders, and its hedges on other venues. Real orders that the adapter no longer tracks stay on the book at old prices, and no component cancels them. False decimals make the order size on the chain larger than the per-order caps and the position limits permit. A false startup answer leaves old orders resting or sets a false starting position. The account is read one time at startup. No component compares the position with the account during a run.

**Evidence.**

- `crates/venues/src/crystal/rpc.rs:76-77`: `` `/// Read a market's parameters from the router, so configuration cannot disagree with the chain.` crates/venues/src/crystal/rpc.rs:133: `if !ChainMarket::read(transport.json_rpc(), &router_address, &market)?.matches(params) {` (the second read uses the same endpoint as the first read) crates/venues/src/crystal/rpc.rs:171-173: `if read_uint(&user)? == 0 { // No router user yet, so no order either. return Ok(Vec::new());` crates/venues/src/evm/transport.rs:635-637: `let logs = self.read("eth_getLogs", json!([{"address": self.contract, "blockHash": hash, "topics": self.log_filter()}]),` crates/venues/src/crystal/venue/reconcile.rs:201: `order.live = remaining != 0;` crates/runtime/src/venue_position.rs:47-50: `let balances = balance_reader(config, address)?.read()...; let position = read.position(&balances)?;` crates/execution/src/limits.rs:45: `if base_quantity > max_base_quantity {` (the cap sees the quantity before `raw_base` applies the decimals that the endpoint gave) ``

**Existing mitigations.** The transport checks the chain ID answer (crates/venues/src/evm/transport.rs:254). Each transaction has the constant chain ID 143, calls only the configured router, and sends no value (crates/venues/src/evm/transport.rs:757). The transport checks block parent hashes, log block hashes, and receipt transaction hashes (crates/venues/src/evm/transport.rs:611, crates/venues/src/evm/transport.rs:656, crates/venues/src/evm/transport.rs:555). A fill must agree with the tracked order (crates/venues/src/crystal/venue/reconcile.rs:174). The HTTP client checks TLS certificates when the URL uses HTTPS. The drawdown limits and the position limits bound the loss only when their inputs are correct.

**Recommendation.** Add a reconciliation on a timer: read the base balance, subtract the target base quantity, and compare the result with the strategy position. Set `Stopped` mode and cancel the orders when the difference is larger than a tolerance. Let the operator set a second endpoint for the startup reads (market parameters, resting orders, balances) and for this reconciliation, and refuse to start when the endpoints disagree. Put the expected token addresses and decimals in the config and compare them with the chain. Read logs with `eth_getBlockReceipts` and check them against the header `logsBloom`, as the proposed channel does. Refuse a plain HTTP `RPC_URL` unless the host is loopback.

**Verification.** 3 of 3 verifier checks confirm the weakness. 3 reviewers reported it independently. Correction from a verifier: 1. Impact of false decimals: only sell orders become larger. For a buy, `resting_size` returns the quote amount, and the false scale factor cancels the false decimals (crates/venues/src/crystal/abi.rs:86, crates/venues/src/crystal/abi.rs:99). The account base balance bounds the sell size on the chain. The repository does not contain the router contract, thus I cannot confirm the router behavior when the balance is too small (a revert is probable). 2. Fund loss is not direct. The endpoint cannot sign. A loss occurs only when a market participant (possibly the same attacker) trades against orders that the strategy prices or sizes from the false position. On this spot venue, the venue balances of the account bound that loss. Hedges on other venues add exposure up to the limits of those venues. 3. A false fill stops the tracking of an order only when its `remaining` is 0 (crates/venues/src/crystal/venue/reconcile.rs:201). A false partial fill changes the position but keeps the order tracked. 4. "No component cancels them" is true during the run. The fatal sweep and the next startup do read the resting orders and cancel them (crates/venues/src/crystal/mod.rs:68, crates/venues/src/crystal/mod.rs:50), but through the same endpoint. 5. The network-path attacker needs a non-default configuration. The documentation gives an HTTPS endpoint as the default (docs/quickstart.md:124), and the HTTP client checks TLS certificates. That part of the attack path is medium at most. The missing scheme check is correct (crates/venues/src/evm/fees.rs:31). 6. Add to the locations: crates/venues/src/crystal/abi.rs:76 (raw size conversion), crates/venues/src/crystal/abi.rs:42 (the only bounds on chain parameters), crates/runtime/src/crystal.rs:56 (single endpoint for the parameter fetch), and crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:477 (the one account read, at startup). 7. The recommendation is sound. The bloom check that it refers to exists in crates/market_data/src/onchain/proposed_logs.rs:99. A bloom check does not help against an endpoint that also controls the header answer, thus the second endpoint and the timed balance reconciliation are the primary controls. Correction from a verifier: 1. Attack path step 2. `raw_base` multiplies by ten to the power of the false base decimals, not by the scale factor (crates/venues/src/crystal/abi.rs:76). With the values in the finding, only sell orders become larger. A buy order keeps its true collateral, because `resting_size` divides by the false scale factor (crates/venues/src/crystal/abi.rs:84-99). To make buy orders larger, the endpoint increases the quote decimals and decreases the scale factor. The factor is always a power of ten. The real transaction succeeds only if the wallet holds that quantity of base. If it does not, the transaction reverts and the strategy gets a rejection. Thus a factor of 10 is more probable than 100. The fee is also false: `fee_quote` becomes a large rebate (crates/venues/src/crystal/venue/reconcile.rs:191-195), thus PnL and drawdown look better than they are. 2. Attack path step 4, additions. `apply` does not check the low 41 bits of the pointer. An `OrdersUpdated` log with kind 0 or 1 and no pending action sets the order to not live and emits `Expired`, with no price check and no size check (crates/venues/src/crystal/venue/reconcile.rs:150-157). This is an easier method to make the adapter stop tracking a resting order. The parent hash check is only a self-consistency check, because the transport does not verify the header (crates/venues/src/evm/transport.rs:609). 3. Impact. "No component cancels them" is correct during the run. Shutdown cancels only tracked orders. The fatal sweep and the next startup read `getAllOrdersByCloid` through the same endpoint (crates/venues/src/crystal/mod.rs:50-57, crates/venues/src/crystal/mod.rs:61-78). They cancel these orders only if the endpoint answers correctly at that time. The effect on other venues needs a strategy with more than one venue. 4. Attacker. The network path variant needs a plain HTTP `RPC_URL`. The quick start uses an HTTPS URL (docs/quickstart.md:124). That variant is a non-default configuration, thus medium for that variant only. The document also says that no funded order has been placed through the adapter yet (docs/venues/order-entry/crystal.md:185). 5. Recommendation. A `logsBloom` check against a header from the same endpoint does not stop a malicious endpoint, because the endpoint can make the header. That check finds only incomplete answers from an honest endpoint. The effective controls are the second endpoint, the position reconciliation through it, and the expected decimals and scale factor in the config. 6. Adjacent observation, not a claim of this finding. With no fee caps set, which is the default, the fee of each transaction comes from `eth_gasPrice` of the same endpoint, with only a u64 bound (crates/venues/src/evm/fees.rs:134, crates/venues/src/evm/fees.rs:159-161). Make sure that a different finding includes this. Correction from a verifier: 1. Impact bound: the attack does not drain funds directly. The endpoint cannot sign, and each transaction calls only the configured router with value 0 (crates/venues/src/evm/transport.rs:757). The loss occurs through trading: a false position, false hedges, orders that the adapter no longer tracks, and sell orders larger than the caps. The balances that the account holds for the venue bound the loss. 2. The false-decimals step changes only sell orders. The buy quote size and the raw price stay the same (crates/venues/src/crystal/abi.rs:56, crates/venues/src/crystal/abi.rs:86). The oversize sell order rests at the price that the strategy selected, thus the damage is inventory beyond the limits and wrong accounting, not a sale at a bad price. The factor is a power of 10. The repository does not contain the router contract, thus it does not show if the router refuses a sell order larger than the account balance. The statement of 100 times is an upper example, not a proven result. 3. The network-path attacker needs a non-default condition: an `RPC_URL` with plain HTTP. The repository defaults use HTTPS (.env.example:1, docs/quickstart.md:124), and the client checks certificates. Rate this sub-path medium. The missing scheme check is a hardening gap. 4. Exposure today: docs/venues/order-entry/crystal.md:185 says `no funded order has been placed through the adapter yet`. The Crystal adapter is production code, but the documentation says it has not traded funds. The risk applies to future use, including external developers after the release. 5. Scope: the log and receipt weakness is in the shared on-chain transport (crates/venues/src/evm/transport.rs:635), not only in Crystal. Other venues on that transport have the same trust in the endpoint. 6. A malicious endpoint can always refuse or delay transactions, and no client check prevents that. With true data, the pending timeout stops the venue (crates/venues/src/evm/transport.rs:546). The finding adds forged data, which hides the fault and prevents that stop. The fatal-error sweep and the startup cancel also read the order list through the same endpoint (crates/venues/src/crystal/rpc.rs:175), thus they do not help against this attacker. 7. Recommendation priority: expected token addresses and decimals in the config, and a balance comparison on a timer, give the largest reduction for the smallest change. A second endpoint is an option for operators.

<a id="chn-02"></a>
### CHN-02 · High · On-chain order entry signs the gas price that the RPC node reports, and no default fee cap exists

- Severity: High. Status: Verified. Category: trust-in-external-data.
- Components: EVM fees and transaction signing (crates/venues/src/evm/fees.rs, RpcTransport::send, Kuru sign_transaction)
- Locations: `crates/venues/src/evm/fees.rs:134`, `crates/venues/src/evm/fees.rs:159`, `crates/venues/src/evm/fees.rs:148`, `crates/venues/src/evm/transport.rs:749`, `crates/venues/src/kuru/mod.rs:1465`, `crates/venues/src/evm/gas_spent.rs:19`, `crates/runtime/src/onchain.rs:9`, `docs/operations/live-strategies.md:174`

**Attacker.** A malicious or compromised RPC endpoint. Also an attacker on the network path when RPC_URL uses http.

**Preconditions.** MAX_FEE_PER_GAS_WEI and MAX_PRIORITY_FEE_PER_GAS_WEI are not set. This is the documented default. The venue pays its own gas: Crystal, Perpl with direct order entry, or KURU2 with order_entry direct.

**Attack path.**

1. GasFees::start reads eth_gasPrice. refresh_gas_price reads it again each second (fees.rs:139-157).
2. The attacker answers eth_gasPrice with a large value P. fetch_gas_price accepts each value that fits in u64 (fees.rs:159-162).
3. GasFees::current returns (P, P) when the two caps are not set (fees.rs:134).
4. RpcTransport::send signs the transaction with max_fee_per_gas = P and max_priority_fee_per_gas = P (transport.rs:749-766). KuruRpcTransactionClient::sign_transaction does the same (kuru/mod.rs:1465-1476).
5. Monad charges gas_limit \* min(max_fee, base_fee + priority_fee). With the two values equal to P, the charge is gas_limit \* P. The gas limits are constants from 250,000 to 1,500,000.
6. The attacker sets P near (native balance / gas_limit). One order transaction then spends almost all the native balance of the wallet.

**Impact.** The wallet loses its native balance as fees. The part above the base fee is the priority fee, which the block producer receives. The attacker gets the funds if the attacker produces the block or cooperates with the producer. After the loss the wallet cannot pay gas for cancels, so resting orders stay on the book. No cumulative limit exists, so a real fee spike on the network also has no cost limit.

**Evidence.**

- `crates/venues/src/evm/fees.rs:134`: `` `(None, None) => (gas_price(), gas_price()),` crates/venues/src/evm/fees.rs:160-161 `let wei = rpc.hex_u128("eth_gasPrice", json!([]))?;` and `u64::try_from(wei).map_err(|_| EvmError::new(format!("gas price {wei} exceeds u64")))` crates/venues/src/evm/transport.rs:749 `let (max_fee_per_gas, max_priority_fee_per_gas) = self.fees.current();` crates/venues/src/evm/fees.rs:7 `//! Monad charges `gas_limit * min(max_fee, base_fee + priority_fee)`. Either` docs/operations/live-strategies.md:170 `- An on-chain strategy needs only `STRATEGY_PRIVATE_KEY` and `RPC_URL`; a` docs/operations/live-strategies.md:174 `- Neither set: pay the network gas price (`eth_gasPrice`, refreshed every` crates/venues/src/evm/gas_spent.rs:19 `pub(crate) fn charge(&self, gas_limit: u64, effective_gas_price: Option<&str>) {` (a total for telemetry; no limit reads it) ``

**Existing mitigations.** FeeCaps supplies optional caps. FeeCaps::validate rejects a max fee of 0 and a priority fee above the max fee (fees.rs:68-84). With only the priority fee set, the charge follows the real base fee. Gas limits are constants and do not come from eth_estimateGas (crystal/abi.rs:161-164, perpl/abi.rs:70-73). The transaction value is always 0 (transport.rs:764). GasSpent counts the spend for telemetry only.

**Recommendation.** Make a max fee cap mandatory for each venue that pays gas, or apply a conservative built-in ceiling when no cap is set. Do not use the full RPC gas price as the priority fee. Refuse a gas price that is many times the last accepted value. Add a gas budget for each run that stops the venue when the spend is above it.

**Verification.** 6 of 6 verifier checks confirm the weakness. 8 reviewers reported it independently. Correction from a verifier: 1. Attack path, step 6. The words "one order transaction" are not always correct. The attacker does not select the next action, and the gas limit depends on the action: Crystal 250,000 to 600,000 (crates/venues/src/crystal/abi.rs:161), Perpl 300,000 to 1,500,000 (crates/venues/src/perpl/abi.rs:70). When P is above balance / gas_limit, the node refuses the send and the venue stops (crates/venues/src/evm/transport.rs:494). The repository does not show the balance rules of the chain, so I cannot verify the single-transaction case. The result does not change: a small number of transactions spend the balance. 2. Gas limits. The KURU2 direct limits are not constants. The defaults are 420,000 plus 100,000 for each order, and 600,000 for an IOC (crates/venues/src/kuru/v2/mod.rs:66, kuru/v2/mod.rs:141). The operator can change them in the venue config and in the environment (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:89). The endpoint cannot change them. 3. Preconditions. KURU2 direct also reads caps from the venue config (kuru_live.rs:108). The documented direct example sets `max_priority_fee_per_gas_gwei: 2` (docs/venues/order-entry/kuru2.md:226). A developer who copies it gets the branch at crates/venues/src/evm/fees.rs:133, where the charge follows the real base fee. Crystal and direct Perpl have no config field and no such example. These two venues are open by default. KURU2 through Kuru Relay and forwarded Perpl sign no transaction with these fees (transport.rs:743). 4. Impact. The statement about cancels is correct, but it is not an added capability. The stated attacker receives each raw transaction and can already drop cancels. One more fact supports the statement: after a refused send, `RpcTransport::send` returns the latched fault (transport.rs:740). Thus the sweep after a fatal error cannot send its cancels through the same transport (crates/venues/src/crystal/mod.rs:61, crates/venues/src/crystal/rpc.rs:204). This fact is outside this finding. 5. Recommendation. A mandatory max fee cap alone is not sufficient. With `MAX_FEE_PER_GAS_WEI` alone, the code signs the two fees as min(P, cap) (fees.rs:129). The endpoint can then make each transaction pay the full cap. Bound the priority fee with a value that does not come from the endpoint. Keep the built-in ceiling and the gas budget for each run. Read the budget from a source that the endpoint does not control, because the receipt price and the balance come from the same endpoint. 6. Locations to add: crates/venues/src/evm/fees.rs:129, crates/venues/src/evm/sync_send.rs:292, crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:108, crates/runtime/src/bin/algo_mm_bot/live.rs:1036. Correction from a verifier: The severity and the main attack path stay as reported. These are small corrections. 1. Preconditions: add that Perpl `direct` is the default (crates/config/src/lib.rs:727-728, docs/venues/order-entry/perpl.md:8) and that Crystal always pays its own gas. Thus the default configuration is exposed on these two venues. KURU2 `direct` is not the default (crates/config/src/lib.rs:212 names `relay` as the default). 2. Attack path step 5: the gas limits are constants only for Crystal and Perpl. For KURU2 `direct`, the venue config and the environment set them, and a packed call uses 420,000 plus 100,000 for each order (crates/venues/src/kuru/v2/mod.rs:66-68 and 133-143). A large packed call can be above 1,500,000. 3. Attack path step 6: the claim that one transaction spends almost all the balance agrees with the formula in fees.rs:7. Other Monad balance rules are not in the repository, so I cannot confirm that one transaction is always sufficient. A lower value of P on many transactions gives the same result. 4. Existing mitigations: add that KURU2 `direct` also reads caps from `venue.max_fee_per_gas_gwei` and `venue.max_priority_fee_per_gas_gwei` (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:108-124). The documented KURU2 example sets only the priority fee (docs/venues/order-entry/kuru2.md:226). That mode is safe from a false gas price (fees.rs:133). Crystal and Perpl have no config field for caps; only the two environment variables apply. 5. Attacker: the network path variant needs an `http://` value in `RPC_URL`. The code has no scheme check (crates/venues/src/evm/rpc.rs:123-129). The documented examples use `https://` (docs/quickstart.md:124). That variant is a non-default configuration, so it is medium. 6. Impact: add that the operator telemetry comes from the same endpoint. The gas total uses the receipt field `effectiveGasPrice` (crates/venues/src/evm/transport.rs:713-714), and the MON balance uses `eth_getBalance` on `RPC_URL` (crates/venues/src/wallet_balances.rs:280, crates/runtime/src/wallet_telemetry.rs:241). Thus the endpoint can hide the loss from the Live Viewer. Also say that the loss is limited to the native balance; trading inventory is not reachable on this path. 7. Recommendation: a check against the last accepted value is not sufficient alone, because the endpoint can increase the value in small steps each second. Put these two controls first: a fixed default priority fee, which makes the charge follow the real base fee (fees.rs:133), and an absolute maximum fee. Keep the gas budget for each run, but calculate it from the signed maximum fee and not from RPC data. 8. Locations: add crates/venues/src/evm/fees.rs:153 (the store with no check), crates/venues/src/evm/transport.rs:330 and crates/venues/src/kuru/mod.rs:1378 (the two `GasFees::start` calls), and crates/config/src/lib.rs:727 (the Perpl default). Correction from a verifier: Severity: medium, not high. The loss is limited to the native gas balance of the signer wallet. Trading funds, collateral, and keys are not reachable through this path. Preconditions: for KURU2 with `order_entry` `direct`, the venue config fields `max_fee_per_gas_gwei` and `max_priority_fee_per_gas_gwei` must also be unset (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:108-124). The documented KURU2 `direct` example sets the priority fee (docs/venues/order-entry/kuru2.md:226), which is the safe branch. The realistic affected defaults are Crystal and Perpl with `direct` order entry. Attack path, step 6: the gas limit changes with the action (cancel 250,000, limit 350,000, IOC 600,000 on Crystal). The attacker must set P for the largest gas limit that the bot will send, or the node refuses the transaction for insufficient balance. One transaction then spends a large part of the balance, not always almost all of it. Impact: say that the attacker gain depends on block production, which the repository does not show. Say that the network-path attacker needs a non-default `http` RPC_URL, because the documented default is https (docs/quickstart.md:124). Remove the stuck-order point as a separate impact, or mark it as not incremental. Locations: all eight locations are correct. Add crates/runtime/src/perpl.rs:124 (the Perpl read of the caps) and crates/venues/src/evm/rpc.rs:124 (no URL scheme check). Recommendation: keep it. The lowest-cost fix is a built-in ceiling on `gas_price()` in the `(None, None)` and `(None, Some)` branches of `GasFees::current`, plus a priority fee that is not the full RPC gas price.

<a id="chn-03"></a>
### CHN-03 · High · Order entry takes the market scales from one RPC endpoint and applies the order caps before it scales the order

- Severity: High (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: KURU2 order entry: startup reads (fetch_kuru2_params), order caps (GuardedKuruExecutionClient), price and size encoding
- Locations: `crates/venues/src/kuru/v2/startup.rs:29`, `crates/venues/src/kuru/v2/startup.rs:109`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:135`, `crates/venues/src/kuru/mod.rs:484`, `crates/venues/src/kuru/mod.rs:1693`, `crates/venues/src/kuru/v2/mod.rs:302`, `crates/venues/src/kuru/v2/mod.rs:326`, `crates/venues/src/kuru/v2/receipt.rs:140`

**Attacker.** A malicious or compromised RPC endpoint (the endpoint in RPC_URL), or an attacker on the network path when RPC_URL uses http. The same party also rests orders in the KURU2 market.

**Preconditions.** The strategy process starts and reads the market through the hostile endpoint. Relay order entry and direct order entry are both affected. Direct fund loss needs an order that can trade on arrival (an Aggressor IOC, or a Quoter order without post_only), or an empty opposite side of the book.

**Attack path.**

1. At startup, `fetch_kuru2_params` reads `getMarketParams()` through `client.rpc.eth_call` (crates/venues/src/kuru/v2/startup.rs:18-36). It keeps `price_precision`, `size_precision`, `tick_size` and `min_quote_notional`. No second source confirms these values.
2. The endpoint returns a `size_precision` that is 1000 times the true value, or a `price_precision` that is 10 times the true value.
3. `check_kuru2_tick_size` (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:128-144) only requires that `venue.tick_size * price_precision / tick_size` is a whole number of 1 or more. A whole multiple of the true precision passes.
4. The strategy sends an order. `GuardedKuruExecutionClient::check_order` (crates/venues/src/kuru/mod.rs:477-487) compares the unscaled price and quantity with the caps.
5. `raw_price` and `raw_size` (crates/venues/src/kuru/v2/mod.rs:302 and 326, crates/venues/src/kuru/mod.rs:1693) multiply by the false precision. The signed call has a size 1000 times the cap, or a price 10 times the intended price.
6. `filled_event` (crates/venues/src/kuru/v2/receipt.rs:140-141) divides the receipt fills by the same false precision. The strategy records fills of normal size. Position limits do not stop the next order.
7. The orders of the attacker rest at prices far from the market. They trade against the orders of the strategy.

**Impact.** The caps `max_order_quantity` and `max_order_quote_notional` do not limit the on-chain order. An order can trade up to the AccountCore balance of the account at prices far from the market. The recorded position is wrong by the same factor, so position limits do not stop the subsequent orders.

**Evidence.**

- `crates/venues/src/kuru/v2/startup.rs:29`: `` `let data = call(views::GET_MARKET_PARAMS, &[])?;` crates/venues/src/kuru/v2/startup.rs:33 `let size_precision = market.size_precision;` crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:135-137 `let raw = tick_size * params.price_precision as f64;` `let ticks = raw / context.tick_size as f64;` `if (ticks - ticks.round()).abs() > 1e-9 || ticks.round() < 1.0 {` crates/venues/src/kuru/mod.rs:485 `.check("Kuru", action, internal_order_id, price, base_quantity)` crates/venues/src/kuru/v2/mod.rs:302 `let scaled = price * params.price_precision as f64;` crates/venues/src/kuru/mod.rs:1693 `let scaled = value * precision as f64;` crates/venues/src/kuru/v2/receipt.rs:140-141 `price: f64::from(fill.price) / params.price_precision as f64,` `quantity: fill.fill_size as f64 / params.size_precision as f64,` ``

**Existing mitigations.** `check_kuru2_tick_size` refuses a tick that is not a whole multiple (crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:137). The venue does not rest a post_only order that crosses. The contract refuses an order that the account cannot fund. A maker fill from the live stream that is larger than the order remainder stops the strategy (crates/execution/src/transitions.rs:163), but only after the fill. The recorder validates the same views (crates/venues/src/kuru2/definition.rs:88-119), but order entry does not use that code.

**Recommendation.** Pin `price_precision`, `size_precision`, the tick and the token addresses in the runtime config or in a checked-in market definition. Refuse to start when the chain answer is different. Read the views from a second independent endpoint and compare the answers. Apply the caps to the raw price and size that the call carries. Compare the price and size in the live record of the receipt with the order.

**Verification.** 2 of 2 verifier checks confirm the weakness. Verification is not complete.

<a id="chn-04"></a>
### CHN-04 · High · Receipts and chain reads from one RPC endpoint set fills, order state and startup cancels with no check and no later reconciliation

- Severity: High (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: KURU2 receipt handling (direct sends and the receipt poller) and startup reads
- Locations: `crates/venues/src/kuru/sync_send.rs:112`, `crates/venues/src/kuru/mod.rs:1516`, `crates/venues/src/kuru/mod.rs:1592`, `crates/venues/src/kuru/mod.rs:1596`, `crates/venues/src/kuru/mod.rs:1604`, `crates/venues/src/kuru/v2/receipt.rs:47`, `crates/venues/src/kuru/v2/receipt.rs:83`, `crates/venues/src/kuru/v2/receipt.rs:330`

**Attacker.** A malicious or compromised RPC endpoint (RPC_URL), or an attacker on the network path when RPC_URL uses http.

**Preconditions.** The strategy process uses the endpoint for sends, receipts and startup reads. Relay order entry and direct order entry both read receipts from RPC_URL.

**Attack path.**

1. A direct send calls `eth_sendRawTransactionSync` (crates/venues/src/evm/sync_send.rs:290-292). `KuruSendOutcomes::finish` gets the answer as the receipt (crates/venues/src/kuru/sync_send.rs:99-124). A send with no answer and each Relay send use `eth_getTransactionReceipt` (crates/venues/src/kuru/mod.rs:1516-1518).
2. `into_kuru_receipt` (crates/venues/src/kuru/mod.rs:1585-1609) copies `status`, `transactionHash` and `logs`. It does not compare the hash with the hash that `SignedTransaction::new` computed.
3. `events_from_receipt` builds the order events from these fields (crates/venues/src/kuru/v2/receipt.rs:289-351). 3a. The endpoint gives status `0x0` for a transaction that succeeded. Each leg gets a reject (receipt.rs:330-340). Each slot becomes free (receipt.rs:304-308). The orders rest on chain and no order record names them. 3b. The endpoint adds `TradesPacked` records. `read_receipt` makes one `Filled` event for each record (receipt.rs:83-113, 123-146). The position changes, but no trade occurred. 3c. The endpoint removes logs. A placement gets `transaction succeeded without a result for this order` (receipt.rs:175-183). A cancel gets `order already filled` (receipt.rs:164-172).
4. At startup the endpoint answers 0 to each `getOrderId` call (crates/venues/src/kuru/v2/startup.rs:282-304). `cancel_resting` sends no cancel. The balance read for the starting position uses the same endpoint (crates/runtime/src/venue_position.rs:47-50).
5. During the run, no code reads the slots or the balances again to compare. `WalletMonitor` reads balances only for display (crates/runtime/src/wallet_telemetry.rs:113-148).

**Impact.** The attacker sets the position that the strategy acts on. Position limits and the PnL monitor use false numbers, and real orders follow from them. Orders can rest on chain with no order record, so no cancel names them. The difference stays until the next restart, and the restart reads the same endpoint.

**Evidence.**

- `crates/venues/src/kuru/mod.rs:1592`: `` `tx_hash: self.transaction_hash,` crates/venues/src/kuru/mod.rs:1596 `success: self.status == "0x1",` crates/venues/src/kuru/mod.rs:1604 `data: decode_hex_data(&log.data).unwrap_or_default(),` crates/venues/src/kuru/sync_send.rs:112 `let receipt = receipt.into_kuru_receipt(submit_start, submit_done, None);` crates/venues/src/kuru/v2/receipt.rs:47-52 `let Ok(updates) = decode_book_updates(&log.data) else {` ... `continue;` crates/venues/src/kuru/v2/receipt.rs:330-336 `let Some(results) = results else {` ... `RejectReason::Reverted(revert::REVERTED_REASON.to_owned()),` crates/venues/src/kuru/v2/startup.rs:300-302 `if order_id != 0 {` `occupied.push(OccupiedSlot { slot, order_id });` ``

**Existing mitigations.** The receipt reader ignores logs from other addresses (crates/venues/src/kuru/v2/receipt.rs:43-45). The order manager refuses a fill above the order remainder or with the wrong side, and deduplicates fill IDs (crates/execution/src/transitions.rs:139-168). Startup reads the slots again after its cancels (crates/venues/src/resting_at_startup.rs:74-99), through the same endpoint. The HTTP client checks the certificate of an https URL. A cancel that gets `order already filled` and no fill in 60 s starts a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:490, 574-598).

**Recommendation.** Compare the receipt hash with the locally computed hash. Make a receipt that has an unreadable market log, or no record for a leg, a fatal error. On a timer, read `getOrderId` for the 62 slots and the AccountCore balances, compare them with the slot book and the strategy position, and stop on a difference. Use a second independent endpoint for this reconciliation. Confirm each fill of the account against the live stream record of the same transaction. Refuse an http RPC_URL for a host that is not loopback.

**Verification.** 2 of 2 verifier checks confirm the weakness. Verification is not complete.

<a id="chn-05"></a>
### CHN-05 · High · The adapter reads the receipt of any transaction hash from the Relay as the result of its intent

- Severity: High (as reported). Status: Not verified. Category: trust-in-external-data.
- Components: KURU2 Relay order entry: crates/venues/src/kuru/v2/receipt.rs, relay.rs, relay_send.rs, and the receipt poller in crates/venues/src/kuru/mod.rs
- Locations: `crates/venues/src/kuru/v2/relay.rs:268`, `crates/venues/src/kuru/v2/relay_send.rs:353`, `crates/venues/src/kuru/mod.rs:1089`, `crates/venues/src/kuru/mod.rs:1603`, `crates/venues/src/kuru/v2/receipt.rs:43`, `crates/venues/src/kuru/v2/receipt.rs:68`, `crates/venues/src/kuru/v2/receipt.rs:111`, `crates/venues/src/kuru/v2/receipt.rs:171`

**Attacker.** A malicious or compromised Kuru Relay. An attacker on the network path has the same position when KURU_RELAY_URL uses http (finding 6).

**Preconditions.** The venue uses order_entry relay (the default). The attacker controls the reply to POST /relay. RPC_URL can be honest. The attacker uses a transaction of a different account in the same KURU2 market, or makes one with its own account.

**Attack path.**

1. The strategy process signs an intent. `RelayClient::submit_with_authorization` posts it to `/relay` (crates/venues/src/kuru/v2/relay.rs:267).
2. The attacker answers with status `BROADCAST` and a `txHash` H. H is a successful transaction of a different account in the same market.
3. `run_worker` does not check H. It gives H and the pending legs to the receipt poller (crates/venues/src/kuru/v2/relay_send.rs:353, 375).
4. `run_kuru_receipt_worker` reads the receipt of H from RPC_URL and calls `events_from_receipt` (crates/venues/src/kuru/mod.rs:1089, 1109). `into_kuru_receipt` keeps only the first topic of each log (crates/venues/src/kuru/mod.rs:1603).
5. `read_receipt` uses each log of the market address. It does not compare the `accountId` topic, the `executor` topic, or the `clientOrderId` word with the call. It does not look for the intent log of the trading wallet. It files each tagged record under its operation index for all accounts (crates/venues/src/kuru/v2/receipt.rs:43, 65-73, 83-112).
6. `leg_events` reports a `Place` leg as `Accepted` with the order ID of the other account. It reports the trades in H as fills of a `Place` leg or an `Ioc` leg. It reports a `Cancel` leg as `order already filled` (crates/venues/src/kuru/v2/receipt.rs:165-172, 224-257).
7. The order manager records the venue order ID and the fills. `kuru2_fill_order` then matches each live stream trade to an order by venue order ID only. Each trade against the order of the other account becomes a maker fill of the strategy (crates/runtime/src/lib.rs:149-163).
8. Variant A: the attacker broadcasts the real intent in a transaction that also emits a log with the failure topic from any contract. `relayed_intent_outcomes` matches the topic only, so `relayed_intent_failure` rejects each leg while the orders rest (crates/venues/src/kuru/v2/receipt.rs:439-449, 473-477).
9. Variant B: with two trading keys, the attacker returns one hash for two intents. `SubmittedTracker::track` replaces the first pending entry. The first call gets no response and no fatal (crates/venues/src/kuru/mod.rs:1222-1226).

**Impact.** The attacker forges accepts, taker fills, and maker fills. The position in the strategy then differs from the position on the venue. The strategy quotes, hedges, and applies its position limits on a false position. This can cause real loss on KURU2 and on a hedge venue. The attacker can also broadcast the real intent or hold it. Then real orders rest with no known venue order ID. A forged `order already filled` response stops the cancels of an order that rests.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:268`: `` `let tx_hash = reply["txHash"].as_str().map(str::to_owned);` crates/venues/src/kuru/v2/relay.rs:270 `(Some("BROADCAST"), Some(tx_hash)) => Ok(Submitted::Broadcast { tx_hash }),` crates/venues/src/kuru/v2/relay_send.rs:353 `Ok(submitted) => Sent::Transaction(submitted.tx_hash().to_owned()),` crates/venues/src/kuru/mod.rs:1603 `topic0: log.topics.first().cloned().unwrap_or_default(),` crates/venues/src/kuru/v2/receipt.rs:43 `if !log.address.eq_ignore_ascii_case(&ctx.market_address) {` (the only filter on a market log) crates/venues/src/kuru/v2/receipt.rs:68 `let result = results.entry(record.operation_index).or_default();` crates/venues/src/kuru/v2/receipt.rs:71 `BookRecordKind::Live => result.rested = Some(record),` crates/venues/src/kuru/v2/receipt.rs:111 `result.fills.push((fill, share));` crates/venues/src/kuru/v2/receipt.rs:225 `Some(rested) => std::iter::once(accepted(rested.order_id.to_string()))` crates/venues/src/kuru/v2/receipt.rs:171 `false => leg.rejected(timestamp, RejectReason::OrderAlreadyFilled, tx_hash),` crates/venues/src/kuru2/packed.rs:14 `BookUpdatesPacked(uint40 indexed accountId, address indexed executor, bytes32 clientOrderId, bytes packedUpdates)` (the log contains the data that can bind it to the call) crates/runtime/src/lib.rs:157 `&& order.venue_order_id.as_ref() == Some(venue_order_id)` crates/venues/src/kuru/v2/tests.rs:485 `let mut data = vec![0x11; 32];` with crates/venues/src/kuru/v2/tests.rs:1213: a receipt with a different clientOrderId and no account topic gives `Accepted`. ``

**Existing mitigations.** TLS with public roots protects the default Relay URL from a network attacker. `bundled_intents` stops the strategy when a receipt has more than one wrapper outcome log (crates/venues/src/kuru/v2/receipt.rs:456). The order manager refuses a fill above the remaining quantity or on the wrong side (crates/execution/src/transitions.rs:157-168). An order in pending fill for 60 s causes a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:490). The startup cancel and the shutdown sweep read the order slots from the chain, so a false hash cannot hide a failed cancel there. The lost-reply path binds a transaction to an intent with the wallet log (crates/venues/src/kuru/v2/lost_intent.rs:159-165). The normal path does not use that check.

**Recommendation.** Accept a receipt for an intent only when it contains the intent log of the trading wallet: log address equal to the trading key, topic `WALLET_INTENT_RAN_TOPIC0`, and the nonce and the `clientOrderId` of the intent. Accept a wrapper failure only for that intent and only from the known wrapper address. Keep all log topics. Use a market log only when its `accountId` topic is the configured account and its `clientOrderId` is the `clientOrderId` of the call. Compare `user_id` and `slot_idx` of a rested record with the leg. Refuse a hash that is already pending and a hash that is not 32 bytes of hex. If the receipt does not contain the intent, settle the call from the chain as a lost reply, or stop with a fatal.

**Verification.** 2 of 2 verifier checks confirm the weakness. Verification is not complete.

<a id="chn-06"></a>
### CHN-06 · Medium · A Relay error code equal to the internal SIGNING_CLOSED marker makes the worker drop a sent call silently

- Severity: Medium. Status: Verified. Category: input-validation.
- Components: KURU2 Relay send worker: crates/venues/src/kuru/v2/relay_send.rs, relay.rs, shutdown.rs
- Locations: `crates/venues/src/kuru/v2/relay.rs:302`, `crates/venues/src/kuru/v2/shutdown.rs:24`, `crates/venues/src/kuru/v2/relay_send.rs:355`, `crates/venues/src/kuru/v2/relay_send.rs:359`

**Attacker.** A malicious or compromised Kuru Relay, or an attacker on the network path when KURU_RELAY_URL uses http.

**Preconditions.** The venue uses order_entry relay. The attacker controls the body of a refusal reply to POST /relay.

**Attack path.**

1. `Kuru2Relay::submit` signs the intent and posts it (crates/venues/src/kuru/v2/relay_send.rs:186-191).
2. The attacker receives the signed intent. It answers with a refusal body that has `status` REJECTED, `code` SIGNING_CLOSED, and `retryable` false.
3. `RelayClient::post` copies the `code` string of the reply into `RelayError.code` (crates/venues/src/kuru/v2/relay.rs:302).
4. `submit` returns the error because it is not retryable (crates/venues/src/kuru/v2/relay_send.rs:204-205).
5. `run_worker` compares the code with the internal marker of the signing gate and runs `continue` (crates/venues/src/kuru/v2/relay_send.rs:355-360). It sends no event, no fatal, and no settle of the order slots.
6. The attacker broadcasts the intent or does not.

**Impact.** The orders of the call stay in pending submit or pending cancel with no response. The Quoter waits for an order in pending submit, so that side stops. The order slots of the call stay reserved. If the attacker broadcasts the intent, the orders rest on the book with no venue order ID in the strategy. The strategy cannot cancel them, and their fills are dropped (finding 4). No fatal stops the strategy. The 30 s receipt timeout and the lost-reply logic do not run for this call.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:302`: `` `code: value["code"].as_str().unwrap_or("HTTP_ERROR").to_owned(),` crates/venues/src/kuru/v2/shutdown.rs:24 `pub(super) const SIGNING_CLOSED: &str = "SIGNING_CLOSED";` crates/venues/src/kuru/v2/relay_send.rs:354 `// Shutting down: the call was never signed, so nothing went out.` crates/venues/src/kuru/v2/relay_send.rs:355 `Err(error) if error.code == SIGNING_CLOSED => {` crates/venues/src/kuru/v2/relay_send.rs:359 `continue;` ``

**Existing mitigations.** TLS on the default URL limits the attacker to the Relay. The shutdown sweep cancels each occupied slot when an operator stops the strategy. None found for the strategy while it runs.

**Recommendation.** Do not use a remote code string for local control flow. Return a typed local error when the signing gate refuses, for example an enum variant that a reply cannot make. Build `RelayError` from a reply only with codes from an allowlist. Map an unknown code to a lost reply (settle from the chain) or to a fatal.

**Verification.** 2 of 2 verifier checks confirm the weakness.

<a id="chn-07"></a>
### CHN-07 · Medium · A stored transport fault blocks the sweep of resting orders that follows a fatal error

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Fatal sweep of the Crystal venue (`crystal/mod.rs`, `crystal/rpc.rs`) on the shared transport
- Locations: `crates/venues/src/evm/transport.rs:740`, `crates/venues/src/evm/transport.rs:384`, `crates/venues/src/evm/transport.rs:503`, `crates/venues/src/evm/transport.rs:435`, `crates/venues/src/evm/transport.rs:793`, `crates/venues/src/crystal/rpc.rs:204`, `crates/venues/src/crystal/mod.rs:68`, `crates/venues/src/evm/live.rs:179`

**Attacker.** No attacker is necessary: an RPC rate limit, a connection error, a fee change, or a nonce error starts the condition. An RPC endpoint, or an attacker on the network path (for example with one TCP reset when the client connects), can cause one refused send at will. A market participant then trades against the orders that stay on the book.

**Preconditions.** The strategy has resting orders. One send gets an answer that the transport classifies as refused: a connection error, an HTTP 4xx status, or a JSON-RPC error other than the sync timeout (crates/venues/src/evm/rpc.rs:78, crates/venues/src/evm/rpc.rs:94, crates/venues/src/evm/sync_send.rs:318). Or the confirmed nonce passes the local sequence.

**Attack path.**

1. The send thread reports `SendOutcome::Refused`. `collect_sent` stores a fault: `self.fault.get_or_insert(fault)` (crates/venues/src/evm/transport.rs:503). `check_outside_sender` and a send that cannot start also store a fault (crates/venues/src/evm/transport.rs:435, crates/venues/src/evm/transport.rs:793).
2. `CrystalExecutionVenue::check_health` returns the fault (crates/venues/src/crystal/venue.rs:442). `Worker::poll` calls `self.stop(fatal)` (crates/venues/src/evm/live.rs:277). The strategy process starts its shutdown, and the venue refuses the shutdown cancels (docs/venues/order-entry/crystal.md:123).
3. `Worker::stop` calls `sweep_after_fatal` (crates/venues/src/evm/live.rs:179). The sweep reads the resting orders and calls `RestingCloids::cancel`, which calls `send_and_await_receipts` (crates/venues/src/crystal/mod.rs:68, crates/venues/src/crystal/rpc.rs:204).
4. `send_and_await_receipts` calls `self.send` for each cancel (crates/venues/src/evm/transport.rs:384). `send` returns the stored fault before it signs (crates/venues/src/evm/transport.rs:740). The sweep returns this error, and the worker logs `could not sweep its resting orders`.
5. The strategy process exits. The documented unit has `Restart=no` (docs/operations/users-and-permissions.md:89). The orders stay on the book until an operator starts the strategy again or cancels them by hand.
6. A second gap: a transaction that got no receipt stays valid on the chain. The transport only waits for it and then fails each poll (crates/venues/src/evm/transport.rs:546). No component replaces it or gives it a time limit, thus it can land after the sweep and after the process exits.

**Impact.** The control that the docs give for this case does not operate: the comparison table says that the worker cancels the resting orders (docs/venues/order-entry/README.md:41). Resting orders stay at old prices with no manager for an unlimited time, and market participants fill them when the price moves through them. This is a direct trading loss, limited by the size of the resting orders and of the late transactions. The faults that cause it are the faults that the docs name as usual stop causes (docs/venues/order-entry/crystal.md:118).

**Evidence.**

- `crates/venues/src/evm/transport.rs:740-741`: `` `if let Some(fault) = &self.fault { return Err(fault.clone());` crates/venues/src/evm/transport.rs:384: `.map(|(data, gas_limit)| self.send(data, gas_limit))` crates/venues/src/evm/transport.rs:494-503: `SendOutcome::Refused(refusal) => { self.pending.remove(&hash); ... self.fault.get_or_insert(fault); }` crates/venues/src/crystal/rpc.rs:204: `self.transport.send_and_await_receipts(calls)` crates/venues/src/evm/transport/tests.rs:406-407: `// Later sends stop without touching the node.` `assert!(client.send(vec![2], 300_000).is_err());` docs/venues/order-entry/README.md:41 (Crystal column): 'Cancelled by the worker from the account's own transactions' ``

**Existing mitigations.** The next startup cancels the cloid orders of the account and refuses to start if orders stay (crates/venues/src/resting_at_startup.rs:74). The sweep can send after a reconcile error, because the transport then has no fault. The worker logs the failed sweep and tells the operator to check the account (crates/venues/src/evm/live.rs:185).

**Recommendation.** Let the sweep send after a fault. For the sweep, set the fault aside, read the nonce again from the chain, and send the cancels with new nonces. For each transaction that has no receipt, send a replacement with the same nonce and a higher fee, for example a cancel. Try the sweep again for a limited time when it fails. Until then, correct the docs.

**Verification.** 2 of 2 verifier checks confirm the weakness. 3 reviewers reported it independently. Correction from a verifier: Small notes. They do not change the verdict. 1. crystal.md:127-129 does tell the operator to check the account by hand after a failed sweep. The defect is that the sweep always fails for the fault class that is the most usual stop cause, while README.md:41 states that the worker cancels the orders. 2. The sweep can send only after a fatal error that sets no transport fault: a reconcile error (venue.rs:219) or a duplicate hash (venue.rs:255). The stop for 20 failed polls also sets no fault, but see crystal-order-entry-2. 3. An attacker on the network path who can reset connections can also block all cancels, so the control gives little against that attacker. The primary case is a fault with no attacker. 4. The second gap (a late transaction that lands after the sweep) is a secondary case. It needs a transaction that stays valid for more than the pending time limit.

<a id="chn-08"></a>
### CHN-08 · Medium · One exchange transaction with an oversized request field stops every forwarded-mode Perpl venue

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Perpl order entry, forwarded mode: event decoder and receipt reconcile
- Locations: `crates/venues/src/perpl/events.rs:237`, `crates/venues/src/perpl/events.rs:239`, `crates/venues/src/perpl/events.rs:243`, `crates/venues/src/perpl/abi.rs:197`, `crates/venues/src/perpl/venue/reconcile.rs:153`, `crates/venues/src/perpl/venue.rs:252`, `crates/venues/src/perpl/rpc.rs:427`, `crates/venues/src/perpl/events.rs:198`

**Attacker.** A market participant with a Perpl account. No other position is necessary.

**Preconditions.** A strategy runs with order_entry forwarded. The attacker can send one execOrders transaction to the exchange.

**Attack path.**

1. The attacker sends execOrders from his own wallet with revertOnFail false. One request has orderDescId 2^64. A perpId or orderId of 2^64, or a price or lot of 2^128, has the same effect.
2. The exchange writes the OrderRequest log before it validates the request. The recorder code states this (crates/market_data/src/perpl/mod.rs:315).
3. A forwarded venue asks for every order event of every account (crates/venues/src/perpl/rpc.rs:427, crates/venues/src/perpl/events.rs:198). RpcTransport::poll_once returns the transaction as a receipt.
4. reconcile::apply decodes every log before it looks at the account (crates/venues/src/perpl/venue/reconcile.rs:153). decode reads the request fields with read_u64 and read_u128, which return an error for a larger value (crates/venues/src/perpl/events.rs:237, crates/venues/src/perpl/abi.rs:197).
5. try_poll puts the error in health (crates/venues/src/perpl/venue.rs:252). The worker calls stop (crates/venues/src/evm/live.rs:278). The strategy stops and the venue sweeps its orders.
6. The attacker sends the transaction again after each restart.

**Impact.** Each transaction stops all forwarded-mode strategies on Perpl. The cost for the attacker is the gas of one transaction. Each strategy keeps its open position, with no quotes, until an operator starts it again. Direct mode is not affected, because its filter has only maker fills and removals.

**Evidence.**

- `crates/venues/src/perpl/events.rs:239`: `` `desc_id: u64_at(2)?,` (also :237 `perp_id: u64_at(0)?,`, :240 `order_id: u64_at(3)?,`, :243 `price: u128_at(5)?,`, :244 `lot: u128_at(6)?,`). crates/venues/src/perpl/abi.rs:197 `word_to_u64(word).ok_or_else(|| error("Perpl ABI integer exceeds u64"))`. crates/venues/src/perpl/venue/reconcile.rs:153 `if let Some(event) = decode(log, cx.exchange)? {`. crates/venues/src/perpl/venue.rs:252 `self.health = Some(e);`. crates/venues/src/perpl/rpc.rs:427 `LogTopics(vec![all_topics()])`. crates/market_data/src/perpl/mod.rs:315 `/// verbatim: the exchange emits the request log before validating it, and` and :322 `Ok(word_to_biguint(word)?.to_u64().unwrap_or(u64::MAX))` (the recorder saturates the same fields, because one transaction stopped it). The test at crates/venues/src/perpl/tests/forwarded.rs:140 shows that a request log of another account goes through decode. ``

**Existing mitigations.** None found in order entry. The recorder has the correction for the same data (crates/market_data/src/perpl/mod.rs:321). The sweep after the fatal error cancels the resting orders, because the API stays available.

**Recommendation.** Make the decode of a request log tolerant. Read the account ID first and skip the log when it is not this account. Saturate or skip the other caller fields, as caller_word_to_u64 does in the recorder. Do not make a decode failure of a log from another account a fatal error. Add a test with a request log from another account that has orderDescId 2^64.

**Verification.** 2 of 2 verifier checks confirm the weakness.

<a id="chn-09"></a>
### CHN-09 · Medium · RPC and venue REST responses have no size limit, and gzip responses expand automatically

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: JSON-RPC client and balance reader (crates/venues/src/evm/rpc.rs, crates/venues/src/wallet_balances.rs)
- Locations: `crates/venues/src/evm/rpc.rs:85`, `Cargo.toml:68`, `crates/venues/src/wallet_balances.rs:98`, `crates/venues/src/wallet_balances.rs:117`, `crates/venues/src/wallet_balances.rs:139`, `docs/operations/users-and-permissions.md:89`

**Attacker.** A malicious or compromised RPC endpoint. An attacker on the network path when RPC_URL uses http. For the balance reads, a malicious venue REST API.

**Preconditions.** The strategy process calls the endpoint in normal operation. No other condition is necessary.

**Attack path.**

1. Each JSON-RPC call reads the full body with response.text() (rpc.rs:85). No code checks the length.
2. The workspace enables the reqwest gzip feature (Cargo.toml:68). The client then expands a gzip body automatically.
3. The attacker answers one request with a small gzip body that expands to many gigabytes. Good targets are the gas price refresh each second and each poll read.
4. The timeouts limit the time of the transfer, not the size. The process memory grows until the kernel stops the process or other processes on the host.
5. BalanceReader::read has the same pattern with Response::json (wallet_balances.rs:98, 117, 139).

**Impact.** The strategy process stops with no graceful shutdown. No cancel goes to any venue of that strategy. The documented strategy unit has no memory limit, so recorders and other strategies on the same host can also fail.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:85`: `` `let body = response.text().map_err(|e| {` Cargo.toml:68 `reqwest = { version = "0.12", default-features = false, features = ["blocking", "gzip", "json", "rustls-tls"] }` crates/venues/src/wallet_balances.rs:98 `.and_then(reqwest::blocking::Response::json)` docs/operations/users-and-permissions.md:72-95: the strategy unit has `Restart=no` (line 89) and no MemoryMax line. ``

**Existing mitigations.** Timeouts exist: 20 s for transport reads (transport.rs:36), 10 s for sends (sync_send.rs:34), and 5 s for balance reads (wallet_balances.rs:81). TLS protects the path when the URL uses https.

**Recommendation.** Read each body with a byte limit of some megabytes and stop when the body is larger. Disable automatic gzip, or limit the expanded size. Add MemoryMax to the strategy unit.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: 1. Impact: 'No cancel goes to any venue of that strategy' adds little for the on-chain venue, because the malicious RPC already controls those cancels. State the added impact as: no graceful shutdown, thus no cancel to the other venues of a multi-venue strategy, and startup of the next run does the cleanup only after an operator restart. 2. Impact: the failure of recorders and other strategies on the host is possible but not certain. The kernel normally stops the process with the largest memory use, which is the strategy process. Use 'can fail' with this qualification. 3. Preconditions: the gas price refresh is a target only when a fee cap is not set (the default). The path attacker case needs an http `RPC_URL`, which is a non-default operator choice. For the venue REST case, the attacker is the venue API host, which already has stronger attacks. 4. Existing mitigations: add that the KURU2 client sets no timeout of its own (crates/venues/src/kuru/mod.rs:1373) and relies on the library default. 5. Recommendation: add that the repository already has the pattern for a unit memory limit (src/algo_trading/deployment/services.py:458); apply it to the strategy unit template in docs/operations/users-and-permissions.md. The severity is at the low end of medium; low is defensible if the reviewer counts only the added impact over the RPC precondition. Correction from a verifier: Small points only. 1. The KURU2 client has no explicit timeout: `JsonRpc::new(config.rpc_url, None)` (crates/venues/src/kuru/mod.rs:1373). Only the default timeout of the HTTP library applies there. 2. The gas price refresh target exists only when a fee cap is not set (`if caps.is_fixed() { None }`, crates/venues/src/evm/fees.rs:104-108). The poll reads are always available as a target. 3. Add rpc.rs:93 and rpc.rs:98 to the locations: the error text keeps a second copy of the body. Add to the recommendation: cut the body to a short length in error text. 4. State the new impact more exactly. A malicious RPC can already keep the orders of its venue on the book. The new impact is a stop by SIGKILL of the full strategy process, no cancels on the other venues of a multi-venue strategy, no restart (`Restart=no`), and memory pressure on the other processes of the host. The stop of other processes is possible, not sure.

<a id="chn-10"></a>
### CHN-10 · Medium · The limit on consecutive poll failures cannot trip when polling reads run on the reader thread

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Shared on-chain worker and transport (`evm::live`, `evm::transport`), as Crystal order entry uses them; Perpl uses the same code
- Locations: `crates/venues/src/evm/live.rs:258`, `crates/venues/src/evm/live.rs:268`, `crates/venues/src/evm/live.rs:109`, `crates/venues/src/evm/transport.rs:813`, `crates/venues/src/evm/transport.rs:817`, `crates/venues/src/evm/transport/reader.rs:108`, `crates/venues/src/crystal/venue.rs:200`, `docs/venues/order-entry/crystal.md:121`

**Attacker.** No attacker is necessary: a chain fault or an RPC fault starts the condition. An RPC endpoint, or an attacker on the network path who drops read requests, can start it at will. A market participant then trades against orders that stay at old prices.

**Preconditions.** A Crystal strategy trades. A poll error occurs that does not go away. Examples: `chain reorganization; reconciliation required` after an abandoned proposal that held logs of the account, `pending transaction timed out` after a transaction that gets no receipt in 30 s, `late ... receipt behind event cursor`, or an endpoint that does not answer reads.

**Attack path.**

1. `spawn_live_venue` always starts the reader thread: `venue.read_off_thread()?` (crates/venues/src/evm/live.rs:109).
2. With a reader, the first run of each poll has no answer for its first read. `Reader::read` sets `waiting` and returns `None` (crates/venues/src/evm/transport/reader.rs:108). `RpcTransport::poll` then returns `Ok(Vec::new())` (crates/venues/src/evm/transport.rs:813, crates/venues/src/evm/transport.rs:817).
3. `CrystalExecutionVenue::try_poll` passes this result (crates/venues/src/crystal/venue.rs:200). `Worker::poll` counts it as a good poll and sets `self.poll_failures = 0` (crates/venues/src/evm/live.rs:258).
4. The answer arrives, and the next run returns the error. `Worker::poll` sets `poll_failures` to 1 (crates/venues/src/evm/live.rs:262). `reader.finish()` removes the answers (crates/venues/src/evm/transport.rs:819, crates/venues/src/evm/transport/reader.rs:140).
5. The next poll starts at step 2 again. The count goes 0, 1, 0, 1 and never gets to `max_consecutive_poll_failures` (20). The stop at crates/venues/src/evm/live.rs:268 never runs.
6. The transport keeps its cursor and returns no receipt and no fill. `check_health` stays `Ok`, because the transport has no fault and the venue has no reconcile error. The strategy continues to send orders.

**Impact.** The fail-stop does not operate. After a persistent poll error, the venue gives no acceptance and no fill, but the strategy stays in its strategy mode and the process stays online. Fills on resting orders do not get to the position or to the PnL limits. Each tracked order accepts one more request; then its pending action never ends. Orders stay on the book at old prices. No fatal error occurs, thus the worker does not cancel the resting orders. Only the log line `crystal poll failed (1 in a row)` shows the condition. The docs give about one abandoned proposal each 2.4 days on mainnet (docs/reference/market-data-spec/onchain-engine.md:181), and order entry reports blocks with no confirmations (docs/venues/order-entry/crystal.md:86).

**Evidence.**

- `crates/venues/src/evm/live.rs:257-259`: `` `Ok(events) => { self.poll_failures = 0; self.output.emit_all(events); }` crates/venues/src/evm/live.rs:268: `if self.poll_failures >= self.settings.max_consecutive_poll_failures {` crates/venues/src/evm/transport.rs:813-817: `if reader.take_waiting() { ... self.behind = true; return Ok(Vec::new()); }` crates/venues/src/evm/transport/tests.rs:665-666: `assert!(polled.is_err()); assert_eq!(waits, 1);` and crates/venues/src/evm/transport/tests.rs:578: `assert!(polled.unwrap().is_empty());` (each failed poll has one waiting run before it, and the waiting run returns `Ok`) crates/venues/src/evm/live.rs:40-43: `/// Consecutive failed polls tolerated before the venue reports fatal. ... the bound keeps a dead RPC from going unnoticed.` docs/venues/order-entry/crystal.md:121-122: '**A failed poll is retried**; 20 consecutive failures stop the order-entry worker with an execution error.' ``

**Existing mitigations.** A transport fault (a refused send, or a nonce that a different sender used) still stops the venue through `check_health` (crates/venues/src/evm/live.rs:277). A reconcile error still stops it (crates/venues/src/crystal/venue.rs:219). The count operates only for a transport with no reader. The tests use such a mock (crates/venues/src/crystal/live/tests.rs:165), thus they do not show the defect.

**Recommendation.** Do not count a waiting poll as a good poll. Let the transport report `waiting` apart from `completed`, and reset `poll_failures` only when a poll completes. Add a time limit: stop the venue when no poll completes for a set number of seconds. Add a test with the real `RpcTransport`, `read_off_thread`, and a read that always fails.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: Two small notes. They do not change the verdict. 1. The example of an endpoint that does not answer reads is weaker when sends use the same endpoint: a refused send sets a transport fault and stops the venue through `check_health` (transport.rs:494-503, live.rs:277). The examples of the reorganization error and of the pending transaction time limit are sufficient. 2. A malicious RPC endpoint can already hide fills with false answers, so the control gives little against that attacker. The primary case is a fault with no attacker.

<a id="chn-11"></a>
### CHN-11 · Medium · Crystal fill accounting compares f64 quantities with no tolerance, so a fill that is valid in raw units can stop the venue

- Severity: Medium. Status: Verified. Category: denial-of-service.
- Components: Crystal order entry reconcile (crates/venues/src/crystal/venue/reconcile.rs); Crystal unit conversion (crates/venues/src/crystal/abi.rs); EVM order entry worker (crates/venues/src/evm/live.rs)
- Locations: `crates/venues/src/crystal/venue/reconcile.rs:196`, `crates/venues/src/crystal/venue/reconcile.rs:189`, `crates/venues/src/crystal/venue/reconcile.rs:233`, `crates/venues/src/crystal/venue/reconcile.rs:268`, `crates/venues/src/crystal/abi.rs:111`, `crates/venues/src/crystal/venue.rs:343`, `crates/venues/src/crystal/venue.rs:219`, `crates/venues/src/evm/live.rs:277`

The Crystal adapter checks each fill with exact integers and then checks it again with f64 quantities and no tolerance. The conversion from raw base units to f64 does not round-trip, so a fill that is correct in raw units can be larger than the f64 remainder by one unit in the last place. The adapter then returns a fatal error and the venue worker stops. An IOC order with a quantity that does not round-trip causes this with no attacker, and a taker can probably cause it on a resting sell order with the fill sizes that the taker selects.

**Attacker.** A market participant who buys from a resting sell order of the strategy on Crystal. The IOC case needs no attacker.

**Preconditions.** Taker path: the strategy rests a sell order on a market whose base token has 18 decimals. The venue contract lets a taker leave a remainder smaller than the f64 error of the order size (approximately 1e5 raw units for a quantity of 1000). The repository does not contain the contract source, so this rule is probable and not proven. The taker must first take the orders ahead of the target order at that price. IOC path: the strategy sends an IOC order with a quantity for which the f64 conversion of the raw size is not equal to the quantity, and one Trade log reports the complete fill.

**Attack path.**

1. The strategy rests a sell order of quantity Q. The adapter stores the raw size as an integer and the remainder as the f64 request quantity (crates/venues/src/crystal/venue.rs:342, crates/venues/src/crystal/venue.rs:343).
2. The taker buys the order in parts. Each Fill log passes the exact integer checks (crates/venues/src/crystal/venue/reconcile.rs:179).
3. For each fill that leaves a remainder, the adapter computes the fill quantity as an f64 from the raw paid amount and subtracts it from the f64 remainder (crates/venues/src/crystal/venue/reconcile.rs:189, crates/venues/src/crystal/venue/reconcile.rs:199).
4. The taker selects the amounts so that the last partial fill leaves a very small raw remainder. For Q = 1000 with 18 decimals, six fills of 142857142857142857142 raw units and one fill of 142857142857142857147 raw units give a seventh quantity of 142.85714285714286, which is larger than the f64 remainder of 142.8571428571427. For Q = 619.886004, one fill of all but 1 raw unit is sufficient, because the f64 quantity is 619.8860040000001.
5. The adapter returns the error for a fill that exceeds the remaining quantity (crates/venues/src/crystal/venue/reconcile.rs:196) and stores it as the venue health (crates/venues/src/crystal/venue.rs:219).
6. The worker reads the health, latches the fatal error, and sweeps the resting orders (crates/venues/src/evm/live.rs:277, crates/venues/src/evm/live.rs:179). The strategy sends this venue no more orders.
7. Variant: a first fill of all but 1 raw unit can report the full f64 quantity and set the f64 remainder to 0.0 while the order stays live. A later fill of the last raw unit then fails at the integer check (crates/venues/src/crystal/venue/reconcile.rs:181) or at the f64 check (crates/venues/src/crystal/venue/reconcile.rs:196), if the contract emits such a fill.
8. Proven case with no attacker: for a complete IOC fill, the f64 quantity can be one unit in the last place above the request quantity, and the adapter returns the IOC overfill error (crates/venues/src/crystal/venue/reconcile.rs:233). It can also be one unit below, and the adapter then emits Expired after the complete fill (crates/venues/src/crystal/venue/reconcile.rs:268), which the order manager refuses for a filled order (crates/execution/src/transitions.rs:269).

**Impact.** A Crystal venue worker stops with a fatal error on a fill that is valid on chain. The strategy stops trading on that venue until an operator restarts it, because the documented service unit has Restart=no (docs/operations/users-and-permissions.md:89). The sweep cancels the resting orders, and a restart reads the spot position from the account balance (docs/operations/live-strategies.md:348), so no fill stays lost. The loss is trading time and operator work. If the venue rule holds, a taker can repeat the attack after each restart for the cost of a small purchase and gas. In a standard-library model, a complete IOC fill gives one of the two failure results for approximately 19 to 25 percent of quantities with up to 6 decimals.

**Evidence.**

- `crates/venues/src/crystal/venue/reconcile.rs:196`: `if quantity <= 0.0 || quantity > order.remaining {` The f64 comparison has no tolerance. The error on the next line is fatal for the venue.
- `crates/venues/src/crystal/venue/reconcile.rs:189`: `params.base(paid)` For a sell order with a remainder, the fill quantity is an f64 conversion of the raw paid amount.
- `crates/venues/src/crystal/abi.rs:111`: `raw as f64 / 10f64.powi(self.base_decimals as i32)` The conversion from raw base units to f64 does not round-trip for many quantities.
- `crates/venues/src/crystal/venue/reconcile.rs:233`: `if quantity > order.remaining {` The IOC overfill check uses the same f64 comparison with no tolerance.
- `crates/venues/src/crystal/venue/reconcile.rs:268`: `if order.remaining > 0.0 {` A complete IOC fill that converts to one unit in the last place below the quantity leaves a positive f64 remainder, and the adapter emits Expired.
- `crates/venues/src/crystal/venue.rs:219`: `self.health = Some(e);` A reconcile error becomes the venue health. The worker then stops the venue (crates/venues/src/evm/live.rs:277).

**Existing mitigations.** The integer checks on the raw size, the paid amount, and the remainder are exact (crates/venues/src/crystal/venue/reconcile.rs:179). The order manager accepts a fill inside a relative slack (crates/execution/src/transitions.rs:117, used at crates/execution/src/transitions.rs:163), but the adapter fails before it emits the event. After the fatal error, the worker sweeps the resting orders (crates/venues/src/evm/live.rs:179), and production wires the sweep (crates/venues/src/crystal/mod.rs:61). The exposure of the taker path is limited to sell orders with an 18-decimal base token: for a buy order the raw size is in 6-decimal quote units, and 1 raw unit is much larger than the f64 error.

**Recommendation.** In `apply` in crates/venues/src/crystal/venue/reconcile.rs, decide the validity of a fill only with the integer fields (`raw_size`, `paid`, `remaining`). Derive the reported f64 quantity from the integers and limit it to `order.remaining` in place of the error at line 196. For an IOC order, keep the raw base size in `Order`, subtract the raw `base` amount of each Trade log, apply the overfill check at line 233 to the integers, and emit `Expired` at line 268 only when the raw remainder is not zero. Add tests in crates/venues/src/crystal/tests.rs for sell-side partial fills that leave 1 raw unit and for IOC quantities that do not round-trip.

**Verification.** Two verifiers examined the weakness, and each confirmed the code path, both arithmetic examples, and the medium severity. They corrected the entry as follows: the taker path depends on a venue contract rule that the repository does not show, the exposure is on the sell side with an 18-decimal base token only, a repeat needs an operator restart, and the IOC defect is the proven case. The writer of this entry reproduced both examples and the IOC rate with a standard-library model. The verifiers did not trace the strategy code after the worker stops, and the repository does not show how many Trade logs the venue emits for one IOC.

<a id="chn-12"></a>
### CHN-12 · Medium · The adapter reads a failed copy of an intent (NonceTooLow) as a final reject, and it resends an intent on the word of the Relay

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 Relay order entry: crates/venues/src/kuru/v2/receipt.rs, relay_send.rs, relay.rs, and crates/venues/src/kuru/revert.rs
- Locations: `crates/venues/src/kuru/v2/receipt.rs:327`, `crates/venues/src/kuru/revert.rs:165`, `crates/venues/src/kuru/v2/relay.rs:307`, `crates/venues/src/kuru/v2/relay_send.rs:204`, `docs/architecture/kuru-relay.md:253`

**Attacker.** A malicious or compromised Kuru Relay. A Relay that broadcasts one intent two times through two sponsor accounts has the same effect. A party that copies the signed intent from a pending transaction has the same effect if the trading wallet accepts a call from all senders (not confirmed).

**Preconditions.** The venue uses order_entry relay. Two transactions carry the same intent. The copy that the Relay reports lands second.

**Attack path.**

1. The worker posts the signed intent I (crates/venues/src/kuru/v2/relay_send.rs:191).
2. The attacker broadcasts I in transaction T1. Then it broadcasts I again in T2. As an alternative, it answers a refusal with `retryable` true, and the worker sends the same signed intent again (crates/venues/src/kuru/v2/relay.rs:307; crates/venues/src/kuru/v2/relay_send.rs:204-214). That send gives T2.
3. T1 runs first. Its orders rest and its cancels run. T2 fails with `NonceTooLow()`.
4. The attacker answers `BROADCAST` with the hash of T2.
5. `events_from_receipt` rejects each leg of the call (crates/venues/src/kuru/v2/receipt.rs:321-340). Only `StaleAuthorizationEpoch` makes a fatal (crates/venues/src/kuru/revert.rs:156-176).
6. The strategy continues. The slot map shows the slots as free. The orders from T1 rest with no venue order ID in the strategy.

**Impact.** Orders rest that the strategy does not know. Their maker fills are dropped after 30 s (finding 4), so the position drifts with no fatal. A cancel leg reads as rolled back although the cancel ran. The next cancel of that order then reads `order already filled`, and the strategy stops after 60 s.

**Evidence.**

- `crates/venues/src/kuru/v2/receipt.rs:327`: `` `.map(|leg| rolled_back(leg, RejectReason::Reverted(reason.clone())))` crates/venues/src/kuru/revert.rs:165 `reason.message().ends_with("StaleAuthorizationEpoch()")` (the only intent failure that makes a fatal) crates/venues/src/kuru/v2/relay.rs:307 `retryable: value["retryable"].as_bool().unwrap_or(false),` crates/venues/src/kuru/v2/relay_send.rs:204 `if !error.retryable || retries >= MAX_RETRIES || expired {` docs/architecture/kuru-relay.md:253-254 "Whichever lands second fails with `NonceTooLow`, and if that is the one being polled, an order that rests reads as rejected." ``

**Existing mitigations.** The worker does not resend after a timeout or a dropped connection (crates/venues/src/kuru/v2/relay.rs:69-99). Each trading key keeps one intent in flight (crates/venues/src/kuru/v2/relay_send.rs:390-392). The submit reject policy stops the strategy after 6 unexpected rejects in 10 s or 25 in a row (crates/strategy/src/submit_reject_policy.rs:48-54, 74-76). A later placement in the same slot replaces the unknown order. The shutdown sweep cancels each occupied slot.

**Recommendation.** When an intent fails with `NonceTooLow`, do not reject its legs immediately. With one intent in flight for each key, this error shows that the wallet ran this nonce or a higher nonce. Settle the call as `lost_intent.rs` does: find the wallet log with the nonce and the `clientOrderId` at a finalized block, and answer from that receipt. Make a fatal if the read cannot tell. After a resend that follows a `retryable` refusal, confirm from the chain that only one copy ran.

**Verification.** 2 of 2 verifier checks confirm the weakness. Correction from a verifier: 1. Attacker. The third variant (a party that copies the signed intent from a pending transaction) cannot be decided from the repository. The trading wallet contract is not in the repository. Keep only the Relay variants as confirmed. 2. Root cause and recommendation. The receipt path does not bind the hash from the Relay to the signed intent. Only crates/venues/src/kuru/v2/lost_intent.rs:161-162 compares the wallet log with the nonce and the `clientOrderId`. `events_from_receipt` and `bundled_intents` do not (crates/venues/src/kuru/v2/receipt.rs:289-351, 456-467). Thus the NonceTooLow case is one instance. A Relay can give the hash of any transaction. Related observation, outside this finding and not traced to the end: `read_receipt` records the outcome, the rested order, and the taker fills of each operation index with no account filter (crates/venues/src/kuru/v2/receipt.rs:65-73, 102-112). Add to the recommendation: before the adapter reads a receipt, it must find the wallet log with the nonce and the `clientOrderId` of the signed intent in that receipt. If the log is absent, settle the call from the chain or make a fatal. 3. I did not confirm how the reject policy classifies a `Reverted` reject. The count of 6 in 10 s or 25 in a row applies only if the class is unexpected. Correction from a verifier: 1. Attack path: the `retryable` resend gives a malicious Relay no new capability, because the Relay holds the signed intent and can broadcast two copies without help. The resend matters for a faulty Relay that marks a refusal retryable after it scheduled a broadcast. Make the NonceTooLow handling the primary item of the title. 2. Impact, missing case: an IOC uses the `wallet.execute_batch` intent (crates/venues/src/kuru/v2/mod.rs:606-613). The adapter reads taker fills only from the receipt (crates/venues/src/kuru/v2/receipt.rs:12-13 and :341-346), and the held-fill path takes only maker fills (crates/runtime/src/lib.rs:227-228 `if trade.maker_account_id == account_id`). If the first copy of an IOC fills and the polled copy fails with `NonceTooLow()`, the strategy reads the IOC as rejected and loses the taker fill. The position drifts immediately, with no 30 s hold and no later event. An actor that sends the IOC again increases the drift until the reject policy stops the strategy. 3. Impact, limit: for a resting order, the next placement in the lowest free slot replaces the unknown order, so the exposure time is usually short (the same-intent cooldown is 5 s). 4. The third attacker (a party that copies the intent from a pending transaction) is not verifiable from the repository. The trading wallet contract is not in the repository. Record it as an open question, not as an attacker. 5. Recommendation: keep the proposal to settle a `NonceTooLow()` failure from the chain as `lost_intent.rs` does. Apply it to IOC intents also.

<a id="chn-13"></a>
### CHN-13 · Medium · The strategy process drops a KURU2 maker fill that is lost or matches no order, and does not reconcile the position

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 fill derivation in the runtime library and MultiLiveVenue::on_market_data_packet
- Locations: `crates/runtime/src/lib.rs:59`, `crates/runtime/src/lib.rs:160`, `crates/runtime/src/lib.rs:218`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:405`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:19`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:181`, `crates/execution/src/manager.rs:21`, `crates/runtime/src/bin/algo_mm_bot.rs:1533`

**Attacker.** A party that can cause loss or delay on the live stream: a NATS publisher that floods the server, or a malicious RPC node that delays the recorder. A second key that trades the same KURU2 account. The fault also occurs without an attacker: a recorder outage, or a resync on the proposed channel.

**Preconditions.** The strategy trades KURU2. A trade partly fills an order of the strategy. The envelope with that trade is lost, or arrives after the order manager removes the order, or matches no order.

**Attack path.** Order X rests. A trade partly fills X on the chain. 2a. Core NATS drops the envelope. FeedSequences::observe finds the gap, cancels all orders, and holds the feed for 10 s (algo_mm_bot.rs:1533, 1752-1767). The cancel of the remainder is successful. X is Canceled with a filled quantity of 0. No source sends the trade again. 2b. The recorder stops for more than approximately 3.5 minutes. After 90 s of silence the strategy process cancels all orders. The order manager removes each canceled order after 120 s (crates/execution/src/manager.rs:21, 334-347). The recorder then publishes the old trade. kuru2_fill_order finds no order (lib.rs:154-162). kuru2_unmatched_own_fills returns the fill (lib.rs:223-237). hold_fills drops it after 30 s with one stderr line (kuru_live.rs:177-191). 3. The strategy continues with a wrong position.

**Impact.** The position, the position limits, the skew, the PnL, and the drawdown use a wrong number until the next start. The account has an exposure that the strategy does not know. The strategy log and the status show no error.

**Evidence.**

- `docs/architecture/prod-strategy-architecture.md:310`: `` `- There is no separate fill polling.` ``
- `crates/runtime/src/lib.rs:160-162`: `` `named().find(|order| order.is_open()).or_else(|| named().find(|order| order.status == OrderStatus::Canceled))` ``
- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:181-183`: `` `eprintln!( "KURU2 dropping fill {} of our order {}: no acceptance named it within {}s",` ``
- `crates/execution/src/manager.rs:21`: `` `pub const PRUNED_ORDER_RETENTION_NS: Timestamp = 120 * 1_000_000_000;` ``
- `crates/runtime/src/bin/algo_mm_bot.rs:1636-1638`: `` `/// envelope, so a jump means Core NATS dropped something: best effort, with no redelivery. The book is then missing an update and nothing resyncs it` ``

**Existing mitigations.** For a full fill, the cancel reject as already filled puts the order in PendingFill. After 60 s without the fill, the strategy process starts a graceful shutdown (crates/runtime/src/bin/algo_mm_bot/live.rs:490, 574-598). A fill for a canceled order counts for 120 s (crates/execution/src/transitions.rs:222-248). Startup reads the position from the account. The wallet telemetry reads the account balances each 30 s but the strategy does not compare them.

**Recommendation.** Compare the KURU2 position with the account balances at regular intervals and after each gap, and stop on a difference. Make a fill of the account that matches no order a fatal error with a strategy log entry, not a dropped line. After a gap, read the trades of the lost blocks from the chain.

**Verification.** 2 of 2 verifier checks confirm the weakness. 3 reviewers reported it independently. Correction from a verifier: Correct the attacker description. The documented NATS server listens on 127.0.0.1:4222 (docs/operations/nats-server.md:3, :54, :63). Thus the flood path needs a local account or a compromised service account on the host. A party that can publish to NATS can also publish forged KURU2 trade updates directly, which is a stronger attack than a lost fill. The realistic causes are faults with no attacker: a Core NATS drop, a recorder outage, or a recorder restart (docs/architecture/feed-validity.md:340 says a restarted recorder `drops whatever arrived while it was down without skipping a sequence`). The second key on the same account already has trading authority, so it is not an attacker case. Add one detail to step 2b: `hold_fills` runs only when a later packet has a fill of the account (multi_venue.rs:398-406), so the drop message can come much later than 30 s. Add one partial detection control: the wallet telemetry shows the account balances to the operator, but the strategy does not compare them. The severity stays medium. Correction from a verifier: 1. Add a third path that needs no attacker. After a recorder restart, the on-chain engine does not publish the catch-up blocks on the live stream (crates/market_data/src/onchain/engine.rs:650-656 `if self.live && !output.live.is_empty()`; crates/market_data/src/onchain/engine_tests.rs:856 `"catch-up is not published"`). A session change with no missing sequence does not hold the feed (algo_mm_bot.rs:1727-1744). A partial fill in a block of the restart interval thus never arrives, with no gap report. 2. Path 2b as written (`The recorder then publishes the old trade`) applies to a recorder that stalls and continues in the same run, not to a recorder that restarts. 3. `hold_fills` runs only when a later packet has a fill of the account (multi_venue.rs:398-406). The drop line prints then, not at 30 s. Until then the fill stays held and is not applied. 4. The gap of path 2a is not silent: the strategy log gets an error line for the lost messages (algo_mm_bot.rs:1526). Only the wrong position is silent. 5. Attacker: a party that can publish on the NATS server can do more than cause loss. Treat the NATS flood as a secondary case. The primary case is a fault (Core NATS loss, recorder restart or stall). The second-key case is an operator configuration error: the dropped fill is not a fill of an order of the strategy.

<a id="chn-14"></a>
### CHN-14 · Medium · The transport accepts an empty eth_getLogs answer for a block behind the head, and a forwarded venue has no second check

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Shared on-chain transport, as Perpl forwarded and direct order entry use it
- Locations: `crates/venues/src/evm/transport.rs:650`, `crates/venues/src/evm/transport.rs:642`, `crates/venues/src/evm/transport.rs:589`, `crates/venues/src/evm/transport/tests.rs:213`, `crates/venues/src/perpl/venue/forwarding.rs:370`, `crates/venues/src/perpl/venue/forwarding.rs:378`, `crates/venues/src/perpl/venue/reconcile.rs:367`

**Attacker.** An RPC provider whose nodes do not agree. No malice is necessary. A malicious RPC node can cause the same result on purpose.

**Preconditions.** RPC_URL points to a set of nodes behind a load balancer. One node is two or more blocks behind the node that gave the head. That node answers an empty list for a block hash that it does not have. The code comment and a transport test say that nodes do this.

**Attack path.**

1. poll_once reads the head from node A (crates/venues/src/evm/transport.rs:589).
2. For the block before the head, a node that has the block gives the header. Node B, which does not have the block, gives an empty log list.
3. The guard refuses an empty answer only when the block is the head, or when a receipt of this account has a log that the filter matches (crates/venues/src/evm/transport.rs:650). A forwarded venue has no receipts of its own. The transport counts the block as loaded with no events.
4. The block had the request log and the OrderPlaced log of a forwarded request. The request stays pending. When loaded_through reaches its last block, settle_forwarded rejects it as not sent (crates/venues/src/perpl/venue/forwarding.rs:370).
5. The order rests on the book. The strategy received a rejection and places a second order.
6. A later fill of the first order stops the venue (crates/venues/src/perpl/venue/reconcile.rs:367). The strategy does not count that fill. In direct mode, the same loss hides a fill of a resting order by another user, and nothing stops the venue.

**Impact.** An order rests that no strategy manages. The position is wrong by the size of that order until the next restart. In direct mode the position can drift with no error.

**Evidence.**

- `crates/venues/src/evm/transport.rs:642`: `` says 'A node answers `[]` for a block hash it does not have, so an empty answer is only trusted once the block is behind the head'. crates/venues/src/evm/transport.rs:650 `if logs.is_empty() && (block >= head || ours_logged) {`. crates/venues/src/evm/transport/tests.rs:213-214 says that a node which answers `[]` for a block with our receipt 'has not caught up, however far behind the head the block is'. crates/venues/src/perpl/venue/forwarding.rs:370 `.filter(|(_, pending)| pending.last_block.is_some_and(|last| last <= loaded))`. crates/venues/src/perpl/venue/reconcile.rs:367 `.ok_or_else(|| error("Perpl fill of an order this venue does not hold"))?;`. ``

**Existing mitigations.** The transport does not accept an empty answer for the head block. It checks the parent hash of each block and the block hash of each log. In direct mode, a receipt of this account with a matching log makes the transport read the block again.

**Recommendation.** Accept an empty log answer only when the block header agrees: read logsBloom from the header and read the logs again when the bloom has the exchange address. In forwarded mode, also keep a request pending when the API reports that its order is open, and stop the venue on that difference.

**Verification.** 2 of 2 verifier checks confirm the weakness. 2 reviewers reported it independently. Correction from a verifier: Attack path, step 6: add that the stop on the fill also starts the sweep of resting orders, and that the next startup reads the position from the account. If no fill occurs, the order stays on the book after shutdown, because shutdown cancels only the orders that the venue holds. The next startup cancels it. Direct mode: 'nothing stops the venue' is too strong. A lost fill leaves an order marked live. If the exchange gives the same order number to a later order of this account, the venue stops with 'Perpl placed an order under a number this venue holds' (crates/venues/src/perpl/venue/reconcile.rs:277-280). This check depends on chance. Without it, the position drifts with no error, as the finding says. Preconditions: add that forwarded mode is not the default (`Direct` is `#[default]` at crates/config/src/lib.rs:727-728), and that docs/quickstart.md:124 points `RPC_URL` to a public endpoint, which makes nodes that disagree realistic. Attacker: keep the provider fault as the primary case. Remove the weight on the malicious RPC node, because that attacker can forge logs directly. Locations: all seven locations are correct. Recommendation: keep it. As a smaller change, the transport can also refuse an empty answer until a second read agrees, or until the block is a fixed number of blocks behind the newest head in `self.head`. Correction from a verifier: 1. The silent loss of a maker fill is not only a direct-mode problem. In forwarded mode, a MakerFilled or removal log of a tracked resting order in the missed block is also lost with no error. The order stays live in the venue state and the position drifts. 2. A missed block in forwarded mode can also hold a cancel or change request. The venue then rejects the cancel as NotSent while the order is off the book. 3. The malicious RPC node case adds nothing to this finding. The transport does not authenticate logs, so such a node can also forge or remove logs in a block that is not empty. The specific weakness is the case of honest nodes that do not agree. 4. Add crates/market_data/src/onchain/proposed_logs.rs:3 to the evidence. It documents the node behavior with a mainnet measurement and shows the logsBloom check that the recommendation asks for. 5. After the venue stops on the unknown fill, the fatal sweep of the forwarded venue cancels the resting orders of the account through the API (crates/venues/src/perpl/mod.rs:162-180). This limits the time that the unmanaged order rests after the stop. It does not correct the uncounted fill.

<a id="chn-15"></a>
### CHN-15 · Low · KURU2 order entry does not validate the market parameters that it reads; a zero or very large value causes a panic or a hang

- Severity: Low. Status: Verified. Category: input-validation.
- Components: fetch_kuru2_params; check_kuru2_tick_size; QuoteScales
- Locations: `crates/venues/src/kuru/v2/startup.rs:34`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:137`, `crates/venues/src/kuru/v2/mod.rs:313`, `crates/venues/src/kuru/v2/startup.rs:53`, `crates/venues/src/kuru/v2/startup.rs:113`, `crates/venues/src/kuru2/quote.rs:33`, `crates/venues/src/kuru/v2/startup.rs:78`, `crates/venues/src/kuru2/definition.rs:99`

`fetch_kuru2_params` accepts a `tickSize` of 0, a zero multiplier or precision, and a `quoteTokenDecimals` of any `u32` value. A tick of 0 passes the floating-point check in `check_kuru2_tick_size` and then the first order panics on a remainder by zero; a zero product panics in `ilog10`; a very large decimals value makes `QuoteScales::new` compute a very large power for each order. The effect is a strategy process that stops by panic or hangs, in place of a clean startup error.

**Impact.** The strategy process panics at startup or at its first order, or hangs, with no graceful shutdown. The effect is loss of availability only. A hostile RPC endpoint can already stop a strategy with errors.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:137`: `if (ticks - ticks.round()).abs() > 1e-9 || ticks.round() < 1.0 {` With a tick of 0, `ticks` is infinite and the difference is NaN, so the two comparisons are false and startup continues.
- `crates/venues/src/kuru/v2/mod.rs:313`: `if u64::from(raw) % ctx.tick_size != 0 {` The remainder panics for a tick of 0 at the first order.

**Recommendation.** In `fetch_kuru2_params` (crates/venues/src/kuru/v2/startup.rs), call `kuru2::definition::resolve` or apply the same checks: tick and precision above 0, `checked_mul` for the multiplier and the precision, an upper limit of 38 for the quote decimals, and `u64::try_from` for `root_of_signer`. Do the check in `check_kuru2_tick_size` with integers, or refuse a result that is not finite.

**Verification.** One verifier examined the weakness and confirmed all four code paths at low severity. The verifier noted that the `ilog10` panic occurs before the startup cancel, the same as a clean error, and did not verify that no order rests at the first-order panic for a strategy with a second venue. A second report of the zero tick has no verdict; its claim about the shared unit helpers is not used here.

<a id="chn-16"></a>
### CHN-16 · Low · KURU_RELAY_URL accepts a cleartext http URL and any host, also on the production chain

- Severity: Low. Status: Verified. Category: network-transport.
- Components: Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); KURU2 onboarding (crates/venues/src/kuru/v2/onboard.rs)
- Locations: `crates/venues/src/kuru/v2/relay.rs:33`, `crates/venues/src/kuru/v2/relay.rs:164`, `crates/venues/src/kuru/v2/relay.rs:283`, `crates/venues/src/kuru/v2/relay.rs:688`, `crates/venues/src/kuru/v2/relay_send.rs:111`, `docs/architecture/kuru-relay.md:285`

`base_url` returns the value of `KURU_RELAY_URL` after a trim and does not check the scheme, the host, or the chain. The HTTP client does not set `https_only`, and a unit test pins that an `http` URL is accepted. If an operator sets a cleartext URL, an attacker on the network path can read, delay, drop, or replay each signed intent before its deadline, read the bearer token and the login signature, and change the Relay replies (for example the transaction hash).

**Impact.** The attacker gets the position of a malicious Relay for the trading session and for the onboarding grant. The repository does not show what the bearer token permits without a signed intent, because each Relay call also carries an EIP-712 intent that the trading key signs.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:34`: `return Ok(url.trim().trim_end_matches('/').to_owned());` The configured URL is returned with no scheme, host, or chain check.
- `crates/venues/src/kuru/v2/relay.rs:688`: `base_url(Some("http://relay.local/".into()), 1).unwrap(),` A test pins that a cleartext http URL is accepted.

**Recommendation.** In `base_url` (crates/venues/src/kuru/v2/relay.rs), refuse a URL whose scheme is not `https`, and permit `http` only for a loopback host. Set `.https_only(true)` on the client builder in `RelayClient` when the URL is not loopback. Print the Relay host at startup and in the onboarding plan. Refuse an override on the production chain ID unless an explicit flag is set. Add a warning to the `KURU_RELAY_URL` row in docs/architecture/kuru-relay.md.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier removed the claim that the bearer token alone lets the attacker act as the wallet, and restated the impact as read, delay, drop, or replay of signed intents and changed replies.

<a id="chn-17"></a>
### CHN-17 · Low · RPC response bodies and error messages go into error text, the journal, and the strategy log with no limit and no filter

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: JSON-RPC client errors (crates/venues/src/evm/rpc.rs, crates/venues/src/evm/hex.rs); EVM worker and sender logs (crates/venues/src/evm/live.rs, crates/venues/src/evm/sync_send.rs); Strategy log (crates/runtime/src/bin/algo_mm_bot/live.rs)
- Locations: `crates/venues/src/evm/rpc.rs:93`, `crates/venues/src/evm/rpc.rs:98`, `crates/venues/src/evm/rpc.rs:85`, `crates/venues/src/evm/rpc.rs:102`, `crates/venues/src/evm/hex.rs:20`, `crates/venues/src/evm/transport.rs:501`, `crates/venues/src/evm/live.rs:264`, `crates/runtime/src/bin/algo_mm_bot/live.rs:310`

The JSON-RPC client reads the full response body with no size limit and copies it, and the node error message, into error text. That text goes to the journal and, for a fatal error, to the strategy log on NATS that the Live Viewer shows. An RPC endpoint or a gateway in front of it can thus write false log lines, fill the journal, or use much memory with a compressed body; a gateway that repeats the request path can disclose an API key in the RPC URL.

**Impact.** False lines in the journal can mislead an operator during an incident. A large body, also from a small gzip body that expands, can fill the journal or stop the bot process. The module comment says that errors do not repeat the endpoint URL, but the body is not under that control.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:93`: `format!("rpc {method} failed with HTTP {status}: {body}"),` The full body from response.text() at line 85 goes into the error message. Line 98 does the same for a decode failure.
- `crates/runtime/src/bin/algo_mm_bot/live.rs:310`: `.error(now_timestamp_ns(), format!("fatal {reason}: {error}"));` The fatal error text goes to the strategy log, which the process publishes on NATS.

**Recommendation.** In post_json_rpc_with_timeout (crates/venues/src/evm/rpc.rs), read a bounded number of bytes from the response and not the full body. Cut the body, the node error message, and the hex values in crates/venues/src/evm/hex.rs to a short length, for example 200 characters, and replace control characters. Remove the path and query of the RPC URL from the text. Publish a fixed text to NATS and keep the detail in the local journal.

**Verification.** One verifier examined the weakness and confirmed it at low severity with high confidence. The verifier added the memory impact of a gzip body and the node error message path, required a size limit at the read, and made the API key leak conditional on a gateway that repeats the path. A second report of the same weakness has no verdict, and the code supports its statements.

<a id="chn-18"></a>
### CHN-18 · Low · The Crystal adapter keeps each order for the life of the process and copies the full order state for each receipt

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Crystal venue state (`venue.rs`, `venue/reconcile.rs`)
- Locations: `crates/venues/src/crystal/venue.rs:206`, `crates/venues/src/crystal/venue.rs:336`, `crates/venues/src/crystal/venue.rs:416`, `crates/venues/src/crystal/venue.rs:295`, `crates/venues/src/crystal/venue/reconcile.rs:313`

**Impact.** Memory use, the time for each receipt, and the time for each submit grow with the number of orders that the process sent. After a long run the worker thread reports events late and sends orders late. A memory limit can kill the process; then no sweep runs and the orders stay on the book.

**Evidence.**

- `crates/venues/src/crystal/venue.rs:205-206`: `` `for receipt in receipts { let mut staged = self.state.clone();` crates/venues/src/crystal/venue.rs:336: `self.state.orders.insert(` (the file has no `remove` and no `retain` for `state.orders`) crates/venues/src/crystal/venue/reconcile.rs:310-313: `let mut owners = state.orders.iter().filter(|(id, order)| order.cloid == cloid && (order.live || pending_id == Some(*id)))` ``

**Recommendation.** Remove an order when it has a terminal state and no pending action. Keep an index from cloid to the resting order. Apply a receipt with an undo log, or copy only the entries that the receipt changes.

**Verification.** 1 of 1 verifier checks confirm the weakness. Correction from a verifier: Small precision only. The cloid search at crates/venues/src/crystal/venue.rs:292-304 usually costs one scan of all orders for each submit. It costs up to 1023 scans only when many cloids are in use. The pending map is small, thus its inner scan is not important.

<a id="chn-19"></a>
### CHN-19 · Low · The JSON-RPC client and other configurable endpoints accept plain-text schemes, and the client follows redirects and uses a constant request id

- Severity: Low. Status: Verified. Category: network-transport.
- Components: JsonRpc client (crates/venues/src/evm/rpc.rs); RPC_URL input (crates/venues/src/evm/fees.rs); Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); Recorder websocket, ClickHouse, and Databento clients (crates/market_data)
- Locations: `crates/venues/src/evm/rpc.rs:123`, `crates/venues/src/evm/fees.rs:31`, `crates/venues/src/evm/rpc.rs:72`, `crates/venues/src/evm/rpc.rs:35`, `crates/venues/src/kuru/v2/relay.rs:33`, `crates/venues/src/kuru/v2/relay.rs:286`, `crates/market_data/src/recorder_websocket.rs:169`, `crates/market_data/src/clickhouse.rs:183`

rpc_url returns the RPC_URL value with no scheme check, and JsonRpc::new builds a default reqwest client that sets only a timeout. The client thus accepts http, follows redirects, and adds a Referer header that keeps the URL path, which can hold an API key. Each request uses the id 1 and the client does not read the response id; the Kuru Relay URL, recorder websocket URLs, the ClickHouse client, and the Databento backfill also accept plain-text schemes.

**Impact.** With http, a network attacker reads and changes each RPC request and response and has the position of a malicious RPC endpoint. A redirect can disclose the URL path and the signed transactions to a third host. The constant id has no direct attack, because HTTP pairs each response with its request. For the other endpoints, a plain-text URL exposes the relay session token, database credentials, or the vendor API key.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:123`: `let mut builder = reqwest::blocking::Client::builder();` Only the timeout is set, at line 125. No HTTPS-only mode, redirect policy, or Referer option is set.
- `crates/venues/src/evm/fees.rs:31`: `fn rpc_url(lookup: &Lookup) -> Result<String, EvmError> {` The function returns the RPC_URL value with no check of the scheme.

**Recommendation.** In rpc_url (crates/venues/src/evm/fees.rs) and base_url (crates/venues/src/kuru/v2/relay.rs), refuse http for a host that is not loopback, unless an explicit option permits it. In JsonRpc::new, set https_only(true) when the option is off, redirect(Policy::none()), and referer(false). Apply the same scheme check to connect_websocket, the ClickHouse client, and the Databento backfill config. Use a new id for each JSON-RPC request and compare the id of the response.

**Verification.** One verifier examined the JSON-RPC client and confirmed it at low severity with high confidence and no correction; the verifier read the pinned reqwest defaults for redirects and the Referer header. The report on the other endpoints has no verdict; the writer of this entry confirmed the cited relay, websocket, ClickHouse, and Databento lines.

<a id="chn-20"></a>
### CHN-20 · Low · The check of a forwarded request log does not include leverage or the last execution block, and covers post-only and IOC only by their effects

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Perpl order entry, forwarded mode: request log check
- Locations: `crates/venues/src/perpl/venue/reconcile.rs:563`, `crates/venues/src/perpl/events.rs:236`, `crates/venues/src/perpl/forward/mod.rs:178`, `crates/venues/src/perpl/forward/socket.rs:397`, `crates/venues/src/perpl/forward/signing.rs:69`, `crates/market_data/src/perpl/decode.rs:23`

In forwarded mode, the order frame is JSON without a signature, and the venue API and the forwarder make the on-chain request from it. check_request compares only the order type, order ID, price, and lot of the request log, although the log also has the leverage, the last execution block, the post-only flag, and the IOC flag. A request with a different leverage passes as the request of the venue, so the account can open positions at a leverage that is not the configured value, with no signal. Direct mode is not exposed, because the wallet signs the calldata.

**Impact.** The liquidation price moves nearer when the on-chain leverage is higher than the configured leverage, and the venue does not stop. A removed post-only flag is not detected while the order does not cross. A changed IOC flag stops the venue or gives a rejection by its effects.

**Evidence.**

- `crates/venues/src/perpl/venue/reconcile.rs:563`: `order_type == OrderDescType::open(order.side) as u8` The submit check compares the type, then order_id, price, and lot on lines 564 to 566. It compares no other field.
- `crates/venues/src/perpl/events.rs:236`: `Kind::Request | Kind::RequestV2 => PerplEvent::Request {` The decoder keeps words 0 to 6 of the request log. The recorder reads leverage_hdths at word 12 and last_execution_block at word 13 of the same log (crates/market_data/src/perpl/decode.rs:23, :24).

**Recommendation.** Add the post-only flag, the IOC flag, leverage_hdths, and last_execution_block to PerplEvent::Request in the decode function of crates/venues/src/perpl/events.rs. In check_request (crates/venues/src/perpl/venue/reconcile.rs), compare them with the request that the venue sent, and stop the venue on a difference.

**Verification.** One verifier examined the weakness and confirmed the missing comparison and the severity low. The verifier corrected the impact: only the leverage and the last execution block have no cover, because the flags are detected by their effects in most cases, and added the location of the unsigned send.

<a id="chn-21"></a>
### CHN-21 · Low · The forwarded sweep after a fatal error numbers its cancels below the last forwarded request ID of the account

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl order entry, forwarded mode: sweep after a fatal error
- Locations: `crates/venues/src/perpl/forward/startup.rs:118`, `crates/venues/src/perpl/venue/forwarding.rs:112`, `crates/venues/src/perpl/venue/forwarding.rs:158`, `crates/venues/src/perpl/mod.rs:167`, `crates/venues/src/perpl/forward/startup.rs:134`, `crates/venues/src/perpl/venue.rs:233`, `crates/venues/src/resting_at_startup.rs:95`, `crates/venues/src/evm/live.rs:186`

In forwarded mode, the sweep after a fatal error numbers its cancels from next_desc_id as it is. The sweep does not apply the dispatch rule that takes the maximum with last_forwarded + 1, and its cancel loop drops the account reports that carry the new last forwarded ID. When a second client of the account causes the fatal error with a request ID at or above the next ID of the venue, the exchange refuses each cancel, and the resting orders stay on the book until the next startup.

**Impact.** The resting orders of the venue stay on the book after the strategy stops on the error 'was not forwarded by this venue'. The only signal is a log line that tells the operator to check the account by hand. The second client can trade the account already, and the next startup cancels the orders.

**Evidence.**

- `crates/venues/src/perpl/forward/startup.rs:118`: `let rq = *self.next_rq;` The sweep cancel uses the next request ID as it is. The value comes from next_rq_and_forwarder, which returns &mut self.next_desc_id with no adjustment (crates/venues/src/perpl/venue/forwarding.rs:112).
- `crates/venues/src/perpl/venue/forwarding.rs:158`: `let rq = self.next_desc_id.max(forwarding.last_forwarded + 1);` The normal dispatch path takes the maximum with the last forwarded ID of the account. The sweep does not apply this rule.

**Recommendation.** In the fatal sweep closure in crates/venues/src/perpl/mod.rs, set the first cancel ID to the maximum of next_desc_id, last_forwarded + 1, and the time in milliseconds before the call of cancel_resting. In RestingForwardedOrders::cancel (crates/venues/src/perpl/forward/startup.rs), read ForwardReport::Account to learn the new last forwarded ID, and send a cancel again with a higher ID when the exchange refuses it as too low.

**Verification.** One verifier examined the weakness and confirmed all quotes, the trigger, and the severity low. The verifier corrected the precondition (the second request ID must be at or above the next ID of the venue, for any client), added the case in which the sweep succeeds, and added two locations. The repository does not confirm the exact refusal reason that the API reports for the cancel; each refusal leaves the order on the book.

<a id="chn-22"></a>
### CHN-22 · Low · A send that does not reach a node leaves a nonce gap that no code fills

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: SyncSender (crates/venues/src/evm/sync_send.rs); RpcTransport pending transactions for Crystal and Perpl (crates/venues/src/evm/transport.rs)
- Locations: `crates/venues/src/evm/sync_send.rs:316`, `crates/venues/src/evm/sync_send.rs:305`, `crates/venues/src/evm/transport.rs:159`, `crates/venues/src/evm/transport.rs:535`, `crates/venues/src/evm/transport.rs:546`, `crates/venues/src/evm/transport.rs:392`, `crates/venues/src/evm/live.rs:258`

When a send fails after the connection opens and the one resend also fails, SyncSender returns an unconfirmed result and keeps the nonce allocated. The transport does not keep the signed bytes and polls only for the receipt, so no code sends the transaction again or fills the nonce. Each later transaction has a higher nonce and cannot execute, and the venue continues to run with no fills and no cancels until an operator starts it again.

**Impact.** The venue cannot place or cancel orders, and resting orders stay on the book. The poll timeout is not fatal in live mode, because a successful poll that waits for an answer sets the failure count back to 0. Thus the strategy sees no fills of its resting orders until a restart. A sweep after a different fatal error also fails at its first poll. At restart, old transactions with higher nonces in a node pool can possibly become executable when the gap is filled; the repository cannot confirm this pool behavior.

**Evidence.**

- `crates/venues/src/evm/sync_send.rs:316`: `self.unconfirmed(&signed, &label, error.message)` After one resend, whose error is only printed, the send ends as unconfirmed. This path does not release the nonce.
- `crates/venues/src/evm/transport.rs:535`: `let receipt = self.read("eth_getTransactionReceipt", json!([hash]))?;` Polling asks only for the receipt by hash. The Pending type at line 159 holds no raw transaction bytes.

**Recommendation.** Add the raw signed bytes to the Pending type in crates/venues/src/evm/transport.rs and send them again at intervals in the poll while the receipt is missing. As an alternative, send a no-op transaction at the missing nonce before the sweep. Make the pending timeout a fatal error in the live worker (crates/venues/src/evm/live.rs). At startup, handle old transactions with higher nonces before the first send.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier corrected the precondition (a failure to connect does not cause the gap), explained why the timeout is not fatal in live mode, added the possible restart effect, and limited the component to the Crystal and Perpl transport.

<a id="chn-23"></a>
### CHN-23 · Low · Account reads at startup and in the sweep use the latest block on each call and are not pinned to one block

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: BalanceReader (crates/venues/src/wallet_balances.rs); venue_starting_positions (crates/runtime/src/venue_position.rs); JsonRpc::eth_call (crates/venues/src/evm/rpc.rs); Startup cancels and sweep (crates/venues/src/resting_at_startup.rs)
- Locations: `crates/venues/src/evm/rpc.rs:171`, `crates/venues/src/wallet_balances.rs:162`, `crates/venues/src/wallet_balances.rs:165`, `crates/venues/src/wallet_balances.rs:192`, `crates/runtime/src/venue_position.rs:47`, `crates/venues/src/resting_at_startup.rs:76`, `crates/venues/src/crystal/rpc.rs:176`

Each eth_call reads at the latest block of the node that answers, and no caller shares one block number between related reads. For KURU2, the starting position is the sum of two reads (free and reserved balance) that can see different heights around the block of the startup cancels. The starting position can then be wrong by up to the size of the cancelled orders, and no later step corrects it during the run.

**Impact.** The strategy starts with a wrong position and trades to remove a position that does not exist. The error is limited to the size of the cancelled orders. The reports also state that a node that is behind can give a Crystal balance without the released tokens, or an empty read of resting orders that ends a sweep early; no verifier examined these two paths.

**Evidence.**

- `crates/venues/src/evm/rpc.rs:171`: `self.eth_call_at(to, data, "latest")` Each eth_call uses the latest block. eth_call_at at line 176 accepts a block, but the balance reader does not use it.
- `crates/venues/src/wallet_balances.rs:165`: `self.call(&core, "getSpotReservedBalance(uint40,address)", &args)?;` The second read of the pair. Line 162 reads getBalance, and lines 166-167 add the two values with no shared block.

**Recommendation.** In BalanceReader::read, read one block number first, not lower than the block of the last startup cancel receipt, and give it to each call through JsonRpc::eth_call_at. Refuse to start, or try again, when the node cannot serve that block. Read the resting orders in cancel_and_confirm at a block number in the same way.

**Verification.** One verifier examined the KURU2 balance path and confirmed it at low severity with no correction. The verifier found that the probability is small and that a malicious endpoint gets no new capability. The Crystal balance path and the sweep path come from a report with no verdict; the writer of this entry confirmed only the cited lines.

<a id="chn-24"></a>
### CHN-24 · Low · Direct order transactions have no execution deadline, so a delayed transaction stays valid

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl direct order entry (crates/venues/src/perpl/abi.rs); Crystal order entry (crates/venues/src/crystal/abi.rs); Startup nonce check (crates/venues/src/evm/nonce.rs)
- Locations: `crates/venues/src/perpl/abi.rs:177`, `crates/venues/src/crystal/abi.rs:219`, `crates/venues/src/evm/nonce.rs:27`, `crates/venues/src/evm/nonce.rs:4`, `crates/venues/src/evm/transport.rs:548`, `crates/venues/src/perpl/venue/forwarding.rs:165`

A direct Perpl order sets lastExecutionBlock to 0, and the Crystal order calls have no deadline argument. A signed order transaction that an RPC node holds stays valid while its nonce is free, and it can execute at an old price after a restart. The startup check for pending transactions compares two counts from the same endpoint, and the module comment says that the pending count often omits a transaction.

**Impact.** One order rests or executes at an old limit price, and the new run does not track it. The first transaction of the new run with the same nonce then gets a nonce error, which stops the venue. The loss is limited to one order at its limit price.

**Evidence.**

- `crates/venues/src/perpl/abi.rs:176`: `// lastExecutionBlock: none.` The next line encodes uint_word(0). A direct request has no last execution block.
- `crates/venues/src/evm/nonce.rs:28`: `if next != rpc.hex_u64("eth_getTransactionCount", json!([owner, "latest"]))? {` The startup control compares the pending count and the latest count of one endpoint. The endpoint can report equal counts.

**Recommendation.** In PerplCall::encode (crates/venues/src/perpl/abi.rs), set lastExecutionBlock to the head block plus a small number of blocks, as forwarded mode does. For Crystal calls, which have no deadline argument, send a no-op transaction at each uncertain nonce before the venue reports the timeout. Write the hash and nonce of each unconfirmed transaction to disk, and make next_nonce_none_pending check them at startup.

**Verification.** One verifier examined the weakness and confirmed all quotes, the attack path, and the low severity, with no correction. The verifier could not confirm the contract semantics of lastExecutionBlock or the transaction pool behavior of the chain from the repository. A second report of the same weakness has no verdict, and the code supports its statements.

<a id="chn-25"></a>
### CHN-25 · Low · In relay mode each KURU2 cancel goes through the Relay, so an unreachable Relay leaves the orders resting

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: KURU2 Relay send (crates/venues/src/kuru/v2/relay_send.rs); KURU2 shutdown sweep and startup cancel (crates/venues/src/kuru/v2/startup.rs, crates/venues/src/resting_at_startup.rs)
- Locations: `crates/venues/src/kuru/v2/relay_send.rs:411`, `crates/venues/src/kuru/v2/relay_send.rs:259`, `crates/venues/src/kuru/v2/startup.rs:318`, `crates/venues/src/resting_at_startup.rs:86`, `docs/architecture/kuru-relay.md:208`

With `order_entry: relay`, each cancel, including the shutdown sweep, is a signed intent that the client posts to the Relay, and no direct fallback exists. When the Relay is unreachable, the strategy cancels fail, `relay_startup_call` returns the first Relay error, `cancel_and_confirm` stops at that error, and the process exits with its orders at their last prices. A refused connection gives an immediate fatal, and a silent packet drop most probably goes through the lost-reply path first, but the result is the same: no cancel reaches the chain.

**Impact.** The strategy cannot cancel its quotes while the Relay is unreachable, and a market participant can trade against the stale orders. The loss is limited to the resting orders. The documentation states that the shutdown cancels still go out, which is true only when the Relay is reachable.

**Evidence.**

- `crates/venues/src/kuru/v2/relay_send.rs:411`: `.map_err(relay_error)?` The sweep cancel returns the first Relay error and has no other send path.
- `crates/venues/src/resting_at_startup.rs:86`: `venue.cancel(&orders)?;` The cancel loop stops at the first cancel error.

**Recommendation.** Add a fallback cancel path for relay mode: an emergency command that cancels each occupied slot with a direct transaction from a funded key that has the trade permission on the account. In the caller of the shutdown sweep (crates/runtime/src/bin/algo_mm_bot/multi_venue.rs), try the sweep again for a limited time before the exit and raise an alert when it fails. State in docs/architecture/kuru-relay.md that a Relay outage leaves orders resting.

**Verification.** One verifier examined the weakness and confirmed it at severity low with changes. The verifier corrected the error class: only a refused or reset connection or a name-resolution failure gives the immediate fatal, and a silent drop most probably gives a timeout that goes through the lost-reply path, which the verifier did not run to confirm.

<a id="chn-26"></a>
### CHN-26 · Low · KURU2 direct order entry has no shutdown sweep, no slot read-back, and no method to cancel a signed transaction

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: KURU2 direct sends; KURU2 receipt poller; algo_mm_bot graceful shutdown
- Locations: `crates/venues/src/kuru/mod.rs:898`, `crates/venues/src/kuru/mod.rs:816`, `crates/venues/src/kuru/mod.rs:688`, `crates/venues/src/kuru/mod.rs:1180`, `crates/venues/src/evm/sync_send.rs:324`, `crates/runtime/src/bin/algo_mm_bot/kuru_live.rs:15`, `crates/runtime/src/bin/algo_mm_bot/live.rs:403`, `docs/venues/order-entry/kuru2.md:123`

With `venue.order_entry` set to `direct`, a signed KURU2 transaction has no deadline and stays valid until the wallet uses its nonce. The receipt poller waits up to 330 s for a transaction with an unused nonce, the shutdown grace is 5 s, and `sweep_after_shutdown` does nothing without Relay. Resting orders can thus stay on the book, or a late transaction can land, with no strategy process to manage them until the next startup cancel.

**Impact.** Resting orders stay on the book at old prices after the strategy process exits. An order from a late transaction rests with no order record. The exposure is bounded by the order sizes and ends at the next startup cancel.

**Evidence.**

- `crates/venues/src/kuru/mod.rs:898`: `None => Ok(None),` `sweep_after_shutdown` sends no cancels when there is no Relay sweep, which is the case for direct order entry (line 816 to line 826 give `None`).
- `crates/venues/src/evm/sync_send.rs:322`: `// The node rejected it, so this nonce never lands. Later sends` The sender treats each node error that is not a nonce error as proof that the transaction does not land, and releases the nonce at line 324.

**Recommendation.** In the direct branch of `sweep_after_shutdown` (crates/venues/src/kuru/mod.rs), read the slots after the shutdown cancels, cancel each occupied slot as the startup does, and return an error if a slot stays occupied. In the receipt poller, send an unconfirmed transaction again at intervals while its nonce is unused. To cancel a kept transaction, send a packed cancel of all occupied slots at the same nonce with a higher fee. In `SyncSender::run` (crates/venues/src/evm/sync_send.rs), do not release the nonce on a node error until a nonce read confirms that the transaction did not land.

**Verification.** One verifier examined the weakness and confirmed each quote and each mitigation with no corrections. The verifier kept the severity at low because the setting is not the default, the documentation states the limit, and a hostile RPC endpoint can already withhold each cancel.

<a id="chn-27"></a>
### CHN-27 · Low · KURU2 order entry and kuru2_onboard sign for the chain ID that the RPC node reports

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KuruRpcTransactionClient (crates/venues/src/kuru/mod.rs); KURU2 Kuru Relay order entry (crates/venues/src/kuru/v2/relay_send.rs); kuru2_onboard (crates/venues/src/kuru/v2/onboard.rs, crates/runtime/src/bin/kuru2_onboard.rs)
- Locations: `crates/venues/src/kuru/mod.rs:1376`, `crates/venues/src/kuru/mod.rs:1330`, `crates/venues/src/kuru/mod.rs:1468`, `crates/venues/src/kuru/v2/onboard.rs:84`, `crates/venues/src/kuru/v2/relay_send.rs:186`, `crates/runtime/src/bin/kuru2_onboard.rs:58`, `crates/venues/src/evm/transport.rs:254`, `docs/venues/order-entry/kuru2.md:208`

When KURU_CHAIN_ID is not set (the default), KuruRpcTransactionClient::try_new and Onboarding::new take the chain ID from eth_chainId and no code compares it with an expected value, although the shared transport for Crystal and Perpl does this comparison (crates/venues/src/evm/transport.rs:254). The value goes into each EIP-1559 transaction, into the EIP-712 domain of each Kuru Relay intent, and into the owner grant and the EIP-7702 authorization of kuru2_onboard. A malicious RPC node can thus get signatures that are valid on a different chain: with order_entry direct, a key that also holds native funds on that chain loses gas there, and kuru2_onboard can make a grant and a delegation on the other Monad network (143 or 10143) than the operator intended.

**Impact.** With order_entry direct, each signed transaction is valid on the chain that the RPC node names. The transaction has value 0 and goes to the market address in the config, so the loss on the other chain is a gas fee for each transaction, and the attacker receives the fee only if the attacker produces the block. With no fee caps, the same RPC node also selects the fee through eth_gasPrice (crates/venues/src/evm/fees.rs:134). kuru2_onboard can sign a TRADE grant and an EIP-7702 delegation for the other Monad network. Without key reuse across chains, the result is a failed start. Orders on the other network are not a result, because the intent and the transaction target the market address in the config.

**Evidence.**

- `crates/venues/src/kuru/mod.rs:1376`: `None => rpc.hex_u64("eth_chainId", json!([]))?,` The RPC answer becomes the chain ID for signing when the config has no value. No comparison with an expected chain follows. Onboarding::new has the same fallback at crates/venues/src/kuru/v2/onboard.rs:84.
- `crates/venues/src/evm/transport.rs:254`: `if client.number("eth_chainId", json!([]))? != chain_id {` The shared transport for Crystal and Perpl compares the RPC answer with a fixed chain ID and refuses a mismatch. KURU2 has no such check.

**Recommendation.** Add a required network or chain ID value to the KURU2 venue config and to kuru2_onboard. In KuruRpcTransactionClient::try_new (crates/venues/src/kuru/mod.rs:1374) and Onboarding::new (crates/venues/src/kuru/v2/onboard.rs:82), compare eth_chainId with that value and refuse to start on a mismatch, as RpcTransport does at crates/venues/src/evm/transport.rs:254. Change the KURU_CHAIN_ID row in docs/venues/order-entry/kuru2.md:208 to agree.

**Verification.** Three verifiers examined the weakness and all confirmed the missing chain ID check. Two gave low and one gave medium; this entry uses low, because the gas loss needs the non-default direct mode and a key with funds on a second chain. The verifiers removed the claim of mainnet orders from a testnet session, limited the kuru2_onboard and Kuru Relay exposure to a swap between chains 143 and 10143, and corrected the impact to a gas fee that the attacker receives only as block producer.

<a id="chn-28"></a>
### CHN-28 · Low · The Crystal adapter ignores order events and fills of the account that agree with no tracked order

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Crystal reconcile and startup cancels
- Locations: `crates/venues/src/crystal/venue/reconcile.rs:115`, `crates/venues/src/crystal/venue/reconcile.rs:170`, `crates/venues/src/crystal/venue/reconcile.rs:220`, `crates/venues/src/crystal/venue/reconcile.rs:307`, `crates/venues/src/crystal/rpc.rs:176`, `crates/venues/src/crystal/venue.rs:44`

**Impact.** The position goes away from the account balance with no signal, until the next startup. The repository rule for trading venues says that a fill that the strategy did not place is fatal (AGENTS.md:225). The Perpl adapter stops on a request of the account that it did not send (crates/venues/src/perpl/tests.rs:812).

**Evidence.**

- `crates/venues/src/crystal/venue/reconcile.rs:170-172`: `` `let Some(id) = cloid_owner(state, cloid, None)? else { continue; };` crates/venues/src/crystal/venue/reconcile.rs:307-308: `if cloid == 0 { return Ok(None);` crates/venues/src/crystal/rpc.rs:176: `getAllOrdersByCloid(address,uint256)` is the only order list that startup reads crates/venues/src/crystal/venue.rs:44: `/// Use a dedicated account with no pre-existing orders.` ``

**Recommendation.** Make each `OrdersUpdated`, `Fill`, and `Trade` log of the account that agrees with no tracked order a fatal error, as Perpl does for unknown requests. At startup, also read the orders of the account that have no cloid, and refuse to start when one rests.

**Verification.** 1 of 1 verifier checks confirm the weakness. Correction from a verifier: No change to the claim or the severity. Notes on precision: 1. The precondition 'an order from a transaction of an earlier run that lands late' is mostly covered, because startup refuses an account with pending transactions (crates/venues/src/evm/transport.rs:229 and :257). It stays possible only if the node does not report the pending transaction. 2. The precondition that refers to finding crystal-order-entry-9 is outside this check. 3. The repository does not contain the Crystal contract, thus the claim that an order with no cloid can rest for the account comes from the adapter's own terms ('cloid orders') and the schema comment, not from contract code. 4. The AGENTS.md rule is at lines 225-227, not only line 225.

<a id="chn-29"></a>
### CHN-29 · Low · The KURU2 receipt reader finds Relay outcome logs by topic only and does not check the address that emits them

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 receipt reader (crates/venues/src/kuru/v2/receipt.rs); KURU2 receipt poller
- Locations: `crates/venues/src/kuru/v2/receipt.rs:442`, `crates/venues/src/kuru/v2/receipt.rs:321`, `crates/venues/src/kuru/v2/receipt.rs:459`, `crates/venues/src/kuru/mod.rs:1102`, `crates/venues/src/kuru/sync_send.rs:118`

`relayed_intent_outcomes` selects logs by `topic0` only and does not compare `log.address` with the address of the Relay wrapper. A contract that runs in the transaction of the strategy and emits the failure topic makes `events_from_receipt` return a reject for each leg after the reader has already marked the slots as rested. The direct send path uses the same function, although no Relay wrapper runs there. The repository does not show that a third party can run such code in the transaction.

**Impact.** The strategy gets rejects for orders that rest or fill, so the slot stays occupied and no order record names the order. With two such logs in one receipt, the receipt poller reports a fatal error and the strategy stops. The effect on the position of the strategy is not confirmed.

**Evidence.**

- `crates/venues/src/kuru/v2/receipt.rs:442`: `receipt.logs.iter().filter(|log| {` The filter at lines 442 to 448 compares only `log.topic0` with the two outcome topics. The comment at line 427 names the wrapper address, but no code uses it.
- `crates/venues/src/kuru/v2/receipt.rs:43`: `if !log.address.eq_ignore_ascii_case(&ctx.market_address) {` For comparison, the same reader takes market records only from the market address.

**Recommendation.** Pin the Relay wrapper address for each chain and require `log.address` to match it in `relayed_intent_outcomes` (crates/venues/src/kuru/v2/receipt.rs). Do not run the `relayed_intent_failure` check in `events_from_receipt` for a direct send.

**Verification.** One verifier examined the weakness and confirmed the code facts with changes. The verifier removed the hostile RPC endpoint as an attacker (it supplies the full receipt), limited the fatal error for two logs to the receipt poller, added the shutdown sweep as a partial mitigation, and marked the wrong-position impact as not proven.

<a id="chn-30"></a>
### CHN-30 · Low · The KURU2 startup cancel does not fence each intent of an earlier run, and the shutdown sweep trusts the host clock

- Severity: Low. Status: Verified. Category: other.
- Components: KURU2 startup cancel (crates/venues/src/kuru/v2/startup.rs, crates/venues/src/resting_at_startup.rs); KURU2 shutdown sweep (crates/venues/src/kuru/v2/shutdown.rs); Relay send (crates/venues/src/kuru/v2/relay_send.rs)
- Locations: `crates/venues/src/resting_at_startup.rs:76`, `crates/venues/src/kuru/v2/relay_send.rs:407`, `crates/venues/src/kuru/v2/startup.rs:216`, `crates/venues/src/kuru/v2/relay_send.rs:113`, `crates/venues/src/kuru/v2/shutdown.rs:100`, `docs/venues/order-entry/kuru2.md:112`

After a hard stop, a new run sends no cancel intent when no slot holds an order, and a cancel that it does send is signed with the first trading key only, so an intent that an earlier run left in flight can land after the slot read and place an order that the new run does not track. `KURU_RELAY_DEADLINE_SECS` has no upper limit, which widens this window. The shutdown sweep waits for the latest deadline plus 2 s on the host clock, not on a finalized block time as the lost-reply path does, and its total time can exceed the documented `TimeoutStopSec=60`.

**Impact.** One or a few orders rest that the new run does not track, until the next startup cancel. The documentation states that the startup cancel fences off the last run, which is true only for the first trading key and only when a cancel is sent.

**Evidence.**

- `crates/venues/src/resting_at_startup.rs:76`: `if orders.is_empty() {` With no resting order at the read, the function returns and sends no cancel intent, so no later nonce fences the earlier intents.
- `crates/venues/src/kuru/v2/shutdown.rs:100`: `let quiet_at = UNIX_EPOCH + Duration::from_secs(latest_deadline) + BLOCK_TIME_MARGIN;` The sweep wait uses the host clock and a 2 s margin.

**Recommendation.** In `cancel_kuru2_resting_at_startup` (crates/venues/src/kuru/v2/startup.rs), wait until a finalized block time is past the maximum intent deadline of an earlier run, or send a no-op intent with each trading key before the slot read. Set an upper limit for `KURU_RELAY_DEADLINE_SECS` in crates/venues/src/kuru/v2/relay_send.rs, for example 30 s. In crates/venues/src/kuru/v2/shutdown.rs, use the finalized block time as crates/venues/src/kuru/v2/lost_intent.rs does. Correct the fence statement in docs/venues/order-entry/kuru2.md and add the sweep time to the `TimeoutStopSec` guidance.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. The verifier did not check the statement that the fills of such an order are dropped, so this entry does not make that statement.

<a id="chn-31"></a>
### CHN-31 · Low · The Perpl adapter reports a liquidator cancel as an expiry and does not detect a liquidation or a position that the fills do not explain

- Severity: Low. Status: Verified. Category: risk-control-bypass.
- Components: Perpl order entry event decoder (crates/venues/src/perpl/events.rs); Perpl receipt reconcile (crates/venues/src/perpl/venue/reconcile.rs); Starting position read (crates/runtime/src/venue_position.rs)
- Locations: `crates/venues/src/perpl/events.rs:37`, `crates/venues/src/perpl/venue/reconcile.rs:449`, `crates/venues/src/perpl/events.rs:206`, `crates/venues/src/perpl/events.rs:287`, `crates/runtime/src/venue_position.rs:27`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:477`, `docs/venues/order-entry/perpl.md:119`, `AGENTS.md:225`

The Perpl decoder maps `OrderCancelledByLiquidator` to a plain removal, and reconcile reports it as `OrderEvent::Expired`; no filter asks for position or liquidation logs, and the account position is read only at startup. After a liquidation the strategy keeps the position from its own fills, so its position limits, skew, and PnL use a false position until a restart. The repository rule for trading venues says that a liquidation or a position that the fills do not explain is fatal, and the other perpetual adapters obey it.

**Impact.** The Quoter places orders around a position that the account does not have. The position error is at most the liquidated position, which the position limit bounds. The liquidation is the primary loss and this weakness does not cause it.

**Evidence.**

- `crates/venues/src/perpl/events.rs:37`: `"OrderCancelledByLiquidator(uint256,uint256,uint256,uint256)",` A member of REMOVALS (line 29), so the decoder gives `PerplEvent::Removed` and keeps no record of the cause.
- `crates/venues/src/perpl/venue/reconcile.rs:449`: `events.push(OrderEvent::Expired {` Each removed order of the account becomes an expiry; no branch makes a liquidator cancel fatal.

**Recommendation.** In `decode` (crates/venues/src/perpl/events.rs), keep the cause of a removal, and in the removal loop of crates/venues/src/perpl/venue/reconcile.rs return a fatal error for `OrderCancelledByLiquidator` on this account, as the Hyperliquid, Lighter, and HelloTrade adapters do. Add the liquidation and position events of the exchange to `others_topics` and `all_topics` and stop on one for this account. Read the account position at a regular interval and stop when it differs from the starting position plus the fills. Update docs/venues/order-entry/perpl.md:119 at the same time.

**Verification.** Two verifiers examined the weakness and both confirmed the missing liquidation handler and the missing position check; one gave medium and one gave low, and this entry takes low because the precondition is itself the large loss and the added impact is bounded. One verifier removed the administrator cancel from the weakness, because that cancel does not change the position and an expiry is the correct report; the repository does not contain the exchange contract, so the logs that a liquidation writes are not confirmed.

<a id="chn-32"></a>
### CHN-32 · Low · The Relay client reads a reply of any size and decompresses gzip with no limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); Workspace reqwest features (Cargo.toml)
- Locations: `crates/venues/src/kuru/v2/relay.rs:293`, `crates/venues/src/kuru/v2/relay.rs:164`, `crates/venues/src/kuru/v2/relay.rs:22`, `crates/venues/src/kuru/v2/relay.rs:305`, `crates/venues/src/kuru/v2/relay.rs:272`, `Cargo.toml:68`

`RelayClient::post` reads the full reply body with `response.text()` and the workspace enables the reqwest `gzip` feature, so the client decompresses a gzip reply automatically with no size limit. A malicious Relay can send a very large body or a small gzip body that expands to a large size, and the only limit is the 5 s request timeout. A possible result is that the kernel stops the strategy process for lack of memory, so the shutdown cancels and the sweep do not run; the `message` string of a refusal also goes to the logs with no length limit and no control-character filter.

**Impact.** A possible hard stop of the strategy process with no graceful shutdown, which leaves orders resting. The documented unit has `Restart=no` and no memory limit. Log lines can carry attacker text of any length.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:293`: `.text()` The full reply body is kept in memory with no size limit.
- `Cargo.toml:68`: `reqwest = { version = "0.12", default-features = false, features = ["blocking", "gzip", "json", "rustls-tls"] }` The gzip feature makes the client decompress replies automatically.

**Recommendation.** In `RelayClient::post`, read the body in chunks and stop at a fixed limit, for example 64 KiB. Add `.gzip(false)` to the client builder at crates/venues/src/kuru/v2/relay.rs:164, or count the decompressed bytes. Cut the `message` string to a fixed length and remove control characters before it goes into `RelayError`. Add `MemoryMax` to the strategy unit guidance.

**Verification.** One verifier examined the weakness and confirmed it at severity low with changes. The verifier limited the control-character claim to the `message` path and stated that memory exhaustion in 5 s is probable but not proven.

<a id="chn-33"></a>
### CHN-33 · Low · With `onchain_blocks` set to `proposed`, KURU2 maker fills come from blocks that are not final, and no code corrects them

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: KURU2 maker fills from the live stream (proposed channel); algo_mm_bot market data subscription
- Locations: `crates/runtime/src/lib.rs:139`, `crates/runtime/src/bin/algo_mm_bot.rs:2102`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:384`, `docs/reference/market-data-spec/onchain-engine.md:190`, `docs/operations/live-strategies.md:387`

KURU2 maker fills come only from trades on the live stream. When `onchain_blocks` is `proposed`, the strategy takes these trades from the proposed channel, and the documentation states that no update retracts a trade of an abandoned proposal and that the trades of the finalized blocks that a resync replaces are not published. The position of the strategy can then include a fill that did not occur, or not include a fill that occurred, until the next restart.

**Impact.** The position accounting of the strategy is wrong by at most the quantity of one order for each event. No code compares the position or the slots with the account during a run, so the error stays until the next restart.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot.rs:2102`: `true => config.onchain_blocks.channel(),` An on-chain feed subscribes to the channel that `onchain_blocks` selects, and the maker fills at crates/runtime/src/lib.rs:139-141 come from the trades on that feed.
- `docs/reference/market-data-spec/onchain-engine.md:190`: `- Consumers have already seen the abandoned block's trades, and no update` Lines 190 to 193 state that no update retracts such a trade and that the trades of replaced finalized blocks do not reach the channel.

**Recommendation.** For a venue that takes fills from the live stream, subscribe the fill path to the default channel and use the proposed channel only for the book. As an alternative, after each resync read the slots and the balances and compare them with the strategy state, and stop on a difference. State the limit in docs/venues/order-entry/kuru2.md.

**Verification.** One verifier examined the weakness and confirmed the code facts and the documentation quotes with no corrections. The verifier kept the severity at low because the setting is not the default, the natural rate is low, and the error is bounded by one order until the next restart.

<a id="chn-34"></a>
### CHN-34 · Low · Fixed KURU2 gas limits let a market participant make an order that trades on arrival run out of gas

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: KURU2 direct gas limits (Kuru2Gas)
- Locations: `crates/venues/src/kuru/v2/mod.rs:623`, `crates/venues/src/kuru/v2/mod.rs:68`, `crates/venues/src/kuru/v2/mod.rs:142`, `crates/venues/src/kuru/v2/mod.rs:554`, `docs/venues/order-entry/kuru2.md:243`

With direct order entry, an IOC order uses the fixed limit `gas.ioc` and a packed call uses a fixed base plus a fixed amount for each leg. The limit does not change with the number of resting orders that the order can match, so many small resting orders at the best prices can make the call run out of gas, and the chain charges the full gas limit. The gas cost of each match is in the venue contract and is not measurable from the repository.

**Impact.** The order that trades on arrival fails and each try costs the full gas limit. The submit reject policy limits the tries and then stops the strategy, so the result is a bounded gas loss and possibly a stopped strategy.

**Evidence.**

- `crates/venues/src/kuru/v2/mod.rs:623`: `gas_limit: ctx.gas.ioc,` The IOC gas limit is a fixed setting (600,000 by default at line 68), independent of the book.
- `docs/venues/order-entry/kuru2.md:242`: `with no orders yet costs more than at one that has them. A crossing order` Lines 242 to 244 state that a crossing order that matches many small resting orders can need well over `packed_per_op`.

**Recommendation.** In the IOC and packed encoders of crates/venues/src/kuru/v2/mod.rs, calculate the gas limit of an order that can trade from its value divided by the market minimum value, or limit the IOC quantity so that the worst case stays in `gas.ioc`.

**Verification.** One verifier examined the weakness and confirmed the code facts with changes. The verifier added the submit reject policy as a mitigation, reduced the impact from an unlimited loop of sends to a bounded gas loss and a strategy stop, and removed the recommendation to count rejects because that control exists.

<a id="chn-35"></a>
### CHN-35 · Info · Perpl forwarded order entry uses unchecked narrowing and addition on values from the config and the venue API

- Severity: Info. Status: Verified. Category: memory-numeric-safety.
- Components: Perpl forwarded order entry (crates/venues/src/perpl/forward); Perpl runtime assembly (crates/runtime/src/perpl.rs); Config validation (crates/config/src/validation.rs)
- Locations: `crates/venues/src/perpl/forward/mod.rs:178`, `crates/runtime/src/perpl.rs:205`, `crates/config/src/validation.rs:1305`, `crates/venues/src/perpl/forward/startup.rs:24`, `crates/venues/src/perpl/venue/forwarding.rs:97`, `crates/venues/src/perpl/venue/forwarding.rs:165`, `crates/venues/src/perpl/forward/mod.rs:65`, `crates/venues/src/perpl/forward/socket.rs:240`

The config validation gives `venue.leverage` no upper limit, and `ForwardedOrder::frame` narrows the leverage from u128 to u64 with `as`, so a leverage of 2^64 hundredths becomes 0, which the exchange reads as its maximum leverage. The values `last_forwarded`, the heartbeat head, and `order_ttl_blocks` come from the venue API and go through unchecked `+` (which wraps in a release build) or have only a check for above 0. There is no effect with an honest API and a sensible config, and a person who controls the config or the API can already cause equal or larger effects.

**Impact.** With the crafted leverage, forwarded orders use the maximum leverage of the exchange and not the configured value. With extreme API values, request IDs and last blocks become wrong, the venue refuses requests, and requests can stay pending longer than the 30 s that the fatal sweep waits. No new capability results, because the config owner sets leverage and limits directly and the API can refuse or delay each request already.

**Evidence.**

- `crates/venues/src/perpl/forward/mod.rs:178`: `"lv": self.leverage_hdths as u64,` The cast truncates a u128 leverage of 2^64 hundredths to 0. Validation (crates/config/src/validation.rs:1305) and `leverage_hdths` (crates/runtime/src/perpl.rs:205) set no upper limit.
- `crates/venues/src/perpl/forward/startup.rs:24`: `now_ms().max(last_forwarded + 1)` Unchecked addition on a value from the venue API. The same pattern is at crates/venues/src/perpl/venue/forwarding.rs:97 and :165.

**Recommendation.** Give `venue.leverage` an upper limit in crates/config/src/validation.rs:1305 and in `leverage_hdths` (crates/runtime/src/perpl.rs:197). Use `u64::try_from` in `ForwardedOrder::frame` (crates/venues/src/perpl/forward/mod.rs:178) and return an error on failure. Use `checked_add` for `last_forwarded + 1` (crates/venues/src/perpl/forward/startup.rs:24, crates/venues/src/perpl/venue/forwarding.rs:97) and for the last block (crates/venues/src/perpl/venue/forwarding.rs:165). Give `order_ttl_blocks` an upper limit at crates/venues/src/perpl/forward/mod.rs:65, and calculate `FATAL_SWEEP_WAIT` from it.

**Verification.** One verifier examined the weakness, confirmed each quote and line number, and confirmed severity info with no corrections. The verifier added that the wrap of `last_forwarded + 1` causes refused requests only.

<a id="chn-36"></a>
### CHN-36 · Info · The Crystal docs state that the adapter never placed a funded order, and some call encodings are not verified

- Severity: Info. Status: Verified. Category: other.
- Components: Crystal adapter as a whole (`crates/venues/src/crystal/`) and its docs
- Locations: `docs/venues/order-entry/crystal.md:4`, `docs/venues/order-entry/crystal.md:185`, `crates/venues/src/crystal/abi.rs:157`, `crates/venues/src/crystal/abi.rs:241`

**Impact.** The fail-closed checks limit a wrong model to a venue that stops, in most cases. A wrong IOC argument, such as a missing amount limit, can cause a taker order at a bad price. The config example does not show this condition to an external developer.

**Evidence.**

- `docs/venues/order-entry/crystal.md:4-5`: `` 'No funded order has been placed through the adapter yet.' crates/venues/src/crystal/abi.rs:159-160: the comment says 'IOC was not measured on Crystal; it takes KURU2's one-level IOC limit.' crates/venues/src/crystal/abi.rs:241-246: `uint((2u128 << 56) | (internal << 68)), zero, uint(base_size), uint(price), zero, zero,` ``

**Recommendation.** Before the release, test each call on the chain with minimum size and add the receipts as test data. Explain each flag and each zero argument of the IOC call at the encoder. Until then, make live Crystal trading an explicit opt-in.

**Verification.** 1 of 1 verifier checks confirm the weakness. Correction from a verifier: 1. The comment at crates/venues/src/crystal/abi.rs:157-160 is about gas limits. It says that the IOC gas limit was not measured. It does not speak about the IOC argument encoding. 2. The flag word is explained in part: the comment at crates/venues/src/crystal/abi.rs:235-236 says 'Exact output for buys, exact input for sells: size is always base. STP=2 cancels the taker'. Only the three zero arguments have no explanation. 3. The mitigation 'Config validation refuses a Crystal Quoter without post_only' does not cover IOC. An Aggressor on Crystal sends IOC orders and no validation refuses it (crates/config/src/validation.rs:482 checks only a Quoter). State this in the finding, because it is the path that reaches the unmeasured call. 4. The first doc location is docs/venues/order-entry/crystal.md:4-5 (the sentence starts on line 4 and ends on line 5). 5. The example of 'a missing amount limit' is a hypothesis. The encoder does send a price limit (`uint(price)`, crates/venues/src/crystal/abi.rs:244).

<a id="chn-37"></a>
### CHN-37 · Info · The on-chain clientOrderId of KURU2 is an unsalted hash of the internal order IDs

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: KURU2 order entry call encoding (crates/venues/src/kuru/v2); Order manager internal order ID format (crates/execution); docs/glossary.md
- Locations: `crates/venues/src/kuru/v2/mod.rs:229`, `crates/venues/src/kuru/v2/mod.rs:232`, `crates/venues/src/kuru/v2/mod.rs:550`, `crates/venues/src/kuru/v2/startup.rs:312`, `crates/execution/src/manager.rs:614`, `crates/venues/src/kuru2/packed.rs:14`, `docs/glossary.md:340`

The function `client_order_id_word` sets the on-chain `clientOrderId` to the Keccak-256 hash of the internal order IDs of the call, with no secret or salt. An internal order ID has a known format (strategy ID, actor ID, side, counter), and the startup cancel and the shutdown cancel hash the constant strings `startup-cancel` and `shutdown-cancel`. A reader of the public chain can thus confirm a guessed strategy ID and actor ID, read the order counter, and find each start and stop of a strategy process, although the glossary says that venues never see the internal order ID.

**Impact.** A reader confirms guessed strategy and actor names, reads the order counter of a run, and finds the accounts that use this framework with their start and stop times. No funds, keys, or controls are at risk. The orders and fills of the account are public on chain already.

**Evidence.**

- `crates/venues/src/kuru/v2/mod.rs:232`: `hasher.update(id.as_str().as_bytes());` The hash input is only the internal order ID bytes and a zero byte. There is no key or salt.
- `crates/venues/src/kuru/v2/startup.rs:312`: `let id = InternalOrderId::new(format!("{}-cancel", self.moment));` The startup cancel and the shutdown cancel hash a constant string, so their `clientOrderId` values are the same for every user of the framework.

**Recommendation.** In `client_order_id_word` (crates/venues/src/kuru/v2/mod.rs:229), put a random secret for each run into the hash (a keyed hash), or use a random 32-byte value for each call and keep the map to the internal order IDs in the strategy process and the post-trade records. Use the same function for the startup cancel and the shutdown cancel in crates/venues/src/kuru/v2/startup.rs:312. Correct the sentence at docs/glossary.md:340 to say that a venue can see a hash of the ID.

**Verification.** One verifier examined the weakness and confirmed it at severity info; a second reviewer reported the same weakness independently. The verifier corrected one point: the venue sees a hash of the internal order ID and not the ID, so the glossary sentence is wrong only for an ID that a reader can guess, and the fixed hashes add only a small increment.

<a id="chn-38"></a>
### CHN-38 · Info · Perpl direct order entry does not detect forwarded requests for the account, and the docs do not tell the operator to revoke forwarding

- Severity: Info. Status: Verified. Category: other.
- Components: Perpl order entry, direct mode: log filter and startup checks (crates/venues/src/perpl); EVM transport outside-sender check (crates/venues/src/evm/transport.rs); docs/venues/order-entry/perpl.md
- Locations: `crates/venues/src/perpl/rpc.rs:421`, `crates/venues/src/perpl/events.rs:185`, `crates/venues/src/perpl/rpc.rs:138`, `crates/venues/src/evm/transport.rs:428`, `docs/venues/order-entry/perpl.md:6`, `docs/venues/order-entry/perpl.md:276`, `docs/venues/order-entry/perpl.md:166`

In direct order entry, the Perpl venue subscribes only to maker fills and removals, checks only the wallet nonce for outside activity, and reads no forwarding permission at startup. If the account allowed order forwarding earlier and an API key is still valid, the holder of that key can cancel orders or send an IOC through the venue API, and the strategy gets no event, so its position can be wrong with no error. The doc page says that a change of mode needs only a config edit and a restart, and it does not tell the operator to delete the API key or to call `allowOrderForwarding(false)`.

**Impact.** The rule of one wallet for one strategy has no check for this path in direct mode. An IOC through the API changes the position with no event for the venue, so position accounting can drift without an error. The trust in the forwarder of the exchange also stays after a change back to direct mode, and the doc page does not say so.

**Evidence.**

- `crates/venues/src/perpl/rpc.rs:421`: `LogTopics(vec![others_topics()])` The direct transport filter has only the maker fill and removal topics (crates/venues/src/perpl/events.rs:185). Request logs, placements, cancels, and taker fills of a forwarded request do not reach the venue.
- `docs/venues/order-entry/perpl.md:276`: `2. **Allow forwarding once**, from the owner wallet:` The docs give only the `allowOrderForwarding(true)` step. No text tells the operator to turn the permission off or to delete the API key when the mode goes back to direct.

**Recommendation.** Add a step to docs/venues/order-entry/perpl.md: on a change back to direct mode, delete the API key and call `allowOrderForwarding(false)` from the owner wallet. In direct startup (`check_market_and_account` in crates/venues/src/perpl/rpc.rs), read the forwarding permission of the account into `ChainAccount` and refuse to start when it is on.

**Verification.** One verifier examined the weakness and confirmed it at severity info with no corrections. The verifier noted that the doc page does say that the administrator of the exchange submits forwarded orders, and that the repository does not contain the exchange contract, so what the forwarder can do without an API key is not confirmed.
