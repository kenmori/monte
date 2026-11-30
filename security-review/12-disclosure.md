# Secrets and confidential data

This file has the findings with the prefix `DIS` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [DIS-01](#dis-01) | Medium | Verified | The git history of main names production strategies with their parameters and dated incidents |
| [DIS-02](#dis-02) | Low | Verified | Backfill and fixture tools take the RPC URL as an argument and print it in the plan |
| [DIS-03](#dis-03) | Low | Verified | The ignore rules do not cover the secret file names that the documents and the deployment tools use |
| [DIS-04](#dis-04) | Low | Verified | The recorder RPC client writes the full RPC URL, which can contain an API key, to the log on each transport error |
| [DIS-05](#dis-05) | Low | Verified | A commit message on main holds the public address of a prod host |
| [DIS-06](#dis-06) | Low | Verified | Checked-in research files and git history disclose the Valuation and Quoter parameters of a Strategy for a retired Venue that had a production config generator |
| [DIS-07](#dis-07) | Low | Verified | Test code and documents contain identifiers that seem to be real mainnet accounts |
| [DIS-08](#dis-08) | Low | Verified | The strategy file of a simulation test comes from the config of a production strategy |
| [DIS-09](#dis-09) | Info | Verified | Documents, defaults, and example configs describe the production infrastructure and say that production NATS has no authentication |
| [DIS-10](#dis-10) | Info | Verified | Git history of an example notebook holds stored cell outputs, and no control removes notebook outputs |
| [DIS-11](#dis-11) | Info | Verified | Test data in the venue modules lists the markets that the installation recorded |

<a id="dis-01"></a>
### DIS-01 · Medium · The git history of main names production strategies with their parameters and dated incidents

- Severity: Medium. Status: Verified. Category: information-disclosure.
- Components: Git history of main (commit messages and earlier file versions); AGENTS.md (Production Strategies rule); Pull-request titles and descriptions of the hosting repository
- Locations: `AGENTS.md:23`, `tests/test_strategy_simulation.py:1608`, `crates/runtime/src/venue_position.rs:206`, `crates/runtime/src/venue_position.rs:220`, `control-repo-example/README.md:15`, `CLA.md:11`

The history of main (969 commits at 471d225f) holds commit messages and earlier file versions that name production strategies by ID. The text gives a venue, an instrument, the number of levels, the price change mode, an edge, a control repo directory name, and incidents with dates, times, and counts of orders and refused requests. AGENTS.md forbids such text, but the rule dates from 2026-11-14 and does not change earlier commits. A public release that keeps the history gives this confidential data to each reader, and a change to the current files does not remove it.

**Attacker.** A reader of the repository after the public release. The reader can also be a market participant on the same venues.

**Preconditions.** The owners publish main with its history, for example through a visibility change of the hosting repository. The named strategies continue to trade with the same wallets and venue accounts.

**Attack path.**

1. The attacker clones the public repository and reads the commit messages with `git log`.
2. The message of commit 04ca39b7 gives one production strategy: its ID, its directory name in the control repo, its instrument, and its edge.
3. The messages of commits 20279aa0, a8ff6672, and 258b5632 give a second production strategy: its ID, venue, instrument, number of levels, and price change mode. They also give incidents with a date or a time and with counts of orders and refused requests.
4. The messages of commits 9d732472, 1d03eb84, 257dd0a4, and 0d6bc856 give more strategy IDs, a latency, an action rate, and a key of the production runtime config.
5. The attacker reads earlier file versions. The versions d2f163e5:tests/test_strategy_simulation.py (line 1474), 45c414e7:crates/execution/src/tests.rs (line 351), and 8e386481:crates/strategy/src/tests.rs (line 3591) name a production strategy and its edge or its crash.
6. For a strategy on an on-chain venue, a refused request is a reverted transaction on a public chain. The attacker searches the chain data for the incident pattern at the stated time. The result can be the wallet and the venue account of the strategy. This step is an inference. It does not apply in the same way to a venue with off-chain order entry.
7. The attacker follows that account. The attacker knows some parameters and the stop conditions from the history. Thus the attacker can estimate the quotes and the limits, and can try to cause the conditions that stop the strategy.

**Impact.** Confidential information about production trading becomes public: strategy IDs, some parameters, limits, stop conditions, and incident detail. An adversary can attribute wallets and venue accounts on an on-chain venue to the owners. The orders of an on-chain wallet are public already, so the new data is the attribution and the parameters, not the quotes. No key material and no wallet address is in the commit messages. A hosting visibility change also publishes pull-request titles and descriptions, which the commit subjects refer to by number.

**Evidence.**

- `AGENTS.md:23`: `- Do not name or describe specific production strategies in docs, code` The rule that the history breaks. Commit 75abe2d6 (2026-11-14) adds this rule. All cited commits with strategy IDs have earlier dates, from 2026-09-24 to 2026-11-02.
- `AGENTS.md:24`: `comments, commit messages, or PR descriptions: no prod strategy IDs, their` The rule includes commit messages and PR descriptions. A search of all commit messages of main for the strategy ID pattern gives 8 matching lines. Example without an ID: commit 9d732472, message line 37, says "- Prod's runtime.json must drop `"confirmations": 2`, which is now refused".
- `tests/test_strategy_simulation.py:1608`: `"""A Quoter on HELLOTRADE.BTCUSDCP, a level venue, with a 0.5 bp edge` The current docstring is general. The version of the same test at commit d2f163e5 (line 1474) starts with "Prod strategy [N] quoting" and line 1475 gives the production edge. The writer of this entry removed the text in square brackets.
- `control-repo-example/README.md:15`: `1. Copy this folder into a new private repo, beside your algo-trading` The documentation treats strategy registry data and runtime configs as private data.
- `crates/runtime/src/venue_position.rs:205`: `r#"{"type": "Kuru2", "instrument": "KURU2.WETHUSDC", "tick_size": 0.01,` The next line (206), and line 220, hold a venue account ID value in a test of the current tree. The same value is in a runtime config example of the earlier version 6cf3f033:docs/operations/live-strategies.md (line 312). The repository does not show if this value is a real venue account.
- `CLA.md:11`: `**"Open Source Release"** means the Foundation's public release of the Work, or any portion of it, under one or more licenses approved by the Open Source Initiative ("OSI").` The planned release is defined here. The verifiers found no release procedure that starts a new history or rewrites the history.

**Existing mitigations.** AGENTS.md:23 forbids such text in new docs, code comments, commit messages, and PR descriptions. Commit f0422ce0 changes test comments to the general case, and the current tree does not name production strategy IDs. These controls do not change earlier commits. The commit messages hold no key material and no wallet address.

**Recommendation.** Publish from a new repository that starts with one commit of the release tree. Do not change the visibility of the current hosting repository, because that also publishes pull-request titles and descriptions. A history rewrite in place removes the commit text but not the pull-request text. Before the release, confirm if the account ID value at crates/runtime/src/venue_position.rs:206 and crates/runtime/src/venue_position.rs:220 is a real venue account, and replace it with a placeholder if it is. Do the same check for the strategy directory name at docs/operations/live-strategies.md:141. Move the strategies that the history names to new wallets and venue accounts before the release. Add a CI job to .github/workflows/tests.yml that refuses a commit message or a PR title that matches the strategy ID pattern or a control repo directory name.

**Verification.** Two verifiers read each cited commit and earlier file version, and both confirmed the weakness at medium with changes. They corrected these points: the repository does not prove that the earlier registry example, the earlier runtime config example, and a directory name in the current docs are production data; the wallet identification is an inference that applies only to on-chain venues and no verifier examined chain data; the attacker can estimate quotes but not predict them exactly. They added the account ID value in the current tree and the exposure of pull-request text.

<a id="dis-02"></a>
### DIS-02 · Low · Backfill and fixture tools take the RPC URL as an argument and print it in the plan

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: src/algo_trading/market_data/backfill.py; src/algo_trading/market_data/fixtures.py; scripts/market_data/backfill.py; scripts/market_data/fixture.py
- Locations: `src/algo_trading/market_data/backfill.py:630`, `src/algo_trading/market_data/backfill.py:553`, `src/algo_trading/market_data/backfill.py:162`, `src/algo_trading/market_data/backfill.py:191`, `src/algo_trading/market_data/backfill.py:516`, `src/algo_trading/market_data/backfill.py:521`, `src/algo_trading/market_data/fixtures.py:260`, `src/algo_trading/market_data/fixtures.py:205`

The backfill and fixture tools accept `--rpc-url`, so an RPC URL with an API key is in the arguments of the Python process and in the shell history. `_writer_env` copies the value to `RPC_URL` in `writer_env`, and `BackfillPlan.to_dict` includes `writer_env` in the JSON that the `plan` and `run` commands print. The leak occurs only when the operator uses the flag: the documents use the `RPC_URL` environment variable, which the plan does not print.

**Impact.** One RPC provider API key leaks. A third party can use the quota of the provider account.

**Evidence.**

- `src/algo_trading/market_data/backfill.py:553`: `env["RPC_URL"] = request.rpc_url` The value of `--rpc-url` (line 630) goes into `writer_env`.
- `src/algo_trading/market_data/backfill.py:162`: `"writer_env": self.writer_env,` `BackfillPlan.to_dict` includes the value. Lines 516 and 521 print it, and `BackfillResult.to_dict` embeds the plan at line 191. The fixture tool prints the same data at fixtures.py:200 and 205.

**Recommendation.** Remove `--rpc-url` from the parsers at backfill.py:630 and fixtures.py:260, or replace it with `--rpc-url-env NAME`. In `BackfillPlan.to_dict` (backfill.py:162), replace the value of `RPC_URL` in `writer_env` with the scheme and the host only.

**Verification.** One verifier examined one member and confirmed it at severity low; the second member reports the same weakness without a verdict. The verifier added the path through `BackfillResult.to_dict` (backfill.py:191) and fixtures.py:117 and 205, and limited the process-list exposure to the Python process.

<a id="dis-03"></a>
### DIS-03 · Low · The ignore rules do not cover the secret file names that the documents and the deployment tools use

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: .gitignore; control-repo-example/.gitignore; crates/runtime/src/bin/kuru2_onboard.rs; order entry and operations documents
- Locations: `.gitignore:2`, `.gitignore:46`, `control-repo-example/.gitignore:3`, `docs/venues/order-entry/kuru2.md:280`, `docs/operations/live-strategies.md:275`, `crates/runtime/src/bin/kuru2_onboard.rs:10`, `src/algo_trading/deployment/services.py:53`

The documents tell the operator to put the KURU2 owner key and the strategy private key in files with the names `onboard.env` and `secrets.env`, with relative paths. The repository `.gitignore` ignores only `.env` and `.env*`, and the control repo example ignores `secrets.env` but no other `*.env` name, such as `onboard.env` or the service env file name `algo-mm.env`. A command that stages all files can thus put a key into Git history, and `kuru2_onboard` has no external signer path that keeps the owner key out of a file.

**Impact.** If the mistake occurs, a strategy private key or the KURU2 owner key becomes readable in Git history. The owner key can withdraw the funds of the account. The gap alone gives no access.

**Evidence.**

- `.gitignore:46`: `.env*` This rule and `.env` at line 2 are the only env rules. `git check-ignore` reports that `secrets.env`, `onboard.env`, and `algo-mm.env` are not ignored.
- `docs/venues/order-entry/kuru2.md:280`: `` `kuru2_onboard --secrets-env onboard.env`. `` The document names a relative env file that holds the owner key. The control repo example ignores `secrets.env` (control-repo-example/.gitignore:3) but not this name.

**Recommendation.** Add `*.env`, `*.key`, `*.pem`, and `rclone.conf` to `.gitignore`. Add `*.env` to `control-repo-example/.gitignore`. No exception for `.env.example` is necessary, because `*.env` does not match that name. Use paths outside the checkout in the examples at docs/venues/order-entry/kuru2.md:280 and docs/operations/live-strategies.md:275. Add a secret scan to `.github/workflows/` and enable push protection on the hosting service. As a second step, let `kuru2_onboard` print the EIP-712 grant and accept a signature from a hardware wallet or a multisig.

**Verification.** One verifier examined one member and confirmed it at severity low, with a `git check-ignore` run. The verifier corrected the recommendation: a `*.env` rule needs no exception for `.env.example`. Three other members report the same weakness without a verdict, and the writer of this entry confirmed their ignore-rule statements against the files.

<a id="dis-04"></a>
### DIS-04 · Low · The recorder RPC client writes the full RPC URL, which can contain an API key, to the log on each transport error

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: crates/market_data/src/evm_rpc.rs (EvmRpcClient); on-chain recorders and backfills in crates/market_data
- Locations: `crates/market_data/src/evm_rpc.rs:199`, `crates/market_data/src/evm_rpc.rs:181`, `crates/market_data/src/evm_rpc.rs:184`, `crates/market_data/src/evm_rpc.rs:204`, `crates/market_data/src/onchain/source.rs:206`, `crates/venues/src/evm/rpc.rs:80`

`EvmRpcClient::post_once` adds only a context text to a reqwest error, and the reqwest error text contains the full request URL. `post_with_retry` prints the full error chain to stderr before each retry, so an API key in `RPC_URL` goes into the recorder journal on each transport fault. The order entry RPC client in crates/venues removes the URL with `without_url()`, but no code in crates/market_data does this.

**Impact.** The RPC provider API key leaks to the readers of the recorder log. A reader can use the provider quota or exhaust its rate limit, which slows or stops the recorders. Strategy processes are affected only if the operator uses the same provider key for them.

**Evidence.**

- `crates/market_data/src/evm_rpc.rs:199`: `.with_context(|| format!("rpc send failed for {method}"))?;` The reqwest error keeps its URL. Line 181 formats the full chain with `{error:#}`, and lines 183-185 print it with `eprintln!`.
- `crates/venues/src/evm/rpc.rs:80`: `format!("rpc {method} send failed: {}", e.without_url()),` The order entry client removes the URL. The recorder client has no equivalent call.

**Recommendation.** In `EvmRpcClient::post_once` (crates/market_data/src/evm_rpc.rs:193-204), call `without_url()` on the two reqwest errors before the context is added, as crates/venues/src/evm/rpc.rs does. Add a test that makes a request fail with a URL that holds a marker string and checks that the error text does not contain the marker.

**Verification.** One verifier examined one member and confirmed it with changes at severity low; four other members report the same weakness without a verdict. The verifier narrowed the attacker: an operator in the service group can read the env file directly, so the exposure applies to journal-only accounts, log forwarders, and shared log extracts, and strategy processes are affected only when they use the same key.

<a id="dis-05"></a>
### DIS-05 · Low · A commit message on main holds the public address of a prod host

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: Git history of main (commit message of 0825dfee)
- Locations: `docs/operations/host-roles.md:227`, `control-repo-example/AGENTS.md:36`, `control-repo-example/deploy/colos.csv:3`, `control-repo-example/deploy/hosts/fal0/production-host.json:3`

**Impact.** The attacker gets a direct network target for a host that holds signing keys. A loss of network during trading leaves resting orders at stale prices until the strategy process can cancel them. The address alone gives no access.

**Evidence.**

- `` Commit 0825dfee534f5e9c8cc909f0f44bff3c3b197ba0, message body line 10: `"install release binaries on tok0 (52.1[...])"` (address cut after 4 characters by the reviewer). ``
- `docs/operations/host-roles.md:226-227`: `` "The deployment helpers name hosts by it in their plans (`install release binaries on tok0 (203.0.113.12)`)". ``

**Recommendation.** Remove the address from the history before the release (new history or message rewrite). Change the public address of that host, or permit SSH only from known control hosts with a firewall. Use SSH keys only. Use documentation addresses in commit messages.

**Verification.** 1 of 1 verifier checks confirm the weakness. Correction from a verifier: 1. A second commit holds the same message line: 9630c567 (2026-11-30) on the remote branch keone/host-aliases, which is the commit before the squash. A history rewrite must include all refs, not only main. The description of pull request 458 on the hosting service can hold the same text. I did not check that. 2. The address is in the commit message only. The four listed locations are context (documentation addresses and example config), not the leak. Give the location as the message of commit 0825dfee, body line 10. 3. The statement that the address belongs to the provider region is consistent with ranges that I remember. It is not checked on the network. 4. The statement about the scan of 9,926 history blobs is not checked here. I checked commit messages on main, files at HEAD, and history diffs for this one address.

<a id="dis-06"></a>
### DIS-06 · Low · Checked-in research files and git history disclose the Valuation and Quoter parameters of a Strategy for a retired Venue that had a production config generator

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: scripts/research/kuru_xaut0usdc/; git history of main; docs/operations/live-strategies.md
- Locations: `scripts/research/kuru_xaut0usdc/strategy_recipe.py:28`, `scripts/research/kuru_xaut0usdc/kuru_xaut0usdc_valuation.json:262`, `scripts/research/kuru_xaut0usdc/strategy_recipe.py:26`, `docs/operations/live-strategies.md:141`, `AGENTS.md:23`

A research directory holds a fitted Valuation file with its full signal graph and weights, and a recipe with the Quoter quantity grid, edge grid, position limit, skew values, and drawdown limits. Git history holds a removed generator of production runtime configs that uses this recipe and this Valuation file as defaults and holds a default production strategy ID, which is contrary to AGENTS.md:23-27. The recipe targets the retired Venue KURU1, so no live Strategy can use the weights as they are, but the operations document shows an example directory for the KURU2 successor with the same case name, and the model structure and Quoter parameters probably carry over.

**Impact.** The reader learns the model structure (reference instruments, signal types, lookbacks), the Quoter parameter grid, the default case, and the drawdown limits. The checked-in weights are fitted to the book of the retired Venue and are some months old, so the reader must estimate the weights of a successor Strategy and cannot calculate its quotes from these files.

**Evidence.**

- `scripts/research/kuru_xaut0usdc/strategy_recipe.py:28`: `DEFAULT_VALUATION_PATH = Path(__file__).with_name("kuru_xaut0usdc_valuation.json")` The recipe uses the checked-in Valuation file as its default. Lines 29-35 and 95-96 hold the Quoter and drawdown values. The weights start at kuru_xaut0usdc_valuation.json:262.
- `scripts/research/kuru_xaut0usdc/strategy_recipe.py:26`: `TARGET_INSTRUMENT = "KURU1.XAUT0USDC"` The target is the retired Venue. docs/glossary.md:130-131 says that a runtime config cannot trade it.

**Recommendation.** Before the release, confirm that no live Strategy uses these values or values near them, and replace the Valuation file and the recipe values in `scripts/research/kuru_xaut0usdc/` with a synthetic example. Publish the release without the git history, or rewrite the history to remove the generator file added in commit bd2b1ead. Change the example directory name at docs/operations/live-strategies.md:141 and 282-284 to a neutral name.

**Verification.** One verifier examined the finding and confirmed it with changes at severity low. The verifier corrected the title and the impact: the repository shows a generator of production runtime configs for a retired Venue, not proof of a live Strategy, and the reader cannot calculate live quotes from the files. The verifier added the production strategy ID in history and the recommendation about history and the document example.

<a id="dis-07"></a>
### DIS-07 · Low · Test code and documents contain identifiers that seem to be real mainnet accounts

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: crates/venues and crates/runtime test code
- Locations: `crates/venues/src/perpl/forward/tests.rs:173`, `crates/venues/src/perpl/forward/tests.rs:179`, `crates/venues/src/perpl/simulate_tests.rs:22`, `crates/venues/src/perpl/tests.rs:15`, `crates/venues/src/wallet_balances.rs:732`, `crates/venues/src/kuru/v2/lost_intent.rs:37`, `crates/venues/src/kuru/v2/lost_intent.rs:172`, `crates/venues/src/kuru/v2/lost_intent.rs:180`

**Impact.** Chain data is public. The link between these accounts and the owners is confidential. A reader can follow balances, positions, orders, and fills of the owners. This helps adverse trading and targeted attacks on the wallets, for example phishing.

**Evidence.**

- `Text in square brackets is removed by the reviewer.`
- `crates/venues/src/perpl/forward/tests.rs:170`: `` `/// Shapes from mainnet frames (2026-11-28).` ``

**Recommendation.** Replace these addresses, account IDs, and balances with dummy values. Keep the frame shapes. If an address or account belongs to a production strategy, move that strategy to a new wallet and account before the release.

**Verification.** 2 of 2 verifier checks confirm the weakness. 4 reviewers reported it independently. Correction from a verifier: 1. Add locations. The wallet address of crates/venues/src/perpl/forward/tests.rs:173 is also in crates/config/src/tests.rs:1444, :1456, :1489, :1495, and :1501 as `account_address`. The venue account ID 54 is also in crates/runtime/src/bin/algo_mm_bot.rs:4209 (`maker_account_id: 54`) and crates/runtime/src/venue_position.rs:220. The account ID 5548 is in more lines of crates/venues/src/perpl/forward/tests.rs (for example :74, :81, :194, :345). The recommendation must include these lines. 2. crates/venues/src/kuru/v2/lost_intent.rs:37 holds only short prefixes of the transaction hash and the wallet. The full wallet address is at line 172 only. 3. The strength of the ownership evidence is not equal. The Perpl wallet snapshot (forward/tests.rs:173-174) is the strongest, because the venue sends it to the party that signs in (socket.rs:243-267). For the address at simulate_tests.rs:22, the tests are `#[ignore]` (simulate_tests.rs:133), the address can come from the environment variable PERPL_SIMULATE_FROM, and wallet_balances.rs:726 calls it a public address. That address can be a third-party account. The Kuru2 wallet and account ID 54 come from mainnet receipts, with a deadline constant at lost_intent.rs:173 that is a real time (2026-11-15), which agrees with data from a real event. 4. The market address at crates/runtime/src/venue_position.rs:205 is a public market contract that is also in control-repo-example/deploy/hosts/fal0/production-services.json. It is not confidential. 5. I did not check the statement that other commit messages name a production strategy on the same venue. The commits that add these values (7a3a8c48, bf1e32fa, 71cddc67) do not name a production strategy in the lines that I read.

<a id="dis-08"></a>
### DIS-08 · Low · The strategy file of a simulation test comes from the config of a production strategy

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: tests/fixtures/simulations (strategy file of one simulation test); git history of main
- Locations: `tests/fixtures/simulations/hellotrade_btcusdcp_2026-10-22_135645_135745/strategy.json:170`, `tests/fixtures/simulations/hellotrade_btcusdcp_2026-10-22_135645_135745/strategy.json:5`, `tests/fixtures/simulations/hellotrade_btcusdcp_2026-10-22_135645_135745/strategy.json:206`, `tests/fixtures/simulations/hellotrade_btcusdcp_2026-10-22_135645_135745/strategy.json:209`, `tests/test_strategy_simulation.py:1624`, `AGENTS.md:23`

The strategy file of one simulation test holds a `LinearCombination` valuation with five weights at full precision, Quoter parameters, drawdown limits, and a maximum short position. The message of commit 04ca39b7 and an earlier version of the test docstring in history say that the file is the config of a production strategy with a changed edge, which is contrary to AGENTS.md:23-25. The current tree does not state this link, and the signals and weights did not change after that commit.

**Impact.** The reader can estimate the fair value that the strategy uses, because the valuation signals read public market data of two centralized venues. The edge, `iterations_widen`, `iterations_max`, and `level_spacing` in the file are test or derived values, and the quotes of each Quoter are visible in the venue book, so the added advantage is small. The limits in the file bound a loss to a very small strategy (order quantity 0.001, drawdown shutdown 20, maximum short position 0.005). No key material, wallet, or account leaks.

**Evidence.**

- `tests/fixtures/simulations/hellotrade_btcusdcp_2026-10-22_135645_135745/strategy.json:169`: `"type": "LinearCombination",` The weights follow from line 170, at full precision.
- `tests/fixtures/simulations/hellotrade_btcusdcp_2026-10-22_135645_135745/strategy.json:206`: `"drawdown_shutdown": 20,` The file holds the risk limits. The test loads this directory at tests/test_strategy_simulation.py:1624.

**Recommendation.** Publish the release without the git history, or rewrite the history so that the message of commit 04ca39b7 and the earlier docstring do not identify the file; this removes most of the risk. If the owners want no production-derived config in the tree, replace the weights in this `strategy.json` with a synthetic valuation and write the fixtures of the simulation test again. Do not use production strategy files as test data. A new fit of the production valuation is an owner decision.

**Verification.** Two verifiers examined the finding and both confirmed it with changes. Both decreased the severity from medium to low, because the link to production is only in history, the limits are very small, and the repository cannot show that the valuation is still in production. They also corrected the attack claim from knowledge of the quote prices to an estimate of the fair value.

<a id="dis-09"></a>
### DIS-09 · Info · Documents, defaults, and example configs describe the production infrastructure and say that production NATS has no authentication

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: docs/operations; docs/venues/market-data; Live Viewer documentation; control-repo-example; src/algo_trading/deployment/nats_server.py; src/algo_trading/signal_sampling/historical_research.py
- Locations: `docs/operations/nats-server.md:115`, `docs/operations/nats-server.md:99`, `src/algo_trading/deployment/nats_server.py:14`, `docs/operations/market-stats.md:323`, `docs/venues/market-data/binance.md:250`, `control-repo-example/deploy/hosts/fal0/production-services.json:2`, `apps/live-viewer/README.md:11`, `src/algo_trading/signal_sampling/historical_research.py:228`

The documents tell a reader that the production NATS server does not require authentication, and that each process on the host can then send a strategy a control request. Other pages connect production recording, research data, and the viewer server to a named hosting provider, give the production service user name and hardware type, and say that the example recorder lists are the lists that production records. The text gives no access by itself, because the NATS server binds to loopback, but it helps an attacker who already has a process on a production host.

**Impact.** Reconnaissance only. A party with access to a production host knows that strategy control is open and knows the ports, the config, and the service user. The provider name is not confidential in general, because docs/quickstart.md:56 recommends that provider to external developers. The sensitive part is the statement that production recording and research data are at that provider, with a host directory path.

**Evidence.**

- `docs/operations/nats-server.md:115`: `- **Production does not require it yet.** Turning it on needs every unit's` The public document states that production NATS runs without authentication.
- `src/algo_trading/deployment/nats_server.py:14`: `"host: 127.0.0.1\nport: 4222\nmax_payload: 8MB\nhttp: 127.0.0.1:8222\n"` The deployment helper writes a NATS config with no authorization block, so the code shows the same default after the sentence is removed.

**Recommendation.** Make the deployment helper in src/algo_trading/deployment/nats_server.py write an authorization block by default, and turn on NATS authentication on the production hosts before the release. Then remove the sentence at docs/operations/nats-server.md:115 and the production statements at docs/operations/nats-server.md:337 and docs/operations/deployment.md:246. Make one decision for the provider name in all places: accept it as public, or replace the statements that connect production to the provider (docs/venues/market-data/binance.md:250, docs/operations/market-stats.md:323, apps/live-viewer/README.md:11, docs/core-workflow/live-viewer/development.md:76) with general terms. Replace the default `hetzner:algo-trading` in historical_research.py:228 with a placeholder or a required value, and confirm that the real bucket refuses anonymous requests. If the release keeps the git history, review the history for deployment host names and personal data.

**Verification.** Two members each had one verifier, and each verifier confirmed the member at severity info. The verifiers corrected the scope and the recommendation: the provider name is in more files and the quickstart recommends it, and the deployment helper writes the unauthenticated NATS config, so a change to the text alone is not sufficient. Four members have no verdict; the writer of this entry confirmed their quotes in the current tree, but did not confirm their statements about git history, and one cited history file path does not exist.

<a id="dis-10"></a>
### DIS-10 · Info · Git history of an example notebook holds stored cell outputs, and no control removes notebook outputs

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: examples/build_strategy.ipynb; examples/run_sims.ipynb; Git history; .github/workflows
- Locations: `examples/build_strategy.ipynb:229`, `examples/build_strategy.ipynb:228`, `examples/run_sims.ipynb:127`, `.gitignore:22`

Five commits of examples/build_strategy.ipynb in the history of main contain stored cell outputs with a personal home directory path, local data paths, and fit and PnL results. The current notebooks have no outputs, but they print the SSH target and the remote paths, and no pre-commit hook, .gitattributes filter, or CI step removes outputs before a commit. No credential is in the outputs.

**Impact.** The reader gets a personal user name, local paths, and research results. Two of the five commits also contain the SSH login and a host alias, but the alias is already in tracked files at this commit and is not new information. No IP address and no credential leaks.

**Evidence.**

- `examples/build_strategy.ipynb:229`: `"print(f\"REMOTE_HOST={REMOTE_SAMPLING.config.ssh_target}\")\n",` The cell prints the SSH target. A commit after a run stores this value in the repository.
- `examples/build_strategy.ipynb:20`: `"outputs": [],` At this commit the code cells have no stored outputs.

**Recommendation.** Add a step to .github/workflows/tests.yml that fails when a tracked `*.ipynb` file has a code cell with outputs (for example `nbstripout --verify`), and add a pre-commit hook or a .gitattributes filter with the same tool. Make an explicit decision about the history before the release: publish without history, or rewrite the five commits of examples/build_strategy.ipynb that hold outputs.

**Verification.** One verifier parsed each historical version of the notebooks and confirmed the five commits, the absence of an output control, and the severity info. The verifier corrected the detail: line 228 prints a local path and line 229 prints the SSH target, only two of the five commits contain the SSH login and host alias, and the alias is already public in tracked files. The writer of this entry confirmed the current-tree lines but did not examine the history again.

<a id="dis-11"></a>
### DIS-11 · Info · Test data in the venue modules lists the markets that the installation recorded

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: crates/venues test modules; control-repo-example services config
- Locations: `crates/venues/src/coinbase.rs:113`, `crates/venues/src/kraken.rs:160`, `crates/venues/src/lighter.rs:227`, `crates/venues/src/hyperliquid/mod.rs:346`, `crates/venues/src/hellotrade/market.rs:198`, `crates/venues/src/databento.rs:185`, `control-repo-example/deploy/hosts/fal0/production-services.json:40`

The test modules of the market definition files hold lists of each market that the installation recorded, and the comments say so. The lists hold only public market names and add no information: the example services config and the public Data Dashboard show the same recorded instruments by design. No attack follows.

**Impact.** The reader learns which instruments the installation recorded on each venue. The reader gets no keys, no accounts, and no strategy configs. The example services config and the public Data Dashboard already show the same lists.

**Evidence.**

- `crates/venues/src/coinbase.rs:113`: `/// Each market recorded before definitions were resolved, with the name` The comment identifies the test list as the recorded markets. The same comment is in the other venue modules.
- `control-repo-example/deploy/hosts/fal0/production-services.json:2`: `"_comment": "Each recorder records only its instruments: the venue's own IDs, which the recorder resolves and names itself; see docs/architecture/market-definitions.md for every venue's entry shape. An entry may carry a \"comment\" naming its market for read` Start of the line only. The same line also says: "These lists are what production records; choose your own." The example config publishes the same lists on purpose.

**Recommendation.** Decide before the release if the list of recorded instruments is confidential. If it is not, no action is necessary. If it is, replace the test lists with a small set of neutral markets, and also change the `instruments` blocks in control-repo-example/deploy/hosts/fal0/production-services.json and the public Data Dashboard, because a change to the test lists alone hides nothing.

**Verification.** One verifier examined the weakness and confirmed the quotes and the severity info. The verifier corrected the impact and the recommendation: the example services config and the public Data Dashboard publish the same lists, so the test data gives no new disclosure.
