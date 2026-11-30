# Keys, secrets, and signing

This file has the findings with the prefix `KEY` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [KEY-01](#key-01) | Medium | Verified | The wallet lock directory is below world-writable /run/lock, and the lock code follows symbolic links, truncates the opened file, and trusts lock files of other users |
| [KEY-02](#key-02) | Low | Verified | The Kuru Relay login signs a message that the server supplies, with no check of its content |
| [KEY-03](#key-03) | Low | Verified | The TRADE grant from kuru2_onboard has no expiry, and the repository has no revoke command |
| [KEY-04](#key-04) | Low | Verified | The secrets file loader does not check the owner or the mode of the file |
| [KEY-05](#key-05) | Low | Verified | Validation accepts a secret value in private_key_env, api_key_env, or api_secret_env, and the strategy process then prints it |
| [KEY-06](#key-06) | Low | Verified | The HelloTrade authenticate and cancelAll signatures bind no action, no network, and no deadline |
| [KEY-07](#key-07) | Low | Verified | The Lighter signing path sends the API private key and each signature nonce through an unaudited crate with variable-time arithmetic |
| [KEY-08](#key-08) | Low | Verified | The key sharing rule lets the KURU2 Relay trading key also be the funded key of a second venue |
| [KEY-09](#key-09) | Low | Verified | kuru2_onboard does not show the delegate contract, the AccountCore address, or the Kuru Relay URL before it signs, and environment variables change them |
| [KEY-10](#key-10) | Info | Verified | Private key text stays in the process environment and in config structures for the full run, and one error path can print RPC_URL |
| [KEY-11](#key-11) | Info | Verified | The Hyperliquid adapter accepts the own key of the account without a warning |
| [KEY-12](#key-12) | Info | Verified | The documentation for `direct` order entry on KURU2 leads to an owner key on the prod host |
| [KEY-13](#key-13) | Info | Verified | The Lighter message hash can contain a limb that is not canonical, so the signer refuses its own signature and the venue adapter stops |

<a id="key-01"></a>
### KEY-01 · Medium · The wallet lock directory is below world-writable /run/lock, and the lock code follows symbolic links, truncates the opened file, and trusts lock files of other users

- Severity: Medium. Status: Verified. Category: file-permissions.
- Components: Wallet lock (crates/runtime/src/wallet_lock.rs); Process lock (crates/market_data/src/process_lock.rs); Live venue startup for each venue (on-chain venues, KURU2, Perpl, Hyperliquid, Lighter, HelloTrade); Strategy unit template (docs/operations/users-and-permissions.md)
- Locations: `crates/runtime/src/wallet_lock.rs:123`, `crates/runtime/src/wallet_lock.rs:34`, `crates/runtime/src/wallet_lock.rs:132`, `crates/market_data/src/process_lock.rs:70`, `crates/market_data/src/process_lock.rs:126`, `crates/market_data/src/process_lock.rs:79`, `crates/market_data/src/process_lock.rs:100`, `docs/operations/live-strategies.md:190`

The default wallet lock directory is /run/lock/algo-mm-wallets. No deployment tool creates it, and the strategy process does not examine the owner, the mode, or the type of a directory that exists. The lock code opens the lock file without O_NOFOLLOW, and after a successful flock it sets the file length to 0 and writes a pid line. A local user who creates the directory first after a boot can thus make the strategy process destroy the content of a file of the service user, and a local user who creates a lock name first can prevent the start of a strategy.

**Attacker.** A local user without privileges on the prod host: an operator account without sudo, a different local account, or the account of a different service. An attacker who is the service user gets nothing new from this weakness.

**Preconditions.** ALGO_MM_WALLET_LOCK_DIR is not set, which is the default. /run/lock has mode 1777, as on Debian and Ubuntu, the targets of the deployment helper. The attacker acts after a boot and before the first claim: before the first live start or startup check for the directory, and before the first claim of one lock name for the startup block. /run is a tmpfs, so this window opens again after each boot. If strategy units start at boot, the attacker must win a race at boot. The attacker knows the lock name. The signer address is public, and a listing of the mode 1777 directory before a reboot shows each name.

**Attack path.**

1. After a boot, the attacker creates the directory /run/lock/algo-mm-wallets before a live strategy starts. The attacker owns the directory and sets no sticky bit.
2. The attacker makes a symbolic link in it with the name &lt;signer address>.lock (or an account name such as hyperliquid-&lt;account>.lock or lighter-&lt;index>.lock). The link points to a file that the service user can write, for example the secrets.env of a strategy. The unit file has mode 0644 and shows that path.
3. An operator starts the strategy process with --live, or runs the startup check. The process reads its key from the environment and then calls wallet_lock::claim.
4. acquire finds that the directory exists and does no owner check, no mode check, and no lstat (crates/runtime/src/wallet_lock.rs:123).
5. process_lock::try_lock opens the path with read, write, and create, and without O_NOFOLLOW (crates/market_data/src/process_lock.rs:70). The kernel follows the link, because fs.protected_symlinks applies only in a sticky world-writable directory and permits a link whose owner is the directory owner.
6. flock succeeds. record_holder sets the length of the link target to 0 and writes the line 'pid N (unit)' (crates/market_data/src/process_lock.rs:126).
7. Second path (startup block): in a directory with mode 1777, the attacker creates a regular file with a lock name that has no file since the last boot and holds an exclusive flock on it. The create-open of the strategy process fails with a permission error, the read-only fallback opens the file of the attacker (crates/market_data/src/process_lock.rs:79), flock returns EWOULDBLOCK, and startup stops with the holder text that the attacker wrote.
8. Third path (lock bypass, low): the attacker removes a lock file that the attacker owns, or a file in a directory that the attacker owns, while a strategy process holds it. A second process then locks a new file with the same name.

**Impact.** The strategy process destroys the content of a file that the service user can write and that the attacker cannot write: secrets.env, strategy.json, runtime.json, a post-trade record, or a segment. The written text is fixed, so the attacker gets no key, no code execution, and no data of its choice. The process reads the key before the claim, so the current run continues and the next start fails. The repository does not show if a second copy of the key exists, so permanent key loss is possible but not shown. A link to a path that does not exist creates a new file with the fixed text. The startup block stops a live strategy for one lock name while the attacker holds the lock, which also stops the startup cancel of resting orders, and the error message shows text of the attacker as the holder. The holder read has no size limit. The lock bypass removes only a protection against an operator error, because the attacker has no signing key.

**Evidence.**

- `crates/runtime/src/wallet_lock.rs:34`: `const DEFAULT_WALLET_LOCK_DIR: &str = "/run/lock/algo-mm-wallets";` The default lock directory is below /run/lock, which has mode 1777 on Debian and Ubuntu.
- `crates/runtime/src/wallet_lock.rs:123`: `if !dir.exists() {` This is the only check of the directory. A directory that exists gets no owner, mode, or type check.
- `crates/runtime/src/wallet_lock.rs:132`: `let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o1777));` The process sets the sticky world-writable mode only on a directory that it creates. Each local user can then create lock names in it.
- `crates/market_data/src/process_lock.rs:70`: `let (mut file, writable) = match OpenOptions::new()` Lines 71 to 75 set read, write, create, and no truncate, then open the path. There is no O_NOFOLLOW, no O_EXCL, and no fstat.
- `crates/market_data/src/process_lock.rs:126`: `file.set_len(0)?;` record_holder truncates the opened file after flock succeeds. Line 128 then writes the pid line.
- `crates/market_data/src/process_lock.rs:79`: `let file = File::open(path)` The read-only fallback on a permission error lets a file of a different user give the Held result with its own text (read without a limit at line 100).

**Existing mitigations.** When the service user or root owns the directory and it has mode 1777, fs.protected_symlinks stops the follow of a link that a different user made, and the result is a failed start. The strategy unit uses UMask=0077 (docs/operations/users-and-permissions.md:82), so a lock file that the strategy process creates has mode 0600, and the sticky bit stops its removal by other users. Thus each path works only before the first claim of a name after a boot. The lock fails closed, and the kernel releases a flock when its holder exits. The secrets are in process memory before the claim. No control applies when the attacker owns the directory, and the read-only fallback cancels the effect of fs.protected_regular for the startup block.

**Recommendation.** Let root create the lock directory: add RuntimeDirectory= to the strategy unit template in docs/operations/users-and-permissions.md, or a tmpfiles.d entry in the deployment helper, for example /run/algo-mm/wallets with the service user as owner and mode 0700 or 0750. Change DEFAULT_WALLET_LOCK_DIR in crates/runtime/src/wallet_lock.rs to that path and remove the set_permissions call with mode 0o1777. In acquire, do an lstat of the directory and refuse it if it is a link, if its owner is not root or the current user, or if other users can write to it. In process_lock::try_lock, open with O_NOFOLLOW, call fstat, and accept only a regular file that the current user owns with one link, before record_holder truncates it. For the wallet lock, remove the read-only fallback on PermissionDenied or accept it only for a file of root or the current user. Read a small fixed number of bytes of the holder record and remove control characters before the text goes into the error message.

**Verification.** Four verifiers examined two of the member findings, and all four confirmed the weakness at medium with changes; the other members report the same root cause and have no verdict. The verifiers corrected these points: the startup block is not always possible and needs a lock name with no file since the last boot, the documentation path is at line 190, the written text is fixed, permanent key loss is not shown, the service user is not a useful attacker, and the lock bypass is a low variant. No verifier did a test with two different users.

**Related entries.** [DEP-06](09-deploy.md#dep-06)

<a id="key-02"></a>
### KEY-02 · Low · The Kuru Relay login signs a message that the server supplies, with no check of its content

- Severity: Low. Status: Verified. Category: cryptography-signing.
- Components: Kuru Relay client (crates/venues/src/kuru/v2/relay.rs); kuru2_onboard
- Locations: `crates/venues/src/kuru/v2/relay.rs:217`, `crates/venues/src/kuru/v2/relay.rs:220`, `crates/venues/src/kuru/v2/relay.rs:210`, `crates/venues/src/kuru/v2/relay.rs:34`, `crates/venues/src/kuru/v2/relay.rs:234`, `crates/venues/src/kuru/v2/relay.rs:190`, `crates/venues/src/kuru/v2/relay_send.rs:198`

`RelayClient::login` signs the EIP-191 digest of the `message` text that the Relay returns, and it does not check the content, the length, or the format. A malicious or compromised Relay thus gets `personal_sign` signatures of the trading key on text that it selects, and it can repeat the login through a short `expiresAt`. The EIP-191 prefix prevents use as a transaction, an EIP-712 intent, or an EIP-7702 authorization, so the signatures have value only at a service that accepts a signed text from this address.

**Impact.** The attacker gets valid EIP-191 signatures of the trading key, and of each additional trading key, on messages of its choice. The attacker cannot place orders or move funds with them. The attacker can open a session at a service that uses a signed text challenge for this address.

**Evidence.**

- `crates/venues/src/kuru/v2/relay.rs:217`: `let message = field(&challenge, "message")?;` The text comes from the server reply. No check is between this line and the signature.
- `crates/venues/src/kuru/v2/relay.rs:220`: `.sign_digest(&personal_message_digest(message.as_bytes()))?;` The trading key signs the EIP-191 digest of the server text.

**Recommendation.** In `RelayClient::login`, check the challenge before `sign_digest`: require the format that Kuru documents (fixed prefix, this wallet address, expected chain ID, nonce), printable ASCII, and a small maximum length, and refuse all other text. In `base_url`, refuse a configured URL that is not https. Limit the login rate when `expiresAt` is in the past or inside `TOKEN_RENEW_MARGIN`.

**Verification.** One verifier confirmed each cited line and the low severity. The verifier corrected one point: the AUTHENTICATION_FAILED path gives one extra login for each submit, and the repeat signatures come from the `expiresAt` path and the idle check. The challenge format of Kuru is not in the repository.

<a id="key-03"></a>
### KEY-03 · Low · The TRADE grant from kuru2_onboard has no expiry, and the repository has no revoke command

- Severity: Low. Status: Verified. Category: key-management.
- Components: kuru2_onboard; crates/venues/src/kuru/v2/onboard.rs; docs/venues/order-entry/kuru2.md
- Locations: `crates/venues/src/kuru/v2/onboard.rs:280`, `crates/venues/src/kuru/v2/onboard.rs:260`, `crates/venues/src/kuru/v2/onboard.rs:237`, `crates/runtime/src/bin/kuru2_onboard.rs:22`, `crates/venues/src/kuru/v2/intent.rs:48`, `docs/venues/order-entry/kuru2.md:291`, `docs/architecture/kuru-relay.md:66`

kuru2_onboard signs the owner's `TRADE` grant with `expiry` 0 and has no option for a different value. The grant covers every KURU2 market for the root account and its subaccounts, so a leaked trading key stays usable until the owner revokes it. The documentation tells operators to revoke a retired key, but the repository has no revoke command and no check that a retired key lost its permission.

**Impact.** A leaked trading key can sign intents for the account with no time limit and can move value out through trades against the attacker's own orders. The key cannot withdraw. During an incident, the owner must build the revoke transaction by other means, which slows the response.

**Evidence.**

- `crates/venues/src/kuru/v2/onboard.rs:280`: `"expiry": "0",` The grant payload has a fixed expiry of 0. The signed typed data uses `uint_word(0)` in the same position (line 260), and the comment at line 237 says that the grant has no expiry.
- `docs/venues/order-entry/kuru2.md:291`: `- **Rotating a trading key**: stop the strategy, onboard the new key, revoke` The procedure needs a revocation with the owner key. The usage text at crates/runtime/src/bin/kuru2_onboard.rs:22 shows only `--secrets-env PATH [--submit]`, and no other tool in the repository revokes a grant.

**Recommendation.** Add a revoke command, for example a `--revoke` mode of kuru2_onboard, as the primary fix. The command signs the revocation with the owner key and confirms on chain that `isAuthorizedAccountSignerById` is false for the retired key. Put the command in the rotation and retirement steps of docs/venues/order-entry/kuru2.md. Offer an expiry as an option of kuru2_onboard, but do not make a finite expiry the default without a renewal procedure: each grant or revocation advances the authorization epoch of the root, and a running strategy then stops with `StaleAuthorizationEpoch` and must restart.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier changed the recommendation (the revoke command is the primary fix, and the expiry is an option only) and narrowed the scope statement to one root for each strategy. The repository does not confirm that the venue contract reads expiry 0 as no expiry; the code comment and the documentation state that intent. A text search for `revok` by the writer of this entry also returned lines from a `security-review` directory in the checkout. The writer of this entry did not open those files and did not use them.

<a id="key-04"></a>
### KEY-04 · Low · The secrets file loader does not check the owner or the mode of the file

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: Secrets file loader (crates/runtime/src/secrets_env.rs); algo_mm_bot (crates/runtime/src/bin/algo_mm_bot.rs); kuru2_onboard (crates/runtime/src/bin/kuru2_onboard.rs)
- Locations: `crates/runtime/src/secrets_env.rs:13`, `crates/runtime/src/bin/algo_mm_bot.rs:180`, `crates/runtime/src/bin/kuru2_onboard.rs:50`, `docs/operations/users-and-permissions.md:54`, `docs/operations/live-strategies.md:152`, `docs/venues/order-entry/kuru2.md:278`

`secrets_env::load` gives the path to `dotenvy::from_path_override` and reads no file metadata. Thus `algo_mm_bot` and `kuru2_onboard` accept a secrets file that group or other users can read, or that a different user owns, and they give no warning. The documents specify owner and mode `0600` for `secrets.env`, but no code enforces the rule, and the onboarding instructions give no mode for the env file that holds the owner key.

**Impact.** A file mode error stays silent. A local reader gets the strategy private key and the RPC URL with its provider key. For the onboarding env file, the reader also gets the owner key, which controls the funds of the account.

**Evidence.**

- `crates/runtime/src/secrets_env.rs:13`: `dotenvy::from_path_override(path).map_err(|error| describe(path, error))` The loader function body is this one call. It does no check of the file type, the owner, or the mode.
- `docs/operations/users-and-permissions.md:54`: `` | `secrets.env` | `algo:algo` | `0600` | Private key and RPC URL. Never group-readable. | `` The rule is in the documents only. The check is a manual `stat` command (docs/operations/users-and-permissions.md:139).

**Recommendation.** In `secrets_env::load` (crates/runtime/src/secrets_env.rs:12), open the file and read the metadata of the open file before the parse. Return an error if the file is not a regular file, if the mode has a group or other permission bit (`mode & 0o077 != 0`), or if the owner is not the effective user or root. OpenSSH does the same for private key files. This one change protects `algo_mm_bot` and `kuru2_onboard`. In docs/venues/order-entry/kuru2.md (Onboarding, step 2), give mode 0600 for the env file and tell the operator to remove the file after use.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier added one mitigation: the 0750 mode of the strategy directory limits the readers of a loose `secrets.env` to the service group. Three other reports describe the same weakness and have no verdict; the writer of this entry checked their statements about the loader and the documents in the code.

<a id="key-05"></a>
### KEY-05 · Low · Validation accepts a secret value in private_key_env, api_key_env, or api_secret_env, and the strategy process then prints it

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: Venue config validation (crates/config/src/validation.rs); Key load (crates/venues/src/strategy_key.rs); algo_mm_bot
- Locations: `crates/config/src/validation.rs:1007`, `crates/config/src/validation.rs:1375`, `crates/venues/src/strategy_key.rs:27`, `crates/runtime/src/bin/algo_mm_bot.rs:113`, `crates/runtime/src/onchain.rs:37`, `crates/runtime/src/perpl.rs:177`, `crates/runtime/src/perpl.rs:178`, `crates/config/src/validation.rs:1054`

`validate_private_key_env` and `is_env_name` examine only the character set of the configured name and set no length limit. A key value that an operator pastes there in error passes validation when it has only letters, digits, and underscores and its first character is not a digit (a 64-digit hex key without the 0x prefix passes in 6 of 16 cases). The secret then stays in a runtime config with mode 0640, and `strategy_key::from_env_named` puts it in a startup error that the strategy process prints to stderr and the journal keeps.

**Impact.** A private key or an API secret is in the service log and in a config file that the service group can read. The attacker needs read access to the journal or to the config.

**Evidence.**

- `crates/config/src/validation.rs:1009`: `&& name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');` The check is a character-set check only. There is no length limit and no test for key material. `is_env_name` at line 1375 applies the same rule to `api_key_env` and `api_secret_env`.
- `crates/venues/src/strategy_key.rs:27`: `format!("{name} is not set; put this strategy's own key in its --secrets-env file")` The error contains the configured name. crates/runtime/src/bin/algo_mm_bot.rs:113 prints the error with `eprintln!`.

**Recommendation.** In `validate_private_key_env` and `is_env_name` (crates/config/src/validation.rs), refuse a value that looks like key material: 64 or more hex digits, or a length above a small limit such as 64 characters. Keep the configured value out of the error text for this refusal. In `strategy_key::from_env_named`, do not print a name that fails the same test.

**Verification.** One verifier examined the weakness and confirmed it at low severity. The verifier removed crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:519 as a leak location, because the process stops first with the error from strategy_key.rs:27, and added the load points crates/runtime/src/perpl.rs:177 and 178 for the API key and API secret.

<a id="key-06"></a>
### KEY-06 · Low · The HelloTrade authenticate and cancelAll signatures bind no action, no network, and no deadline

- Severity: Low. Status: Verified. Category: cryptography-signing.
- Components: HelloTrade signer (crates/venues/src/hellotrade/signing.rs); HelloTrade order entry documentation
- Locations: `crates/venues/src/hellotrade/signing.rs:129`, `crates/venues/src/hellotrade/signing.rs:141`, `crates/venues/src/hellotrade/orders.rs:339`, `crates/venues/src/hellotrade/orders/cancel.rs:94`, `crates/venues/src/hellotrade/mod.rs:34`, `crates/venues/src/hellotrade/mod.rs:53`

`HelloTradeSigner::simple` signs only the text `{account}:{nonce}` with EIP-191, and `authenticate` and `cancelAll` use this one signature form. The request type, the scope, the instrument, the deadline, and the network are not in the signed text. If an operator uses one wallet key on testnet (staging) and on mainnet, the party that receives a staging signature can possibly send it to mainnet as `authenticate` or as `cancelAll`; the result depends on venue nonce rules that the repository does not show.

**Impact.** The attacker opens an authenticated mainnet session for the wallet and reads its private order and fill data, or cancels all resting orders of the wallet. The attacker cannot place orders, because orders need an EIP-712 signature over the vault domain with the chain ID.

**Evidence.**

- `crates/venues/src/hellotrade/signing.rs:129`: `let message = format!("{}:{nonce}", self.account_hex());` This is the full signed text. The deadline is only a payload word at line 141.
- `crates/venues/src/hellotrade/orders/cancel.rs:94`: `let signature = self.signer.simple(` `cancelAll` uses the same signature form as `authenticate` (crates/venues/src/hellotrade/orders.rs:339). The type, scope, and instrument are outside the signature.

**Recommendation.** State in docs/venues/order-entry/hellotrade.md, at the `network` option, that a wallet private key for testnet must never be a key for mainnet. Report the missing binding to the venue and ask for a signed text that includes the action, the deadline, and the network.

**Verification.** One verifier confirmed the code facts and the low severity with no correction. The replay itself is not confirmed, because the nonce rules of the venue are not in the repository.

<a id="key-07"></a>
### KEY-07 · Low · The Lighter signing path sends the API private key and each signature nonce through an unaudited crate with variable-time arithmetic

- Severity: Low. Status: Verified. Category: cryptography-signing.
- Components: Lighter order signing (crates/venues/src/lighter/signing.rs); Dependencies goldilocks-crypto 0.1.2 and poseidon-hash 0.1.4
- Locations: `crates/venues/src/lighter/signing.rs:148`, `crates/venues/src/lighter/signing.rs:154`, `crates/venues/src/lighter/signing.rs:201`, `Cargo.toml:59`, `Cargo.toml:60`, `Cargo.toml:66`, `crates/venues/src/lighter/live.rs:455`

The Lighter signer multiplies the secret nonce by the generator with a crate whose README says that it is not audited. The verifiers read the pinned crate source: the multiplication skips leading zero digits of the scalar, so the signing time shows when a nonce is short, and approximately 3 % of nonces are short. A party that has the timing and the signatures of the same transactions can try a lattice attack on the trade-only API private key, but the repository does not write signatures to local files and no exploit is demonstrated.

**Impact.** A successful attack gives the Lighter API private key. The key can trade for the account but cannot withdraw. The attack needs two positions together and a noisy measurement, so the direct risk is small.

**Evidence.**

- `crates/venues/src/lighter/signing.rs:148`: `let commitment = Point::generator().mul(&scalar).encode().to_bytes_le();` The secret nonce goes to the variable-time scalar multiplication of the crate. Line 154 calls sign_hashed_message, which does the multiplication again.
- `Cargo.toml:59`: `# Pinned exactly: signing code is reviewed against these versions.` The comment claims a review. The README of each pinned crate says that the crate is not audited, and the repository holds no record of the review.

**Recommendation.** Replace the nonce multiplication in `LighterSigner::sign_with_fresh_bytes` with a constant-time multiplication that has a fixed loop count and a masked table lookup, or keep a reviewed copy of that arithmetic in the repository. Make the nonce reduction at crates/venues/src/lighter/signing.rs:201 constant-time. Record the review that Cargo.toml:59 claims, or correct the comment. Add `ProtectProc=invisible` to the strategy unit template, and restrict each Lighter API key to its markets.

**Verification.** Two verifiers confirmed the code facts against the crate archives, whose checksums equal the lockfile. One gave low and one gave medium; this entry uses low, because the attacker needs the timing and the signatures together and the repository cannot show that a local user gets the signatures. They removed the malicious venue as a timing attacker and added the nonce reduction with num-bigint and the group-readable send timing in the post-trade records as possible timing sources.

<a id="key-08"></a>
### KEY-08 · Low · The key sharing rule lets the KURU2 Relay trading key also be the funded key of a second venue

- Severity: Low. Status: Verified. Category: key-management.
- Components: KeyUse rule (crates/config/src/lib.rs); Config validation (crates/config/src/validation.rs); Multi-venue documentation (docs/operations/live-strategies.md)
- Locations: `crates/config/src/lib.rs:203`, `crates/config/src/lib.rs:357`, `crates/config/src/validation.rs:1024`, `crates/runtime/src/bin/algo_mm_bot/multi_venue.rs:503`, `docs/operations/live-strategies.md:220`, `docs/venues/order-entry/kuru2.md:259`, `crates/venues/src/kuru/v2/onboard.rs:9`

`KeyUse::can_share` accepts one `RelayIntents` venue and one `AccountNonce` venue on one key, and the documented multi-venue example uses one key as the KURU2 trading key and as the owner of a Perpl account. The KURU2 page and the onboarding code state that the trading key holds no funds and no gas, so the example removes this isolation property. The trading key is an EOA delegated with EIP-7702 to third-party wallet code, so a fault in or a change of that code can then reach the collateral and the gas of the second venue.

**Impact.** A fault in the delegated wallet code, or a theft of the trading key, affects the collateral and the gas of the second venue, not only TRADE rights at KURU2. No direct attack follows from the repository code.

**Evidence.**

- `docs/operations/live-strategies.md:220`: `` `STRATEGY_PRIVATE_KEY`: the key is the KURU2 account's trading key and owns `` The documented example makes the delegated trading key the owner of a funded account at a second venue (the sentence continues on line 221).
- `docs/venues/order-entry/kuru2.md:259`: `only and holds no funds and no MON.` The KURU2 page states the isolation property that the shared-key example contradicts.

**Recommendation.** In `KeyUse::can_share`, refuse a key that has a `RelayIntents` use and an `AccountNonce` use together, or require an explicit opt-in in the config. Change the example in docs/operations/live-strategies.md to two keys with `private_key_env` on one venue. State in the documents that a delegated trading key must hold no funds and must own no account at a different venue.

**Verification.** One verifier confirmed the rule, the documents, and the low severity. The verifier removed the path through a Relay login signature, because an EIP-191 signature cannot move collateral or gas, and kept only the path through the delegate contract, which the repository cannot assess.

<a id="key-09"></a>
### KEY-09 · Low · kuru2_onboard does not show the delegate contract, the AccountCore address, or the Kuru Relay URL before it signs, and environment variables change them

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: kuru2_onboard (crates/runtime/src/bin/kuru2_onboard.rs); Kuru onboarding (crates/venues/src/kuru/v2/onboard.rs); Kuru deployment addresses (crates/venues/src/kuru/v2/wallet.rs); Kuru Relay client (crates/venues/src/kuru/v2/relay.rs)
- Locations: `crates/runtime/src/bin/kuru2_onboard.rs:88`, `crates/venues/src/kuru/v2/wallet.rs:39`, `crates/venues/src/kuru/v2/wallet.rs:50`, `crates/venues/src/kuru/v2/onboard.rs:87`, `crates/venues/src/kuru/v2/onboard.rs:36`, `crates/venues/src/kuru/v2/onboard.rs:172`, `crates/venues/src/kuru/v2/onboard.rs:193`, `docs/venues/order-entry/kuru2.md:288`

`KURU_TRADING_WALLET_DELEGATE`, `KURU_ACCOUNT_CORE`, and `KURU_RELAY_URL` replace the built-in delegate address, AccountCore address, and Kuru Relay URL, also on the two known chains. The plan that `kuru2_onboard` prints before `--submit` shows only the chain, the owner, the account, and the trading wallet, so the operator cannot see a replaced value before the owner key and the trading key sign. The check after the receipt compares the delegation with the same replaced address, so it accepts a hostile delegate.

**Impact.** With `--submit`, the trading key signs an EIP-7702 authorization for the delegate address from the variable, and the owner key signs the `TRADE` grant for that trading key. The tool sends them to the URL from the variable. A URL from the variable also receives a `personal_sign` signature of a message that the endpoint selects, made with the trading key (crates/venues/src/kuru/v2/relay.rs:217). The effect of a hostile delegate on the account funds depends on the venue contracts, which are not in the repository.

**Evidence.**

- `crates/runtime/src/bin/kuru2_onboard.rs:88`: `"chain {}\nowner {} (account {})\ntrading wallet {}\nto do: {todo}",` The plan text has no delegate address, no AccountCore address, and no Relay URL. `OnboardPlan` has no field for them (crates/venues/src/kuru/v2/onboard.rs:36).
- `crates/venues/src/kuru/v2/wallet.rs:39`: `let configured = env::var(name).ok().filter(|value| !value.trim().is_empty());` The environment value has priority over the built-in address for each chain (crates/venues/src/kuru/v2/wallet.rs:40). The Relay URL comes from `KURU_RELAY_URL` in the same manner (crates/venues/src/kuru/v2/onboard.rs:87).

**Recommendation.** Add the Relay URL, the AccountCore address, and the delegate address to `OnboardPlan` (crates/venues/src/kuru/v2/onboard.rs:36) and print them in `describe` (crates/runtime/src/bin/kuru2_onboard.rs:81). Mark each value that is not the built-in default. In `Deployment::for_chain` and in `Onboarding::new`, refuse an override on chains 143 and 10143 unless the operator gives an explicit command-line flag to `kuru2_onboard`. As a further step, support an owner signature from a hardware wallet or an offline step, so that the owner key and the trading key are not in one env file.

**Verification.** One verifier examined the weakness and confirmed it with changes at severity low. The verifier removed the claim that the check after the receipt reports a wrong delegate, limited the path that matters to the delegate variable (with the Relay URL variable where necessary), added the `personal_sign` exposure, and stated that the on-chain effect of a hostile delegate is not confirmed from the repository.

**Related entries.** [CHN-17](04-chain.md#chn-17)

<a id="key-10"></a>
### KEY-10 · Info · Private key text stays in the process environment and in config structures for the full run, and one error path can print RPC_URL

- Severity: Info. Status: Verified. Category: key-management.
- Components: crates/runtime (secrets_env, OnchainSecrets); crates/venues (RpcTransportConfig, EvmLocalSigner, PerplApiConfig, LighterSigner, evm/fees.rs)
- Locations: `crates/venues/src/evm/fees.rs:184`, `crates/venues/src/evm/transport.rs:121`, `crates/venues/src/evm/transport.rs:195`, `crates/venues/src/evm/signer.rs:18`, `crates/runtime/src/secrets_env.rs:13`, `crates/venues/src/perpl/forward/socket.rs:44`, `crates/venues/src/lighter/signing.rs:109`, `crates/runtime/src/onchain.rs:26`

The strategy process loads the secrets file into its environment and keeps the private key as hex text in config structures for the full run. `RpcTransport` keeps `private_key_hex` after it builds the signer, and `EvmLocalSigner::from_private_key_hex` drops the decoded key bytes without zeroize. `fees::process_env` formats a `VarError` whose text includes the value, so an `RPC_URL` value that is not UTF-8 can go to stderr with a provider key. There is no remote attack: memory access needs the service user or root, and that position can read the secrets file directly.

**Impact.** The process holds more copies of key material than necessary, so a core dump or a memory disclosure defect gives the key. There is a small chance that an RPC provider key goes to the journal.

**Evidence.**

- `crates/venues/src/evm/transport.rs:195`: `config: RpcTransportConfig,` `RpcTransport` keeps the config, which holds `private_key_hex` (line 121), for its full life. After the signer is built at line 250, the hex text has no later use.
- `crates/venues/src/evm/fees.rs:184`: `Err(error) => Err(EvmError::new(format!("{name} is not valid UTF-8: {error}"))),` The Display text of `VarError::NotUnicode` includes the value. This lookup reads `RPC_URL`.

**Recommendation.** Do these steps in this order. (1) In `process_env` in crates/venues/src/evm/fees.rs, replace the `VarError` text with a fixed message. (2) Drop or zeroize `private_key_hex` after `RpcTransport` builds the signer (crates/venues/src/evm/transport.rs:250). (3) Zeroize the decoded bytes in `EvmLocalSigner::from_private_key_hex` (crates/venues/src/evm/signer.rs:18) and the scalar copies in `LighterSigner::new`. (4) Keep a parsed API key in `PerplApiConfig` and not `api_secret_hex`. (5) Set `LimitCORE=0` on the generated strategy units. Removal of the variables from the environment has small value: the C library does not erase the bytes, and `std::env::remove_var` is unsafe in a process with more than one thread.

**Verification.** One verifier examined one member and confirmed each quote and the severity info; the second member reports the same weakness and has no verdict. The verifier corrected the mitigation statement about Debug output, added a precondition for the log path, and put the fix of the error text before the removal of environment variables. The verifier did not confirm from source that dotenvy and systemd refuse values that are not UTF-8.

<a id="key-11"></a>
### KEY-11 · Info · The Hyperliquid adapter accepts the own key of the account without a warning

- Severity: Info. Status: Verified. Category: key-management.
- Components: crates/runtime/src/hyperliquid.rs; crates/venues/src/hyperliquid/live.rs; docs/venues/order-entry/hyperliquid.md
- Locations: `crates/runtime/src/hyperliquid.rs:55`, `crates/runtime/src/hyperliquid.rs:86`, `crates/venues/src/hyperliquid/live.rs:79`, `crates/venues/src/hyperliquid/live.rs:67`, `docs/venues/order-entry/hyperliquid.md:7`, `docs/venues/order-entry/hyperliquid.md:208`

When the config has no `account_address`, `hyperliquid_account` uses the address of the signing key as the account, and the bot prints no warning. The documentation tells the operator to sign with an API wallet, which can trade but not withdraw, but the code does not enforce or flag the other setup. A compromise of the prod host then gives a key that can withdraw, not only trade. The key text also stays in the process environment and in a `String` in `HyperliquidLiveConfig` that nothing erases, which has small extra value to an attacker who can already read the secrets file.

**Impact.** A compromise of the prod host has a larger effect: the stolen key can withdraw the funds of the account. With an API wallet, the same compromise gives trading rights only, which can still lose funds through bad trades.

**Evidence.**

- `crates/runtime/src/hyperliquid.rs:55`: `.unwrap_or(key_address)` With no `account_address`, the account is the address of the signing key. No warning follows at the call in line 86.
- `docs/venues/order-entry/hyperliquid.md:7`: `- **Sign with an API wallet, not the account's own key.** Approve a fresh API` The control is a documentation statement only.

**Recommendation.** In `build_hyperliquid_live_venue` (crates/runtime/src/hyperliquid.rs), print a warning at startup, or require an explicit config flag, when `account_address` is not set and the signer address is thus the account. In docs/venues/order-entry/hyperliquid.md, say that a stolen API wallet key can still lose funds through trades. As a second priority, zeroize `private_key_hex` after `HyperliquidSigner::new`.

**Verification.** One verifier examined the weakness and confirmed it at severity info with no corrections. The verifier noted that the missing warning is the real point and that the erase step gives small value, because the signing key must stay in memory and the service account can read the secrets file.

<a id="key-12"></a>
### KEY-12 · Info · The documentation for `direct` order entry on KURU2 leads to an owner key on the prod host

- Severity: Info. Status: Verified. Category: key-management.
- Components: docs/venues/order-entry/kuru2.md; crates/venues/src/kuru/v2/startup.rs (fetch_kuru2_params)
- Locations: `crates/venues/src/kuru/v2/startup.rs:78`, `docs/venues/order-entry/kuru2.md:175`, `docs/venues/order-entry/kuru2.md:196`, `docs/venues/order-entry/kuru2.md:249`, `docs/venues/order-entry/kuru2.md:254`

With `direct` order entry and no `account_id`, `fetch_kuru2_params` trades the root account of the signer, so the signing key in the secrets file on the prod host is the owner key of the account. The documentation gives the split between owner key and trading key for Relay only, and gives no instruction to use a TRADE-only key with `direct`. A compromise of the prod host then gives the right to withdraw the funds of the account, not only the right to trade.

**Impact.** A compromise of the prod host gives the right to withdraw, not only the right to trade. This is a documentation gap that makes a host compromise worse. There is no direct attack.

**Evidence.**

- `crates/venues/src/kuru/v2/startup.rs:78`: `None if root_of_signer != 0 => root_of_signer as u64,` With no configured account, the bot trades the root account of the signer, so the signer is the owner.
- `docs/venues/order-entry/kuru2.md:175`: `` - With `direct` it defaults to the signer's own root account. `` The documentation states the default and gives no warning. The owner key guidance at lines 249-255 applies to Relay only.

**Recommendation.** In docs/venues/order-entry/kuru2.md, document `direct` order entry with a trading key that has only the TRADE permission and with `account_id` set to the root account of the owner. In `fetch_kuru2_params` (crates/venues/src/kuru/v2/startup.rs), print a warning at startup when the account comes from the root account of the signer, because the signer is then the owner of the account that it trades.

**Verification.** One verifier examined the weakness and confirmed it at severity info with no corrections. The verifier noted that the config block in the Gas section is a gas fragment and not a full `direct` example, so the entry uses the statement of the default and the Relay-only key guidance as the evidence.

<a id="key-13"></a>
### KEY-13 · Info · The Lighter message hash can contain a limb that is not canonical, so the signer refuses its own signature and the venue adapter stops

- Severity: Info. Status: Verified. Category: cryptography-signing.
- Components: Lighter transaction hash (crates/venues/src/lighter/tx.rs); Lighter signer (crates/venues/src/lighter/signing.rs); Lighter order entry session (crates/venues/src/lighter/live.rs); poseidon-hash 0.1.4 and goldilocks-crypto 0.1.2 (pinned dependencies)
- Locations: `crates/venues/src/lighter/tx.rs:143`, `crates/venues/src/lighter/tx.rs:157`, `crates/venues/src/lighter/tx.rs:267`, `crates/venues/src/lighter/signing.rs:161`, `crates/venues/src/lighter/tx.rs:221`, `crates/venues/src/lighter/live.rs:442`, `Cargo.toml:66`, `Cargo.lock:1548`

`Tx::message_hash` and `auth_message_hash` write the Poseidon2 hash with `Fp5Element::to_bytes_le` of the pinned poseidon-hash crate, which writes the raw limb value, and a raw limb can be equal to or larger than the Goldilocks modulus. The sign function of goldilocks-crypto accepts such a message, but its verify function refuses it, so the self-check in `LighterSigner::sign_with_fresh_bytes` fails and the Lighter venue adapter stops with a false signature error. The condition occurs by chance for approximately 1.2e-9 of the signatures (approximately one false stop in 2 to 3 years at 1,000,000 signatures each day), no party can select the hash, no key material leaks, and no bad signature goes to the venue.

**Impact.** The Lighter venue adapter ends its session as fatal and the strategy stops with the error `a Lighter signature failed to verify; refusing to send it`. On the fatal stop, the adapter signs a new cancel-all with a new nonce and a new time, so the open orders are cancelled in almost all cases. The same fault can occur when the session signs an auth token. The fault is a reliability defect in the signing path, not an attack.

**Evidence.**

- `crates/venues/src/lighter/tx.rs:143`: `return tx_hash.to_bytes_le();` The message hash bytes come from `Fp5Element::to_bytes_le`, which writes raw limbs. Lines 157 and 267 use the same call for the hash with attributes and for the auth token hash.
- `crates/venues/src/lighter/signing.rs:161`: `if !verify(&self.public, message, &signature) {` The signer verifies each signature before it returns it. The verify function of the crate refuses a message limb that is not canonical, so line 162 returns the error and `take_batch` makes it `SessionEnd::Fatal` at crates/venues/src/lighter/live.rs:442.

**Recommendation.** In `Tx::message_hash` (crates/venues/src/lighter/tx.rs:143 and 157) and `auth_message_hash` (crates/venues/src/lighter/tx.rs:267), write each of the 5 limbs with `Goldilocks::to_canonical_u64()` as little-endian bytes. Do not use `Fp5Element::to_bytes_le` for these hashes. Add a test in crates/venues/src/lighter/signing.rs that signs a message with a limb value of p or larger, because the test helper at signing.rs:238 uses only small limbs. As optional hardening, write the public key and commitment bytes at signing.rs:110 and signing.rs:148 in the same canonical form. Report the fault to the maintainer of the poseidon-hash crate.

**Verification.** One verifier examined the weakness, read the two crate archives (the checksums agree with Cargo.lock), and confirmed it at severity info. The verifier corrected these points: no `SignedTx` with a wrong hash exists, the code that makes the error fatal is in live.rs and not in the doc comment of orders.rs, the cancel-all after the stop is independent, and the auth token path is also affected. The writer of this entry confirmed each repository line, but did not read the crate source, which is not in the checkout.
