# Strategy control and the Live Viewer

This file has the findings with the prefix `CTL` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [CTL-01](#ctl-01) | Medium | Verified | Control commands can set the drawdown limits to off with no bound, and the change leaves no durable record |
| [CTL-02](#ctl-02) | Medium | Verified | Strategy control is on by default in the viewer server, and the services config has no key for a read-only viewer or a loopback-only bind address |
| [CTL-03](#ctl-03) | Medium | Verified | The LiveViewer document gives a manual run command that binds the viewer server to all interfaces |
| [CTL-04](#ctl-04) | Medium | Verified | The viewer server has no authentication: each caller of the HTTP port reads strategy data and sends strategy control requests |
| [CTL-05](#ctl-05) | Medium | Verified | The viewer server accepts each Host value, which permits a DNS rebinding attack on strategy data and strategy control |
| [CTL-06](#ctl-06) | Low | Verified | A control reply can say rejected for a command that the strategy process applies |
| [CTL-07](#ctl-07) | Low | Verified | Different strategy IDs can map to the same NATS subjects, and a control request does not name its Strategy |
| [CTL-08](#ctl-08) | Low | Verified | Each allowed browser origin gets strategy control, also the viewer web app that needs read access only |
| [CTL-09](#ctl-09) | Low | Verified | The Live Viewer HTTP server has no limits for connections, request line size, or read time, and the process exits when accept fails |
| [CTL-10](#ctl-10) | Low | Verified | The Live Viewer page stores an unchecked control reply and writes one of its fields into HTML with no escape |
| [CTL-11](#ctl-11) | Low | Verified | The viewer server does not bind a status or log payload to the subject or the sender of its message |
| [CTL-12](#ctl-12) | Low | Verified | The viewer server state has no bounds for strategy data from NATS |
| [CTL-13](#ctl-13) | Low | Verified | A number that is not finite in a status snapshot makes the Live Viewer server drop each status of that Strategy |
| [CTL-14](#ctl-14) | Low | Verified | The Live Viewer page has no frame protection and no Content-Security-Policy, and its control buttons act with no confirmation (clickjacking) |
| [CTL-15](#ctl-15) | Low | Verified | The viewer server sends control requests to a subject from a status message, and NatsClient does not validate the publish subject |
| [CTL-16](#ctl-16) | Info | Verified | An empty drawdown field goes to the strategy process as 0, which disables the limit, and no control asks for confirmation |
| [CTL-17](#ctl-17) | Info | Verified | The control listener publishes its response on any reply subject that a request names |

<a id="ctl-01"></a>
### CTL-01 · Medium · Control commands can set the drawdown limits to off with no bound, and the change leaves no durable record

- Severity: Medium. Status: Verified. Category: risk-control-bypass.
- Components: Strategy control in the strategy process (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs); Drawdown limit logic (crates/strategy/src/state.rs); Mode change log (crates/runtime/src/bin/algo_mm_bot.rs)
- Locations: `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:213`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:221`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:205`, `crates/strategy/src/state.rs:383`, `crates/strategy/src/state.rs:191`, `crates/runtime/src/bin/algo_mm_bot.rs:1929`, `crates/runtime/src/bin/algo_mm_bot/live.rs:470`

The strategy process accepts a set_drawdown_params command with the value 0 or with each large finite value. It does not compare the values with the configured limits. A value of 0 sets the drawdown limit to off, and a reset_high_water_mark command sets the drawdown to zero at the current loss. The strategy log records only a mode change, thus the new drawdown values, the high-water mark reset, and the sender of a command get no durable record.

**Attacker.** A party that can already send a control command. This is a local process that can publish on the control subject of the strategy on NATS, or a party that can call POST /strategy-control on the viewer server. This weakness is not an entry point. It makes the impact of each control access weakness larger.

**Preconditions.** The attacker can publish on the control subject of the strategy or can reach the viewer server without --read-only. The strategy process does not authenticate control requests itself. The strategy process is online. For reset_high_water_mark, the strategy process has a valid PnL mark.

**Attack path.**

1. The attacker sends the command set_drawdown_params with drawdown_reduce 0 and drawdown_shutdown 0.
2. validate_drawdown_params refuses only a value that is not finite or is below zero, thus it accepts 0.
3. apply_control_command writes the two values to drawdown_params and does not compare them with the configured limits.
4. threshold_enabled returns false for 0, thus the PnL mark logic never sets Stopped or ReducePosition for a drawdown.
5. As an alternative, the attacker sends reset_high_water_mark. The high-water mark becomes the current PnL, thus the drawdown is zero at the current loss.
6. If a drawdown stop is active, the attacker then sends set_mode Normal. Without the first command, the next PnL mark sets Stopped again.
7. For a stop from the submit-reject policy or the rate-limit backoff, set_mode Normal alone is sufficient, because no latch holds the stop.
8. The strategy log gets a line only for the mode change, with the fixed reason text. No record contains the drawdown values, the high-water mark reset, or the sender.

**Impact.** The strategy trades without its loss limit until a restart restores the configured values. The attacker cannot make the strategy send specific orders, and the position limits and the order guardrails stay in force, thus the loss has a bound. An operator cannot find from the strategy log when the limits changed or who changed them. A set_drawdown_params or reset_high_water_mark command that causes no order action leaves no durable record.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490`: `if !value.is_finite() || value < 0.0 {` The only value check. It accepts 0 and each large finite value.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:213`: `engine.strategy.state.drawdown_params.drawdown_reduce = *drawdown_reduce;` The command value replaces the limit. No code compares it with the configured limit.
- `crates/strategy/src/state.rs:383`: `fn threshold_enabled(value: f64) -> bool {` The body at line 384 is value > 0.0, thus a limit of 0 is off.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:221`: `engine.strategy.state.high_water_mark = metrics.pnl;` The reset sets the drawdown to zero at the current loss.
- `crates/runtime/src/bin/algo_mm_bot.rs:1929`: `let changes = engine.take_mode_changes();` The log function reads mode changes only. A drawdown change or a high-water mark reset gets no log line.
- `docs/architecture/prod-strategy-architecture.md:562`: `- The strategy process does not authenticate control requests itself; who` The strategy process relies on the NATS server permissions for control access.

**Existing mitigations.** The drawdown values must be finite and not negative, and drawdown_reduce must not be larger than drawdown_shutdown when the two are on. A command can set only Normal, ReducePosition, or Stopped. A mode change from a command gets a log line with the reason "set by control command". The control cycle has the trigger type manual_control in the action records. The status snapshot shows the current drawdown values and the high-water mark, but it is not a durable record. A restart restores the configured values. The documents say that a raised limit through a control command is an intended operator function.

**Recommendation.** First, write each accepted control command to stdout and to the strategy log in drain_controls (crates/runtime/src/bin/algo_mm_bot/live.rs): the command, the old and new values, the time, and the result. Then change validate_drawdown_params to refuse 0 when the strategy config sets a limit, and to refuse a value above a configured maximum unless the strategy config permits it. Add a sender identity to the control request and record it. In crates/live_viewer/src/ui/viewer.js, refuse an empty drawdown field, because Number("") is 0 and an operator error then sets the limit to off.

**Verification.** Two verifiers examined the weakness and confirmed it with changes at severity medium. They corrected three points: set_mode Normal alone does not keep a drawdown stop cleared, a mode change does get a log line, and the weakness needs a separate control access. They also classified the empty field in the viewer page as an operator error path, not an attacker path.

**Related entries.** [BUS-02](01-bus.md#bus-02), [CTL-04](#ctl-04), [CTL-16](#ctl-16)

<a id="ctl-02"></a>
### CTL-02 · Medium · Strategy control is on by default in the viewer server, and the services config has no key for a read-only viewer or a loopback-only bind address

- Severity: Medium. Status: Verified. Category: configuration-default.
- Components: viewer server config (crates/live_viewer/src/config.rs); LiveViewer unit generation (src/algo_trading/deployment/services.py); example services config (control-repo-example)
- Locations: `src/algo_trading/deployment/services.py:449`, `crates/live_viewer/src/config.rs:78`, `crates/live_viewer/src/config.rs:118`, `src/algo_trading/deployment/services.py:90`, `src/algo_trading/deployment/services.py:324`, `src/algo_trading/deployment/services.py:715`, `src/algo_trading/deployment/staging.py:184`, `control-repo-example/deploy/hosts/fal0/production-services.json:29`

The viewer server starts with strategy control on. Only the `--read-only` argument sets it off, and no environment variable does. The generated LiveViewer unit starts the binary with no arguments, and `viewer_service` has no read-only key, so each generated viewer accepts control requests. The generator also accepts each bind address that has a colon, and the `generate` command does not run the validation.

**Attacker.** A local user without privileges, or a compromised service account, on a prod host. A party with network access to the viewer port, if the operator sets a bind address that is not loopback.

**Preconditions.** `viewer_service.enabled` is true. The example services config sets it. The attacker can connect to the bind address. The default is 127.0.0.1:8787. In the default deployment, the generated NATS config has no authorization (src/algo_trading/deployment/nats_server.py:14), so a local user on the prod host can send the same control requests directly to NATS on 127.0.0.1:4222. The generated viewer unit gives new access in two states: NATS authorization is on and the viewer identity has the control publish permission (docs/operations/nats-server.md:158), or the bind address is not loopback.

**Attack path.**

1. `viewer_unit` writes `ExecStart=<repo>/target/release/live_viewer` with no arguments (src/algo_trading/deployment/services.py:449).
2. The `ViewerService` dataclass has no read-only field (services.py:90-99), and `_viewer_service_from_dict` reads no such key (services.py:807-827).
3. The binary starts with `read_only: false` (crates/live_viewer/src/config.rs:78). Only `--read-only` changes it (config.rs:118-119). The environment variables that `from_env_and_args` reads (config.rs:58-76) do not include it, so the environment of the unit cannot set it.
4. The attacker sends `POST /strategy-control` with a JSON body and no `Origin` header, for example with curl on the host. `cors_headers` accepts a request that has no `Origin` (crates/live_viewer/src/http.rs:357-359). The server has no login.
5. `handle_http_client` calls `send_strategy_control` (http.rs:95). It publishes the command on the control subject of the strategy with the NATS identity of the viewer server (crates/live_viewer/src/control.rs:28-32).
6. For a bind address that is not loopback: `validate_deployment` only looks for a colon (services.py:324-325). Only the `validate` command calls it (services.py:720). The `generate` command (services.py:711-716) and staging (src/algo_trading/deployment/staging.py:184) call `generate_deployment` without it. A party with network access to the port then sends the same request.

**Impact.** A caller of the viewer port sends the three control commands to each strategy process: set the strategy mode, set the drawdown limits, and reset the high-water mark. The caller does not get keys and cannot move funds directly. An installation that needs only monitoring gets a control endpoint on the prod host. The operator must add a systemd drop-in that replaces `ExecStart`, or remove the control subjects from the viewer NATS identity, to remove it. When NATS authorization is on with the documented viewer identity, the HTTP port is the only control path that needs no credentials.

**Evidence.**

- `src/algo_trading/deployment/services.py:449`: `f"ExecStart={config.repo_path}/target/release/live_viewer",` The generated unit starts the binary with no arguments.
- `crates/live_viewer/src/config.rs:78`: `read_only: false,` Strategy control is on by default.
- `crates/live_viewer/src/config.rs:118`: `"--read-only" => {` Only this argument sets `read_only` to true (line 119). No environment variable sets it.
- `src/algo_trading/deployment/services.py:324`: `if ":" not in viewer.bind:` The only check of the bind address. A bind address on all interfaces passes.
- `crates/live_viewer/src/http.rs:95`: `"/strategy-control" => match send_strategy_control(&config, &shared, &request.body) {` The only guard before this branch is `config.read_only` (line 82).
- `control-repo-example/deploy/hosts/fal0/production-services.json:29`: `"enabled": true,` The example services config enables the viewer unit in this state.

**Existing mitigations.** The default bind address is loopback (src/algo_trading/deployment/services.py:59, crates/live_viewer/src/config.rs:5). The docs and the bundle README tell the operator that the viewer is not read-only and to keep the port on loopback or behind an authenticating proxy (docs/operations/deployment.md:480-482, services.py:670-675). With NATS authorization, an operator can leave the control subjects out of the viewer identity (docs/operations/nats-server.md:152-153). The Origin check refuses a browser request with an Origin that is not permitted and is not equal to the Host header (crates/live_viewer/src/http.rs:360-370). It does not stop a DNS rebinding page, because the server has no list of permitted Host values.

**Recommendation.** Add a `LIVE_VIEWER_READ_ONLY` environment variable to `ViewerConfig::from_env_and_args` and a `read_only` key to `viewer_service` (`ViewerService` and `_viewer_service_from_dict`). Make read-only the default in the two places, so that an operator sets control on explicitly for the one viewer that needs it. Make `generate_deployment` run the viewer checks, and make it refuse a `viewer_service.bind` that is not loopback unless the config has an explicit override key. Change the manual command in docs/core-workflow/live-viewer/README.md:82 to `--bind 127.0.0.1:8787`. Add authentication to `POST /strategy-control` and authorization to the generated NATS config, or the read-only default gives no protection against a local user on the prod host.

**Verification.** Two verifiers examined the code and confirmed each step at medium. They added that the default NATS config has no authorization, so the unit gives new access only when NATS authorization is on or the bind address is not loopback. They corrected the claim that a generated deployment cannot run a read-only viewer: an operator can use a systemd drop-in or the NATS permissions. One verifier said that the generator gaps alone, without the missing authentication, are a hardening gap (low). A second reviewer reported the same weakness at low with no verdict. This entry keeps medium because the default leaves the control endpoint open on each generated deployment.

**Related entries.** [CTL-03](#ctl-03), [CTL-04](#ctl-04), [CTL-05](#ctl-05), [DEP-12](09-deploy.md#dep-12), [DEP-14](09-deploy.md#dep-14), [DEP-21](09-deploy.md#dep-21)

<a id="ctl-03"></a>
### CTL-03 · Medium · The LiveViewer document gives a manual run command that binds the viewer server to all interfaces

- Severity: Medium. Status: Verified. Category: configuration-default.
- Components: docs/core-workflow/live-viewer/README.md; crates/live_viewer (viewer server HTTP listener and config)
- Locations: `docs/core-workflow/live-viewer/README.md:82`, `docs/core-workflow/live-viewer/README.md:85`, `crates/live_viewer/src/http.rs:31`, `crates/live_viewer/src/http.rs:357`, `crates/live_viewer/src/http.rs:95`, `crates/live_viewer/src/config.rs:87`, `crates/live_viewer/src/config.rs:78`

The section Run On A Host of the LiveViewer document gives a manual run command with `--bind 0.0.0.0:8787` and without `--read-only`. The viewer server has no login and accepts a request that has no Origin header, thus each party that reaches the port can send strategy controls and read the strategy telemetry. The sentence after the command tells the operator to add an authenticating reverse proxy before exposure, but the bind address already exposes the port, and a proxy does not close the direct path to it. External developers copy documented commands after the public release.

**Attacker.** A party with network access to port 8787 of the host. This is an anonymous internet caller when the host has a public address and no firewall rule for the port.

**Preconditions.** An operator starts the viewer server with the documented manual run command. This is not the default: the binary default and the generated unit bind loopback. No firewall or provider filter blocks port 8787. The command does not set `--read-only`.

**Attack path.**

1. The operator runs `live_viewer` with `--bind 0.0.0.0:8787`, as the document shows at docs/core-workflow/live-viewer/README.md:79-83.
2. The config parser stores the `--bind` value with no check, and `serve_http` binds the listener to all interfaces with plain HTTP.
3. The attacker sends `POST /strategy-control` with a strategy ID and a command. The request has no Origin header, thus `cors_headers` accepts it. The server has no login.
4. `read_only` is false by default, thus the server calls `send_strategy_control` and sends the command on NATS to the strategy process.
5. The attacker also reads `GET /state.json`, `GET /strategy-log`, and `GET /strategy-history`, which have no check.

**Impact.** A remote caller changes the mode of each strategy on the host, sets the drawdown limits, and resets the high-water mark. `validate_drawdown_params` accepts 0 and each finite value that is not negative (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490), thus the caller can remove or widen the drawdown limits. The caller also reads all strategy status and log data in clear text. The caller cannot sign orders or move funds directly.

**Evidence.**

- `docs/core-workflow/live-viewer/README.md:82`: `--bind 0.0.0.0:8787` The documented manual run command binds all interfaces and does not set `--read-only`.
- `docs/core-workflow/live-viewer/README.md:85`: `Put an authenticating reverse proxy in front of the HTTP port before` The sentence continues on line 86: `exposing it outside the host.` The bind address in the command already exposes the port.
- `crates/live_viewer/src/config.rs:87`: `config.bind_addr = next_arg(&mut args, "--bind")?;` The parser stores the bind address with no loopback check.
- `crates/live_viewer/src/http.rs:31`: `let listener = TcpListener::bind(&config.bind_addr)` The listener binds the configured address as given.
- `crates/live_viewer/src/http.rs:357`: `let Some(origin) = origin else {` A request with no Origin header passes `cors_headers`; line 358 returns `Ok(String::new())`.
- `crates/live_viewer/src/http.rs:95`: `"/strategy-control" => match send_strategy_control(&config, &shared, &request.body) {` The control request goes to NATS with no authentication when `read_only` is false, which is the default (crates/live_viewer/src/config.rs:78).

**Existing mitigations.** The binary default bind is `127.0.0.1:8787` (crates/live_viewer/src/config.rs:5). The deployment default is the same (src/algo_trading/deployment/services.py:59), and the example services config uses loopback (control-repo-example/deploy/hosts/fal0/production-services.json:30). The top of the same document tells the reader not to expose the port and to use `--read-only` where control is not necessary (docs/core-workflow/live-viewer/README.md:7-15). The server rejects a cross-origin browser request unless the origin is in the allowed list, but this does not stop a direct caller.

**Recommendation.** Change the example at docs/core-workflow/live-viewer/README.md:82 to `--bind 127.0.0.1:8787` and let the reverse proxy listen on the external address. A proxy on the same host needs only loopback, thus no documented case needs `0.0.0.0`. In the `--bind` handling of crates/live_viewer/src/config.rs, refuse a bind address that is not loopback unless `--read-only` is set or an explicit override flag is given.

**Verification.** Two verifiers examined the weakness and confirmed each step of the path at severity medium, with no corrections. They added that a reverse proxy in front of a `0.0.0.0` bind does not close the direct path to the port, and that the repository tools set no firewall. A second member with no verdict reports the same weakness, and the code supports it.

**Related entries.** [CTL-02](#ctl-02), [CTL-04](#ctl-04), [CTL-05](#ctl-05), [DEP-12](09-deploy.md#dep-12)

<a id="ctl-04"></a>
### CTL-04 · Medium · The viewer server has no authentication: each caller of the HTTP port reads strategy data and sends strategy control requests

- Severity: Medium. Status: Verified. Category: authentication.
- Components: viewer server HTTP API (crates/live_viewer/src/http.rs); viewer server control path (crates/live_viewer/src/control.rs); docs/core-workflow/live-viewer/README.md
- Locations: `crates/live_viewer/src/http.rs:357`, `crates/live_viewer/src/http.rs:95`, `crates/live_viewer/src/http.rs:364`, `crates/live_viewer/src/http.rs:154`, `crates/live_viewer/src/control.rs:61`, `crates/live_viewer/src/config.rs:78`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490`, `docs/core-workflow/live-viewer/README.md:82`

The viewer server does no check of the caller identity. A request with no `Origin` header passes the only check, so each process that can connect to the port reads the strategy data and sends control requests. The viewer server publishes each control request with its own NATS identity. A control request can set the drawdown limits to 0, which disables them.

**Attacker.** A local user without privileges, or a compromised process, on the prod host. A local process on the control host while an SSH tunnel to port 8787 is open. A party with network access to the port, when the operator uses the documented `--bind 0.0.0.0:8787` command. A hostile website that the operator opens while the port is reachable on the operator loopback (DNS rebinding, not tested in a browser).

**Preconditions.** The attacker can connect to the bind address (default 127.0.0.1:8787) or to a forwarded port. For control requests, the viewer server operates without `--read-only`, which is the default. In the default deployment, NATS has no authorization (src/algo_trading/deployment/nats_server.py:14, docs/operations/nats-server.md:99-100), so a local user on the prod host gets the same control and data directly on 127.0.0.1:4222. The HTTP port gives new access in three cases: NATS authorization is on, a local process on the control host uses the forwarded port, or the bind address is not loopback.

**Attack path.**

1. The attacker sends `GET /state.json` with no `Origin` header. `cors_headers` returns `Ok` for such a request (crates/live_viewer/src/http.rs:357-359). The response is the full snapshot (http.rs:154-155). Each strategy record has the strategy ID, the control subject, the wallet data, the positions, the PnL, the drawdown limits, and the active orders (crates/live_viewer/src/state.rs:434-492).
2. `/strategy-log`, `/strategy-history`, and `/events` have the same absence of a check (http.rs:164, 175, 186).
3. The attacker sends `POST /strategy-control` with a strategy ID, the command `set_drawdown_params`, and the two limits set to 0. The only guard is `config.read_only` (http.rs:82). `handle_http_client` has no token, cookie, or peer check.
4. `send_strategy_control` finds the control subject (crates/live_viewer/src/control.rs:28-32). `request_control` connects with the NATS address and credentials of the viewer server and publishes the command (control.rs:56-61).
5. The strategy process refuses only a value that is not finite or is negative (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490), so 0 passes. A limit of 0 is not enabled (crates/strategy/src/state.rs:383-385).
6. The attacker sends `set_mode` and `reset_high_water_mark` in the same way (strategy_control.rs:201-222).
7. Network party: the manual run example in the docs binds all interfaces (docs/core-workflow/live-viewer/README.md:82). With that command and no proxy, a party with network access to port 8787 does the same steps with no local account.
8. Hostile website: `cors_headers` also accepts an `Origin` whose authority is equal to the `Host` header of the request (http.rs:364, 373-378). The server has no list of permitted `Host` values. A page that rebinds its DNS name to 127.0.0.1 sends same-origin requests that pass this check.

**Impact.** The caller disables the drawdown limits, resets the high-water mark, and sets the strategy mode of each strategy. A strategy then continues to trade after its drawdown limit, or starts again from Stopped. The control enum has only these three commands: the caller does not get keys and cannot move funds directly. The caller also reads confidential trading data: wallet data, positions, PnL, open orders, and log lines. `--read-only` refuses the commands, but the data endpoints stay open. When NATS authorization is on, the viewer server is a confused deputy: a caller without NATS credentials uses the `strategy.*.control` publish permission of the viewer identity (docs/operations/nats-server.md:158).

**Evidence.**

- `crates/live_viewer/src/http.rs:357`: `let Some(origin) = origin else {` Line 358 returns `Ok(String::new())`. A request with no `Origin` header passes.
- `crates/live_viewer/src/http.rs:95`: `"/strategy-control" => match send_strategy_control(&config, &shared, &request.body) {` No check of the caller before the control request goes to NATS.
- `crates/live_viewer/src/http.rs:364`: `|| origin_matches_host(origin, host)` An `Origin` equal to the `Host` header passes. The server has no list of permitted `Host` values.
- `crates/live_viewer/src/control.rs:61`: `client.publish_with_reply(control_subject, Some(&inbox), payload)?;` The viewer server publishes the command with its own NATS identity.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490`: `if !value.is_finite() || value < 0.0 {` A drawdown limit of 0 passes. `threshold_enabled` (crates/strategy/src/state.rs:383-385) treats 0 as off.
- `docs/core-workflow/live-viewer/README.md:10`: `The viewer has no login, so who may use it is decided at the edge` The docs state the property. Line 82 of the same file shows `--bind 0.0.0.0:8787`.

**Existing mitigations.** The default bind address is loopback (crates/live_viewer/src/config.rs:5, src/algo_trading/deployment/services.py:59). `--read-only` refuses control requests (crates/live_viewer/src/http.rs:82-94). A request with an `Origin` that is not permitted and is not equal to its `Host` header gets 403 (http.rs:370), which stops usual cross-site browser requests but not DNS rebinding. The docs tell the operator to keep the port on loopback, behind an SSH tunnel, or behind an authenticating proxy (docs/core-workflow/live-viewer/README.md:7-12, docs/operations/deployment.md:480-482). Some browsers ask for permission before a public page connects to loopback.

**Recommendation.** Add a required secret to the viewer server and make `handle_http_client` refuse each request that does not have it, before the routing of GET and POST. Read the secret from an environment variable or a file that only the service account reads. Accept it as a bearer header or as a session cookie that a login request sets, and compare it in constant time. In `cors_headers`, compare the `Host` header with loopback names and a configured list, and refuse other values. Refuse to start with a bind address that is not loopback when no secret is set. Change the manual command in docs/core-workflow/live-viewer/README.md:82 to `--bind 127.0.0.1:8787`. Also give authorization to the generated NATS config (src/algo_trading/deployment/nats_server.py:14), or the viewer secret gives no protection against a local user on the prod host.

**Verification.** Two verifiers examined the code and confirmed each step at medium. They added that the default NATS config has no authorization, so the HTTP port gives new access only with NATS authorization on, through the forwarded port on the control host, or with a bind address that is not loopback. They corrected the Origin mitigation: an `Origin` equal to the `Host` header passes, so a DNS rebinding page is a possible attacker, but no verifier tested this path in a browser. Two other reviewers reported the same weakness with no verdict.

**Related entries.** [BUS-02](01-bus.md#bus-02), [CTL-01](#ctl-01), [CTL-02](#ctl-02), [CTL-03](#ctl-03), [CTL-05](#ctl-05), [CTL-16](#ctl-16)

<a id="ctl-05"></a>
### CTL-05 · Medium · The viewer server accepts each Host value, which permits a DNS rebinding attack on strategy data and strategy control

- Severity: Medium. Status: Verified. Category: web-security.
- Components: Viewer server HTTP handler (crates/live_viewer/src/http.rs); Viewer server config (crates/live_viewer/src/config.rs)
- Locations: `crates/live_viewer/src/http.rs:377`, `crates/live_viewer/src/http.rs:364`, `crates/live_viewer/src/http.rs:357`, `crates/live_viewer/src/http.rs:95`, `crates/live_viewer/src/http.rs:154`, `crates/live_viewer/src/http.rs:381`, `crates/live_viewer/src/config.rs:5`, `docs/quickstart.md:260`

The same-origin check of the viewer server compares the authority of the Origin header only with the Host header of the same request. No code compares Host with the bind address or with a list of permitted names. After a DNS rebind, a hostile page has an Origin and a Host that are equal, thus the page reads strategy data and sends strategy control requests. The viewer server has no login, thus this check is the only control for a viewer server on a loopback address.

**Attacker.** A hostile website that an operator opens in a browser.

**Preconditions.** The browser of the operator can connect to the viewer server on a loopback or private address without a proxy. This is the default bind 127.0.0.1:8787 or the documented SSH tunnel. The page of the attacker uses the same port number as the viewer server, and the default port is public. The browser permits a public page to connect to a loopback address. This control is different in each browser and is not in the repository. For the control step only, the viewer server operates without --read-only, which is the default.

**Attack path.**

1. The operator opens a page on a host name of the attacker with port 8787.
2. The DNS server of the attacker then gives 127.0.0.1 for this host name. The page stays open.
3. The page script sends GET /state.json. The request is same-origin for the browser and has no Origin header, thus cors_headers accepts it.
4. The page reads the response, because the browser sees one origin. /strategy-log, /strategy-history, and /events answer in the same way.
5. The page script sends POST /strategy-control. The browser sets Origin and Host to the host name of the attacker with the same port.
6. origin_matches_host compares the authority of Origin with Host. The two values are equal, thus the request passes.
7. send_strategy_control publishes the command on the control subject of the strategy on NATS.

**Impact.** The website reads positions, PnL, open orders, and strategy log lines. The website sets strategy modes, sets the drawdown limits to off, and resets the high-water mark. The attacker does not get keys and cannot send orders directly. A viewer server with --read-only refuses the control step, but it still gives the data.

**Evidence.**

- `crates/live_viewer/src/http.rs:357`: `let Some(origin) = origin else {` A request without an Origin header passes. Line 358 returns Ok.
- `crates/live_viewer/src/http.rs:364`: `|| origin_matches_host(origin, host)` The check accepts each Origin that is equal to the Host of the same request.
- `crates/live_viewer/src/http.rs:377`: `origin_authority(origin).is_some_and(|authority| authority.eq_ignore_ascii_case(host.trim()))` The comparison uses only values that the client supplies.
- `crates/live_viewer/src/http.rs:95`: `"/strategy-control" => match send_strategy_control(&config, &shared, &request.body) {` The control request goes to NATS after the origin check only.
- `crates/live_viewer/src/config.rs:5`: `const DEFAULT_BIND_ADDR: &str = "127.0.0.1:8787";` The default address and port are public knowledge after the release.
- `docs/quickstart.md:260`: `ssh -N -L 8787:127.0.0.1:8787 prod` The documented tunnel puts the viewer server on a loopback port of the operator workstation.

**Existing mitigations.** A request with an Origin that is different from Host and is not in the allowed origins gets 403, which stops a usual cross-site request. --read-only refuses the control requests only. Some browsers block or ask for permission before a public page connects to a loopback address, and some DNS resolvers remove loopback answers. A viewer server that the operator reaches only through an authenticating proxy on a public host name is not open to this attack.

**Recommendation.** In handle_http_client (crates/live_viewer/src/http.rs), refuse each request whose Host header is not in a list, before the route selection. Make the list at startup from the bind address, localhost and 127.0.0.1 with the bind port, and the host names of the configured --allowed-origin values, so that a proxy that forwards the original Host continues to operate. Answer 403 for each other Host value, also for a request without an Origin header. In origin_authority, compare the full Origin value with the scheme, because the current code discards the scheme.

**Verification.** Two verifiers examined the weakness and confirmed the code path at severity medium, with medium confidence because the browser controls for loopback requests are not in the repository. They corrected the preconditions: --read-only stops only the control step, the page of the attacker must use the same port, and a viewer server behind an authenticating proxy only is not open to the attack. No verifier examined the variant in which the ignored scheme helps an attacker on the network path.

**Related entries.** [CTL-02](#ctl-02), [CTL-03](#ctl-03), [CTL-04](#ctl-04)

<a id="ctl-06"></a>
### CTL-06 · Low · A control reply can say rejected for a command that the strategy process applies

- Severity: Low. Status: Verified. Category: other.
- Components: algo_mm_bot control command handling (apply_control_command, drain_controls, dispatch_control)
- Locations: `crates/runtime/src/bin/algo_mm_bot/live.rs:1074`, `crates/runtime/src/bin/algo_mm_bot/live.rs:1081`, `crates/runtime/src/bin/algo_mm_bot/live.rs:479`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:452`, `docs/architecture/prod-strategy-architecture.md:490`

`apply_control_command` changes the mode or the drawdown limits before the control cycle runs. If `on_manual_control` then fails (for example, on an order guardrail), `drain_controls` sends a rejected reply and the loop continues with the change in effect, although the docs list a failed control command as fatal. `dispatch_control` also replies "timed out" after 2 s but leaves the command in the queue, and the main loop applies it later.

**Impact.** The operator gets a wrong reply about the strategy mode or the limits. A strategy can start to trade after the operator got a rejection for `set_mode`. A guardrail breach on this path does not stop the strategy process, unlike the packet and clock paths.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/live.rs:479`: `Err(error) => strategy_control::rejected_response(error),` A failed control cycle becomes a reply. The loop continues, and no code undoes the change that `apply_control_command` made at live.rs:1074.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:452`: `.unwrap_or_else(|_| rejected_response("strategy control command timed out"))` The timeout reply does not remove the command from the queue. The main loop applies it later.

**Recommendation.** In `drain_controls` (crates/runtime/src/bin/algo_mm_bot/live.rs), return the error of a failed control cycle so that the strategy process stops, as docs/architecture/prod-strategy-architecture.md says. As an alternative, make `apply_control_command` restore the previous mode and limits when `on_manual_control` fails. Add a cancel flag to `PendingControlCommand`. Set the flag in `dispatch_control` on a timeout, and make the loop skip a command that has the flag.

**Verification.** One verifier examined the weakness and confirmed the two cases and all quoted lines at severity low. The verifier made no corrections.

<a id="ctl-07"></a>
### CTL-07 · Low · Different strategy IDs can map to the same NATS subjects, and a control request does not name its Strategy

- Severity: Low. Status: Verified. Category: authorization.
- Components: crates/core strategy_subjects; algo_mm_bot control listener; LiveViewer control relay and strategy map; crates/config strategy ID validation
- Locations: `crates/core/src/strategy_subjects.rs:20`, `crates/core/src/strategy_subjects.rs:9`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:63`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:417`, `crates/live_viewer/src/control.rs:21`, `crates/config/src/validation.rs:1984`, `crates/live_viewer/src/state.rs:212`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:95`

The function subject_token changes a strategy ID to lower case and changes each run of other characters to one underscore, thus two valid strategy IDs that are different only in letter case, in `-` and `_`, or in repeated or trailing separators get the same default control, status, and log subjects. The LiveViewer server removes strategy_id from a control request before it publishes the request, and StrategyControlCommand has no strategy or session field, thus each strategy process on the subject applies the command with no identity check. A set_mode or set_drawdown_params request for one Strategy then also changes the other Strategy, and the LiveViewer reads only the first reply and shows no indication of the second Strategy.

**Impact.** A control request for one Strategy also applies to a second Strategy. A Strategy that must stay in Stopped mode can go to Normal mode, and its drawdown thresholds or high water mark can change. The two strategies also share the status subject, the log subject, and the default output directory, and two processes with an equal strategy ID replace the single LiveViewer entry of each other.

**Evidence.**

- `crates/core/src/strategy_subjects.rs:23`: `for ch in value.chars().flat_map(char::to_lowercase) {` subject_token makes all letters lower case. Lines 27-29 change each run of other characters to one `_`, and line 32 removes `_` at the two ends. The mapping from strategy ID to subject token is not one-to-one.
- `crates/live_viewer/src/control.rs:22`: `.remove("strategy_id")` The LiveViewer server removes the strategy ID from the request before it publishes the payload (line 31). StrategyControlCommand (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:63) has no strategy or session field, and the listener parses and dispatches the payload at lines 417-419 with no identity check.

**Recommendation.** Add the strategy ID and the session ID to each control request: keep strategy_id in the payload in crates/live_viewer/src/control.rs, add the fields to StrategyControlCommand, and make the control listener in crates/runtime/src/bin/algo_mm_bot/strategy_control.rs refuse a request for a different Strategy or session. This check also covers two processes that use an equal strategy ID string. In addition, make the mapping one-to-one: at start, refuse a strategy ID whose identifier is not equal to its subject_token result, or put the prod strategy ID in the subject token and in the LiveViewer map key.

**Verification.** Two verifiers examined the weakness and confirmed all code facts, one at severity low and one at severity info for a broader record of how the subjects are built. They added that the LiveViewer reads only the first reply, that the collision applies only when the processes use the default control subject (the LiveViewer takes the control subject from the status payload first), and that a one-to-one token does not help when two processes use an equal strategy ID. A third report of the same weakness has no verdict, and the code supports its statements that this entry uses.

<a id="ctl-08"></a>
### CTL-08 · Low · Each allowed browser origin gets strategy control, also the viewer web app that needs read access only

- Severity: Low. Status: Verified. Category: authorization.
- Components: viewer server origin check (crates/live_viewer/src/http.rs); viewer web app setup procedure (docs/core-workflow/live-viewer/development.md, apps/live-viewer)
- Locations: `crates/live_viewer/src/http.rs:363`, `crates/live_viewer/src/http.rs:70`, `crates/live_viewer/src/http.rs:95`, `docs/core-workflow/live-viewer/README.md:293`, `docs/core-workflow/live-viewer/development.md:94`, `apps/live-viewer/main.js:348`

One origin list controls all endpoints of the viewer server, and `POST /strategy-control` has no second origin check. The documented procedure puts the origin of the viewer web app in `LIVE_VIEWER_ALLOWED_ORIGINS` and does not tell the reader to add `--read-only`, although the viewer web app uses `/events` only. A party that can change the content of that origin can thus change strategy modes and drawdown limits from the browser of an operator.

**Impact.** Script on the allowed origin sends control requests for each strategy: a strategy mode change, new drawdown limits, and a high-water mark reset. It also reads `/state.json`, `/strategy-log`, and `/strategy-history`. The trust boundary of strategy control then includes the hosting account and the deploy path of a static site that shows only ladders.

**Evidence.**

- `crates/live_viewer/src/http.rs:363`: `.any(|allowed| allowed == origin)` One check accepts an allowed origin for all routes. The `/strategy-control` route at line 95 has only the `read_only` gate at line 82.
- `docs/core-workflow/live-viewer/README.md:293`: `` | `--allowed-origin ORIGIN` (repeatable) | `LIVE_VIEWER_ALLOWED_ORIGINS`, comma-separated | Browser origins allowed to call `/events`, `/state.json`, `/strategy-log`, and `/strategy-control` with credentials. | `` The documentation gives control access to each allowed origin as a design decision.

**Recommendation.** In `handle_http_client` (crates/live_viewer/src/http.rs), refuse `POST /strategy-control` when the `Origin` comes from `allowed_origins`, unless a separate option (for example `--allowed-control-origin`, empty by default) names it. In docs/core-workflow/live-viewer/development.md, tell the reader to run the viewer server with `--read-only` when it serves the viewer web app.

**Verification.** One verifier examined one member and confirmed the code and the documentation at severity low. The verifier added that the allowed origin also reads `/strategy-history`, that the control commands include drawdown limits and the high-water mark reset, and the `--read-only` instruction for the documentation.

<a id="ctl-09"></a>
### CTL-09 · Low · The Live Viewer HTTP server has no limits for connections, request line size, or read time, and the process exits when accept fails

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Live Viewer viewer server HTTP listener and event stream (crates/live_viewer/src/http.rs, crates/live_viewer/src/state.rs)
- Locations: `crates/live_viewer/src/http.rs:38`, `crates/live_viewer/src/http.rs:41`, `crates/live_viewer/src/http.rs:217`, `crates/live_viewer/src/http.rs:236`, `crates/live_viewer/src/http.rs:487`, `crates/live_viewer/src/state.rs:148`, `crates/live_viewer/src/control.rs:56`

`serve_http` starts one thread for each connection with no maximum, and `HttpRequest::read` reads the request line and each header with `read_line`, with no read timeout, no length limit, and no header count limit. An `accept` error makes `serve_http` return, and the process exits. A party that can connect to the port can thus exhaust memory, threads, or file descriptors (also with many zstd event streams, each with an 8 MB window) until systemd restarts the viewer server, and the operator loses the console and its control buttons during that time.

**Impact.** The viewer server stops or restarts for as long as the attack continues. After each restart, its in-memory strategy logs, chart history, and books are empty. Strategy processes are not affected and keep their own risk controls. Many `POST /strategy-control` requests also each open a new NATS connection, which puts load on the NATS server.

**Evidence.**

- `crates/live_viewer/src/http.rs:38`: `let stream = stream.context("failed to accept HTTP connection")?;` An `accept` error ends `serve_http`, and thus the process. Line 41 starts a thread for each connection with no count limit.
- `crates/live_viewer/src/http.rs:217`: `.read_line(&mut first_line)` The request line goes into a `String` with no length limit and no read timeout. The header loop at line 236 has the same behavior.

**Recommendation.** In `handle_http_client`, call `set_read_timeout` with some seconds on each accepted socket. In `HttpRequest::read`, limit the request line and each header to 8 KB (for example with `reader.take(...)`) and limit the number of headers. In `serve_http`, keep a count of open connections and event streams, refuse a connection above a maximum, and log an `accept` error and continue instead of returning it. Use one long-lived NATS connection for control requests in crates/live_viewer/src/control.rs.

**Verification.** One verifier examined the weakness and confirmed it at severity low; two more reviewers reported the same weakness with no verdict. The verifier corrected that engines and NATS subscriptions are shared between streams by instrument and are not a cost for each stream, that the memory estimate for each stream is not measured, and that a systemd task limit can stop thread creation before the file descriptor limit applies.

<a id="ctl-10"></a>
### CTL-10 · Low · The Live Viewer page stores an unchecked control reply and writes one of its fields into HTML with no escape

- Severity: Low. Status: Verified. Category: web-security.
- Components: viewer server control reply path (crates/live_viewer/src/control.rs, crates/live_viewer/src/http.rs); Live Viewer page render (crates/live_viewer/src/ui/viewer.js)
- Locations: `crates/live_viewer/src/ui/viewer.js:763`, `crates/live_viewer/src/ui/viewer.js:1377`, `crates/live_viewer/src/ui/viewer.js:579`, `crates/live_viewer/src/control.rs:34`, `crates/live_viewer/src/control.rs:74`, `crates/live_viewer/src/http.rs:95`

The viewer server returns the raw bytes of the first NATS reply to a control request as the HTTP response. The page stores `body.status` with no type check and writes `(strategy.active_orders || []).length` into `innerHTML` with no `escapeHtml` call. A NATS client that answers the control request first (a compromised strategy identity, or a local process when NATS has no authorization) can thus run script in the Live Viewer origin of the operator browser.

**Impact.** Script of the attacker runs in the Live Viewer origin. It can show false strategy state and can send `/strategy-control` requests with the session of the operator through an authenticating proxy. In the deployment that this repository generates, the same local attacker can already send control requests through NATS or through the viewer HTTP port on loopback. The escalation between strategy identities applies only in a hardened deployment with NATS authorization, separate OS users, and no local access to the viewer HTTP port.

**Evidence.**

- `crates/live_viewer/src/ui/viewer.js:763`: `<td class="num">${(strategy.active_orders || []).length}</td>` The page writes the value into the row with no `escapeHtml` call. An object with a string `length` field puts attacker HTML into the row, which line 579 assigns to `innerHTML`.
- `crates/live_viewer/src/ui/viewer.js:1377`: `strategies.set(body.status.strategy_id, body.status);` The page stores the status of the control reply with no shape check. The server returns the raw reply bytes (crates/live_viewer/src/control.rs:34).

**Recommendation.** In `send_strategy_control` (crates/live_viewer/src/control.rs), deserialize the reply into a typed response (`accepted`, `message`, and a status that deserializes into `ViewerStrategy`) and return the value that the server serializes again. Wrap the value at crates/live_viewer/src/ui/viewer.js:763 in `escapeHtml`. Add a Content-Security-Policy header in `send_response_with_headers` (crates/live_viewer/src/http.rs) that does not permit inline event handlers.

**Verification.** Two verifiers examined one member and confirmed the code path from the NATS reply to `innerHTML`. One verifier kept severity medium. The other decreased it to low, because a local NATS attacker already has strategy control in the generated deployment. This entry uses low and the corrected impact.

**Related entries.** [CTL-14](#ctl-14)

<a id="ctl-11"></a>
### CTL-11 · Low · The viewer server does not bind a status or log payload to the subject or the sender of its message

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: viewer server strategy NATS worker (crates/live_viewer/src/nats.rs); viewer server state (crates/live_viewer/src/state.rs, crates/live_viewer/src/strategy_log.rs); control reply path (crates/live_viewer/src/control.rs)
- Locations: `crates/live_viewer/src/nats.rs:393`, `crates/live_viewer/src/nats.rs:394`, `crates/live_viewer/src/state.rs:287`, `crates/live_viewer/src/state.rs:212`, `crates/live_viewer/src/control.rs:47`

`run_strategy_nats_once` gives only the payload to the parser, and the viewer server stores a status or a log batch under the `strategy_id` of the payload. A NATS client with publish permission on one status or log subject can thus replace the row or the log of a different strategy, because a status with a different `session_id` always replaces the stored row. The operator then sees a false strategy mode, PnL, position, and order list for a strategy that is not compromised.

**Impact.** The operator console shows false data for a strategy, for example `Stopped` mode and no orders while the strategy trades. Each session change also starts the chart history again. The forged row supplies the `control_subject` that the viewer server uses for the next control request to that strategy.

**Evidence.**

- `crates/live_viewer/src/nats.rs:393`: `match parse_strategy_message(&message.payload) {` The parser gets the payload only. The code uses `message.subject` only in the error line at crates/live_viewer/src/nats.rs:400.
- `crates/live_viewer/src/state.rs:287`: `if existing.session_id != incoming.session_id {` A status with a different session ID always replaces the stored row of the `strategy_id` in the payload.

**Recommendation.** In `run_strategy_nats_once` (crates/live_viewer/src/nats.rs), before `apply_strategy` and `apply_strategy_log`, require that `message.subject` is the configured or default subject for the `strategy_id` in the payload, and that the message type agrees with the subject suffix. The check must allow a strategy that operates with a custom status subject. Drop and log a message that fails. In `apply_control_response_status` (crates/live_viewer/src/control.rs), accept a reply status only when its `strategy_id` is equal to the requested strategy ID.

**Verification.** One verifier examined one member and confirmed each code fact at severity low. The verifier corrected one mitigation (a new session line shows for log batches only) and extended the recommendation to custom subjects and to the control reply. The market data ladder path that one member without a verdict reports is not in this entry.

**Related entries.** [CTL-15](#ctl-15)

<a id="ctl-12"></a>
### CTL-12 · Low · The viewer server state has no bounds for strategy data from NATS

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: viewer server state (crates/live_viewer/src/state.rs, crates/live_viewer/src/strategy_log.rs, crates/live_viewer/src/strategy_history.rs)
- Locations: `crates/live_viewer/src/state.rs:212`, `crates/live_viewer/src/strategy_log.rs:115`, `crates/live_viewer/src/strategy_history.rs:66`, `crates/live_viewer/src/strategy_history.rs:123`, `crates/live_viewer/src/nats.rs:394`

`apply_strategy` adds one entry for each new `strategy_id` in a status message, and no code removes a strategy, its log, or its history. The viewer server also sets no limit on the payload size, the string lengths, or the `markouts` length, and the markout lookup in the history is quadratic with the state lock held. A NATS client that can publish on a strategy subject can thus make the viewer server reach its memory limit or stop for a long time, and the operator loses the console.

**Impact.** The viewer server reaches `MemoryMax=2G` and systemd restarts it again and again, or one large message holds the state lock for a long time. The operator cannot see or control strategies from the page during the attack. Strategy processes continue.

**Evidence.**

- `crates/live_viewer/src/state.rs:212`: `state` Lines 212 to 214 insert the status into `strategies` under the `strategy_id` of the payload. No code in crates/live_viewer/src removes an entry.
- `crates/live_viewer/src/strategy_log.rs:115`: `let state = self` Lines 115 to 118 make one log state for each `strategy_id` of a batch, with no limit on the number of IDs or on the line length.

**Recommendation.** In `SharedState::apply_strategy` and `apply_strategy_log` (crates/live_viewer/src/state.rs), set a maximum number of strategies and remove a strategy that is offline for a set time, together with its log and history. In `run_strategy_nats_once` (crates/live_viewer/src/nats.rs), drop a strategy message above a maximum payload size. Set limits on string lengths and on the `markouts` length before `RunHistory::new` copies the list. Deserialize `wallet` and `wallets` into typed structs so that the server refuses values out of range.

**Verification.** One verifier examined one member and confirmed the growth without a limit at severity low. The verifier corrected three points: the snapshot is serialized one time for each change and not for each browser, the live instrument map is bounded by its TTL, and the claim that the kernel stops a strategy process is a guess. The page render failures that one member without a verdict reports are not in this entry.

<a id="ctl-13"></a>
### CTL-13 · Low · A number that is not finite in a status snapshot makes the Live Viewer server drop each status of that Strategy

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: algo_mm_bot strategy status snapshot; crates/strategy state (high-water mark); Live Viewer server (crates/live_viewer)
- Locations: `crates/strategy/src/state.rs:186`, `crates/live_viewer/src/state.rs:456`, `crates/runtime/src/bin/algo_mm_bot/strategy_control/snapshot.rs:169`, `crates/live_viewer/src/nats.rs:419`, `crates/live_viewer/src/nats.rs:399`, `crates/market_data/src/live_consume.rs:917`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:221`

The Strategy sets its high-water mark from the PnL without a finite check, and the live stream parser accepts the number text "inf". serde_json writes a high-water mark of +infinity as null in the status snapshot, and the Live Viewer server reads that field as an f64 that is not optional, so the parse of the full status fails and the server drops it. The operator console then shows the Strategy as Stale and Offline with old PnL, Position, and order data while the Strategy continues to trade.

**Impact.** The operator loses the live status of one Strategy on the Live Viewer at the time when its risk state is wrong. A viewer server that starts after the event does not show the Strategy. The server writes one error line for each dropped status. The Strategy, its risk logic, and the control path continue to operate.

**Evidence.**

- `crates/strategy/src/state.rs:186`: `if pnl > self.high_water_mark {` The next line sets the high-water mark to the PnL. No finite check exists, so a PnL of +infinity becomes the high-water mark.
- `crates/live_viewer/src/state.rs:456`: `pub(crate) high_water_mark: f64,` The field has no Option and no serde default. A null value fails the parse of the full status at crates/live_viewer/src/nats.rs:419.

**Recommendation.** In mark_to_position_value_at (crates/strategy/src/state.rs), refuse a PnL that is not finite before the high-water mark comparison. In required_f64 and optional_f64 (crates/market_data/src/live_consume.rs), refuse a parsed value that is not finite. In ViewerStrategy (crates/live_viewer/src/state.rs), read high_water_mark, drawdown_reduce, and drawdown_shutdown as Option&lt;f64>, and show an explicit error state for the row when a status does not parse.

**Verification.** One verifier examined the weakness and confirmed each cited line and the full path from the live stream parse to the dropped status, at severity low. The verifier corrected three points: the high-water mark does not stay infinite when the operator sends reset_high_water_mark, the preconditions are narrower (long Position, not the first mark), and the log volume is not measured. The alternative path through an infinite drawdown threshold in the strategy config is not confirmed.

**Related entries.** [BUS-12](01-bus.md#bus-12), [RSK-23](06-risk.md#rsk-23)

<a id="ctl-14"></a>
### CTL-14 · Low · The Live Viewer page has no frame protection and no Content-Security-Policy, and its control buttons act with no confirmation (clickjacking)

- Severity: Low. Status: Verified. Category: web-security.
- Components: Live Viewer viewer server response headers (crates/live_viewer/src/http.rs); Live Viewer page controls (crates/live_viewer/src/ui/viewer.js)
- Locations: `crates/live_viewer/src/http.rs:342`, `crates/live_viewer/src/ui/viewer.js:375`, `crates/live_viewer/src/ui/viewer.js:320`, `crates/live_viewer/src/ui/viewer.js:369`

The viewer server sends only `Content-Type`, `Content-Length`, `Cache-Control`, and `Connection` headers, so a different site can put the page in a frame, and no Content-Security-Policy gives a second barrier against script injection. The control buttons send a command with one click and no confirmation. A hostile website can thus guide an operator to click Details and then Reset HWM in a hidden frame, which resets the high-water mark and moves the drawdown baseline; the request comes from the viewer page itself, so the Origin check accepts it.

**Impact.** One control command that the operator did not intend: most realistically a high-water mark reset, or an apply of drawdown values. A `set_mode` change is harder, because the mode control is a native select element that needs two guided interactions and shows its option list.

**Evidence.**

- `crates/live_viewer/src/http.rs:342`: `"HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\n{extra_headers}Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",` These are all the headers of a response. The page response passes no extra headers (http.rs:330).
- `crates/live_viewer/src/ui/viewer.js:375`: `sendStrategyControl(strategyId, { command: "reset_high_water_mark" });` One click on Reset HWM sends the command with no confirmation.

**Recommendation.** In `send_response_with_headers` (crates/live_viewer/src/http.rs), add `Content-Security-Policy: frame-ancestors 'none'`, `X-Frame-Options: DENY`, and `X-Content-Type-Options: nosniff` to each response. As a second step, extend the policy with a hash for the inline script. In crates/live_viewer/src/ui/viewer.js, ask for confirmation before `sendStrategyControl` sends `reset_high_water_mark` or `set_drawdown_params`.

**Verification.** One verifier examined the weakness and confirmed it with changes at severity low; a second reviewer reported the same weakness with no verdict. The verifier corrected the attack path: a `set_mode` change through the select element needs two guided interactions, so the realistic sequence is Details and then Reset HWM, and the headers belong in `send_response_with_headers`.

**Related entries.** [CTL-10](#ctl-10)

<a id="ctl-15"></a>
### CTL-15 · Low · The viewer server sends control requests to a subject from a status message, and NatsClient does not validate the publish subject

- Severity: Low. Status: Verified. Category: injection.
- Components: viewer server control path (crates/live_viewer/src/control.rs, crates/live_viewer/src/state.rs, crates/live_viewer/src/nats.rs); NatsClient publish path (crates/market_data/src/live_consume.rs)
- Locations: `crates/market_data/src/live_consume.rs:309`, `crates/live_viewer/src/control.rs:28`, `crates/live_viewer/src/control.rs:61`, `crates/live_viewer/src/state.rs:249`, `crates/live_viewer/src/state.rs:441`, `crates/live_viewer/src/state.rs:287`, `crates/live_viewer/src/nats.rs:393`

`send_strategy_control` takes the control subject from the `control_subject` field of the stored status message, and `publish_with_reply` writes that text into the NATS `PUB` line with no check. A NATS client that publishes a forged status can redirect an operator control request to its own subject, or can add CR LF and a second `PUB` command that the NATS server reads with the permissions of the viewer identity. The weakness breaks the separation that per-identity NATS permissions give, which is an optional control that the generated deployment does not use.

**Impact.** In a hardened deployment, one strategy identity sends control commands (strategy mode, drawdown limits, high-water mark reset) to other strategies through the viewer identity. It can also intercept the `Stopped` command of an operator and reply with a false accepted response. In the deployment that this repository generates, the same local attacker can already send control requests directly, thus the weakness adds no new impact there.

**Evidence.**

- `crates/market_data/src/live_consume.rs:309`: `Some(reply) => self.write_line(&format!("PUB {subject} {reply} {}", payload.len()))?,` The publish path writes the subject into the protocol line with no check. Only `subscribe` refuses an empty subject or white space (crates/market_data/src/live_consume.rs:130).
- `crates/live_viewer/src/state.rs:249`: `.map(|strategy| strategy.control_subject.clone())` The control subject comes from the stored status payload. `send_strategy_control` prefers it to `default_control_subject` (crates/live_viewer/src/control.rs:28).

**Recommendation.** In `send_strategy_control` (crates/live_viewer/src/control.rs), do not use `strategy_control_subject`. Compute the subject with `default_control_subject(strategy_id)`, or read it from an operator config for a strategy with a custom subject. In `NatsClient::publish_with_reply` (crates/market_data/src/live_consume.rs), refuse a subject or a reply that is empty or that has white space or control characters, as `subscribe` does. In `run_strategy_nats_once` (crates/live_viewer/src/nats.rs), accept a status only when its `strategy_id` agrees with the subject on which the message arrived.

**Verification.** Two verifiers examined one member and confirmed the redirect and the line injection from the code. They did not run a NATS server. One verifier kept severity medium. The other decreased it to low because the precondition gives the same impact through other paths in the generated deployment. Both added the 250 ms replacement condition and the subject binding fix. This entry uses low.

**Related entries.** [CTL-11](#ctl-11)

<a id="ctl-16"></a>
### CTL-16 · Info · An empty drawdown field goes to the strategy process as 0, which disables the limit, and no control asks for confirmation

- Severity: Info. Status: Verified. Category: risk-control-bypass.
- Components: Live Viewer page controls (crates/live_viewer/src/ui/viewer.js); Strategy control validation (crates/runtime/src/bin/algo_mm_bot/strategy_control.rs); Drawdown threshold check (crates/strategy/src/state.rs)
- Locations: `crates/live_viewer/src/ui/viewer.js:371`, `crates/live_viewer/src/ui/viewer.js:372`, `crates/live_viewer/src/ui/viewer.js:320`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490`, `crates/strategy/src/state.rs:384`

The Live Viewer page converts each drawdown field with `Number()`, so an empty field becomes 0. The strategy process accepts 0, and a threshold of 0 is not enabled, so the drawdown limit is off. The page shows no confirmation for this request, and the mode control sends its command on each `change` event.

**Impact.** An operator disables a drawdown limit or changes a strategy mode by accident. No attacker gets a capability from this behavior alone.

**Evidence.**

- `crates/live_viewer/src/ui/viewer.js:371`: `drawdown_reduce: Number(draft.drawdown_reduce),` The page converts the raw field text. `Number("")` is 0 in JavaScript.
- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:490`: `if !value.is_finite() || value < 0.0 {` The strategy process refuses only a negative value or a value that is not finite. It accepts 0, and `threshold_enabled` is `value > 0.0` at crates/strategy/src/state.rs:384.

**Recommendation.** In the `set-drawdown` branch of crates/live_viewer/src/ui/viewer.js, refuse an empty field and a value of 0 unless the operator uses an explicit control that disables the limit. Show a confirmation with the old and new values before `sendStrategyControl` sends `set_drawdown_params` or `set_mode`. Optionally, make `validate_drawdown_params` in strategy_control.rs require an explicit disable flag before it accepts 0.

**Verification.** One verifier examined the weakness and confirmed all quotes and line numbers, with severity info and no corrections. The verifier added that a status with no drawdown field also gives an empty draft; the writer of this entry did not check that added path again.

**Related entries.** [BUS-02](01-bus.md#bus-02), [CTL-01](#ctl-01), [CTL-04](#ctl-04)

<a id="ctl-17"></a>
### CTL-17 · Info · The control listener publishes its response on any reply subject that a request names

- Severity: Info. Status: Verified. Category: input-validation.
- Components: algo_mm_bot control listener; LiveViewer control relay; market_data NatsClient
- Locations: `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:422`, `crates/live_viewer/src/control.rs:52`, `crates/market_data/src/live_consume.rs:109`

The control listener publishes its response on the reply subject of a request with no check of that subject, and the documented NATS permissions give the strategy identity allow_responses: true. A requester with publish permission on a control subject can thus make the strategy identity publish one fixed-structure JSON message on a subject of its selection, for example a market data subject. This gives the requester no more than the control command already gives, and no direct attack is known; the LiveViewer reply inbox uses the process ID and a timestamp and is not random, and NatsClient::connect writes the SUB line for --strategy-control-subject with no subject check.

**Impact.** The strategy identity publishes one control response on a subject that the requester selects. A market data consumer cannot parse this message as an envelope. No direct attack is known.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:423`: `if let Err(error) = publish_control_response(&mut client, &reply, &response) {` The listener publishes on message.reply (line 422) with no check of the subject.
- `crates/live_viewer/src/control.rs:52`: `"_INBOX.live_viewer.{}.{}",` The reply inbox uses the process ID and the time in nanoseconds (lines 53-54). It is not random.

**Recommendation.** In the control listener loop in crates/runtime/src/bin/algo_mm_bot/strategy_control.rs, publish a control response only when the reply subject starts with `_INBOX.`. In request_control in crates/live_viewer/src/control.rs, add a random part to the inbox name. Check --strategy-control-subject for an empty value and white space before NatsClient::connect writes the SUB line.

**Verification.** One verifier examined this behavior and confirmed the code facts at severity info. The verifier added the bounded effect on a market data subject and corrected one line number for the control subject default (lines 95-96, not line 94).
