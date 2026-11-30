# Secrets and confidential data

This file has the findings with the prefix `DIS` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [DIS-01](#dis-01) | Medium | Verified | The git history of main names production strategies with their parameters and dated incidents |
| [DIS-02](#dis-02) | Medium | Verified | Two unmerged remote branches hold the design, the guard limits, and the incident history of a separate private production trading system |
| [DIS-03](#dis-03) | Low | Verified | Backfill and fixture tools take the RPC URL as an argument and print it in the plan |
| [DIS-04](#dis-04) | Low | Verified | Branches other than main hold infrastructure names and personal data that the main history does not hold |
| [DIS-05](#dis-05) | Low | Verified | Remote branches and pull request refs keep the confidential content of the main history reachable after a rewrite of main |
| [DIS-06](#dis-06) | Low | Verified | The Data Dashboard function writes the full DATABASE_URL, with the password, to the function log when the driver cannot parse the URL |
| [DIS-07](#dis-07) | Low | Verified | The ignore rules do not cover the secret file names that the documents and the deployment tools use |
| [DIS-08](#dis-08) | Low | Verified | The recorder RPC client writes the full RPC URL, which can contain an API key, to the log on each transport error |
| [DIS-09](#dis-09) | Low | Verified | A commit message in the history of main contains a global IPv4 address that is probably the address of a prod host |
| [DIS-10](#dis-10) | Low | Verified | Checked-in research files and git history disclose the Valuation and Quoter parameters of a Strategy for a retired Venue that had a production config generator |
| [DIS-11](#dis-11) | Low | Verified | Test code and one code comment contain mainnet wallet addresses and venue account IDs that are probably real accounts of the developers |
| [DIS-12](#dis-12) | Low | Verified | The strategy file of a simulation test comes from the config of a production strategy |
| [DIS-13](#dis-13) | Info | Verified | An unmerged fix branch describes the plain-HTTP weakness of the RPC and Kuru Relay URLs that main still has |
| [DIS-14](#dis-14) | Info | Verified | Documents, defaults, and example configs describe the production infrastructure and say that production NATS has no authentication |
| [DIS-15](#dis-15) | Info | Verified | Git history of an example notebook holds stored cell outputs, and no control removes notebook outputs |
| [DIS-16](#dis-16) | Info | Verified | Test data in the venue modules lists the markets that the installation recorded |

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

**Related entries.** [DIS-05](#dis-05), [DIS-09](#dis-09), [DIS-10](#dis-10), [DIS-11](#dis-11), [DIS-12](#dis-12), [DIS-15](#dis-15)

<a id="dis-02"></a>
### DIS-02 · Medium · Two unmerged remote branches hold the design, the guard limits, and the incident history of a separate private production trading system

- Severity: Medium. Status: Verified. Category: information-disclosure.
- Components: Remote branch kuru_integration_main_merge_0705: strategy_migration.md, phase_0_5_findings.md, crates/market_data/src/monad_ws.rs, and three commit messages; Remote branch kz/kuru_quoting_experimental: crates/actors/src/multi_venue/quoter.rs; Release procedure of the repository (all remote refs)
- Locations: `strategy_migration.md:10`, `strategy_migration.md:5`, `strategy_migration.md:143`, `phase_0_5_findings.md:77`, `phase_0_5_findings.md:132`, `phase_0_5_findings.md:202`, `phase_0_5_findings.md:237`, `crates/actors/src/multi_venue/quoter.rs:299`

Two remote branches that main does not contain describe a separate private production market-making system. The files give its architecture, its guards with their time limits, its transaction replacement and gas price rules, its operations services, and a list of its known weaknesses. All cited paths exist on these branches only: the first seven locations are on origin/kuru_integration_main_merge_0705 and the last location is on origin/kz/kuru_quoting_experimental. If the release makes all refs public, this confidential information becomes public. No key, credential, wallet, or account is in these files.

**Attacker.** A reader of the repository after the public release. The reader can be a competitor or a market participant on the venues where the private system trades.

**Preconditions.** The release publishes all refs of this repository (for example, a visibility change), and the two branches are not removed first. A release that puts only a reviewed main branch into a new repository does not expose this content. The CLA workflow keeps contributor signatures on a ref of this repository (.github/workflows/cla.yml:39) and starts on pull requests (.github/workflows/cla.yml:4), which makes a visibility change of this repository a probable release path. The repository does not show if the private system still operates with the documented values. The documents are from 2026-06-30 to 2026-07-01.

**Attack path.**

1. The reader clones the public repository and lists the remote branches (approximately 290).
2. The reader opens strategy_migration.md (656 lines) on branch origin/kuru_integration_main_merge_0705 (tip 48c35a2f, 2026-07-05, 17 commits that main does not contain). Main does not contain this file or the name of the private system.
3. Line 5 names the private system and says that it is a production market-making strategy on one on-chain spot venue with hedges on two perp venues. Line 10 gives five commit IDs of the private repository and says that they fix production incidents.
4. Lines 143 to 148 give each guard with its time limit and its source file: the age limit of a target order, the silence time, the rate limit constants for one venue, the reconciliation period, and the period of the cancel-all for an inactive strategy. Lines 80 and 81 name the telemetry, alert, and config store services. Lines 595 to 600 name source paths and symbols of the private system.
5. The reader opens phase_0_5_findings.md (265 lines) on the same branch. Line 77 says that all numbers come from production code. Line 132 starts the rules that calculate the gas price bid from profit. Line 170 names the relay for transaction submission. Line 202 starts a full list of constants (timeouts, replace-by-fee step and cap, a circuit breaker count). Line 237 starts a list of known weaknesses, which includes a panic on an RPC failure at a named source line and the absence of tests for stuck transactions.
6. The reader finds the same name in code: crates/market_data/src/monad_ws.rs:3 on the first branch, and crates/actors/src/multi_venue/quoter.rs:299 on branch origin/kz/kuru_quoting_experimental (tip 00c893c7, 7 commits that main does not contain), where a test copies the position skew formula of the private system.
7. The reader uses the gas price bid rules, the replace-by-fee rules, and the weakness list to compete with the private system on the same venue. This step is a hypothesis. The files give no direct method to take funds.

**Impact.** Confidential information about production trading becomes public: the architecture, the guard time limits, the gas price bid and transaction replacement rules, the submission relay, the operations stack, the commit IDs and the name of a private repository, the size of a first live run in relation to production (strategy_migration.md:344), and the fact that production incidents occurred. The list of known weaknesses and the gas bid rules have value for a competitor on the same venue. The files also show a planned strategy name (strategy_migration.md:306) and the local home path of a developer with a user name (strategy_migration.md:566). The impact is a loss of confidential design information and of competitive advantage. A direct fund loss is not shown, and no key or credential is exposed.

**Evidence.**

- `strategy_migration.md:10`: `these were *fixes for production incidents* and must not regress.` Branch origin/kuru_integration_main_merge_0705. The quote is the end of the line. The start of the line gives five commit IDs of the private repository and the names of the guards.
- `strategy_migration.md:5`: `is a production multi-venue HFT market-making strategy quoting` Same branch. The quote is a part of the line. The other parts of the line give the name of the private system and its three venues, which this entry does not repeat.
- `phase_0_5_findings.md:77`: `**All numbers below are from production code and must be ported verbatim unless explicitly reconsidered.**` Same branch. The quote is the end of the line. The tables and the constant list that follow give production values.
- `phase_0_5_findings.md:132`: `Gas price (separate from limit) is computed dynamically from arbitrage profit:` Same branch. The table that follows gives the gas price bid rules of the private system.
- `phase_0_5_findings.md:237`: `## 8. Known fragilities flagged for fix during port` Same branch. The list that follows gives known weaknesses of the production code, with a source file and line for one of them.
- `AGENTS.md:23`: `- Do not name or describe specific production strategies in docs, code` Main. The owners classify this type of information as confidential. The rule applies to new text and does not remove the content of old branches.

**Existing mitigations.** The files are not on main. A search of the tree of main, of its history (git log -S), and of its commit messages finds no occurrence of the name of the private system. AGENTS.md:23 to :27 forbid names and descriptions of production strategies in new docs, comments, and commit messages. The two documents hold no key, wallet address, or endpoint. The 26 files below research/, backtests/, and backtest_results/ on the second branch hold simulated results only.

**Recommendation.** Publish a new repository that receives only a reviewed main branch. Do not change the visibility of the current repository, because that publishes all refs. If the owners must change the visibility, first delete origin/kuru_integration_main_merge_0705 and origin/kz/kuru_quoting_experimental, then examine the pull request refs on the hosting service, because a deleted branch can stay reachable through its pull request ref and through known commit IDs. Before the release, search each remote ref and its full history (file content and commit messages) for the name of the private system and for other sensitive terms, not only the two branch tips. Add this search as a mandatory step of the release checklist. If the private system still uses the documented limits, gas rules, or relay, change them or accept that they are public. Correct the weaknesses that phase_0_5_findings.md lists in the private system.

**Verification.** Two verifiers examined the branches and confirmed the weakness with changes; both gave medium at the low end. They corrected the name count (33 lines in strategy_migration.md, 4 lines in phase_0_5_findings.md, 3 commit messages), showed that the ID at strategy_migration.md:306 is a planned strategy name, removed .claude/CLAUDE.md from the sensitive files, added phase_0_5_findings.md and two code files as the more sensitive content, and marked the timing attack on stale quotes as not proven. The writer of this entry confirmed each cited line with git show on the two branches.

**Related entries.** [DIS-04](#dis-04), [DIS-05](#dis-05), [DIS-13](#dis-13)

<a id="dis-03"></a>
### DIS-03 · Low · Backfill and fixture tools take the RPC URL as an argument and print it in the plan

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

<a id="dis-04"></a>
### DIS-04 · Low · Branches other than main hold infrastructure names and personal data that the main history does not hold

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: Remote branch feat/redirect-to-monadinternal (data-dashboard/vercel.json); Remote branches kuru_integration_main_merge_0705 and kz/kuru_quoting_experimental; Commit metadata on feat/batch-sbmit and kuru_integration_main_merge_0705; Remote branch cla-signatures (.github/cla-signatures.json)
- Locations: `data-dashboard/vercel.json:6 (branch origin/feat/redirect-to-monadinternal)`, `data-dashboard/vercel.json:5 (branch origin/feat/redirect-to-monadinternal)`, `.claude/CLAUDE.md:3 (branch origin/kuru_integration_main_merge_0705)`, `strategy_migration.md:566 (branch origin/kuru_integration_main_merge_0705)`, `research/compare_binance_[vendor].py:11 (branch origin/kz/kuru_quoting_experimental)`, `research/compare_binance_[vendor].py:13 (branch origin/kz/kuru_quoting_experimental)`, `.github/cla-signatures.json:9 (branch origin/cla-signatures)`, `.github/cla-signatures.json:12 (branch origin/cla-signatures)`

Four branches hold data that is in no commit of main: the internal host name and access model (access proxy with single sign-on) of the Data Dashboard, a workstation home path with the account name of a person, the name of a second private repository, the name of a market data vendor, and one personal email address in the metadata of 5 commits. The cla-signatures branch holds the signature ledger with 6 records (account login, capacity, entity name, signature time, pull request number). The redirect from the legacy public deployment host name to the internal host name is not on main, thus the owners must confirm that the legacy URL has the same access control; the repository cannot show the deployment state.

**Impact.** The reader gets reconnaissance data (an internal host name and domain, its access model, the name of a private repository, a workstation account name) and personal data (a personal email address, and the list of persons and entities in the signature ledger). The name of the redirect branch gives the internal domain name without a read of a file. A path around the sign-on of the Data Dashboard is possible but not confirmed.

**Evidence.**

- `research/compare_binance_[vendor].py:12`: `[VENDOR]_CSV = Path(` Line on branch origin/kz/kuru_quoting_experimental; the file is not on main. Lines 11 and 13 give a workstation home path with an account name and the name of a second repository. The vendor name and this account name are in 0 commits of main.
- `data-dashboard/lib/coverage-core.js:32`: `// The API is public. The page's date grid shows 60 days; a request may span` Line on main. The code plans a public Data Dashboard API, thus the sign-on that the branch commit message describes is a deployment control and not a control in the code. `data-dashboard/vercel.json` on main has no `redirects` key.

**Recommendation.** Delete the branches `feat/redirect-to-monadinternal`, `kuru_integration_main_merge_0705`, `kz/kuru_quoting_experimental`, and `feat/batch-sbmit` before the release, or publish a new repository with main only. Confirm on the deployment platform that the legacy deployment URL of the Data Dashboard has the same access control as the internal host name, or add the `redirects` rule to `data-dashboard/vercel.json` on main. Tell the persons in `.github/cla-signatures.json` that the ledger becomes public. Ask the author of the 5 commits if the personal address can be public.

**Verification.** One verifier read each cited object on its branch and confirmed the content. The verifier corrected these points: all locations are on branches and not on main, the legacy deployment host name and the second personal address are already in the main history, the branches add a second workstation account name to the one in main, and the possible path around the sign-on is a question for the owners that the repository cannot confirm.

**Related entries.** [DIS-02](#dis-02), [DIS-05](#dis-05), [DIS-13](#dis-13)

<a id="dis-05"></a>
### DIS-05 · Low · Remote branches and pull request refs keep the confidential content of the main history reachable after a rewrite of main

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: Remote branches other than main (289 refs, 682 commits that main cannot reach); The cla-signatures branch that the CLA workflow reads; Pull request head refs on the hosting service
- Locations: `.github/workflows/cla.yml:39`, `.github/workflows/cla.yml:113`, `.github/workflows/cla.yml:227`, `crates/venues/src/kuru/v2/RELAY.md:69 (commit aad59c93, branch origin/keone/kuru2-relay; the file is not on main)`, `crates/runtime/src/bin/algo_mm_bot.rs:3502 (commit 9e1a637d, branch origin/keone/kuru2-relay)`, `crates/venues/src/kuru/v2/tests.rs:898 (commit ce630897, branch origin/keone/kuru2-relay)`

Each sensitive commit of the main history is an ancestor of many other branch tips (29 to 193 tips for the six commits examined), thus a rewrite of main alone does not remove production strategy IDs, dated incidents, a host address, deployment host names, or a personal email address. The cla-signatures branch starts from an old main commit and keeps 488 old main commits reachable, and the CLA workflow needs this branch. Two commit messages and three file comments on one branch also connect a production strategy number to a dated on-chain incident, which the squash message on main gives with the date only.

**Impact.** The reader gets the confidential data of the old main history after the owners think that it is removed. The reader also gets a link between a strategy number and a dated on-chain incident, which makes the search for the wallet on the chain easier. No branch-only key or credential is part of this entry.

**Evidence.**

- `.github/workflows/cla.yml:39`: `const SIGNATURE_REF = "cla-signatures";` The CLA workflow reads the signature ledger from this branch (line 227), thus the owners cannot delete the branch without a replacement. `git rev-list --count origin/cla-signatures` gives 495: 7 ledger commits and 488 old main commits.
- `.github/workflows/cla.yml:113`: `sha: defaultRef,` The workflow creates the ledger branch from the base commit of a pull request. This is why the branch carries the main history up to its merge base (9158939a) with main.

**Recommendation.** Do not change the visibility of this repository. Create a new public repository and push only a reviewed main branch with a clean history. If the current repository must become public: delete all branches other than main, create `cla-signatures` again as an orphan branch that holds only `.github/cla-signatures.json` (the `ensureSignatureBranch` function in `.github/workflows/cla.yml` accepts a branch that exists), and ask the hosting service to remove the pull request refs and the cached commits. Read the pull request descriptions and review comments for strategy IDs, addresses, and incident data before the release.

**Verification.** One verifier ran the git commands again and confirmed the ref counts, the ancestor counts, the branch-only commit messages, and the three file lines; the verifier corrected the file locations to branch commits and made the label of one commit more accurate. The verifier gave line 38 for the workflow constant, but the code at commit 471d225f has it at line 39, as the writer of this entry confirmed. The counts exclude two documentation branches that this review did not read (291 refs and 697 commits with them), and the statement about pull request refs comes from general knowledge of the hosting service, not from the repository.

**Related entries.** [DIS-01](#dis-01), [DIS-02](#dis-02), [DIS-04](#dis-04), [DIS-09](#dis-09), [DIS-13](#dis-13), [SUP-13](11-supply-chain.md#sup-13)

<a id="dis-06"></a>
### DIS-06 · Low · The Data Dashboard function writes the full DATABASE_URL, with the password, to the function log when the driver cannot parse the URL

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: Data Dashboard API database client (data-dashboard/lib/coverage-core.js, data-dashboard/lib/hourly-stats-core.js); Driver @neondatabase/serverless 1.1.0 (locked in data-dashboard/package-lock.json)
- Locations: `data-dashboard/lib/coverage-core.js:55`, `data-dashboard/lib/hourly-stats-core.js:22`, `data-dashboard/lib/coverage-core.js:341`, `data-dashboard/lib/hourly-stats-core.js:86`, `data-dashboard/package-lock.json:12`

The two Data Dashboard API handlers pass the full error object to `console.error` for each 5xx error. When the locked database driver cannot parse DATABASE_URL, its error message contains the full connection string, with the user name and the password. Each anonymous request to the public API then writes one more copy of the credential to the function log, but the response to the caller stays generic.

**Impact.** The Postgres user name and password leave the environment variable store and stay in the log store for the log retention time. The value is a database credential, not key material, and the path gives no direct fund loss. An anonymous caller of the API does not get the value.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:55`: `` if (status >= 500) console.error(`${genericMessage}:`, error); `` The handler writes the full error object, with the driver message, to the function log. data-dashboard/lib/hourly-stats-core.js:22 does the same for the hourly stats API.
- `data-dashboard/lib/coverage-core.js:341`: `const sql = neon(databaseUrl, { fullResults: true });` Each request gives the DATABASE_URL value to the driver with no parse check before the call. The driver source is not in the checkout. A verifier read the 1.1.0 package and found that its parse error message appends the full connection string.

**Recommendation.** Parse DATABASE_URL in `buildSegmentDbConfigFromEnv` (data-dashboard/lib/coverage-core.js:186) and `buildHourlyStatsConfigFromEnv` (data-dashboard/lib/hourly-stats-core.js:69) before the call to `neon()`. On a parse failure, throw an error that does not contain the value. In `sendError` and in the catch handler of `hourlyStatsHandler`, remove the credential part of a URL (`//user:password@`) from the error text before `console.error`, or log only the error name and code. Give the Data Dashboard a read-only database role, so a leak of this URL gives no write access.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. The verifier confirmed the driver error text from the 1.1.0 package, whose hash agrees with the lock file, and confirmed the URL values that cause the parse failure. The writer of this entry confirmed the cited repository lines but did not read the driver source, because it is not in the checkout.

**Related entries.** [WEB-05](10-web.md#web-05), [WEB-09](10-web.md#web-09), [WEB-10](10-web.md#web-10)

<a id="dis-07"></a>
### DIS-07 · Low · The ignore rules do not cover the secret file names that the documents and the deployment tools use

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

<a id="dis-08"></a>
### DIS-08 · Low · The recorder RPC client writes the full RPC URL, which can contain an API key, to the log on each transport error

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

<a id="dis-09"></a>
### DIS-09 · Low · A commit message in the history of main contains a global IPv4 address that is probably the address of a prod host

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: Git history of main (message of commit 0825dfee, body line 10); Remote branch keone/host-aliases (message of commit 9630c567)
- Locations: `docs/operations/host-roles.md:227`, `control-repo-example/deploy/hosts/fal0/production-host.json:3`

Body line 10 of the message of commit 0825dfee on main gives a host alias together with a global IPv4 address as an example of a deployment plan line, and the docs use a documentation address in the same phrase, so the value in the message is probably a real plan output for a prod host. After the public release with history, a reader gets a direct network target (scan, SSH login attempts, flood) for a host that the docs describe as the place of strategy processes and signing keys. The address is not in a file at HEAD or in a diff, and the address alone gives no access.

**Impact.** The reader learns the internet address of a host that probably runs strategy processes, recorders, NATS, and the Live Viewer (docs/operations/host-roles.md:76-79). A flood or a login attack on that host during trading can delay cancels and new quotes. The impact is bounded because the address gives no access by itself.

**Evidence.**

- `docs/operations/host-roles.md:227`: `` binaries on tok0 (203.0.113.12)`), and it makes a good SSH alias. The `` The docs give the plan line with a documentation address. The message of commit 0825dfee534f5e9c8cc909f0f44bff3c3b197ba0 (2026-11-29), body line 10, gives the same plan line with a global IPv4 address that is not in a documentation range. That address occurs one time in the commit messages of main and in no file at HEAD.
- `control-repo-example/deploy/hosts/fal0/production-host.json:3`: `"ssh_user": "root",` The example host config uses SSH as root on port 22 (line 4). An operator who copies this default exposes root SSH on the address that the commit message gives.

**Recommendation.** Before the release, remove the address from the history: publish a new history, or rewrite the messages of commit 0825dfee on main and of commit 9630c567 on the remote branch keone/host-aliases, and include all refs that become public. Examine the description of the related pull request on the hosting service for the same text. Change the public address of that host, or permit SSH to it only from known control hosts with a firewall and with key authentication only. Use documentation addresses (203.0.113.0/24) in commit messages and pull request descriptions.

**Verification.** One verifier examined the weakness and confirmed that the address is in the commit message, that it is global, and that no other commit message on main and no file at HEAD holds a global address of this type. The verifier corrected the locations (the leak is in the commit message only; the cited files are context), added the second commit on a remote branch, and noted that the provider range of the address and the scan of all history blobs are not checked. The writer of this entry confirmed the message line, the second commit, and the cited file lines.

**Related entries.** [DIS-01](#dis-01), [DIS-05](#dis-05), [DIS-10](#dis-10), [DIS-12](#dis-12), [DIS-15](#dis-15)

<a id="dis-10"></a>
### DIS-10 · Low · Checked-in research files and git history disclose the Valuation and Quoter parameters of a Strategy for a retired Venue that had a production config generator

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

**Related entries.** [DIS-01](#dis-01), [DIS-09](#dis-09), [DIS-12](#dis-12), [DIS-15](#dis-15)

<a id="dis-11"></a>
### DIS-11 · Low · Test code and one code comment contain mainnet wallet addresses and venue account IDs that are probably real accounts of the developers

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: crates/venues test code (Perpl forwarded order entry, Perpl simulation tests, Kuru2 lost intent, wallet balances); crates/config test code; crates/runtime test code
- Locations: `crates/venues/src/perpl/forward/tests.rs:173`, `crates/venues/src/perpl/forward/tests.rs:174`, `crates/config/src/tests.rs:1444`, `crates/venues/src/kuru/v2/lost_intent.rs:172`, `crates/venues/src/kuru/v2/lost_intent.rs:37`, `crates/venues/src/perpl/simulate_tests.rs:22`, `crates/venues/src/wallet_balances.rs:732`, `crates/runtime/src/venue_position.rs:206`

A Perpl test holds a wallet snapshot frame that its comment calls a mainnet frame, with a full wallet address, a venue account ID, and a balance; the venue sends this frame only to the party that signs in, and the same address is the example `account_address` in the config tests. A Kuru2 test holds a second full wallet address and a venue account ID that a comment in production code attributes to mainnet receipts, and two ignored Perpl tests name a third mainnet account and its address, which can be a third-party account. After the public release, a reader can connect these on-chain accounts with the owners and follow their orders, fills, and balances, and AGENTS.md:23-25 forbids wallets and accounts of production strategies in the repository if one of them is a production account.

**Impact.** The chain data is public, but the link between these accounts and the owners is new information. A reader can follow the balances, positions, orders, and fills of the accounts, which helps adverse trading and targeted attacks on the wallet owners such as phishing. No key or credential is in these files.

**Evidence.**

- `crates/venues/src/perpl/forward/tests.rs:170`: `/// Shapes from mainnet frames (2026-11-28).` The test at lines 173-174 that follows holds a wallet snapshot (`mt` 19) with a full wallet address, a venue account ID, and a balance. `sign_in` at crates/venues/src/perpl/forward/socket.rs:243-267 shows that the venue sends this frame to the party that signs in. The same address is at crates/config/src/tests.rs:1444, 1456, 1489, 1495, and 1501.
- `crates/venues/src/kuru/v2/lost_intent.rs:36`: `` /// `(market, clientOrderId, nonce)` as data. Read from mainnet receipts `` Line 37 gives short prefixes of a mainnet transaction hash and a wallet. Line 172 holds a full wallet address with the same prefix, and line 180 holds a small venue account ID. The same account ID is in the test configs at crates/runtime/src/venue_position.rs:206 and :220.

**Recommendation.** Before the release, replace these values with invented values and keep the frame shapes: the address, account ID, and balance in crates/venues/src/perpl/forward/tests.rs (lines 173-179, and the same account ID at lines 74, 81, 194, 345), the `account_address` values in crates/config/src/tests.rs (1444, 1456, 1489, 1495, 1501), `WALLET` and `account_id` in crates/venues/src/kuru/v2/lost_intent.rs (172, 180) and the prefixes in its comment (37), the account ID in crates/runtime/src/venue_position.rs (206, 220) and crates/runtime/src/bin/algo_mm_bot.rs:4209, and `DEFAULT_FROM` in crates/venues/src/perpl/simulate_tests.rs:22 with the same address at crates/venues/src/wallet_balances.rs:732 and the account ID at crates/venues/src/perpl/tests.rs:15, unless the owners confirm that it is a third-party account. Also examine the 32-byte value at crates/venues/src/kuru/v2/tests.rs:320, which can be a real transaction hash. Search the Git history that becomes public for the same values, and move a production strategy to a new wallet and account if one of these values belongs to it.

**Verification.** Two verifiers examined two of the four member reports and confirmed all quotes and line numbers; the two other reports have no verdict and describe the same values. One verifier gave the severity info to the Perpl values only and the other gave low to the full set; this entry keeps low because the code shows that the Perpl frame comes from a session that signed in to the account, and this is a hardening gap for the release. The verifiers removed the claim that the city of a measurement host is confidential (the public docs already name that city as an example colo), corrected that the ownership of the second Perpl address is not shown, and found that no member proves that an account is a production account.

**Related entries.** [DIS-01](#dis-01)

<a id="dis-12"></a>
### DIS-12 · Low · The strategy file of a simulation test comes from the config of a production strategy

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

**Related entries.** [DIS-01](#dis-01), [DIS-09](#dis-09), [DIS-10](#dis-10), [DIS-15](#dis-15)

<a id="dis-13"></a>
### DIS-13 · Info · An unmerged fix branch describes the plain-HTTP weakness of the RPC and Kuru Relay URLs that main still has

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: Remote branch fix/https-rpc-relay-urls (file crates/venues/src/secure_url.rs on that branch only); crates/venues/src/evm/fees.rs (RPC_URL); crates/venues/src/kuru/v2/relay.rs and relay_send.rs (KURU_RELAY_URL)
- Locations: `crates/venues/src/evm/fees.rs:32`, `crates/venues/src/kuru/v2/relay.rs:34`, `crates/venues/src/kuru/v2/relay_send.rs:111`, `crates/venues/src/evm/fees.rs:260`

The remote branch fix/https-rpc-relay-urls has 3 commits that main does not have. Its commit message and its module crates/venues/src/secure_url.rs (branch only, lines 4-5) say that a party on the network path can forge gas prices, receipts, nonces, and Relay responses when the URL is plain HTTP. Main has no such check: `rpc_url` and `base_url` return the configured `RPC_URL` and `KURU_RELAY_URL` values with no scheme check, so a public release with its branches shows a known open weakness together with its fix.

**Impact.** No new attack. The weakness is visible in the code on main. The branch only gives a reader a short description of it and shows that the fix is not released.

**Evidence.**

- `crates/venues/src/evm/fees.rs:32`: `lookup(RPC_URL)?.ok_or_else(|| {` On main, `rpc_url` returns the `RPC_URL` value without a scheme check. The test at crates/venues/src/evm/fees.rs:260 accepts the value "http://a".
- `crates/venues/src/kuru/v2/relay.rs:34`: `return Ok(url.trim().trim_end_matches('/').to_owned());` On main, `base_url` returns a configured `KURU_RELAY_URL` value without a scheme check. crates/venues/src/kuru/v2/relay_send.rs:111 reads the variable from the environment.

**Recommendation.** Before the release, merge the branch fix/https-rpc-relay-urls, so that `rpc_url` in crates/venues/src/evm/fees.rs and `base_url` in crates/venues/src/kuru/v2/relay.rs call `secure_url::require_secure_url`. If the owners do not merge it, delete the branch. Compare each other remaining fix branch with main: merge the fix, or delete the branch, or record why main does not need it.

**Verification.** One verifier examined the weakness and confirmed it with the severity info. The verifier corrected the locations: crates/venues/src/secure_url.rs is on the branch only, the line crates/venues/src/evm/fees.rs:260 is a test line, and the production code that accepts the value is crates/venues/src/evm/fees.rs:31-37. The writer of this entry confirmed the 3 branch commits, the branch module text, and that main has no `secure_url` module. The claim that five other fix branches have equivalent code on main is not confirmed and is not in this entry.

**Related entries.** [CHN-17](04-chain.md#chn-17), [CHN-19](04-chain.md#chn-19), [DIS-02](#dis-02), [DIS-04](#dis-04), [DIS-05](#dis-05)

<a id="dis-14"></a>
### DIS-14 · Info · Documents, defaults, and example configs describe the production infrastructure and say that production NATS has no authentication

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

**Related entries.** [BUS-02](01-bus.md#bus-02), [DAT-23](08-data-files.md#dat-23)

<a id="dis-15"></a>
### DIS-15 · Info · Git history of an example notebook holds stored cell outputs, and no control removes notebook outputs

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

**Related entries.** [DIS-01](#dis-01), [DIS-09](#dis-09), [DIS-10](#dis-10), [DIS-12](#dis-12)

<a id="dis-16"></a>
### DIS-16 · Info · Test data in the venue modules lists the markets that the installation recorded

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
