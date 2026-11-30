# Data Dashboard, Signal Viewer, and other web surfaces

This file has the findings with the prefix `WEB` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [WEB-01](#web-01) | Low | Verified | The Data Dashboard API sends a wildcard CORS header, and the local dev server does no Host or Origin check |
| [WEB-02](#web-02) | Low | Verified | The Data Dashboard deployment sets no security response headers, and the pages depend on inline scripts |
| [WEB-03](#web-03) | Low | Verified | The Signal Viewer HTTP server has no authentication, so each local account can read the trace |
| [WEB-04](#web-04) | Low | Verified | The Signal Viewer page puts `packet_update_index` and `packet_update_count` into innerHTML without an escape, thus a crafted trace runs script in the viewer origin |
| [WEB-05](#web-05) | Low | Verified | The documented setup gives the public Data Dashboard the read-write database URL of the ingestion services |
| [WEB-06](#web-06) | Low | Verified | The notebook launcher gives no transport security and no warning when the bind host is not loopback |
| [WEB-07](#web-07) | Low | Verified | The notebook start script writes the Jupyter token to a log file that other local accounts can read |
| [WEB-08](#web-08) | Low | Verified | The public coverage API serves the segment index of every colo, with object keys, and the documentation claims a colo list that does not exist |
| [WEB-09](#web-09) | Low | Verified | No rate limit or query timeout protects the public Data Dashboard API, and each request runs an expensive query on the shared database |
| [WEB-10](#web-10) | Low | Verified | The Data Dashboard API gives each DATABASE_URL to a Neon-only HTTP driver, which sends the full URL to a host that it derives from the database host name |
| [WEB-11](#web-11) | Low | Verified | The Signal Viewer HTTP server does not check the Host header, thus a hostile website can read the trace with DNS rebinding |
| [WEB-12](#web-12) | Low | Verified | The Signal Viewer HTTP server has no request limits: each `/trace.json` request reads the full trace into memory, and connections have no timeout |
| [WEB-13](#web-13) | Low | Verified | The Signal Viewer server trusts the trace index sidecar that is adjacent to the trace without an integrity check, and it writes the sidecar through a temporary file with a predictable name |
| [WEB-14](#web-14) | Info | Verified | A request target that the URL parser refuses stops the Data Dashboard dev server |
| [WEB-15](#web-15) | Info | Verified | The Signal Viewer expands a shared signal graph into a full tree, thus a small crafted strategy file causes exponential CPU, memory, and disk use |
| [WEB-16](#web-16) | Info | Verified | The coverage endpoint sends loosely validated `start`, `end`, and `exchange` values to Postgres, so a caller can cause database errors and error-log entries |
| [WEB-17](#web-17) | Info | Verified | The demo page loads a stylesheet from a third-party host with no integrity check |
| [WEB-18](#web-18) | Info | Verified | The simulation event list of the Signal Viewer script prints CSV fields to the terminal and does not remove control characters |
| [WEB-19](#web-19) | Info | Verified | Two README commands start a Python web server that listens on all network interfaces |
| [WEB-20](#web-20) | Info | Verified | Unused object-storage code stays in the Data Dashboard function module and puts upstream error text into the response if a later change connects it |
| [WEB-21](#web-21) | Info | Verified | The Data Dashboard deployment publishes the full data-dashboard directory, with function source, tests, and dev tools |

<a id="web-01"></a>
### WEB-01 · Low · The Data Dashboard API sends a wildcard CORS header, and the local dev server does no Host or Origin check

- Severity: Low. Status: Verified. Category: web-security.
- Components: data-dashboard/dev-server.cjs; Data Dashboard API handlers (sendJson)
- Locations: `data-dashboard/lib/coverage-core.js:923`, `data-dashboard/lib/hourly-stats-core.js:295`, `data-dashboard/dev-server.cjs:36`, `data-dashboard/lib/coverage-core.js:71`, `data-dashboard/lib/hourly-stats-core.js:38`, `data-dashboard/package.json:6`

`sendJson` and the OPTIONS replies add `Access-Control-Allow-Origin: *` to each API response, and the local dev server sends requests to the handlers with no check of `Host`, `Origin`, or `Sec-Fetch-Site`. When `npm run dev` runs with the repository `.env`, a hostile website in the browser of the operator can call the loopback API and read the segment index and the market stats of an installation that has no public dashboard. The absence of a `Host` check also permits DNS rebinding.

**Impact.** The website reads recorded instruments, colos, recording gaps, sizes, and object keys, and it can load the database through the browser of the operator. No credential leaks. On a deployed dashboard, the wildcard header also defeats an access rule that depends on the network position of the browser.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:923`: `res.setHeader("Access-Control-Allow-Origin", "*");` Each JSON response permits each origin to read it. data-dashboard/lib/hourly-stats-core.js:295 has the same line.
- `data-dashboard/dev-server.cjs:36`: `if (Object.hasOwn(handlers, pathname)) return handlers[pathname](req, res);` The dev server calls the handler with no check of the Host or Origin header.

**Recommendation.** Remove the `Access-Control-Allow-Origin` header from `sendJson` and from the OPTIONS replies in data-dashboard/lib/coverage-core.js and data-dashboard/lib/hourly-stats-core.js. In the request callback of data-dashboard/dev-server.cjs, refuse a request whose `Host` is not `127.0.0.1:<port>` or `localhost:<port>`, and refuse a request whose `Sec-Fetch-Site` is `cross-site`.

**Verification.** One verifier examined the weakness and confirmed each citation at severity low. The verifier added that the OPTIONS replies set the same header and that the absent `Host` check permits DNS rebinding without the wildcard header.

<a id="web-02"></a>
### WEB-02 · Low · The Data Dashboard deployment sets no security response headers, and the pages depend on inline scripts

- Severity: Low. Status: Verified. Category: web-security.
- Components: Data Dashboard front end; data-dashboard/vercel.json; data-dashboard/dev-server.cjs
- Locations: `data-dashboard/vercel.json:7`, `data-dashboard/index.html:962`, `data-dashboard/stats.html:660`, `data-dashboard/index.html:533`, `data-dashboard/stats.html:406`, `data-dashboard/dev-server.cjs:42`

data-dashboard/vercel.json has no `headers` entry, so the deployment sets no Content-Security-Policy, no frame restriction, no `X-Content-Type-Options`, and no `Referrer-Policy`. The pages build HTML from API data for `innerHTML`, and two interpolations use API fields without the escape function; they are safe only because the server makes the values. No injection exists at this commit, but a later omission of an escape has no second barrier, and each website can show the pages in a frame.

**Impact.** The direct effect is small: the site has no login and no action that changes state. The gap removes defense in depth for a public page that external developers copy.

**Evidence.**

- `data-dashboard/vercel.json:7`: `"rewrites": [` The last key of the file. The keys are buildCommand, outputDirectory, framework, installCommand, cleanUrls, and rewrites; no headers key exists (lines 1-17).
- `data-dashboard/index.html:962`: `` const dayLabel = `<span>${month}</span><span>${date.slice(-2)}</span>`; `` An API field goes into an HTML string without the escape function. data-dashboard/stats.html:660 does the same with `row.hour`.

**Recommendation.** Move the inline scripts into files, including the short scripts in the head of data-dashboard/index.html, data-dashboard/stats.html, and data-dashboard/coverage.html. Then add a `headers` block to data-dashboard/vercel.json with `Content-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'`, `X-Content-Type-Options: nosniff`, and `Referrer-Policy: no-referrer`, and set the same headers in data-dashboard/dev-server.cjs, because vercel.json does not apply there. Apply `esc` at data-dashboard/index.html:962 and data-dashboard/stats.html:660.

**Verification.** One verifier examined the weakness, read all `innerHTML` sinks, found no injection at this commit, and confirmed severity low. The verifier added that each page also has a short inline script in the head and that a vercel.json `headers` block does not apply to the dev server.

<a id="web-03"></a>
### WEB-03 · Low · The Signal Viewer HTTP server has no authentication, so each local account can read the trace

- Severity: Low. Status: Verified. Category: authentication.
- Components: Signal Viewer HTTP server (src/algo_trading/signal_sampling/signal_viewer/_server.py); docs/core-workflow/signal-viewer.md
- Locations: `src/algo_trading/signal_sampling/signal_viewer/_server.py:187`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:57`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:231`, `src/algo_trading/signal_sampling/signal_viewer_sim.py:765`, `src/algo_trading/signal_sampling/signal_viewer_sim.py:380`, `src/algo_trading/signal_sampling/signal_viewer/_builder.py:56`, `docs/core-workflow/signal-viewer.md:239`

`Handler.do_GET` serves `/trace.json`, `/trace-manifest.json`, and `/packets/<n>.json` to each caller with no credential check, and `log_message` discards the access log. On a host with more than one account, each local account reads the trace from the loopback port, although the build path keeps the trace file in a temporary directory with mode 0700. When the operator sets `--host` or `host=` to a non-loopback address, the trace is open to the network on plain HTTP, and the document has no text about access control.

**Impact.** The party reads signal parameters, the signal tree, signal values, and the actions, responses, and fills of a strategy simulation. This is confidential research information, not key material. The party cannot change data through the server, which has only GET handlers.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer/_server.py:192`: `if route == "/trace.json":` `do_GET` (line 187) returns the full trace with no token or credential check.
- `src/algo_trading/signal_sampling/signal_viewer_sim.py:765`: `parser.add_argument("--host", default=DEFAULT_HOST)` The host value goes to the server (line 646) with no check for a loopback address.

**Recommendation.** Add a random token for each run to the URL path in src/algo_trading/signal_sampling/signal_viewer/_server.py, print the URL with the token, and make `do_GET` reject each request without the token. Also compare the Host header with loopback names. Create the cache directory `target/signal-viewer-traces` with mode 0700. Add a security paragraph to docs/core-workflow/signal-viewer.md: the server has no login, keep it on loopback, and use an SSH tunnel from a different machine, as docs/core-workflow/live-viewer/README.md does for the Live Viewer.

**Verification.** One verifier examined the weakness and confirmed all locations at severity low. The verifier added that the trace cache copy on the script path gets default umask permissions, so the statement about a private directory is correct only for the temporary directory of `build_signal_viewer`. A DNS rebinding path from one report without a verdict is not confirmed; the Host header check in the recommendation covers it.

**Related entries.** [WEB-11](#web-11)

<a id="web-04"></a>
### WEB-04 · Low · The Signal Viewer page puts `packet_update_index` and `packet_update_count` into innerHTML without an escape, thus a crafted trace runs script in the viewer origin

- Severity: Low. Status: Verified. Category: web-security.
- Components: Signal Viewer page (src/algo_trading/signal_sampling/signal_viewer/_html.py); `serve_signal_viewer_trace` (src/algo_trading/signal_sampling/signal_viewer/_server.py)
- Locations: `src/algo_trading/signal_sampling/signal_viewer/_html.py:2981`, `src/algo_trading/signal_sampling/signal_viewer/_html.py:2900`, `src/algo_trading/signal_sampling/signal_viewer/_html.py:2909`, `src/algo_trading/signal_sampling/signal_viewer/_html.py:1311`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:528`, `src/algo_trading/signal_sampling/signal_viewer/_simulation.py:285`

The page script writes `frame.packet_update_index` and `frame.packet_update_count` into `innerHTML` without `escapeHtml`, and the server copies these fields from the trace with no type check. A person who supplies a crafted trace file or trace index to an operator who serves it with `serve_signal_viewer_trace` thus runs script in the viewer origin on loopback. The script can show false data and read all data that the server gives, which can include the signal tree of a local JSON strategy file whose path the trace names; it gets no keys or funds.

**Impact.** The attacker script runs in the browser of the operator in the viewer origin. It can show false books, signals, and simulation events, read all viewer data (including the signal identifiers, types, instruments, and dependency roles of a local strategy file that the trace names), and send requests to other loopback services. The attacker gets no direct access to keys or funds.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer/_html.py:2981`: `` $("position").innerHTML = `<span>packet ${{packetOrdinal}} of ${{lastPacketPosition()}}</span><span>update ${{updatePosition(frame)}} of ${{frame.packet_update_count}}</span>`; `` The raw trace fields go into `innerHTML` with no escape. The Python f-string doubles the braces.
- `src/algo_trading/signal_sampling/signal_viewer/_server.py:528`: `summary = {key: frame[key] for key in _FRAME_SUMMARY_KEYS if key in frame}` The server copies the frame fields into the manifest with no type check.

**Recommendation.** In src/algo_trading/signal_sampling/signal_viewer/_html.py, convert the values with `Number(...)` in `updatePosition` and at the `frame.packet_update_count` and packet ordinal uses in `render()`, or set the position text with `textContent`. In `_path_from_trace_value` (src/algo_trading/signal_sampling/signal_viewer/_simulation.py), refuse a `strategy_source` or `strategy_path` that is not in the directory of the trace. Add a Content-Security-Policy header in `_send`.

**Verification.** One verifier examined the weakness and confirmed it from the code at low severity. The verifier corrected two details: the raw `packet_index` value reaches the sink only with a crafted sidecar index, and the strategy file read needs a known path to a JSON file with a `signals` or `signal_specs` list.

**Related entries.** [WEB-13](#web-13)

<a id="web-05"></a>
### WEB-05 · Low · The documented setup gives the public Data Dashboard the read-write database URL of the ingestion services

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: Data Dashboard deployment documentation (docs/quickstart.md, docs/operations/dashboard.md, data-dashboard/README.md); Data Dashboard function (data-dashboard/lib); Segment index and market stats database
- Locations: `docs/quickstart.md:114`, `docs/quickstart.md:187`, `data-dashboard/README.md:25`, `docs/operations/dashboard.md:30`, `data-dashboard/lib/coverage-core.js:186`, `data-dashboard/lib/hourly-stats-core.js:69`, `src/algo_trading/market_data/metadata_db.py:92`, `src/algo_trading/market_stats/hourly_market_stats_db.py:119`

The quickstart tells the operator to use one database URL for the services that create and write the segment index and the market stats, and for the public Data Dashboard. The Data Dashboard function runs only SELECT statements, but its `DATABASE_URL` then holds a role that can change, delete, or drop the two tables. No document tells the operator to make a role with only SELECT, so a leak of the dashboard credential (for example through a malicious release of the npm dependency or a preview build) also gives write access.

**Impact.** The attacker changes or deletes rows of the segment index and of the market stats, or drops the tables. The Data Dashboard and research then use false coverage data. The upload job on a prod host takes `local_path` and `object_key` from segment index rows (src/algo_trading/market_data/sync.py:416, src/algo_trading/market_data/sync.py:433), so a forged row selects the local file that the job copies and the object key that it writes. With a role that has only SELECT, the same leak gives only data that the Data Dashboard already shows.

**Evidence.**

- `docs/quickstart.md:114`: `# Segment index and hourly stats services: use the SAME database URL.` The quickstart gives one URL to `DATABASE_URL`, `MARKET_DATA_SEGMENTS_DATABASE_URL`, and `MARKET_STATS_DATABASE_URL` (lines 112 to 116).
- `docs/quickstart.md:187`: `` `data-dashboard` and the same `DATABASE_URL`, then deploy. See `` The quickstart tells the operator to give the hosting project the same URL. The function reads only this variable (data-dashboard/lib/coverage-core.js:186, data-dashboard/lib/hourly-stats-core.js:69).

**Recommendation.** Create a database role for the Data Dashboard that has only SELECT on `market_data_segments` and `hourly_market_stats`, with a `statement_timeout` and a connection limit. Change docs/quickstart.md (steps 4, 5, and 7), data-dashboard/README.md, and docs/operations/dashboard.md to show a different `DATABASE_URL` for the Data Dashboard than `MARKET_DATA_SEGMENTS_DATABASE_URL` and `MARKET_STATS_DATABASE_URL`. Tell the operator to set the URL only for the production environment of the hosting project, not for preview environments.

**Verification.** One verifier examined the weakness and confirmed each quote and the severity low. The verifier noted that docs/operations/dashboard.md:30 says "the same database" and that the quickstart is the document that says the same URL. Two other reviewers reported the same weakness without a verdict; the code supports their statements that this entry uses.

**Related entries.** [DAT-05](08-data-files.md#dat-05), [DAT-06](08-data-files.md#dat-06), [DEP-03](09-deploy.md#dep-03), [DIS-06](12-disclosure.md#dis-06), [WEB-09](#web-09), [WEB-10](#web-10)

<a id="web-06"></a>
### WEB-06 · Low · The notebook launcher gives no transport security and no warning when the bind host is not loopback

- Severity: Low. Status: Verified. Category: network-transport.
- Components: scripts/notebooks/start_notebook_server.sh
- Locations: `scripts/notebooks/start_notebook_server.sh:168`, `scripts/notebooks/start_notebook_server.sh:5`, `scripts/notebooks/start_notebook_server.sh:24`

The launcher passes `NOTEBOOK_HOST` to `jupyter lab` as `--ip` with no check and no certificate option, and the usage text gives the variable with no warning. When an operator sets a bind host that is not loopback, Jupyter serves plain HTTP, so the token and all notebook traffic go in clear text. An attacker on the network path reads the token, connects to the port, and runs commands as the operator.

**Impact.** Code execution as the operator on the notebook host, and disclosure of research data.

**Evidence.**

- `scripts/notebooks/start_notebook_server.sh:168`: `--ip="$NOTEBOOK_HOST" \` The launcher gives the bind host to Jupyter with no check and adds no TLS option.
- `scripts/notebooks/start_notebook_server.sh:24`: `NOTEBOOK_HOST Bind host. Default: 127.0.0.1` The usage text names the variable and gives no warning about a bind host that is not loopback.

**Recommendation.** In scripts/notebooks/start_notebook_server.sh, refuse a `NOTEBOOK_HOST` that is not `127.0.0.1`, `::1`, or `localhost` unless the caller sets an explicit override variable or passes `--certfile`. Add to the usage text that remote access uses an SSH tunnel to the loopback port.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier limited the attacker to a party on the network path and added that the caller can pass Jupyter TLS options through the launcher arguments.

<a id="web-07"></a>
### WEB-07 · Low · The notebook start script writes the Jupyter token to a log file that other local accounts can read

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: scripts/notebooks/start_notebook_server.sh
- Locations: `scripts/notebooks/start_notebook_server.sh:105`, `scripts/notebooks/start_notebook_server.sh:104`, `scripts/notebooks/start_notebook_server.sh:89`, `scripts/notebooks/start_notebook_server.sh:91`, `scripts/notebooks/start_notebook_server.sh:128`, `scripts/notebooks/start_notebook_server.sh:34`, `scripts/notebooks/start_notebook_server.sh:8`, `scripts/notebooks/start_notebook_server.sh:166`

In daemon mode, the script creates `target/notebook_server/jupyter-<port>.log` with the umask of the calling shell (usually mode 0644 in a 0755 directory) and connects the output of JupyterLab to it. JupyterLab prints its URL with the login token to this log, and the script reads the token from the same log. A second local account that can search the checkout path reads the token, connects to the loopback port, and runs code as the operator.

**Impact.** The attacker gets code execution as the account that started the server. On a research host or prod host, that account is an operator account without sudo, so the result is lateral movement to an equal account and its personal credentials. On a control host with a second local account (not the documented model), the attacker also gets the SSH access of the operator to other hosts. The daemon child sets umask 022, so files that a notebook creates are also readable by all local accounts.

**Evidence.**

- `scripts/notebooks/start_notebook_server.sh:105`: `: >"$NOTEBOOK_LOG_FILE"` The script creates the log with the umask of the caller. No umask or chmod comes before this line. This line sets the mode of the log; the mode argument at line 91 has no effect on a file that exists.
- `scripts/notebooks/start_notebook_server.sh:128`: `grep -Eo 'http://(127\.0\.0\.1|localhost):[0-9]+/lab\?token=[^[:space:]]+' "$NOTEBOOK_LOG_FILE" \` The script itself reads the URL with the token from the log, which shows that the token is in the log.

**Recommendation.** In the daemon branch of scripts/notebooks/start_notebook_server.sh, set `umask 077` before line 104. Run `chmod 700` on `$NOTEBOOK_LOG_DIR` and `chmod 600` on the log file and the PID file after line 105, because `: >` does not change the mode of a file from an earlier run. Change line 91 to mode `0o600` and remove `os.umask(0o022)` at line 89. Remove the token line or the log when the server stops.

**Verification.** Two verifiers examined the weakness and confirmed the mechanism and all cited lines; one repeated the file mode steps in a scratch directory, and none started Jupyter. They disagree on the severity (medium and low). This entry uses low, because the attack needs a local account, an operator action, and a directory layout that the documented host model and the Ubuntu default do not give.

<a id="web-08"></a>
### WEB-08 · Low · The public coverage API serves the segment index of every colo, with object keys, and the documentation claims a colo list that does not exist

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: Data Dashboard API: /api/coverage (data-dashboard/lib/coverage-core.js); docs/operations/host-roles.md; docs/quickstart.md
- Locations: `data-dashboard/lib/coverage-core.js:107`, `data-dashboard/lib/coverage-core.js:12`, `data-dashboard/lib/coverage-core.js:402`, `data-dashboard/lib/coverage-core.js:695`, `data-dashboard/lib/hourly-stats-core.js:194`, `docs/operations/host-roles.md:125`, `data-dashboard/README.md:69`, `docs/quickstart.md:186`

`/api/coverage` accepts each `colo` name that matches a pattern; the code has no allow-list, although docs/operations/host-roles.md says that the Data Dashboard refuses a colo that it does not know and has a `COLOS` list. Without `summary=1`, a mode that the page does not use, the response gives the `object_key` of each segment as `file`, and the responses also give the table names. An external developer who follows the quickstart publishes the recorded instruments, recording gaps, data sizes, and object keys of each colo to anonymous callers, and the quickstart does not say that the deployment is public.

**Impact.** The caller learns each recorded instrument of each colo, the recording gaps, the data sizes, the object key of each segment, and the table names. These are not secrets, and the publication of coverage is the intended function for the repository owners. If a bucket permits anonymous reads, the object keys are direct download paths.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:107`: `const colo = requestUrl.searchParams.get("colo") || defaultColo(process.env);` The caller selects the colo. The only check is the pattern `COLO_NAME` at line 12. The file contains no `COLOS` list.
- `data-dashboard/lib/coverage-core.js:695`: `file: String(row.object_key || ""),` The detail query (line 402) selects `object_key`, and the response without `summary=1` returns it for each segment.

**Recommendation.** Remove the mode without `summary=1` from `handleCoverageRequest`, or remove the `file` field at data-dashboard/lib/coverage-core.js:695. Add an optional environment variable with the list of colos that the API serves, and make `requireColo` refuse other names. Remove the table names from the responses (`market_data_root` and `table` at data-dashboard/lib/hourly-stats-core.js:194). State in docs/quickstart.md and docs/operations/dashboard.md that the deployment is public, and show how to turn on the access protection of the hosting platform. Correct docs/operations/host-roles.md:125-126.

**Verification.** One verifier examined the weakness and confirmed each quote and line number at severity low, with no corrections. The verifier confirmed that the code has no `COLOS` list and that only the detail mode returns object keys.

<a id="web-09"></a>
### WEB-09 · Low · No rate limit or query timeout protects the public Data Dashboard API, and each request runs an expensive query on the shared database

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Data Dashboard API: /api/coverage and /api/hourly-stats (data-dashboard/lib); segment index schema (src/algo_trading/market_data/metadata_db.py)
- Locations: `data-dashboard/lib/coverage-core.js:128`, `data-dashboard/lib/coverage-core.js:408`, `data-dashboard/lib/coverage-core.js:357`, `data-dashboard/lib/coverage-core.js:341`, `data-dashboard/lib/coverage-core.js:99`, `data-dashboard/lib/hourly-stats-core.js:118`, `src/algo_trading/market_data/metadata_db.py:115`, `docs/quickstart.md:97`

The public endpoints have no rate limit, no caller check, and no statement or request timeout, and the 60-second CDN cache does not help because each different query string (or `refresh=1`) reaches the function. A `/api/coverage?summary=1` request with a 92-day range makes Postgres run two window functions and one aggregation on all segments in the range before `LIMIT` applies. The documentation puts the Data Dashboard and the writer services on one database, so an anonymous caller with many concurrent requests can make the Data Dashboard stop and delay spool ingestion, upload status updates, and the market stats job.

**Impact.** A temporary denial of service of the Data Dashboard, a delay of the segment index pipeline, and a bounded increase of usage-based cost. Spool events stay queued and ingestion tries again, so no segment and no index row is lost. Recorders and strategy processes continue, because they do not use the database.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:128`: `"Cache-Control": requestUrl.searchParams.get("refresh") === "1"` Line 129 sets `no-store` for `refresh=1`. An unknown parameter or a changed `start` also gives a new cache entry.
- `data-dashboard/lib/coverage-core.js:341`: `const sql = neon(databaseUrl, { fullResults: true });` The database client has no statement timeout and no request timeout. The same is true at data-dashboard/lib/hourly-stats-core.js:86.

**Recommendation.** Give the Data Dashboard its own read-only database role with a `statement_timeout` and a connection limit, and document it in docs/quickstart.md and data-dashboard/README.md. Add a request timeout in `createNeonQuery`. Document a rate-limit rule for `/api/*` at the hosting firewall as a required deployment step. Then decrease the query cost: add a lower time bound to the filter at data-dashboard/lib/coverage-core.js:357-359 (`segment_start_ns >= $2 - <one window>`) together with an index that starts with `colo, segment_start_ns` in src/algo_trading/market_data/metadata_db.py. Remove the public `refresh=1` bypass, and refuse unknown parameters before the database call. Correct data-dashboard/README.md:74: the rows that Postgres reads increase with the range and the history.

**Verification.** Two verifiers examined the weakness and confirmed the path from the public endpoint to the database; they disagree on the severity (medium and low), and this entry uses low because the impact is temporary and no data is lost. They corrected these points: the claim that each request scans the full history of a colo is probable but depends on the query plan, which no one measured; `refresh=1` is not necessary to miss the cache; the instrument list query of `/api/hourly-stats` is cheap; and rounding of `start` and `end` does not limit the number of valid URLs.

**Related entries.** [DIS-06](12-disclosure.md#dis-06), [WEB-05](#web-05), [WEB-10](#web-10)

<a id="web-10"></a>
### WEB-10 · Low · The Data Dashboard API gives each DATABASE_URL to a Neon-only HTTP driver, which sends the full URL to a host that it derives from the database host name

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: Data Dashboard API: database client (createNeonQuery); Data Dashboard documentation
- Locations: `data-dashboard/lib/coverage-core.js:341`, `data-dashboard/lib/hourly-stats-core.js:86`, `data-dashboard/package.json:9`, `docs/quickstart.md:96`, `data-dashboard/README.md:7`, `docs/operations/dashboard.md:14`

`createNeonQuery` gives each `DATABASE_URL` to the `@neondatabase/serverless` driver with no check of the host name. The driver opens no Postgres connection: it replaces the first label of the host name with `api.` and sends an HTTPS POST to that host with the full connection string, password included, in a request header. The documents say that the operator can host Postgres elsewhere, so a database host that is not a Neon endpoint sends the database credential to a host that a different party can control on a shared domain.

**Impact.** The Postgres user name and password go to a host that is not the database at each API request. The quickstart tells the operator to use one database for the segment index and the dashboard, so the credential can give access to the segment index. The dashboard also does not work with such a URL.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:341`: `const sql = neon(databaseUrl, { fullResults: true });` The code gives the URL to the Neon HTTP driver and does not examine the host name. data-dashboard/lib/hourly-stats-core.js:86 has the same line.
- `docs/quickstart.md:96`: `` connection through `DATABASE_URL`; you can host Postgres elsewhere. `` The quickstart permits a database host that is not a Neon endpoint.

**Recommendation.** In `createNeonQuery` (data-dashboard/lib/coverage-core.js and data-dashboard/lib/hourly-stats-core.js), refuse a `DATABASE_URL` whose host is not a Neon endpoint before the call to `neon()`, and write a clear message without the URL to the function log. Change docs/quickstart.md:95-96, data-dashboard/README.md:7, and docs/operations/dashboard.md:14 to say that the Data Dashboard works only with a Neon endpoint.

**Verification.** One verifier examined the weakness and confirmed it at severity low. The verifier read the published driver package of the version that data-dashboard/package-lock.json pins and confirmed the derived endpoint and the connection string header, which the reviewer did not confirm from the checkout. The writer of this entry did not read the driver package.

**Related entries.** [DIS-06](12-disclosure.md#dis-06), [WEB-05](#web-05), [WEB-09](#web-09)

<a id="web-11"></a>
### WEB-11 · Low · The Signal Viewer HTTP server does not check the Host header, thus a hostile website can read the trace with DNS rebinding

- Severity: Low. Status: Verified. Category: web-security.
- Components: Signal Viewer HTTP server (src/algo_trading/signal_sampling/signal_viewer/_server.py)
- Locations: `src/algo_trading/signal_sampling/signal_viewer/_server.py:188`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:196`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:57`, `src/algo_trading/signal_sampling/signal_viewer_sim.py:34`

`Handler.do_GET` selects the route from the request path only and does not read the Host header or the Origin header. A hostile page that uses DNS rebinding to the loopback address and the viewer port can thus read `/trace.json`, which holds signal parameters, the signal tree, the strategy file path, and the simulation actions, responses, and fills. The attacker gets confidential strategy research data, but no keys and no write access.

**Impact.** The attacker reads the full signal sampling trace: signal labels and parameters, the signal tree, the strategy file path, books, signal values, and each row of the simulation actions, responses, and fills. The attacker gets no keys and cannot change data.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer/_server.py:188`: `route = urlparse(self.path).path` This is the only request value that `do_GET` reads. The handler has no Host check.
- `src/algo_trading/signal_sampling/signal_viewer_sim.py:34`: `DEFAULT_PORT = 8765` The simulation viewer script uses a fixed, documented port, thus the attacker does not have to scan ports.

**Recommendation.** Add a Host header check at the start of `Handler.do_GET` in `_viewer_handler` (src/algo_trading/signal_sampling/signal_viewer/_server.py). Accept only `127.0.0.1:<port>`, `localhost:<port>`, and the configured host and port. Send status 403 for all other values. A random token in the viewer URL is a second control that also stops this attack.

**Verification.** One verifier examined the weakness and confirmed all code facts and the low severity. The verifier added two preconditions: the attacker page must use the viewer port, and some browsers show a permission prompt. No browser test was done.

**Related entries.** [WEB-03](#web-03)

<a id="web-12"></a>
### WEB-12 · Low · The Signal Viewer HTTP server has no request limits: each `/trace.json` request reads the full trace into memory, and connections have no timeout

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Signal Viewer HTTP server (src/algo_trading/signal_sampling/signal_viewer/_server.py)
- Locations: `src/algo_trading/signal_sampling/signal_viewer/_server.py:196`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:239`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:57`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:186`

The server starts one thread for each connection with no maximum, reads the full trace into memory for each `/trace.json` request, and sets no handler timeout. A client that opens many connections and does not read the responses makes the viewer process hold one trace copy for each connection, and an idle connection holds its thread with no time limit. This is a hardening gap: the realistic new exposure is a viewer that binds to a non-loopback host, which is not the default.

**Impact.** The memory use of the viewer process is the number of open requests multiplied by the trace size, thus the viewer can stop or the host can get memory pressure. On the browser path, the browser limits the connections and reads the responses, thus the memory use is small.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer/_server.py:196`: `trace_path.read_bytes(),` Each `/trace.json` request reads the full trace file into memory.
- `src/algo_trading/signal_sampling/signal_viewer/_server.py:57`: `self._httpd = ThreadingHTTPServer((self.host, self.port), handler)` One thread for each connection, with no maximum. The `Handler` class sets no `timeout`.

**Recommendation.** In `_viewer_handler` (src/algo_trading/signal_sampling/signal_viewer/_server.py), send the trace file in blocks with `shutil.copyfileobj` instead of `trace_path.read_bytes()`, and set `timeout` on the `Handler` class (for example 30 seconds). Add a limit on concurrent connections in `SignalViewerServer.start` if a non-loopback host stays permitted.

**Verification.** One verifier examined the weakness and confirmed the code facts at low severity, with changes. The verifier corrected the impact: a local account gets almost no new capability, the statement that the attack can stop production processes is not specific to the viewer, and the browser path gives small memory use.

<a id="web-13"></a>
### WEB-13 · Low · The Signal Viewer server trusts the trace index sidecar that is adjacent to the trace without an integrity check, and it writes the sidecar through a temporary file with a predictable name

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Signal Viewer trace index (`_load_trace_index`, `_write_trace_index`, `copy_signal_viewer_trace_index` in src/algo_trading/signal_sampling/signal_viewer/_server.py)
- Locations: `src/algo_trading/signal_sampling/signal_viewer/_server.py:366`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:393`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:395`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:428`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:429`

`_load_trace_index` accepts a sidecar index file adjacent to the trace when only the schema version, the trace size, and the trace modification time agree, and the server then serves the sidecar `manifest` as `/trace-manifest.json`. `_write_trace_index` writes through a temporary file with a fixed name, and `Path.write_text` follows a symbolic link. A local user who can write in the trace directory can thus make the viewer show false data, or make the operator replace the content of one of the operator's files with index JSON.

**Impact.** The attacker controls the manifest that the viewer shows for the trace of the operator, which gives false viewer data. Together with the unescaped manifest fields in the page script, the false manifest can run script in the viewer page. The symbolic link path replaces the content of one file that the operator can write with JSON text.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer/_server.py:393`: `if trace.get("size") != trace_stat.st_size:` The sidecar check uses only the schema version, the size, and the modification time. There is no owner check and no content hash.
- `src/algo_trading/signal_sampling/signal_viewer/_server.py:428`: `temp_path = index_path.with_name(f".{index_path.name}.tmp")` The temporary file has a fixed, predictable name, and `temp_path.write_text` at line 429 follows a symbolic link.

**Recommendation.** In `_load_trace_index` and `_write_trace_index` (src/algo_trading/signal_sampling/signal_viewer/_server.py), use the sidecar only when the current user owns the trace directory and no other account can write in it; in all other cases, build the index in memory. Make the temporary file with `tempfile.NamedTemporaryFile(dir=..., delete=False)` instead of the fixed name. Apply the same rule to `copy_signal_viewer_trace_index`, which uses the same functions.

**Verification.** One verifier examined the weakness and confirmed the code facts, the locations, and the low severity. The verifier added limits: the false index adds impact only in a sticky directory and fails when the server writes the trace again at start, and the script impact depends on a separate weakness in the page script that this verifier did not examine.

**Related entries.** [WEB-04](#web-04)

<a id="web-14"></a>
### WEB-14 · Info · A request target that the URL parser refuses stops the Data Dashboard dev server

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: data-dashboard/dev-server.cjs
- Locations: `data-dashboard/dev-server.cjs:35`

The request listener of the dev server calls `new URL(req.url, ...)` with no try/catch and the file has no handler for an uncaught exception. A request target such as `//` makes the call throw, and the process stops. Only the local dev server is affected; the deployed handlers catch the error.

**Impact.** The local Data Dashboard stops until the operator starts it again. The deployed site is not affected.

**Evidence.**

- `data-dashboard/dev-server.cjs:35`: `const pathname = new URL(req.url, "http://localhost").pathname;` The parse is in a synchronous listener with no try/catch. The targets `//` and `//[` make it throw.
- `data-dashboard/dev-server.cjs:47`: `}).listen(port, "127.0.0.1", () => {` The server binds to the loopback address only.

**Recommendation.** In the request listener of data-dashboard/dev-server.cjs, put the `new URL` call in a try/catch and return status 400 when it throws.

**Verification.** One verifier confirmed the weakness and the severity info, and reproduced the exception with node without a listening socket. The verifier added that the simpler target `//` also stops the server.

<a id="web-15"></a>
### WEB-15 · Info · The Signal Viewer expands a shared signal graph into a full tree, thus a small crafted strategy file causes exponential CPU, memory, and disk use

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: Signal Viewer signal tree (`_signal_tree_from_spec`, `_signal_tree`)
- Locations: `src/algo_trading/signal_sampling/signal_viewer/_signals.py:79`, `src/algo_trading/signal_sampling/signal_viewer/_signals.py:74`, `src/algo_trading/signal_sampling/signal_viewer/_signals.py:16`, `src/algo_trading/signal_sampling/signal_viewer/_simulation.py:134`, `src/algo_trading/signal_sampling/signal_viewer/_simulation.py:150`, `src/algo_trading/signal_sampling/signal_viewer/_simulation.py:261`, `src/algo_trading/signal_sampling/signal_viewer/_server.py:110`

`_signal_tree_from_spec` builds a shared signal again for each path that reaches it, and the `seen` set stops only a cycle on the current path. A strategy file with a chain of N signal specs, where each spec refers two times to the next spec, gives a tree of 2^N - 1 nodes before the server starts. The Signal Viewer is a local research tool and the operator can stop the process, thus there is no access to data and no effect on trading.

**Impact.** The viewer process uses much CPU time and memory, and it writes the expanded tree into the trace file. A chain of more than approximately 1000 specs causes a `RecursionError` that the caller does not catch, thus the serve call fails. A legitimate strategy with many shared signals can cause the same growth.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer/_signals.py:79`: `child = _signal_tree_from_spec(` The function calls itself for each reference. There is no cache for a shared signal and no limit for nodes or depth. Line 74 (`next_seen = {*seen, signal_id}`) makes a new set for each path, thus it stops only cycles.
- `src/algo_trading/signal_sampling/signal_viewer/_simulation.py:134`: `signal_trees = _signal_trees_from_specs(root_ids, signal_specs, labels=labels)` The enrich step builds the tree from the `strategy.json` file adjacent to the trace (line 261-262). `_server.py:110` calls this step before the server starts. Line 150 writes the expanded tree into the trace file.

**Recommendation.** In `_signal_tree_from_spec` and `_signal_tree` (src/algo_trading/signal_sampling/signal_viewer/_signals.py), build each shared signal one time with a cache by signal ID. Add a node limit (for example 10000) and stop with an error above it. In `_enrich_viewer_trace_signal_tree_from_strategy`, also catch `RecursionError`.

**Verification.** One verifier examined the weakness, repeated the growth measurement, and confirmed it at severity info. The verifier corrected the node count to 2^N - 1, added the write of the expanded tree into the trace file and the `RecursionError` failure mode, and changed the recommendation to a cache plus a node limit.

**Related entries.** [ROB-11](13-robustness.md#rob-11)

<a id="web-16"></a>
### WEB-16 · Info · The coverage endpoint sends loosely validated `start`, `end`, and `exchange` values to Postgres, so a caller can cause database errors and error-log entries

- Severity: Info. Status: Verified. Category: input-validation.
- Components: Data Dashboard API: /api/coverage parameter handling (data-dashboard/lib/coverage-core.js)
- Locations: `data-dashboard/lib/coverage-core.js:873`, `data-dashboard/lib/coverage-core.js:362`, `data-dashboard/lib/coverage-core.js:104`, `data-dashboard/lib/coverage-core.js:55`

`parseIsoToNs` uses `Date.parse`, which accepts loose formats and far-future years, and the handler checks only the order and the 92-day length of the range. A time value outside the bigint range, or an `exchange` value with a NUL character, goes to the database as a bound parameter and is expected to cause a database error, a 500 response, and one error-log entry. No data leaks and no injection exists, but a caller can fill the function log and hide real errors.

**Impact.** Each such request causes a 500 response with generic text and one error entry in the function log. A valid request also causes a database round trip, so the added effect is only the log noise.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:873`: `const ms = Date.parse(value || "");` The parser accepts loose date formats and years that give a nanosecond value larger than the bigint range.
- `data-dashboard/lib/coverage-core.js:362`: `const params = [String(endNs), String(startNs), colo, ...(exchanges === null ? [] : [exchanges])];` The values go to the query as text parameters with no limit check. For a very large year the text has exponent form.

**Recommendation.** In `parseIsoToNs`, accept only a strict ISO 8601 UTC pattern, and refuse a time after tomorrow or before the year of the first recording. In `handleCoverageRequest`, limit the number and the length of `exchange` and `family` values, and accept only letters, digits, `.`, `_`, and `-`. Return status 400 for each refused value.

**Verification.** One verifier confirmed the parameter path and the severity info, and reproduced the parsed values with node. The verifier corrected the range limit to 92 days and noted that the exact Postgres error was not run; the repository supports the path up to the driver call.

<a id="web-17"></a>
### WEB-17 · Info · The demo page loads a stylesheet from a third-party host with no integrity check

- Severity: Info. Status: Verified. Category: web-security.
- Components: demo/index.html
- Locations: `demo/index.html:8`, `demo/index.html:7`

The demo page loads a font stylesheet from a third-party host. The link has no integrity attribute and the page has no Content-Security-Policy. The third party gets a request each time the page opens, and a changed stylesheet can change the appearance of the page, but a stylesheet cannot run script and the page holds no secret and signs no order.

**Impact.** The effect is a small privacy leak (the IP address of the user goes to the third party) and a possible false display of the page content.

**Evidence.**

- `demo/index.html:8`: `<link rel="stylesheet" href="https://rsms.me/inter/inter.css" />` The stylesheet comes from a third-party host with no integrity attribute.

**Recommendation.** Put the font files in the repository and load them from a local stylesheet in demo/index.html, as the Data Dashboard does with data-dashboard/fonts/. Remove the `preconnect` and `stylesheet` links at demo/index.html:7-8.

**Verification.** One verifier confirmed the two links, the absence of an integrity attribute and of a Content-Security-Policy, and the severity info. The verifier corrected only a line range in the mitigation text.

<a id="web-18"></a>
### WEB-18 · Info · The simulation event list of the Signal Viewer script prints CSV fields to the terminal and does not remove control characters

- Severity: Info. Status: Verified. Category: injection.
- Components: Signal Viewer simulation script, options --list-actions and --list-fills (src/algo_trading/signal_sampling/signal_viewer_sim.py)
- Locations: `src/algo_trading/signal_sampling/signal_viewer_sim.py:898`, `src/algo_trading/signal_sampling/signal_viewer_sim.py:890`, `src/algo_trading/signal_sampling/signal_viewer_sim.py:857`

The table output of `--list-actions` and `--list-fills` prints each text field of the actions or fills CSV file with `str(value)` and applies no filter. A crafted CSV file can thus send terminal escape sequences to the terminal of the operator, which can hide or change displayed text or change the window title. The code shows no path from this output to keys, funds, or command execution.

**Impact.** The attacker can change or hide text on the terminal of the operator and can change the window title. No stronger effect is confirmed.

**Evidence.**

- `src/algo_trading/signal_sampling/signal_viewer_sim.py:857`: `event[field] = row.get(field, "")` `_simulation_event_row` copies each CSV field with no change.
- `src/algo_trading/signal_sampling/signal_viewer_sim.py:898`: `return "" if value is None else str(value)` `_table_value` returns the text with no removal of control characters, and `_print_event_table` prints it at line 890.

**Recommendation.** In `_table_value` in src/algo_trading/signal_sampling/signal_viewer_sim.py, replace each control character (below U+0020, and U+007F to U+009F) with a visible escape. Do not apply `unicode_escape` to the full string, because that also changes text that is not ASCII. Keep the column width calculation on the result of `_table_value`, as line 881 does.

**Verification.** One verifier examined the weakness and confirmed each code fact, the reachability from `main`, and the severity info. The verifier added that the row must have a timestamp in the selected window and narrowed the recommendation to control characters only.

<a id="web-19"></a>
### WEB-19 · Info · Two README commands start a Python web server that listens on all network interfaces

- Severity: Info. Status: Verified. Category: configuration-default.
- Components: demo/README.md; apps/live-viewer/README.md
- Locations: `demo/README.md:12`, `apps/live-viewer/README.md:22`

Two README files give a `python3 -m http.server` command with no `--bind` argument, and this module then listens on all network interfaces. A party with network access to the port can get the served files: the demo pages, or the static Live Viewer front end files, which include the generated `config.js` with the backend URL after a build. The files hold no secret and are public after the release, thus the result is only an open port that is not necessary.

**Impact.** Small. The content of `demo/` and of `apps/live-viewer` is visible on the network. The content has low sensitivity.

**Evidence.**

- `demo/README.md:12`: `python3 -m http.server 8000 --directory demo` The command has no `--bind` argument. The help text of `http.server` says `(default: all interfaces)`. Line 15 tells the user to open a `localhost` address, thus a loopback bind is sufficient.
- `apps/live-viewer/README.md:22`: `python3 -m http.server 8788` The same pattern for local static testing. The command serves the current directory, `apps/live-viewer`, on all interfaces.

**Recommendation.** Add `--bind 127.0.0.1` to the command at demo/README.md:12 and to the command at apps/live-viewer/README.md:22.

**Verification.** One verifier examined the demo command, confirmed it at severity info, and added the second location in the front end README. A second member with no verdict reports that second command, and the code supports it.

<a id="web-20"></a>
### WEB-20 · Info · Unused object-storage code stays in the Data Dashboard function module and puts upstream error text into the response if a later change connects it

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: data-dashboard/lib/coverage-core.js (loadCoverageFromBucket and its helpers); data-dashboard/lib/coverage-cache.js
- Locations: `data-dashboard/lib/coverage-core.js:297`, `data-dashboard/lib/coverage-core.js:321`, `data-dashboard/lib/coverage-core.js:517`, `data-dashboard/lib/coverage-core.js:212`, `data-dashboard/lib/coverage-core.js:939`

The request handler calls only the database loader, so no HTTP request gets to `loadCoverageFromBucket` at this commit. The module continues to export that function, which puts the first 300 characters of a storage error body into `warnings` in a 200 response; the generic 5xx error text does not cover that field. If a later change connects the path, an anonymous caller can read storage details such as the access key ID and the bucket name, but not the secret access key.

**Impact.** No effect at this commit. A later change that connects this path can disclose storage details from per-manifest read errors to anonymous callers.

**Evidence.**

- `data-dashboard/lib/coverage-core.js:517`: `` throw new Error(`S3 request failed with HTTP ${response.status}: ${body.slice(0, 300)}`); `` The error message contains the start of the upstream error body.
- `data-dashboard/lib/coverage-core.js:321`: `` warnings.push(`failed to read ${key}: ${error.message}`); `` The message goes into `warnings`, which line 335 copies into the response data.

**Recommendation.** Delete `loadCoverageFromBucket`, `buildCatalogConfigFromEnv`, `signedFetch`, and the other object-storage helpers from data-dashboard/lib/coverage-core.js, delete data-dashboard/lib/coverage-cache.js, and delete their tests.

**Verification.** One verifier confirmed each quoted line, confirmed that only tests call the object-storage functions, and confirmed the severity info. The verifier limited the hypothetical impact: only per-manifest read errors go to `warnings`, and a storage error body does not contain the secret access key.

<a id="web-21"></a>
### WEB-21 · Info · The Data Dashboard deployment publishes the full data-dashboard directory, with function source, tests, and dev tools

- Severity: Info. Status: Verified. Category: information-disclosure.
- Components: .vercelignore; data-dashboard/vercel.json
- Locations: `data-dashboard/vercel.json:3`, `data-dashboard/vercel.json:2`, `.vercelignore:4`, `data-dashboard/.gitignore:2`

The ignore file keeps each path below data-dashboard/, and the deployment config sets no build command and uses the directory itself as the output directory. The hosting platform then can serve the function libraries, the tests, the dev server, and the README as static files, and a CLI deployment from a working tree also uploads an env file that an operator puts below data-dashboard/. All tracked content becomes public with the release, so the remaining risk is a file that an operator adds to this directory.

**Impact.** The site discloses server source, query text, and test fixture values that the repository release also makes public. A file that an operator puts below data-dashboard/ can become public or go to the hosting provider.

**Evidence.**

- `data-dashboard/vercel.json:3`: `"outputDirectory": ".",` The output directory is the full data-dashboard directory. Line 2 sets the build command to null.
- `.vercelignore:4`: `!data-dashboard/**` The ignore file keeps each path below data-dashboard/. No rule drops tests, lib, README, the dev server, or env files.

**Recommendation.** Move the pages, scripts, styles, and fonts into data-dashboard/public/ and set `outputDirectory` in data-dashboard/vercel.json to that directory. Add `data-dashboard/tests/`, `data-dashboard/README.md`, `data-dashboard/dev-server.cjs`, and `data-dashboard/.env*` to `.vercelignore`.

**Verification.** One verifier confirmed the code facts and the severity info. The verifier noted that the static serving of each uploaded file and the default ignore list of the hosting CLI are platform behavior that the repository cannot prove, and that the test fixture values are not shown to be production values.
