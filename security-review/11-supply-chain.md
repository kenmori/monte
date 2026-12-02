# Dependencies, CI, and repository automation

This file has the findings with the prefix `SUP` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [SUP-01](#sup-01) | High | Verified; Fix in review | The locked TLS root list and certificate verifier accept certificates from compromised emSign intermediates |
| [SUP-02](#sup-02) | Medium | Verified | The default branch has no protection: code owner review, the Tests check, and the CLA status do not block a change that prod hosts then pull and build |
| [SUP-03](#sup-03) | Low | Verified | Host builds, release builds, the Python wrappers, and the Vercel install do not enforce the lockfile |
| [SUP-04](#sup-04) | Low | Verified | One repository-wide concurrency group lets comment events cancel pending CLA runs, so statuses and signature records are lost |
| [SUP-05](#sup-05) | Low | Verified | The CLA check trusts commit author data that is not authenticated, reads at most 250 commits, and exempts bot logins that a commit author can copy |
| [SUP-06](#sup-06) | Low | Verified | The CLA script accepts a quoted or partial match as a signature, and it records the comment author as signer when a different user edits the comment |
| [SUP-07](#sup-07) | Low | Verified | The Python research and notebook packages have no version pins, lockfile, or hashes |
| [SUP-08](#sup-08) | Low | Verified | The host bootstrap pipes the rustup installer from the network into a shell with no pinned version and no digest check |
| [SUP-09](#sup-09) | Low | Verified | The workflows refer to GitHub Actions by tags that can move, and CI installs a package with no version pin |
| [SUP-10](#sup-10) | Low | Verified | Agent instruction files make production actions a step of a code task without an operator approval gate, and the shared agent settings have no deny rule for secret files |
| [SUP-11](#sup-11) | Low | Verified | CI has no dependency advisory or secret scan, and the repository has no update automation or security policy file |
| [SUP-12](#sup-12) | Low | Verified | The CLA bot comment includes commit author names, emails, and mentions with no escape |
| [SUP-13](#sup-13) | Low | Verified | The CLA signature ledger has no integrity control, and the workflow silently creates a new branch or an empty ledger when one is missing |
| [SUP-14](#sup-14) | Low | Verified | The CLA signature ledger identifies a signer by login only, so a new owner of a released login gets the signature |
| [SUP-15](#sup-15) | Low | Verified | The CLA status belongs to the head commit, so a second pull request with the same head commit can change it |
| [SUP-16](#sup-16) | Low | Verified | The CLA workflow records comment text of unlimited length in the signature ledger, and a ledger larger than 1 MB stops the CLA check for all pull requests |
| [SUP-17](#sup-17) | Low | Verified | The checked-in agent hooks run a script from the working tree, so a checkout of an untrusted branch runs the script of that branch on the operator workstation |
| [SUP-18](#sup-18) | Low | Verified | The disk guard hook tells the agent to delete target/release, the directory from which services run |
| [SUP-19](#sup-19) | Low | Verified | The locked crypto-bigint version on the EVM signing path is in the range of a timing advisory |
| [SUP-20](#sup-20) | Low | Verified | The quickstart tells the reader to let an AI coding tool install production secrets and configure the execution account on the prod host |
| [SUP-21](#sup-21) | Info | Verified | No CI job runs the Data Dashboard tests that guard its security controls |
| [SUP-22](#sup-22) | Info | Verified | The build commit stamp does not show all build inputs, and a source tree in a different repository gets the commit of that repository |
| [SUP-23](#sup-23) | Info | Verified | The install instructions name two different GitHub organizations for the repository |

<a id="sup-01"></a>
### SUP-01 · High · The locked TLS root list and certificate verifier accept certificates from compromised emSign intermediates

- Severity: High. Status: Verified. Category: network-transport.
- Decision: Fix in review. Pull request #523 updates rustls-webpki to 0.103.17 and webpki-roots to 1.0.12, and adds a RustSec advisory check to CI. After the merge, rebuild and restart each recorder and each Strategy process, and rotate the credentials that the entry names.
- Components: Cargo.lock (webpki-roots 1.0.7, rustls-webpki 0.103.13); Rust TLS stack (reqwest, tokio-tungstenite, rustls) in all recorders and the strategy process; Release build (scripts/deployment/build-release.sh); CI (.github/workflows/tests.yml)
- Locations: `Cargo.lock:2627`, `Cargo.lock:1855`, `Cargo.lock:2622`, `Cargo.toml:68`, `Cargo.toml:77`, `crates/market_data/src/recorder_websocket.rs:183`, `crates/venues/src/live_session.rs:206`, `crates/venues/src/evm/rpc.rs:123`

Cargo.lock locks webpki-roots 1.0.7 and rustls-webpki 0.103.13. Two RustSec advisories (RUSTSEC-2026-0381 and RUSTSEC-2026-0382) say that this root list contains the root `emSign ECC Root CA - G3`, and that this verifier does not reject the distrusted emSign intermediate keys. The private keys of these intermediates are public. The compiled root list is the only trust source of each recorder and each strategy process, so an attacker on the network path can impersonate a venue, an RPC node, a relay, or a data vendor.

**Attacker.** An attacker on the network path between a host and a venue, an RPC node, a relay, or a data vendor. An attacker who changes DNS answers or routes near the host has the same position.

**Preconditions.** The attacker can intercept or redirect a TLS connection from a recorder or a strategy process. No other condition is necessary. The attacker can calculate the private key of a distrusted intermediate from public data. The default build has the weakness. An attacker who controls the DNS zone of a venue does not need this weakness, because that attacker can get a valid certificate from a public certificate authority.

**Attack path.**

1. Cargo.toml:68 gives reqwest the feature `rustls-tls`, and Cargo.toml:77 gives tokio-tungstenite the feature `rustls-tls-webpki-roots`. Each feature fills the root store from the `webpki-roots` crate.
2. Cargo.lock:2627 locks webpki-roots 1.0.7, and version 0.26.11 uses the roots of 1.0.7 (Cargo.lock:2622). Cargo.lock:1855 locks rustls-webpki 0.103.13, which has no distrust list. Cargo.lock contains no other TLS root source.
3. The attacker makes a leaf certificate for the host name of a venue or an RPC provider. The attacker signs it with the key of a distrusted emSign intermediate.
4. The attacker intercepts a connection: a recorder websocket (crates/market_data/src/recorder_websocket.rs:183), an order entry websocket (crates/venues/src/live_session.rs:206), or a JSON-RPC client (crates/venues/src/evm/rpc.rs:123).
5. In the TLS handshake, the attacker sends three certificates: the leaf, the distrusted intermediate, and the public cross-certificate `emSign Root TLS CA - G3` that the root `emSign ECC Root CA - G3` issued.
6. rustls accepts the certificate path. The code sets no certificate pin, no custom root store, and no revocation list.
7. The attacker reads and changes the traffic in the two directions.

**Impact.** The attacker sends false book and trade data to recorders, and the live stream gives this data to strategies. A strategy then quotes at false prices, and the attacker trades against the quotes. The attacker sends false order acknowledgements, fills, and chain state to the strategy process, and can hold back cancels. The attacker reads the credentials that the connections carry: the RPC provider key in the URL (crates/venues/src/evm/rpc.rs:73), the Kuru Relay token (crates/venues/src/kuru/v2/relay.rs:286), the Lighter authorization header (crates/venues/src/lighter/live/rest.rs:52), the Databento API key (crates/market_data/src/databento.rs:424), and the ClickHouse credentials (crates/market_data/src/clickhouse.rs:183). The attacker cannot forge signed orders or signed transactions in the default order entry modes, and gets no signing key. Three cases make the impact larger. In Perpl forwarded order entry (not the default), only the sign-in frame has a signature, and the order frames have none (crates/venues/src/perpl/forward/mod.rs:169), so the attacker can send orders for the account. When the fee caps are not set (the documented default), a forged `eth_gasPrice` answer sets the two fee fields of each signed transaction (crates/venues/src/evm/fees.rs:134), so the attacker can spend the gas balance. In the Kuru Relay login, the client signs the challenge text of the server with no check of the text (crates/venues/src/kuru/v2/relay.rs:217), so the attacker gets a personal-message signature of the trading key for a text that the attacker selects.

**Evidence.**

- `Cargo.lock:2627`: `version = "1.0.7"` The locked webpki-roots version. The advisory gives `>= 1.0.10` as the patched range.
- `Cargo.lock:1855`: `version = "0.103.13"` The locked rustls-webpki version. The advisory gives `>= 0.103.16` as the patched range.
- `Cargo.toml:77`: `tokio-tungstenite = { version = "0.27", features = ["rustls-tls-webpki-roots"] }` Websocket connections take their trust anchors from webpki-roots.
- `Cargo.toml:68`: `reqwest = { version = "0.12", default-features = false, features = ["blocking", "gzip", "json", "rustls-tls"] }` HTTP and JSON-RPC clients take their trust anchors from webpki-roots.
- `crates/market_data/src/recorder_websocket.rs:183`: `let (ws, _) = client_async_tls_with_config(request, stream, Some(config), None).await?;` The TLS connector is `None`, so the recorder uses the default root list with no pin.
- `.github/workflows/tests.yml:31`: `run: cargo test --workspace --locked` This is the only cargo step in CI. No advisory check exists.

**Existing mitigations.** Orders and transactions have signatures in the default order entry modes, so the attacker cannot make new ones there. Order size limits and position limits stay effective. The drawdown rule is not a reliable limit here, because it uses the PnL mark signal and fills, and the attacker controls these two inputs. A venue can limit an API key to IP addresses. The code has no certificate pin, no revocation check, and no advisory check in CI. An update of the OS package `ca-certificates` (src/algo_trading/deployment/hosts.py:32) does not correct the Rust binaries, because the root list is compiled in.

**Recommendation.** Run `cargo update -p rustls-webpki -p webpki-roots@1.0.7`. Make sure that Cargo.lock then has webpki-roots 1.0.10 or later and rustls-webpki 0.103.16 or later. Each update closes the path alone, but do the two updates. Build each binary again with scripts/deployment/build-release.sh, install it, and restart each recorder and each strategy process. Add an advisory check (`cargo audit` or `cargo deny check advisories`) to .github/workflows/tests.yml for each pull request and on a schedule. Set `MAX_FEE_PER_GAS_WEI` and `MAX_PRIORITY_FEE_PER_GAS_WEI` for each on-chain strategy, so a forged gas price cannot set the fee. After the update, replace the RPC provider key, the relay and venue tokens, the Databento API key, and the ClickHouse credentials as a precaution. Record the rustls update to 0.23.46 as a different item, because this weakness does not require it.

**Verification.** Three verifiers examined the weakness, and each confirmed it at severity high with corrections. They added the cross-certificate to the attack path, removed the rustls update from the fix, rejected the statement that strategy risk limits bound the loss, and added the forwarded order entry, gas fee, and relay login cases. They confirmed the advisory text and the content of the locked crates from public sources, and the writer of this entry confirmed only the repository lines. No verifier ran rustls with a forged chain, so the acceptance of the path comes from code analysis and offline signature checks.

**Related entries.** [SUP-11](#sup-11)

<a id="sup-02"></a>
### SUP-02 · Medium · The default branch has no protection: code owner review, the Tests check, and the CLA status do not block a change that prod hosts then pull and build

- Severity: Medium. Status: Verified. Category: ci-cd.
- Components: GitHub repository settings; CODEOWNERS; CLA workflow (.github/workflows/cla.yml); Tests workflow (.github/workflows/tests.yml); Deployment tools (build-release.sh, deployment/hosts.py)
- Locations: `CODEOWNERS:1`, `.github/workflows/cla.yml:400`, `.github/workflows/cla.yml:337`, `.github/workflows/cla.yml:10`, `.github/workflows/tests.yml:6`, `scripts/deployment/build-release.sh:47`, `src/algo_trading/deployment/hosts.py:623`, `AGENTS.md:43`

On 2026-11-30 the GitHub API reports no branch protection and no required status check for `main` or for the CLA ledger branch `cla-signatures`. The CODEOWNERS rule, the Tests workflow, and the `license/cla` status are thus advisory only: one credential with write access can put a commit on `main` with no review. The deployment tools pull the tip of `main` on a host and build it, with no signed tag and no pinned commit. The CLA bot comment tells contributors that a merge is not possible, and this is not correct, because the CLA job stays green and no rule requires the status.

**Attacker.** A person who holds one credential with write access to the repository (a stolen token or a compromised collaborator account). A collaborator who is not a code owner. A compromised GitHub Action in the CLA workflow, which holds a token with `contents: write`.

**Preconditions.** The attacker can push to the repository. The verifiers counted 17 accounts with the role write, maintain, or admin on 2026-11-30. The branch `main` has no protection on that date. For code execution on a host, an operator must then pull and build `main` and restart a service. After the release, external contributors do not get push access, so the attacker set stays the same.

**Attack path.**

1. The attacker pushes a commit directly to `main`. No rule rejects the push. The rule in CODEOWNERS:1 only causes a review request on a pull request.
2. The Tests workflow starts after the push (.github/workflows/tests.yml:3-6). A failed run does not remove the commit.
3. The CLA workflow starts only for pull request events and comment events (.github/workflows/cla.yml:3-7). On a pull request, the status `license/cla` with the state `failure` does not block the merge, and the job does not fail (.github/workflows/cla.yml:399-409).
4. Alternative entry: the CLA workflow uses `actions/github-script@v7` by tag with a token that has `contents: write` (.github/workflows/cla.yml:10, :26). A compromised release of that Action can push to the unprotected `main` and can change the signature ledger on `cla-signatures`.
5. An operator updates a prod host with `build-release.sh --pull`. The script runs `git pull --ff-only` and then builds the release binaries (scripts/deployment/build-release.sh:47, :60). The host setup tool also clones or pulls the default branch `main` as the service user (src/algo_trading/deployment/hosts.py:53, :621-623). No step checks a signed tag or a pinned commit.
6. A running service keeps its old binary until a restart (docs/operations/deployment.md:255-257). At the next restart, the service starts the changed binary as the service user, with the environment file of the service (src/algo_trading/deployment/services.py:384-387).
7. An operator pulls `main` on a control host. A changed AGENTS.md or deployment helper then operates in the AI tool and in the shell of the operator.
8. Possible, not confirmed: if a hosting integration deploys `main` as the production branch, the push also deploys changed Data Dashboard code. The repository does not show the active project (data-dashboard/README.md:22).

**Impact.** One write credential is sufficient to put code on prod hosts and control hosts. No second person must approve. After an operator builds and restarts, the code operates as the service user and can read the private keys and venue API credentials that the service environment supplies. The code owner rule and the CLA status give a false impression of a gate, and the same credential can change the CLA signature ledger. External developers who copy the workflows after the release get the same advisory-only gates.

**Evidence.**

- `.github/workflows/cla.yml:337`: `"This pull request cannot be merged until every required contributor has accepted the CLA.",` The bot comment states a merge block. No branch rule requires the status, so the statement is not correct.
- `.github/workflows/cla.yml:400`: `core.info(failed ? "CLA signature required" : "CLA signed");` The job only writes a log line and then sets the commit status `license/cla` (:401-409). The file has no `setFailed` call, so the job check `CLA status sync` stays green when a signature is missing.
- `.github/workflows/cla.yml:10`: `contents: write` The workflow token can push to branches. An unprotected `main` accepts this push.
- `.github/workflows/cla.yml:26`: `uses: actions/github-script@v7` The Action reference is a tag, not a commit hash. A changed tag runs with the write token.
- `scripts/deployment/build-release.sh:47`: `git pull --ff-only` The prod host takes the tip of the checked-out branch. Line 60 then runs `cargo build --release`. No signature check or commit pin exists.
- `src/algo_trading/deployment/hosts.py:53`: `branch: str = "main"` The host setup tool clones or pulls this branch by default as the service user (:621-623).

**Existing mitigations.** Only collaborators can push. The repository is private and forks are off on the date of the check. Each service logs its build commit at start, so an operator can compare the commit after the event. A pulled commit does not operate until an operator builds and restarts the service. The GitHub API reports that the current plan does not supply rulesets for a private repository; rulesets and branch protection become available when the repository is public.

**Recommendation.** Add a ruleset (or classic branch protection) for `main` in the same step as the visibility change, before external pull requests arrive. Require a pull request. Require a code owner review. Require the check `Rust and Python tests` and the status `license/cla`. Block force pushes and deletions. Do not use the job check `CLA status sync` as the gate, because it is green when a signature is missing; as an alternative, add `core.setFailed` at .github/workflows/cla.yml:400 when `failed` is true. Permit pushes to `cla-signatures` only for the workflow identity. Pin `actions/github-script` in .github/workflows/cla.yml:26 to a commit hash. Record the necessary settings in the docs, so that a person can compare them with the live settings. Make sure that the rules go on the repository that the hosts pull from: the clone URL in docs/quickstart.md:34 names a different organization than the `origin` remote of the checkout. Until rules are available, decrease the number of accounts with write access. As defense in depth, make `build-release.sh --pull` and the clone step in src/algo_trading/deployment/hosts.py build a named commit or a verified signed tag.

**Verification.** Two verifiers examined the weakness and both confirmed it with changes at severity medium. They confirmed the settings with read-only GitHub API calls on 2026-11-30; the writer of this entry checked the file citations only and did not repeat the API calls, so the settings claim is correct only for that date. The verifiers corrected three points: a service starts the new binary only after a restart, the Data Dashboard deployment step is possible but not verifiable from the repository, and the rules become available at the public release.

**Related entries.** [DEP-08](09-deploy.md#dep-08), [DEP-16](09-deploy.md#dep-16), [SUP-09](#sup-09), [SUP-13](#sup-13)

<a id="sup-03"></a>
### SUP-03 · Low · Host builds, release builds, the Python wrappers, and the Vercel install do not enforce the lockfile

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: scripts/deployment/build-release.sh; Python cargo wrappers (signal sampling, backfill, historical dispatch); build commands in the docs; Data Dashboard Vercel config
- Locations: `scripts/deployment/build-release.sh:60`, `scripts/deployment/build-release.sh:74`, `src/algo_trading/signal_sampling/sampling.py:408`, `src/algo_trading/signal_sampling/sampling.py:467`, `src/algo_trading/signal_sampling/historical_dispatch.py:23`, `src/algo_trading/market_data/backfill.py:572`, `scripts/market_data/backpopulate_missing_kuru_data.py:457`, `data-dashboard/vercel.json:5`

Only CI runs cargo with `--locked`. The release build script, the Python wrappers, and the build commands in the docs run `cargo build` or `cargo run` without it, and the Data Dashboard on Vercel runs `npm install` instead of `npm ci`. When a lockfile and a manifest disagree on the build machine, the tool resolves the newest compatible versions at build time and builds them with no error, so build scripts and procedural macros that no person reviewed run as the service user that owns the strategy secret files. When the lockfile agrees with the manifests, the weakness has no effect.

**Impact.** A build on a prod host or a research host can take dependency versions from crates.io or npm that no person reviewed and that CI did not test. With `--stage`, the staged `COMMIT` file (scripts/deployment/build-release.sh:85) then names a commit that did not make the binaries.

**Evidence.**

- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The release build has no `--locked`. Line 74 runs the same build again for staging. The check for uncommitted changes at lines 52-58 runs only with `--stage` and only before the build.
- `data-dashboard/vercel.json:5`: `"installCommand": "npm install",` `npm install` rewrites the dependency tree when the lockfile does not satisfy `package.json`. `npm ci` stops in that condition.

**Recommendation.** Add `--locked` to the two cargo commands in `scripts/deployment/build-release.sh` (lines 60 and 74), and make the script check `git status --porcelain -- Cargo.lock` again after the build before it writes `COMMIT`. Add `--locked` to the cargo commands in `sampling.py` (`_build_default_sampling_binary`, `_default_sampling_command`), `historical_dispatch.py` (`DEFAULT_SIGNAL_SAMPLING_COMMAND`), `backfill.py`, `scripts/market_data/backpopulate_missing_kuru_data.py`, and the build commands in the docs (for example docs/operations/recorder-setup/README.md:248). Change `installCommand` in `data-dashboard/vercel.json` and `apps/live-viewer/vercel.json` to `npm ci`.

**Verification.** One verifier examined the weakness and confirmed each quote; two more reviewers reported parts of it independently. The verifier added the `-dirty` build stamp as a detection control, added three more command locations, found that the Live Viewer front end install has no effect today, and limited the impact to the case where a lockfile and a manifest disagree.

**Related entries.** [SUP-22](#sup-22)

<a id="sup-04"></a>
### SUP-04 · Low · One repository-wide concurrency group lets comment events cancel pending CLA runs, so statuses and signature records are lost

- Severity: Low. Status: Verified. Category: ci-cd.
- Components: CLA workflow (.github/workflows/cla.yml)
- Locations: `.github/workflows/cla.yml:16`, `.github/workflows/cla.yml:6`, `.github/workflows/cla.yml:22`, `.github/workflows/cla.yml:229`, `.github/workflows/cla.yml:308`

All CLA runs share one concurrency group for the repository, and GitHub keeps only one pending run for a group, so a new comment event replaces the pending run. A cancelled run for a signature comment writes no ledger entry, and no later run records it, because the script writes only the comment of the current event. A cancelled run for a push leaves the new head commit without a CLA status until a later event.

**Impact.** The CLA status is absent for some commits until a later event, and a signature that the check accepts can be absent from the ledger. A slow flow of comment events can prevent CLA runs. No trading asset is affected.

**Evidence.**

- `.github/workflows/cla.yml:16`: `group: cla-signatures-${{ github.repository }}` The group has no pull request number, so all runs in the repository share one pending position.
- `.github/workflows/cla.yml:229`: `const eventComment = context.payload.comment;` The ledger write uses only the comment of the current event, so a cancelled run loses the record.

**Recommendation.** In .github/workflows/cla.yml, use one concurrency group for each pull request for the status. Make the ledger write safe without a global group: try again with the new file sha after a 409 conflict. In each run, record each accepted signature comment that is not in the ledger, not only the comment of the event. Add `timeout-minutes` to the `cla-status` job.

**Verification.** One verifier examined the weakness and confirmed it at low severity with no corrections. A read-only count of workflow runs by the verifier agrees that cancelled runs occur in normal use; the verifier did not check the run durations or the bot origin of the comment events.

**Related entries.** [SUP-15](#sup-15)

<a id="sup-05"></a>
### SUP-05 · Low · The CLA check trusts commit author data that is not authenticated, reads at most 250 commits, and exempts bot logins that a commit author can copy

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: CLA workflow (.github/workflows/cla.yml)
- Locations: `.github/workflows/cla.yml:273`, `.github/workflows/cla.yml:282`, `.github/workflows/cla.yml:41`, `.github/workflows/cla.yml:169`

The workflow builds the list of required signers from `commit.author.login`, which GitHub derives from the free-text author email of each commit. It does not require a verified commit signature, does not read the committer or `Co-authored-by` trailers, and exempts three bot logins by name. It reads commits from `pulls.listCommits`, which GitHub documents as limited to 250 commits, and does not compare the count with the size of the pull request. The status `license/cla` = success thus does not show that each author agreed.

**Impact.** A pull request with commits of persons who did not sign gets the status `success`. A large pull request can pass without intent. The impact is on the legal assurance of the CLA status, not on funds, keys, or hosts.

**Evidence.**

- `.github/workflows/cla.yml:273`: `const commits = await github.paginate(github.rest.pulls.listCommits, {` The commit source. The endpoint lists a maximum of 250 commits, and no code compares the result with `pr.commits`.
- `.github/workflows/cla.yml:169`: `if (login && !EXEMPT_LOGINS.has(login)) {` A commit whose author email maps to an exempt bot login (lines 41-45) adds no required signer.

**Recommendation.** In `.github/workflows/cla.yml`, fail the check when `pr.commits` is larger than `commits.length`, or read all commits with the GraphQL API. Remove the login exemption in `addRequired` for commit authors. Exempt only a pull request that the bot opens (`pr.user.type === "Bot"` with an exempt login), or require `commit.commit.verification.verified` for an exempt author. State in the contributor docs that the check does not prove authorship.

**Verification.** One verifier examined the weakness and confirmed all code facts at severity low with no corrections. The 250-commit limit is a documented GitHub behavior, not a fact in the repository.

<a id="sup-06"></a>
### SUP-06 · Low · The CLA script accepts a quoted or partial match as a signature, and it records the comment author as signer when a different user edits the comment

- Severity: Low. Status: Verified. Category: authentication.
- Components: CLA workflow (.github/workflows/cla.yml), signature capture
- Locations: `.github/workflows/cla.yml:183`, `.github/workflows/cla.yml:309`, `.github/workflows/cla.yml:231`, `.github/workflows/cla.yml:248`

The signature parser uses a substring match, so a quote reply to the bot comment, or a sentence that refuses the agreement but contains the text, becomes an individual signature. The comment loop accepts an old signature comment after a change of the CLA text and writes no ledger entry for the new hash. On an `edited` event, the script records the first author of the comment as the signer and the creation time as the signature time, and it does not read the editor.

**Impact.** The ledger can show an agreement that the person did not make, with a time that is earlier than the edit. The result is a wrong CLA record, with no effect on funds, keys, or hosts.

**Evidence.**

- `.github/workflows/cla.yml:183`: `if (normalized.includes(INDIVIDUAL_SIGNATURE_TEXT)) {` A substring match accepts a quote or a refusal that contains the sentence. The bot text at line 344 asks for an exact comment.
- `.github/workflows/cla.yml:231`: `const eventSigner =` Lines 231-237 set the signer to the login of the comment author for each action but `deleted`. The script does not read `context.payload.sender`.

**Recommendation.** In `parseSignature` in .github/workflows/cla.yml, require that the trimmed comment is equal to the signature sentence. For the `edited` action, accept the signature only when `context.payload.sender.login` is equal to `comment.user.login`, or ignore edits and require a new comment. In the comment loop, reject a comment whose last editor is not the author, and require a ledger entry for the current CLA hash. Record the user id, the `updated_at` time, and a hash of the comment text.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier put the substring match and the old-comment acceptance first, because a collaborator with write access can usually write the ledger branch directly, so the edit path adds little for that attacker. The verifier removed the statement about relicensing as a legal conclusion that the repository cannot prove.

<a id="sup-07"></a>
### SUP-07 · Low · The Python research and notebook packages have no version pins, lockfile, or hashes

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: docs/quickstart.md; scripts/notebooks/start_notebook_server.sh; Tests workflow (.github/workflows/tests.yml)
- Locations: `docs/quickstart.md:46`, `docs/quickstart.md:40`, `scripts/notebooks/start_notebook_server.sh:159`, `scripts/notebooks/start_notebook_server.sh:160`, `.github/workflows/tests.yml:29`

The quickstart, the notebook server script, and CI install Python packages with no version, no hash, and no lockfile, so each install takes the newest release of each package and of each transitive dependency. A malicious release on the package index then runs code as the operator on the control host; `uv run --with` can also resolve new releases on a later start of the notebook server. The step from there to prod hosts depends on the SSH setup of the operator, because the quickstart puts research and SSH access to hosts on one machine and the default SSH user of the host tool is root (src/algo_trading/deployment/hosts.py:48).

**Impact.** Code execution as the operator on the operator workstation or control host, with access to the control repo and the research data, and conditionally to hosts through SSH. No prod host installs these packages, and in CI the effect is limited to a test job with a read-only token and no secrets.

**Evidence.**

- `docs/quickstart.md:46`: `python -m pip install numpy pandas scipy scikit-learn matplotlib jupyter` The quickstart install has no version and no hash. Lines 40-41 say that no pinned Python lockfile exists.
- `scripts/notebooks/start_notebook_server.sh:160`: `--with jupyterlab \` The `uv run` command at lines 159-166 adds six packages with no version, no project, and no lock.

**Recommendation.** Add a `pyproject.toml` with a `uv.lock`, or a requirements file with hashes for `pip install --require-hashes -r`. Change `docs/quickstart.md`, `run_jupyter` in `scripts/notebooks/start_notebook_server.sh` (for example `uv run --locked`), and `.github/workflows/tests.yml:29` to install from it. In the quickstart, tell operators to do research in an environment that has no SSH access to prod hosts; this control also limits other supply-chain paths on the workstation.

**Verification.** Two verifiers examined the weakness and confirmed each quote and the absence of a Python lockfile; a second reviewer reported it independently. The verifiers disagree on the severity (low and medium): this entry takes low, because the packages are research tooling that no prod host installs, and the path to prod hosts depends on the SSH setup of the operator and not on the Python setup.

**Related entries.** [SUP-09](#sup-09)

<a id="sup-08"></a>
### SUP-08 · Low · The host bootstrap pipes the rustup installer from the network into a shell with no pinned version and no digest check

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: Host deployment tool, bootstrap step (src/algo_trading/deployment/hosts.py)
- Locations: `src/algo_trading/deployment/hosts.py:731`, `src/algo_trading/deployment/hosts.py:574`, `src/algo_trading/deployment/hosts.py:27`

The host bootstrap downloads the rustup installer script and pipes it into a shell as the service user. The command pins the toolchain version, but it does not pin the installer and it does not check a digest. The integrity of the installer depends only on TLS and on the rustup distribution servers, and the service user owns the toolchain and the strategy secret file.

**Impact.** Changed installer content runs as the service user on a prod host. That user can read the strategy secret file and can change the toolchain that builds the service binaries.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:731`: `"curl https://sh.rustup.rs -sSf | sh -s -- -y --no-modify-path "` The installer script goes from the network directly into a shell. No version and no digest are checked.
- `src/algo_trading/deployment/hosts.py:574`: `_as_service_user(services_config, _rustup_command(host_config.rust_toolchain)),` The bootstrap runs the command as the service user on each host that it sets up.

**Recommendation.** Change `_rustup_command` in src/algo_trading/deployment/hosts.py. Download a pinned `rustup-init` release, compare its SHA-256 with a value in the repository, and run it only when the digest agrees. As an alternative, build on a host that holds no signing keys and send only the binaries to the prod host.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier removed the weight on the absent `--proto` and `--tlsv1.2` options, because the URL is HTTPS and curl does not follow redirects. The verifier moved the release build without `--locked` (scripts/deployment/build-release.sh:60) to a different entry, because a different fix closes it. A second reviewer reported the same installer weakness and has no verdict.

<a id="sup-09"></a>
### SUP-09 · Low · The workflows refer to GitHub Actions by tags that can move, and CI installs a package with no version pin

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: CLA workflow (.github/workflows/cla.yml); Tests workflow (.github/workflows/tests.yml)
- Locations: `.github/workflows/cla.yml:26`, `.github/workflows/cla.yml:10`, `.github/workflows/tests.yml:22`, `.github/workflows/tests.yml:23`, `.github/workflows/tests.yml:21`, `.github/workflows/tests.yml:24`, `.github/workflows/tests.yml:29`

No workflow refers to an action by a full commit SHA, and the Tests workflow installs `pandas` with no version and no hash. A supply-chain attacker who moves an action tag gets the workflow token: a token with write access to contents, issues, pull requests, and statuses in the CLA workflow, and a read-only token in the Tests workflow. The CLA workflow uses only an action that GitHub owns, which makes the precondition strong.

**Impact.** In the CLA workflow, the code of the attacker can write to repository branches that have no protection and can set the `license/cla` status. In the Tests workflow, the code can read the source, change the test result, and write a poisoned build cache.

**Evidence.**

- `.github/workflows/cla.yml:26`: `uses: actions/github-script@v7` A tag reference in a workflow that runs on `pull_request_target` and `issue_comment` with `contents: write` (line 10).
- `.github/workflows/tests.yml:23`: `- uses: Swatinem/rust-cache@v2` A tag reference to an action that GitHub does not own. Lines 21, 22, and 24 also use tags, and line 29 runs `python -m pip install pandas` with no pin.

**Recommendation.** In `.github/workflows/cla.yml` and `.github/workflows/tests.yml`, replace each `uses:` tag with a full commit SHA and write the version in a comment. Add `.github/dependabot.yml` with the `github-actions` ecosystem to update the SHAs. Pin `pandas` at `.github/workflows/tests.yml:29` with a version and hashes, or remove the step. Protect the deploy branch against pushes with the workflow token.

**Verification.** One verifier examined the weakness and confirmed each quoted line and the mitigations, with no correction; a second reviewer reported the same weakness independently. The verifier could not confirm the branch protection state, the Actions secrets, or the organization policy, because these are GitHub settings.

**Related entries.** [SUP-02](#sup-02), [SUP-07](#sup-07), [SUP-13](#sup-13)

<a id="sup-10"></a>
### SUP-10 · Low · Agent instruction files make production actions a step of a code task without an operator approval gate, and the shared agent settings have no deny rule for secret files

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: AGENTS.md; skills/adding-a-market-data-source/SKILL.md; control-repo-example/AGENTS.md; .claude/settings.json; docs/quickstart.md
- Locations: `AGENTS.md:238`, `AGENTS.md:150`, `skills/adding-a-market-data-source/SKILL.md:42`, `control-repo-example/AGENTS.md:154`, `.claude/settings.json:2`, `docs/quickstart.md:107`

The agent instructions tell an AI tool to run a new recorder as a production service and to check a new trading venue `on testnet or with minimum size`, and they name no operator approval before these actions. The shared agent settings contain hooks only, with no rule that denies a read of `.env` or other secret files, and the quickstart tells the user to ask the AI tool to install service secrets on the prod host. This is a guidance and default-configuration gap: the repository shows no automatic start of live orders, and the realistic attacker is a party that puts text into content that the agent reads.

**Impact.** An agent can change production services or send orders of minimum size as a step of a code task without a clear operator decision. Secret values can go into the model context and the session records. The control repo rule `update every host's file here to match` is ambiguous, and an agent can read it as an instruction to copy example values into real host configs.

**Evidence.**

- `AGENTS.md:238`: `it done, check on testnet or with minimum size: fills and position, reject` The venue rule makes a live check a condition of completion and names no operator approval.
- `.claude/settings.json:2`: `"hooks": {` This is the only top-level key. The file has no permissions block and no deny rule for secret files.

**Recommendation.** Add a rule to `AGENTS.md` (New Market Data Sources and New Trading Venues) and to `skills/adding-a-market-data-source/SKILL.md`: get the approval of the operator before each live order, each service change on a prod host, and each `--execute`. Change the rule in `control-repo-example/AGENTS.md` (Keeping Up With algo-trading): copy new fields and structure only, and keep each installation value unless the operator approves a change. Add a `permissions.deny` block to `.claude/settings.json` for reads of `.env`, `deploy/rclone.conf`, and `secrets.env`. Change `docs/quickstart.md:106-108` to tell the user to install the service secrets without the AI tool.

**Verification.** One verifier examined the weakness and confirmed each quote, the absence of an approval gate outside the quickstart prompt, and the absence of deny rules. The verifier corrected the control repo step from an attack path to an ambiguous rule, limited the realistic attacker to prompt injection without a shown source, and limited the impact to a missing approval gate and a missing deny rule.

**Related entries.** [SUP-20](#sup-20)

<a id="sup-11"></a>
### SUP-11 · Low · CI has no dependency advisory or secret scan, and the repository has no update automation or security policy file

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: Tests workflow (.github/workflows/tests.yml); Cargo.lock maintenance; repository automation (.github/)
- Locations: `.github/workflows/tests.yml:31`, `.github/workflows/cla.yml:42`, `Cargo.lock:1831`, `Cargo.lock:2258`, `Cargo.toml:23`

The Tests workflow builds and tests only: no job compares Cargo.lock or the npm lockfiles with an advisory database, and the repository has no Dependabot or Renovate config, no secret scan, and no `SECURITY.md`. A known weakness in a locked crate can thus stay in production binaries until a person finds it, and a person who finds a vulnerability after the release has no documented private channel. One reviewer reported, from an external comparison with the RustSec database, that 15 locked crates (for example rustls 0.23.40 and tokio 1.52.3) have open advisories; the repository cannot confirm that count.

**Impact.** This is a missing detection control with no direct attack path of its own. Known dependency weaknesses stay in the binaries with no signal, and external developers who copy the repository get the same stale lockfile.

**Evidence.**

- `.github/workflows/tests.yml:31`: `run: cargo test --workspace --locked` The only Rust step in CI. The workflow has no audit step and no schedule trigger. `git ls-files .github` shows only `workflows/cla.yml` and `workflows/tests.yml`.
- `.github/workflows/cla.yml:42`: `"dependabot[bot]",` The CLA workflow exempts update bots, but no config for such a tool exists in the repository.

**Recommendation.** Add a `cargo audit` or `cargo deny check advisories` job to `.github/workflows/tests.yml` for each pull request and on a daily `schedule` trigger. Add `.github/dependabot.yml` for the cargo, npm, and github-actions ecosystems. Run the advisory comparison again, then run `cargo update` for the crates that have fixed versions. Add `SECURITY.md`, enable private vulnerability reports, secret scanning, and push protection at the release, and set `publish = false` in `[workspace.package]` in `Cargo.toml`.

**Verification.** One verifier examined the weakness and confirmed the control gap, the locked versions, and the reachability statements; a second reviewer reported the missing automation independently. The verifier could not confirm the advisory identifiers or the count of 35 advisories in 15 crates, because that needs an external database, so a second person must run the comparison again before the count is stated as a fact.

**Related entries.** [SUP-01](#sup-01)

<a id="sup-12"></a>
### SUP-12 · Low · The CLA bot comment includes commit author names, emails, and mentions with no escape

- Severity: Low. Status: Verified. Category: injection.
- Components: CLA workflow (.github/workflows/cla.yml); CLA bot comment
- Locations: `.github/workflows/cla.yml:288`, `.github/workflows/cla.yml:289`, `.github/workflows/cla.yml:371`, `.github/workflows/cla.yml:362`, `.github/workflows/cla.yml:381`, `.github/workflows/cla.yml:388`

For each commit with no linked GitHub account, the workflow writes the commit author name and email into the bot comment as a Markdown list item with no escape, and it writes an `@` mention for each required login that did not sign. A pull-request author controls these values through the commit author fields, so links, images, and mentions of unrelated users show in a comment that has the identity of the workflow bot and the CLA heading. The author can post the same Markdown from the own account on the own pull request, so the only added effect is the bot identity.

**Impact.** Attacker text, limited to one line for each commit, shows in a bot comment on the pull request of the attacker. A reader can follow a phishing link that looks like a CLA instruction, and the bot can send mention notifications to users who have no relation to the pull request. No workflow in the repository gives bot comments to an automated agent, and no trading asset is affected.

**Evidence.**

- `.github/workflows/cla.yml:288`: `author?.name || "unknown author",` The label for a commit with no linked account uses the commit author name as it is. Line 289 adds the email between angle brackets, also with no escape.
- `.github/workflows/cla.yml:371`: `` ...unmappedAuthors.map((author) => `- ${author}`), `` Each label goes into the comment body as a Markdown list item. Line 362 writes `@${login}` for each login in `missing`, and the logins come from commit authors (line 283). Lines 381-393 post the body with the workflow token.

**Recommendation.** In the label code at .github/workflows/cla.yml:286-290, put the author name and email in a code span and remove backticks, or escape Markdown and HTML characters. Limit the length of each label and the number of list items at line 371. At line 362, write an `@` mention only for `pr.user.login` and write each other login without the `@` character.

**Verification.** One verifier examined the weakness, confirmed the cited lines, and reproduced the crafted list item with a standard-library node copy of the label code; a second reviewer reported the missing escape of the author text independently. The verifier kept the severity low because the attacker can post the same content from the own account, and the GitHub rendering and mention notifications are not confirmed from the repository.

<a id="sup-13"></a>
### SUP-13 · Low · The CLA signature ledger has no integrity control, and the workflow silently creates a new branch or an empty ledger when one is missing

- Severity: Low. Status: Verified. Category: authorization.
- Components: CLA workflow (.github/workflows/cla.yml); CLA signature ledger on the branch cla-signatures
- Locations: `.github/workflows/cla.yml:139`, `.github/workflows/cla.yml:109`, `.github/workflows/cla.yml:227`, `.github/workflows/cla.yml:304`, `.github/workflows/cla.yml:10`

The ledger of CLA agreements is a JSON file on an ordinary branch. The workflow trusts each entry and does not examine the author or the signature of the ledger commit. When the branch or the file is missing, the workflow creates the branch again from the base commit of the pull request and starts an empty ledger with no warning. Each principal with write access can thus forge, change, or delete agreement records, and a deletion is silent.

**Impact.** A reader cannot tell a forged ledger entry from a real one, and a deleted ledger loses the agreement records. The gate does not become weaker, because a principal with write access can also set the `license/cla` commit status directly. The signature branch also holds a full copy of the code tree from the commit where the workflow created it.

**Evidence.**

- `.github/workflows/cla.yml:139`: `return { ledger: emptyLedger(), sha: undefined };` A missing ledger file becomes an empty ledger with no warning. Lines 109-114 create a missing branch again from `pr.base.sha`.
- `.github/workflows/cla.yml:304`: `.filter((entry) => hasCurrentSignature(entry, claSha256))` The only test of an entry is `hasCurrentSignature` (lines 208-216), which reads `cla_sha256`, `capacity`, and `entity_name`. No code examines the ledger commit.

**Recommendation.** Add a branch rule for `cla-signatures` that permits pushes from the workflow identity only, or keep the ledger in a different repository that the workflow writes with an app token. Make the branch an orphan branch that holds only `.github/cla-signatures.json`. In `ensureSignatureBranch` and `readLedger`, replace the automatic `createRef` and the `emptyLedger()` fallback on 404 with `core.setFailed`, so a missing ledger stops the run and alerts the maintainers. In `readLedger`, make sure that the tip commit of the branch comes from the workflow identity and has a valid signature.

**Verification.** One verifier examined the weakness and confirmed the code facts at severity low. The verifier corrected the impact (a forged entry gives no new bypass of the gate, because write access can set the status directly), limited the attacker to principals with write access, added the comment re-read as a mitigation, and stated that the unprotected state of the branch is a GitHub setting that the checkout cannot prove.

**Related entries.** [DIS-05](12-disclosure.md#dis-05), [SUP-02](#sup-02), [SUP-09](#sup-09)

<a id="sup-14"></a>
### SUP-14 · Low · The CLA signature ledger identifies a signer by login only, so a new owner of a released login gets the signature

- Severity: Low. Status: Verified. Category: authentication.
- Components: CLA workflow (.github/workflows/cla.yml); CLA signature ledger (.github/cla-signatures.json on the branch cla-signatures)
- Locations: `.github/workflows/cla.yml:251`, `.github/workflows/cla.yml:242`, `.github/workflows/cla.yml:305`, `.github/workflows/cla.yml:320`

Each ledger entry records the GitHub login of the signer and no numeric user id. The workflow compares the logins of the pull-request author and the commit authors with the logins in the ledger. A person who registers a login that a signer released by a rename or an account deletion passes the `license/cla` check without a signature.

**Impact.** A person who did not agree to the CLA gets the status `success`. The ledger attributes the agreement to an account that a different person controls. The impact is on the agreement record only, not on funds, keys, or hosts.

**Evidence.**

- `.github/workflows/cla.yml:251`: `login: eventSigner,` The entry stores the login. Lines 250-260 write no numeric user id.
- `.github/workflows/cla.yml:320`: `const missing = [...required].filter((login) => !signed.has(login)).sort();` The check compares logins only. The set `signed` comes from `entry.login` at line 305.

**Recommendation.** In `.github/workflows/cla.yml`, add `user_id: eventComment.user.id` to the object that `ledger.signatures.push` writes. Build `required` and `signed` from numeric ids (`pr.user.id`, `commit.author.id`, `comment.user.id`, `entry.user_id`). Keep the login for display only. Add the id to the existing entries one time.

**Verification.** One verifier examined the weakness and confirmed it at severity low with no corrections. The verifier noted that the reuse of a released login is a GitHub behavior that the repository cannot prove.

<a id="sup-15"></a>
### SUP-15 · Low · The CLA status belongs to the head commit, so a second pull request with the same head commit can change it

- Severity: Low. Status: Verified. Category: ci-cd.
- Components: CLA workflow (.github/workflows/cla.yml)
- Locations: `.github/workflows/cla.yml:404`, `.github/workflows/cla.yml:22`, `.github/workflows/cla.yml:53`, `.github/workflows/cla.yml:16`

The workflow writes the `license/cla` status for `pr.head.sha`, and the status has no relation to the pull request number. A user who opens a second pull request with the same head commit and does not sign makes the workflow write `failure` on the shared commit, and each new comment on that pull request writes it again, also after the pull request is closed. In the other direction, a pull request can show `success` because of a different pull request with the same head commit.

**Impact.** An external user can keep the CLA status of a different pull request, or of the tip of `main`, in the failure state until a maintainer locks the conversation or blocks the user. The success direction needs a different pull request whose author and commit authors all signed, so it is not a general bypass of the CLA. All runs share one concurrency group with `cancel-in-progress: false` (lines 15-17), so many comment events from the attacker can also replace a pending run of the target pull request.

**Evidence.**

- `.github/workflows/cla.yml:404`: `sha: pr.head.sha,` The status key is the commit SHA and the context `license/cla`. The script does not list the other pull requests for the commit.
- `.github/workflows/cla.yml:22`: `if: github.event_name == 'pull_request_target' || github.event.issue.pull_request` The job condition does not test the pull request state. `getPullRequest` (lines 49-60) does not read `state`, so a comment on a closed pull request starts a run that writes the status.

**Recommendation.** In `.github/workflows/cla.yml`, before `createCommitStatus`, list the open pull requests for the commit with `repos.listPullRequestsAssociatedWithCommit` and write `success` only when each one passes; do not let a pull request from a different author write `failure` on a commit that an accepted pull request has. After `getPullRequest`, return without a status write when `pr.state` is not `open`. Change the concurrency group at line 16 to include the pull request number, and keep a different lock for the ledger write.

**Verification.** One verifier examined the weakness and confirmed each code fact at severity low. The verifier added the effect of the single concurrency group and stated that the required-check condition is a GitHub setting that the checkout cannot confirm.

**Related entries.** [SUP-04](#sup-04)

<a id="sup-16"></a>
### SUP-16 · Low · The CLA workflow records comment text of unlimited length in the signature ledger, and a ledger larger than 1 MB stops the CLA check for all pull requests

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: CLA workflow (.github/workflows/cla.yml); signature ledger (.github/cla-signatures.json on the cla-signatures branch)
- Locations: `.github/workflows/cla.yml:191`, `.github/workflows/cla.yml:198`, `.github/workflows/cla.yml:240`, `.github/workflows/cla.yml:250`, `.github/workflows/cla.yml:129`, `.github/workflows/cla.yml:141`

The entity signature pattern accepts an entity name of any length and content, with line breaks, from each comment on a pull request, and the workflow adds one ledger entry for each new name with no check that the commenter is a required signer. A GitHub user can thus commit selected text to the `cla-signatures` branch and make the ledger larger than 1 MB with approximately 16 comments or edits of maximum size. `readLedger` then throws an error that is not a 404 on each run, so no pull request gets a `license/cla` status until a maintainer repairs the ledger.

**Impact.** The workflow identity commits attacker text to a branch of the repository. The CLA check stops for all pull requests, and no new signature goes into the ledger, until a maintainer edits the ledger by hand. No trading asset is affected.

**Evidence.**

- `.github/workflows/cla.yml:191`: `` `${escapeRegExp(AGREEMENT_TEXT)}\\s+I am contributing on behalf of (.+?)\\. I confirm I am authorized to bind that entity\\.`, `` The capture group accepts all characters. Line 192 sets the flag "s", so line breaks also match. Lines 198-201 reject only an empty name and the placeholder ENTITY_NAME.
- `.github/workflows/cla.yml:141`: `throw error;` `readLedger` changes only status 404 into an empty ledger (line 138). Each other error, which includes the failure of `Buffer.from` at lines 129-132 on an empty content with the encoding `none`, stops the run before `createCommitStatus` at line 401.

**Recommendation.** In `parseSignature`, limit the entity name to one line, a small length, and a safe character set. Record a signature only for a login that is in `required` for that pull request: build `required` before the `if (eventSigner)` block at line 239. Keep one entry for each login and CLA hash: replace the entry at line 250 instead of a new `push`. In `readLedger`, read the file with the raw media type or the Git blob API. Add `timeout-minutes` to the `cla-status` job.

**Verification.** One verifier examined the weakness and confirmed all cited lines, the missing length check, and the error path with a standard-library node copy of the code; a second reviewer reported the same weakness with no verdict. The verifier found that 16 comments of maximum size are sufficient (not 17) and added that the `edited` action also adds one entry for each edit; the GitHub response above 1 MB and the required-status setting are not confirmed from the repository.

<a id="sup-17"></a>
### SUP-17 · Low · The checked-in agent hooks run a script from the working tree, so a checkout of an untrusted branch runs the script of that branch on the operator workstation

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: Agent configuration (.claude/settings.json, .claude/hooks/disk-guard.sh)
- Locations: `.claude/settings.json:21`, `.claude/settings.json:32`, `.claude/settings.json:9`, `.claude/hooks/disk-guard.sh:1`, `docs/quickstart.md:78`

The shared agent settings register three hooks whose command is a script path in the working tree. A branch change in place replaces the script content, and the next hook event runs that content with the privileges of the operator, with no build or test command. This is one of several automatic execution paths after a checkout of an untrusted branch (Cargo build scripts, tests, procedural macros in an editor), so it is a defense-in-depth gap.

**Impact.** Attacker code runs on the operator workstation, which can hold SSH access to prod hosts and infrastructure credentials. The same precondition gives most of this impact through build scripts and tests without the hook.

**Evidence.**

- `.claude/settings.json:21`: `"command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/disk-guard.sh warn PostToolUse",` The hook runs a script in the working tree after each Bash call, which includes the call that does the checkout.
- `.claude/settings.json:32`: `"command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/disk-guard.sh warn UserPromptSubmit",` This entry has no matcher, so the script runs on each prompt.

**Recommendation.** Write a rule in the contributor and operations documentation before the release: review an untrusted branch from the diff (`gh pr diff`), or in a separate directory or host that has no agent session, no SSH keys, no `.env`, and no control repo. As a second control, enforce code owner review for `.claude/`, AGENTS.md, and `skills/`. Removal of the hook from `.claude/settings.json` removes the prepared path, but a branch can still bring its own settings for a new session.

**Verification.** Two verifiers examined the weakness and confirmed the code facts. One assigned low and one assigned medium; this entry uses low, because the precondition (a checkout of an untrusted branch on a workstation with prod access) already gives code execution through build and test paths. The verifiers corrected the recommendation: removal of the hook does not close the path, and the primary control is a documented review procedure. The hook behavior of the agent tool is product behavior that the repository cannot show.

<a id="sup-18"></a>
### SUP-18 · Low · The disk guard hook tells the agent to delete target/release, the directory from which services run

- Severity: Low. Status: Verified. Category: other.
- Components: Agent hook (.claude/hooks/disk-guard.sh); .claude/settings.json
- Locations: `.claude/hooks/disk-guard.sh:51`, `.claude/hooks/disk-guard.sh:28`, `.claude/hooks/disk-guard.sh:24`, `.claude/hooks/disk-guard.sh:48`, `.claude/hooks/disk-guard.sh:20`, `src/algo_trading/deployment/services.py:402`

When the local disk is almost full, the hook refuses a cargo command and tells the agent to run `rm -rf target/release`. The systemd units start each service from `<repo_path>/target/release/<binary>`, so in a checkout that runs services, a service that restarts fails until a new build is complete. The hook also matches the text of a cargo command that runs on a remote host through SSH, but it measures only the local disk, which gives a wrong refusal.

**Impact.** Processes that run continue. A recorder or strategy that restarts does not start until the release build is complete. On a control host, the deletion costs only a new build.

**Evidence.**

- `.claude/hooks/disk-guard.sh:51`: `reason="Disk guard: only ${avail_gb} GB free on the repo's disk (threshold ${block_gb} GB). A Rust build can add several GB at once and fill it. Free space first: reclaimable now: $(reclaimable). Delete what is not needed (e.g. rm -rf target/release target/debug/incremental, or cargo clean), then retry. If space cannot be freed and the build must run anyway, prefix the command with DISK_GUARD_OK=1."` The refusal reason tells the agent to delete the release directory.
- `src/algo_trading/deployment/services.py:402`: `f"ExecStart={config.repo_path}/target/release/{service.binary}",` Each generated systemd unit starts its binary from target/release.

**Recommendation.** In `.claude/hooks/disk-guard.sh`, remove `target/release` from the loop in `reclaimable` (line 28) and from the reason text (line 51). Name only `target/debug` and `target/debug/incremental`. Add a sentence to the reason text that `target/release` holds the service binaries on a prod host or a research host. Do not apply the refusal at line 48 to a command that runs cargo on a remote host, or state in the reason that the measurement is for the local disk.

**Verification.** One verifier examined the weakness and confirmed the quotes, the local-only disk measurement, and the service path. The verifier removed the claim that the agent deletes files on the remote prod host, added the wrong refusal of a remote build as a second defect, and rated the weakness between low and info.

<a id="sup-19"></a>
### SUP-19 · Low · The locked crypto-bigint version on the EVM signing path is in the range of a timing advisory

- Severity: Low. Status: Verified. Category: cryptography-signing.
- Components: EVM signer (crates/venues/src/evm/signer.rs); Cargo.lock (k256 0.13.4, elliptic-curve 0.13.8, crypto-bigint 0.5.5)
- Locations: `Cargo.lock:556`, `Cargo.lock:827`, `Cargo.toml:62`, `crates/venues/src/evm/signer.rs:49`, `crates/venues/src/evm/signer.rs:68`

The EVM signer signs transactions and typed data with k256 0.13.4, which uses crypto-bigint 0.5.5 through elliptic-curve 0.13.8. An external advisory (RUSTSEC-2026-0387, patched in 0.7.6 and later, not in the repository) reports operations that can branch on secret data, and its range includes 0.5.5 because it names no unaffected versions. No leak is shown for this version and build, so key recovery is theoretical; it also needs a local account on the prod host and a high-resolution side channel.

**Impact.** In theory, the attacker learns bits that depend on the EVM private key and recovers the key that holds funds and gas. The finding is a dependency with an open advisory on the signing path, not a demonstrated leak.

**Evidence.**

- `Cargo.lock:556`: `version = "0.5.5"` This is the locked version of crypto-bigint (package name at Cargo.lock:555).
- `crates/venues/src/evm/signer.rs:49`: `.sign_prehash_recoverable(digest)` The signer calls the k256 ECDSA signing function with the private key. Line 68 does the same for EIP-1559 transactions.

**Recommendation.** Confirm that a stable k256 release with crypto-bigint 0.7.6 or later exists, then change `k256 = "0.13"` at `Cargo.toml:62` and update `Cargo.lock`. Until then, keep accounts without privileges off prod hosts and keep strategy threads on isolated cores.

**Verification.** One verifier examined the weakness and confirmed the locked versions and the signing calls. The verifier corrected the claim of a leak: the advisory and the crate sources are external and could not be authenticated from the repository, the 0.5.5 source shows no secret-dependent branch, and a rating of info is also defensible.

<a id="sup-20"></a>
### SUP-20 · Low · The quickstart tells the reader to let an AI coding tool install production secrets and configure the execution account on the prod host

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: docs/quickstart.md (steps 3, 5, and 9)
- Locations: `docs/quickstart.md:107`, `docs/quickstart.md:78`, `docs/quickstart.md:231`, `docs/quickstart.md:234`, `docs/quickstart.md:103`, `docs/operations/live-strategies.md:165`, `control-repo-example/deploy/hosts/fal0/production-host.json:3`

The quickstart gives an AI coding tool the SSH connection to the prod host (root in the example host config) and tells the reader to ask the tool to install the service values, which include database URLs and Venue API credentials. Step 9 tells the tool to configure the execution account, which implies that the tool writes the `secrets.env` file that holds the private key. The documentation has no rule that keeps secrets out of the tool session, out of the local `.env` file that the tool can read, or out of command arguments, and no rule to review the commands that the tool runs on the prod host.

**Impact.** If the second fault occurs, database credentials, Venue API credentials, and possibly the private key can leave the control of the operator, and unwanted commands can run on the prod host. This is a documentation and process gap, not a code defect.

**Evidence.**

- `docs/quickstart.md:107`: `remote systemd services: ask your AI to install the service values in` Step 5 explicitly sends secret service values through the tool. Line 108 names `/etc/algo-mm/algo-mm.env` on prod as the destination. The same values are in the local `.env` file of the checkout (line 103).
- `docs/quickstart.md:78`: `Open the local checkout in your AI coding tool and confirm its terminal can use` Step 3 gives the tool the SSH connection to the prod host. Step 9 (lines 231-232) tells the tool to configure the execution account on prod, which needs `STRATEGY_PRIVATE_KEY` (docs/operations/live-strategies.md:165).

**Recommendation.** Change steps 5 and 9 of docs/quickstart.md. Tell the reader to write the secret files on the host personally: `secrets.env` with the `install -o algo -g algo -m 0600` command at docs/operations/users-and-permissions.md:127, and `/etc/algo-mm/algo-mm.env` as root with `install -m 0600 -o root -g root`. The service user must own `secrets.env` because the strategy process opens it; the shared env file can stay with root because systemd reads `EnvironmentFile=` before it changes to the unit user. Tell the reader to keep credentials and the private key out of the tool context, out of a local `.env` file that the tool can read, and out of command arguments. Tell the reader to give the tool an account that is not root where possible and to review each command that the tool runs on the prod host.

**Verification.** One verifier examined the weakness and confirmed it at low severity as a documentation and process gap. The verifier corrected three points: only step 5 is an explicit instruction to send secrets through the tool, the impact is conditional on a second fault, and the local `.env` file is also in reach of the tool. A second reviewer reported the same weakness and has no verdict.

**Related entries.** [DEP-03](09-deploy.md#dep-03), [DEP-07](09-deploy.md#dep-07), [SUP-10](#sup-10)

<a id="sup-21"></a>
### SUP-21 · Info · No CI job runs the Data Dashboard tests that guard its security controls

- Severity: Info. Status: Verified. Category: ci-cd.
- Components: .github/workflows/tests.yml; data-dashboard test suite
- Locations: `.github/workflows/tests.yml:17`, `data-dashboard/package.json:5`, `data-dashboard/vercel.json:2`, `data-dashboard/tests/coverage-core.test.js:364`

The only test workflow has one job, which runs the Rust and Python suites. No step runs `npm test` in data-dashboard, and the Vercel deployment has no build step, so the tests that check the generic error text, the bound `exchange` filter, and the range limits run only on a developer machine. A pull request that weakens one of these controls on the public Data Dashboard gets a green CI result.

**Impact.** A regression of the error-text, SQL-parameter, or range-limit controls can get to the public site without an automatic check. This is a missing regression check and not a direct attack.

**Evidence.**

- `.github/workflows/tests.yml:17`: `name: Rust and Python tests` The only test job. Its run steps are `cargo test --workspace --locked` (line 31) and `python -m unittest discover -s tests` (line 35). No step runs the Node tests.
- `data-dashboard/package.json:5`: `"test": "node --test tests/*.test.js",` The Data Dashboard test command exists, but no workflow calls it. data-dashboard/vercel.json:2 sets `"buildCommand": null,`, so the deployment also runs no test.

**Recommendation.** Add a job to .github/workflows/tests.yml that sets up Node, runs the locked dependency install in data-dashboard, and runs the `test` script of data-dashboard/package.json on each pull request. Make the job a required check.

**Verification.** One verifier examined the weakness and confirmed each quote and line number, the absence of a Node test step in the two workflows, and the severity info. The verifier made no correction.

<a id="sup-22"></a>
### SUP-22 · Info · The build commit stamp does not show all build inputs, and a source tree in a different repository gets the commit of that repository

- Severity: Info. Status: Verified. Category: supply-chain.
- Components: crates/build_git_commit.rs (build script of the recorders, algo_mm_bot, and the Live Viewer); scripts/deployment/build-release.sh; control-repo-example/prod/README.md (changelog template)
- Locations: `crates/build_git_commit.rs:12`, `crates/build_git_commit.rs:20`, `crates/build_git_commit.rs:31`, `scripts/deployment/build-release.sh:53`, `scripts/deployment/build-release.sh:60`, `control-repo-example/prod/README.md:98`, `docs/operations/deployment.md:316`

The build script sets the `-dirty` mark only from the git status of `crates`, `Cargo.toml`, and `Cargo.lock`. An untracked `.cargo/config.toml`, the variables `RUSTFLAGS` and `RUSTC_WRAPPER`, and the cargo registry can change the binary while the stamp stays a clean hash, and a source tree without `.git` in a directory of a different repository gets the head hash of that repository. The changelog template tells the operator to record this stamp as the commit that the process ran, so an incident analysis can name a commit that is not the code in the binary; there is no direct effect on funds or keys.

**Impact.** The `git_commit=` line in the start log and the `COMMIT` file of a staged release can name a commit that is not the code in the binary. The stamp is a label and gives no proof of the binary content. A party with this access can also replace the binaries directly.

**Evidence.**

- `crates/build_git_commit.rs:12`: `const SOURCE_PATHS: [&str; 3] = ["crates", "Cargo.toml", "Cargo.lock"];` The dirty check at line 31 uses only these paths. The repository root comes from `git rev-parse --show-toplevel` at line 20, which can be the root of a different repository.
- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The release build has no `--locked` and no check of `.cargo/config.toml` or of the compiler environment variables. The check at lines 53-54 uses the same three paths.

**Recommendation.** In `docs/operations/deployment.md` and `control-repo-example/prod/README.md`, describe the stamp as a label and not as proof. In `scripts/deployment/build-release.sh`, for `--stage`, refuse the build when a `.cargo/config.toml` exists in the checkout or a parent directory, or when `RUSTFLAGS`, `RUSTC_WRAPPER`, or `CARGO_BUILD_RUSTC_WRAPPER` is set, and add `--locked` to the `cargo build` command. In `git_commit()` in `crates/build_git_commit.rs`, return `unknown` when the top level that git returns is not the workspace root. Write the SHA-256 of each staged binary next to `COMMIT`, and compare it on the target host in `src/algo_trading/deployment/release_ship.py`.

**Verification.** One verifier examined the weakness and confirmed both cases with git in a temporary directory, at severity info. The verifier added that `--stage` refuses an untracked tree in the second case, that a path below `crates/` that `.gitignore` matches is also not shown, and that cargo also reads `config.toml` from parent directories and from `$CARGO_HOME`.

**Related entries.** [SUP-03](#sup-03)

<a id="sup-23"></a>
### SUP-23 · Info · The install instructions name two different GitHub organizations for the repository

- Severity: Info. Status: Verified. Category: supply-chain.
- Components: docs/quickstart.md; control-repo-example/AGENTS.md
- Locations: `docs/quickstart.md:34`, `control-repo-example/AGENTS.md:4`

The quickstart clone command names one GitHub organization, and the control repo example links to a different organization. The repository contains no statement of the canonical URL, so a reader after the public release cannot know which name is correct. No direct attack exists today: a repository confusion is possible only if the owners release the unused organization name, or if a person with rights in that organization creates a repository at that name.

**Impact.** No direct impact today. If a third person controls the non-canonical name in the future, a reader who follows the quickstart can clone and build code that is not the code of the owners.

**Evidence.**

- `docs/quickstart.md:34`: `git clone git@github.com:monad-exp/algo-trading.git` The only clone instruction in the docs. It names a different organization than the remote of the checkout, and it uses the SSH form.
- `control-repo-example/AGENTS.md:4`: `[algo-trading](https://github.com/monad-xyz/algo-trading) installation. It` The control repo example names the second organization.

**Recommendation.** Put the canonical repository URL in docs/quickstart.md:34 before the release, in the HTTPS form, because the SSH form needs a GitHub account with an SSH key. Use the same URL in control-repo-example/AGENTS.md:4. Keep ownership of each organization name that the docs contain.

**Verification.** Two verifiers examined the weakness. One confirmed the inconsistency at severity info, and one found the attack not decidable from the repository, because the state of the names on GitHub is not known. The verifiers removed the claim of code execution and key access, and they added that the quickstart line is the one to correct.
