# Segment files, replay, sync, and database tools

This file has the findings with the prefix `DAT` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [DAT-01](#dat-01) | Medium | Verified | A fetch writes each segment to the path that a manifest gives, with no containment in the market data root |
| [DAT-02](#dat-02) | Medium | Verified | A signal sampling spec sets the output file path with no limit and puts attacker lines in the file |
| [DAT-03](#dat-03) | Medium | Verified | A simulation spec truncates and writes files at any path before the replay starts |
| [DAT-04](#dat-04) | Medium | Verified | The availability manifest archive extraction follows a symbolic link member out of the destination |
| [DAT-05](#dat-05) | Medium | Verified | The upload job copies each local path that a segment index row names to an object key that the row also names |
| [DAT-06](#dat-06) | Medium | Verified | The database URL templates use sslmode=require, and the psql helper does not require server authentication |
| [DAT-07](#dat-07) | Low | Verified | Catalog directory names come from segment index rows and segment headers with no validation |
| [DAT-08](#dat-08) | Low | Verified | Fetched segments have no integrity anchor outside the bucket, and the hash check is optional |
| [DAT-09](#dat-09) | Low | Verified | On-chain replay uses the receive time, the block position, and the snapshot time from rows without range checks, so one value stops a feed with no error or makes replay read all history |
| [DAT-10](#dat-10) | Low | Verified | Perpl replay takes price and size decimals from the segment header or sidecar with no upper limit |
| [DAT-11](#dat-11) | Low | Verified | Replay does not detect a missing segment in the middle of a range, and the simulation Feed stays valid through the hole |
| [DAT-12](#dat-12) | Low | Verified | Replay takes the market identity and the units from the first header or sidecar that names the instrument, with no authentication and no cross-check |
| [DAT-13](#dat-13) | Low | Verified | Signal sampling writes text cells into the sample table without quotes |
| [DAT-14](#dat-14) | Low | Verified | The post-trade CSV writer does not neutralize spreadsheet formulas in text cells |
| [DAT-15](#dat-15) | Low | Verified | The remote research client copies and reads results from the research host with no size limit |
| [DAT-16](#dat-16) | Low | Verified | The remote simulation job directory uses start_ns and end_ns from the spec without validation |
| [DAT-17](#dat-17) | Low | Verified | UNIV3 replay uses the pool address from a segment header as a directory name with no format check |
| [DAT-18](#dat-18) | Low | Verified | A JSON simulation spec makes the remote research client upload a local JSON file that the spec selects to the research host |
| [DAT-19](#dat-19) | Low | Verified | A recursive writer schema in a segment causes unlimited recursion in the decoder and a stack overflow that aborts the process |
| [DAT-20](#dat-20) | Low | Verified | Example notebooks read the SSH host config from a sibling directory outside the checkout |
| [DAT-21](#dat-21) | Low | Verified | Segment recovery and compaction write through fixed temporary names and follow symbolic links |
| [DAT-22](#dat-22) | Low | Verified | The market lookup reads segment headers with `apache_avro::Reader`, which reserves memory from an entry count in the file |
| [DAT-23](#dat-23) | Low | Verified | The remote research config has a fixed default bucket |
| [DAT-24](#dat-24) | Low | Verified | The segment decoder does not compare an array item count with the remaining input, so items of zero bytes give a loop that does not end in practical time |
| [DAT-25](#dat-25) | Low | Verified | The segment decoder sets no limit on the decompressed size of a block or on the file size |
| [DAT-26](#dat-26) | Info | Verified | A crafted segment header stops the catalog and segment index tools with an error that no code catches |
| [DAT-27](#dat-27) | Info | Verified | A signal sampling spec can use memory and disk space with no limit |
| [DAT-28](#dat-28) | Info | Verified | A simulation case name that starts with a hyphen becomes a tar option on the research host |
| [DAT-29](#dat-29) | Info | Verified | Feed replay prints strings from segments to the terminal without removal of control characters |
| [DAT-30](#dat-30) | Info | Verified | Replay of level-archive, Hyperliquid, and Databento segments accepts prices and sizes that are not finite |
| [DAT-31](#dat-31) | Info | Verified | The Kuru backpopulate script sends ClickHouse Basic credentials on a cleartext http URL |
| [DAT-32](#dat-32) | Info | Verified | The segment compactor accepts any path from a spool event |
| [DAT-33](#dat-33) | Info | Verified | The simulator section of a simulation spec ignores unknown keys, so a misspelled latency key gives zero latency |

<a id="dat-01"></a>
### DAT-01 · Medium · A fetch writes each segment to the path that a manifest gives, with no containment in the market data root

- Severity: Medium. Status: Verified. Category: path-traversal.
- Components: Market data sync fetch plan (src/algo_trading/market_data/sync.py: build_fetch_partition_plan, execute_fetch_plan); Research prefetch (src/algo_trading/signal_sampling/cloud_prefetch.py, RemoteHistoricalResearchClient in src/algo_trading/signal_sampling/historical_research.py); Manifest export from the segment index (src/algo_trading/market_data/metadata_db.py: _relative_path_from_row); Market stats job in fetch mode (src/algo_trading/deployment/market_stats_job.py); Upload plan, secondary sink (src/algo_trading/market_data/sync.py: build_upload_plan)
- Locations: `src/algo_trading/market_data/sync.py:693`, `src/algo_trading/market_data/sync.py:692`, `src/algo_trading/market_data/sync.py:764`, `src/algo_trading/market_data/sync.py:745`, `src/algo_trading/market_data/sync.py:697`, `src/algo_trading/market_data/metadata_db.py:877`, `src/algo_trading/signal_sampling/historical_research.py:222`, `src/algo_trading/market_data/sync.py:313`

The fetch plan reads the `path` field of each segment entry in a manifest and joins it to the market data root with pathlib. No code refuses an absolute path or a `..` part, and no code confirms that the result is below the root. The fetch then makes the parent directories and runs `rclone copyto` to that local path. A party that can write to the object storage bucket thus gets a file write, with attacker content, as the user that runs the fetch on a different host: root for a remote research job by default, and the service user for the market stats job in fetch mode.

**Attacker.** A party that can write to the object storage bucket (the catalog prefix and the data prefix). Examples: a compromised service account on a host that holds the rclone config, a local account in the service group on such a host, a holder of a leaked credential, or the object storage provider. A party that can write only segment index rows controls the manifest path but not the file content.

**Preconditions.** 1. The attacker can replace `{colo}/catalog/v1/<partition>/manifest.json` and can add one object below `{colo}/market-data/v1/`. The deployment tools install the rclone config with mode 0640 and the service group, on prod hosts and on research hosts (src/algo_trading/deployment/hosts.py:351-353). 2. A fetch runs for that partition. A remote research job refreshes the manifest by default (src/algo_trading/signal_sampling/historical_research.py:295). Other entry points are `sync.py fetch-partition --execute` (src/algo_trading/market_data/sync.py:875), the market stats job in fetch mode, and the Signal Viewer with a cloud source, which is off by default (src/algo_trading/signal_sampling/signal_viewer/_builder.py:47). The market stats job in fetch mode builds its manifests from segment index rows (src/algo_trading/deployment/market_stats_job.py:301), so for that job the attacker also needs write access to the segment index. 3. The user that runs the fetch can write the target path. The example research host config sets `ssh_user` to root (control-repo-example/deploy/hosts/fal1/research-host.json:3).

**Attack path.**

1. The attacker writes a manifest for one partition to the catalog prefix of the bucket. One segment entry has an absolute `path` with three or more directory levels, for example a Python module in the repository checkout on the host or a systemd unit file. The entry has the SHA-256 of the attacker payload.
2. The attacker stores the payload in the bucket at the data prefix plus the same path. `_clean_part` removes only the outer slashes, so the remote key is the data prefix plus the path (src/algo_trading/market_data/sync.py:999).
3. An operator starts a research job. `_remote_prefetch_command` builds a `prefetch ... --execute --refresh-manifest` command, and the client sends it through SSH as the configured user (src/algo_trading/signal_sampling/historical_research.py:754, :769, :772, :804).
4. On the host, `prefetch_market_data` downloads the manifest and builds the plan again from it (src/algo_trading/signal_sampling/cloud_prefetch.py:108-128).
5. `build_fetch_partition_plan` reads `segment["path"]` and computes `market_data_root / relative_path` (src/algo_trading/market_data/sync.py:692-693). pathlib returns an absolute right operand unchanged. A path with fewer than four parents raises IndexError at sync.py:697 and stops the plan, so a target such as a file directly below `/root/.ssh` does not work as an absolute path.
6. The window filter keeps the action because the file stem does not start with digits (src/algo_trading/signal_sampling/cloud_prefetch.py:272-273). `segment_batches` keeps only groups of two or more actions, so one hostile entry stays a single action (src/algo_trading/market_data/fetch_batch.py:57). Two or more absolute entries in one manifest go into a batch that fails, so the attacker writes one file for each partition.
7. `execute_fetch_plan` makes the parent directory and runs `rclone copyto <remote path> <local path>` (src/algo_trading/market_data/sync.py:745, :764). The file is written before the hash check. The hash check compares the file with the value from the same manifest (sync.py:765-767).
8. The next Python job on the host imports the changed module, or systemd loads the changed unit file. The attacker code runs as the user of that job.
9. Variant for the market stats job in fetch mode: the attacker writes a segment index row whose `object_key` has two slashes after the data prefix. `_relative_path_from_row` then returns an absolute path (src/algo_trading/market_data/metadata_db.py:872-877), and `export-manifests` puts it in the manifest that the job fetches from. The job writes the object from the bucket to that path as the service user (src/algo_trading/deployment/market_stats_job.py:341).

**Impact.** The attacker creates or replaces one file for each fetched partition, with attacker content, with the rights of the fetch user. On a research host with the example config, the fetch user is root, so the attacker gets code execution as root. That host holds no strategies and no signing keys in the default role. A prod host that takes research jobs as root (docs/operations/host-roles.md:175) gives the attacker root on a host with strategy secrets. On a control host, a local prefetch or the Signal Viewer with a cloud source writes with the rights of the operator. The market stats job in fetch mode writes as the service user. On a prod host, that user owns the checkout and each strategy secrets.env (docs/operations/users-and-permissions.md:34, :54), so a write as that user there leads to code execution as the service user and to the signing keys. The main gain is movement between trust levels: from a service group account or one compromised host to root or the service user on a different host. The repository does not show the file mode that rclone gives a new file, so the path to code execution goes through files that need no execute bit. A secondary sink exists in `build_upload_plan`, which uses the same unchecked join for the local source file (src/algo_trading/market_data/sync.py:312-313, :380). It needs a hostile manifest in the local catalog and a manifest-driven upload, which is not the default production upload path (src/algo_trading/deployment/services.py:484-490).

**Evidence.**

- `src/algo_trading/market_data/sync.py:692`: `relative_path = str(segment["path"])` The path comes from the manifest with no validation.
- `src/algo_trading/market_data/sync.py:693`: `local_path = market_data_root / relative_path` pathlib returns an absolute right operand unchanged and keeps `..` parts. No containment check follows.
- `src/algo_trading/market_data/sync.py:764`: `results.append(runner([rclone_bin, "copyto", action.remote_path, action.local_path]))` The fetch writes the remote object to the local path that the manifest selects.
- `src/algo_trading/market_data/sync.py:765`: `if action.kind == "download_segment" and action.sha256:` The hash check runs after the copy and uses the hash from the same manifest.
- `src/algo_trading/signal_sampling/historical_research.py:222`: `user: str | None = "root"` A remote research job runs the fetch as root by default. Line 253 uses the same default for `ssh_user` of a host config.
- `src/algo_trading/deployment/hosts.py:351`: `mode="0640",` The rclone config is readable by the service group on each host that gets it (owner root at line 352, group at line 353).

**Existing mitigations.** The attacker needs a bucket write credential. The example rclone config uses an HTTPS endpoint (control-repo-example/deploy/rclone.conf.example:6), so an attacker on the network path cannot change a manifest. `_clean_partition` checks only that the partition argument has four parts (src/algo_trading/market_data/sync.py:1002-1006). The `parents[3]` expression at sync.py:697 refuses a path with fewer than four parents, as a side effect and not as a control. The SHA-256 check uses the hash from the manifest and runs after the write, so it does not stop a hostile manifest. The market stats job in fetch mode runs as the service user, not as root, and fetches into a scratch directory, but no check keeps a path in that directory.

**Recommendation.** In `build_fetch_partition_plan` (src/algo_trading/market_data/sync.py), validate `segment["path"]` before use: refuse an absolute path, a `..` part, an empty part, and a control character, and accept only the known market directory layout with a `YYYY/MM/DD` directory and a segment file name. Resolve `local_path` and refuse it if it is not below the resolved `market_data_root`. Apply the same check to the sidecar directory (sync.py:697-711), to `build_upload_plan` (sync.py:312-313), and to `_relative_path_from_row` in src/algo_trading/market_data/metadata_db.py. In `execute_fetch_plan`, download each segment to a temporary file, check the SHA-256, and then move it into position. Change the default of `RemoteHistoricalResearchConfig.user` (src/algo_trading/signal_sampling/historical_research.py:222, :253) and the `ssh_user` of the example research host config to the service user. Give research hosts and control hosts a read-only object storage credential, and give the market stats job a read-only segment index role.

**Verification.** Five verifier examinations of two of the six reports confirmed the unchecked join and the write; four gave medium and one gave high, and the entry uses medium because the attacker must hold a bucket write credential. The verifiers corrected these points: the absolute path needs three or more directory levels, only one absolute entry for each manifest works, a segment index writer also needs content in the bucket, and the upload sink is a secondary path. Not confirmed: how rclone resolves a remote key with `..` parts or a double slash, the file mode that rclone gives a new file, and a chain from one report with no verdict in which a segment index writer with no bucket access uses the upload job to put content in the bucket; this entry does not rely on that chain.

**Related entries.** [DAT-05](#dat-05), [DAT-08](#dat-08), [DEP-01](09-deploy.md#dep-01), [DEP-02](09-deploy.md#dep-02), [DEP-10](09-deploy.md#dep-10), [REC-07](07-recorders.md#rec-07)

<a id="dat-02"></a>
### DAT-02 · Medium · A signal sampling spec sets the output file path with no limit and puts attacker lines in the file

- Severity: Medium. Status: Verified. Category: path-traversal.
- Components: signal_sampling binary (crates/signal_sampling); SignalSamplingConfig and spec validation (crates/config)
- Locations: `crates/signal_sampling/src/cli.rs:20`, `crates/signal_sampling/src/main.rs:47`, `crates/signal_sampling/src/main.rs:37`, `crates/signal_sampling/src/main.rs:43`, `crates/signal_sampling/src/output.rs:65`, `crates/signal_sampling/src/process.rs:409`, `crates/config/src/validation.rs:703`, `crates/config/src/validation.rs:281`

The `output_path` field of a signal sampling spec is a free string, and `resolve_output_path` returns it with no check. The binary makes the parent directories, truncates the file, and writes the CSV header from sampler IDs and lookahead IDs that have no character check. A person who supplies a crafted spec thus replaces a file of the operator with content that contains complete attacker lines. This can give code execution or SSH access under the operator account.

**Attacker.** A person who supplies a crafted signal sampling spec, for example in a shared research bundle, an issue, or a pull request.

**Preconditions.** An operator runs the `signal_sampling` binary with the crafted JSON spec and does not give `--output-path`. The operator account can write the target file. The spec path must be absolute or relative to the working directory, because the code does not expand `~`. In a normal run with market data, the header reaches the file at the end of the run.

**Attack path.**

1. The spec sets `output_path` to a target file, for example a shell start file or an `authorized_keys` file. `resolve_output_path` returns this path with no check (crates/signal_sampling/src/cli.rs:20-21).
2. The spec gives a sampler `id` or a lookahead `id` that contains line breaks and the attacker text. Validation refuses only a duplicate sampler ID (crates/config/src/validation.rs:703-710) and a duplicate or absent lookahead ID (validation.rs:281-291).
3. `main` makes the parent directories (crates/signal_sampling/src/main.rs:37) and truncates the target file with `File::create` (main.rs:47).
4. `SignalSamplingProcess::new` puts the IDs into the column list (crates/signal_sampling/src/process.rs:409 and :416).
5. `write_csv_header_to` writes each column name as raw bytes with no quotes (crates/signal_sampling/src/output.rs:60-68). The run writes the header on the first call of `write_ready_csv`, and `write_csv` calls it at the end of each run (crates/signal_sampling/src/run.rs:143).
6. The first line of the file starts with `timestamp,`. The attacker controls complete lines from the second line. A shell start file or an `authorized_keys` file then contains the attacker lines.

**Impact.** The attacker replaces the content of a file that the operator can write, and the old content is lost. Attacker lines in a shell start file run commands on the control host or research host at the next shell start. Attacker lines in an `authorized_keys` file give SSH access. With `--trace-json`, the binary writes JSON text to the same spec path (crates/signal_sampling/src/main.rs:43), so the attacker selects the file but does not control complete lines.

**Evidence.**

- `crates/config/src/lib.rs:1001`: `pub output_path: Option<String>,` The spec field is a free string. Validation does not examine it.
- `crates/signal_sampling/src/cli.rs:21`: `return Ok(PathBuf::from(output_path));` The function returns the spec path as it is. Only the `name` form has a check (cli.rs:38-48).
- `crates/signal_sampling/src/main.rs:47`: `let file = File::create(&output_path)` The call truncates the target file. Line 37 makes the parent directories before this call.
- `crates/config/src/validation.rs:703`: `if let Some(id) = &sampler.id` The only check of a sampler ID is the duplicate check at lines 703-710. The character allow-list `is_valid_component_id` (validation.rs:1975) does not apply to sampler IDs or lookahead IDs.
- `crates/signal_sampling/src/process.rs:409`: `columns.extend(samplers.iter().map(|sampler| sampler.id.clone()));` The sampler IDs become column names. Line 416 does the same for lookahead IDs.
- `crates/signal_sampling/src/output.rs:65`: `writer.write_all(column.as_bytes())?;` The header writer writes each column name as raw bytes, with no quotes and no escape of line breaks.

**Existing mitigations.** The `--output-path` argument has priority over the spec path (crates/signal_sampling/src/cli.rs:17-19), and the documented examples give it (docs/reference/cli-commands.md:84-86). `validate_sampling_name` permits only one directory name below `SIGNAL_SAMPLING_ROOT` for the `name` form (cli.rs:38-48). Signal IDs have a character allow-list (crates/config/src/validation.rs:1975-1987). The Python helpers make sampler IDs and lookahead IDs from a digest (src/algo_trading/signal_sampling/_spec.py:44-53), so the attack needs a raw JSON spec from a second person. The binary is a research tool, not a live Strategy process.

**Recommendation.** In `resolve_output_path` (crates/signal_sampling/src/cli.rs), resolve the spec `output_path` below an output root such as `SIGNAL_SAMPLING_ROOT`, and refuse an absolute path and `..` components unless the operator gives `--output-path`. In `validate_samplers` and `validate_lookaheads` (crates/config/src/validation.rs), apply `is_valid_component_id` to sampler IDs and lookahead IDs. In `write_csv_header_to` (crates/signal_sampling/src/output.rs), quote the header fields as RFC 4180 specifies. Create the output file with `create_new`, or write a temporary file and rename it.

**Verification.** Three verifier checks examined the weakness. Two confirmed the complete path (unchecked path plus unchecked IDs) at medium, and one confirmed the unchecked path alone at info with weak content control. The code supports the higher value, because the IDs have no character check and the header writer writes them as raw bytes. One verifier did not confirm the claim that the header reaches the file without market data, so this entry does not use that claim.

<a id="dat-03"></a>
### DAT-03 · Medium · A simulation spec truncates and writes files at any path before the replay starts

- Severity: Medium. Status: Verified. Category: path-traversal.
- Components: strategy_simulation binary (crates/runtime/src/bin/strategy_simulation); CSV file writer (crates/post_trade); Actor ID validation (crates/config)
- Locations: `crates/runtime/src/bin/strategy_simulation/spec.rs:416`, `crates/runtime/src/bin/strategy_simulation/spec.rs:197`, `crates/runtime/src/bin/strategy_simulation/run.rs:106`, `crates/runtime/src/bin/strategy_simulation/run.rs:262`, `crates/post_trade/src/csv_writer.rs:24`, `crates/runtime/src/bin/strategy_simulation/run.rs:67`, `crates/post_trade/src/csv.rs:575`, `crates/config/src/validation.rs:366`

The simulation spec gives five output paths (`actions_csv`, `responses_csv`, `fills_csv`, `states_csv`, `summary_json`) as free paths. The `strategy_simulation` binary refuses only a path that two outputs share. It creates the parent directories and truncates the three post-trade CSV files before it builds the replay, so the truncation occurs without market data. In a run that writes action rows, an Actor ID with line breaks puts lines that the attacker selects into the target file.

**Attacker.** A person who supplies a crafted simulation spec and a strategy file.

**Preconditions.** An operator runs `strategy_simulation --config` with the crafted JSON spec directly, not through the Python wrapper that makes the output paths. The operator account can write the target files. The strategy file in the spec is valid, because the Strategy and the simulator must build before the binary opens the outputs. The truncation needs no market data. Content that the attacker selects needs market data (the spec can point `market_data_root` to the test data in the repository) and a Strategy that sends orders.

**Attack path.**

1. The attacker writes a spec whose `output` gives absolute paths or paths with `..` for `actions_csv`, `responses_csv`, `fills_csv`, `states_csv`, or `summary_json`. `OutputSpec` reads each as an `Option<PathBuf>` (crates/runtime/src/bin/strategy_simulation/spec.rs:416-430).
2. The operator runs the documented command `strategy_simulation -- --config <spec>` (docs/reference/cli-commands.md:125). `validate` refuses only a path that two outputs share (spec.rs:197).
3. `run_single_simulation` calls `SimulationPostTradeSink::create` (run.rs:106) before `replay_from_spec` (run.rs:109). `run_multi_simulation` does the same for each strategy case (run.rs:262).
4. `CsvFile::create` makes the parent directories (crates/post_trade/src/csv_writer.rs:22), truncates the file with `File::create` (csv_writer.rs:24), and writes the fixed header (csv_writer.rs:25). Each strategy case in the spec truncates up to three files.
5. With market data and a Strategy that sends orders, each action row contains the Actor ID (crates/post_trade/src/csv.rs:575). The config checks an Actor ID only for a duplicate (crates/config/src/validation.rs:366). `write_csv_field` puts the field in quotes and keeps the line breaks (csv_writer.rs:159-175), so one line of the Actor ID is a complete line in the file.
6. At the end of a good run, `write_state_csv_log` writes the `states_csv` path (run.rs:416) and `std::fs::write` writes the `summary_json` path (run.rs:67).

**Impact.** The sure impact is the loss of files that the operator account can write: each named file becomes a CSV header or a summary. Examples are recorded segments, strategy files, and SSH files. With a run that writes action rows, the attacker also puts a selected line into a file. A selected line in `authorized_keys` is a complete line, and sshd ignores the other lines, which gives SSH access as the operator account. In a shell start file, the selected line is inside a quoted CSV field, so only command substitution text runs.

**Evidence.**

- `crates/runtime/src/bin/strategy_simulation/spec.rs:416`: `pub(crate) actions_csv: Option<PathBuf>,` The output paths are free paths. The four other output fields at lines 420-430 have the same type.
- `crates/runtime/src/bin/strategy_simulation/spec.rs:197`: `if let Some(path) = case.output.paths().find(|path| !output_paths.insert(*path)) {` The only check of the output paths. It refuses a path that two outputs share. It does not refuse an absolute path or `..`.
- `crates/runtime/src/bin/strategy_simulation/run.rs:106`: `let post_trade_sink = SimulationPostTradeSink::create(&case.output, &engine)` The binary opens the output files before `replay_from_spec` at line 109. Line 262 does the same for each case of a multi-case run.
- `crates/post_trade/src/csv_writer.rs:24`: `let mut file = BufWriter::with_capacity(CSV_BUFFER_CAPACITY, File::create(path)?);` `File::create` truncates an existing file. Line 22 creates the parent directories and line 25 writes the header.
- `crates/post_trade/src/csv.rs:575`: `row.field_display_escaped(&record.actor_id)?;` Each action row contains the Actor ID. `write_csv_field` (csv_writer.rs:159-175) adds quotes but keeps line breaks.
- `crates/config/src/validation.rs:366`: `if !actor_ids.insert(fields.id.clone()) {` The only check of an Actor ID is the duplicate check. The component ID rule (`is_valid_component_id`, validation.rs:1975) does not apply to Actor IDs.

**Existing mitigations.** The spec structures refuse unknown keys (spec.rs:19, 59, 412), but that does not limit path values. `validate` refuses two outputs with the same path text (spec.rs:197). The Python `SimulationOutput.from_dict` accepts only fixed file names in one directory (src/algo_trading/strategy/simulation.py:84-110), but the binary does not use that check when an operator runs a JSON spec directly. The output paths are in clear text in the spec, so an operator who reads the spec can see them. No control in the Rust path limits the directory or refuses an absolute path.

**Recommendation.** In `SimulationSpec::validate` (crates/runtime/src/bin/strategy_simulation/spec.rs), resolve each `OutputSpec` path below one output directory, for example the directory of the spec file or a new `--output-dir` CLI argument, and refuse an absolute path and a `..` component. In `run_single_simulation` and `run_multi_simulation` (run.rs), call `SimulationPostTradeSink::create` after `replay_from_spec` succeeds. In `CsvFile::create` (crates/post_trade/src/csv_writer.rs) and `write_summary_json`, write a temporary file and rename it, or open the file with `create_new`. In `validate_actors` (crates/config/src/validation.rs), apply `is_valid_component_id` to each Actor ID, so an Actor ID cannot contain a line break.

**Verification.** Two verifiers examined the weakness and confirmed each step in the code at severity medium. One verifier corrected the impact into two levels: file destruction is sure, and line injection needs market data, a Strategy that sends orders, and a valid strategy file, with only command substitution text active in a shell start file.

**Related entries.** [DAT-14](#dat-14)

<a id="dat-04"></a>
### DAT-04 · Medium · The availability manifest archive extraction follows a symbolic link member out of the destination

- Severity: Medium. Status: Verified. Category: path-traversal.
- Components: src/algo_trading/market_data/availability.py (copy_remote_manifests_to_local_catalog, _extract_manifest_archive); scripts/research/kuru_xaut0usdc/fit_kuru_xaut0usdc_valuation.py
- Locations: `src/algo_trading/market_data/availability.py:317`, `src/algo_trading/market_data/availability.py:314`, `src/algo_trading/market_data/availability.py:222`, `src/algo_trading/market_data/availability.py:219`, `scripts/research/kuru_xaut0usdc/fit_kuru_xaut0usdc_valuation.py:384`, `src/algo_trading/signal_sampling/historical_research.py:253`

`_extract_manifest_archive` checks each member name before the extraction and then calls `extractall` with no filter. The check does not examine link members. An archive with a symbolic link member and a file member below the link name passes the check, and Python before 3.14 writes the file through the link. A compromised remote host thus writes files as the operator on the control host, which holds the SSH access to all hosts.

**Attacker.** A party that controls the SSH account on the research host or prod host that the control host connects to. The default account is root. This is a compromised host or a compromised service account with the rights of that account.

**Preconditions.** An operator on the control host runs the fit script in its default mode, without `--local-market-data-root` and without `--skip-availability-check`. This script is the only caller of `copy_remote_manifests_to_local_catalog`. The control host uses Python 3.10 to 3.13. The quickstart recommends Python 3.12 (docs/quickstart.md:40). The attacker controls the content of `manifests.tar.gz` on the remote host before the copy step.

**Attack path.**

1. The operator runs the fit script. `select_data_available_fit_window` calls `copy_remote_manifests_to_local_catalog` (fit script line 384).
2. The control host tells the remote host to make `manifests.tar.gz` (availability.py:212-217) and copies the archive with scp (availability.py:218-221).
3. The attacker supplies an archive with two members. The first member is a symbolic link with a relative target outside the destination. The second member is a regular file below the name of the link.
4. `_extract_manifest_archive` resolves each member name before the extraction (availability.py:313-316). The link is not on disk at that time, so the two names resolve below the destination and the check passes.
5. `archive.extractall(destination)` has no `filter` argument (availability.py:317). Python before 3.14 makes the link and then writes the second member through the link.
6. The file goes to a location that the attacker selects, for example a Python module of the checkout, a shell start file, or the `authorized_keys` file of the operator. The default output directory is below the checkout (fit script line 479), so a relative link target reaches the source tree.

**Impact.** The attacker writes files with attacker content and with the rights of the operator on the control host. This gives code execution on the control host at the next use of the changed file. The control host holds the SSH access to each host and the control repo. Thus a compromise of one remote host, which can be a research host with no strategies, becomes a compromise of the installation.

**Evidence.**

- `src/algo_trading/market_data/availability.py:314`: `target = (destination / member.name).resolve()` The check resolves the member name before the extraction. It does not examine the member type or the link target.
- `src/algo_trading/market_data/availability.py:317`: `archive.extractall(destination)` The call has no `filter` argument. Python before 3.14 uses the fully trusted behavior.
- `src/algo_trading/market_data/availability.py:219`: `_remote_scp_from_argv(remote_config, remote_archive_path, local_archive_path),` The archive comes from the remote host through scp.
- `src/algo_trading/market_data/availability.py:222`: `_extract_manifest_archive(local_archive_path, local_catalog_root)` The remote archive goes to the extractor with no other check.
- `scripts/research/kuru_xaut0usdc/fit_kuru_xaut0usdc_valuation.py:384`: `catalog_root = copy_remote_manifests_to_local_catalog(` The only caller. The script reaches this line when the operator gives neither `--skip-availability-check` (line 363) nor `--local-market-data-root` (line 373).
- `src/algo_trading/signal_sampling/historical_research.py:253`: `user=_optional_str(host_config.get("ssh_user", "root")),` The default remote account is root. The party that controls this account controls the archive.

**Existing mitigations.** The check at availability.py:313-316 refuses absolute member names and names with `..` parts. SSH host key verification and the default `BatchMode=yes` argument stop an attacker on the network path, so the attacker needs the real remote host. Python 3.14 and later use the `data` filter by default and refuse this archive. The other archive reader extracts only fixed member names with `extractfile` (src/algo_trading/signal_sampling/historical_research.py:1196-1202). The attack needs an operator action: one research script calls the function.

**Recommendation.** In `_extract_manifest_archive`, do not call `extractall` on the full archive. Read each expected relative path (the `rel_paths` list of `copy_remote_manifests_to_local_catalog`) with `archive.extractfile(name)` and write it to a path that the control host computes, as `_extract_archive_file` does in src/algo_trading/signal_sampling/historical_research.py:1196. As a minimum, refuse each member that is not a regular file or a directory in the check loop, and call `archive.extractall(destination, filter="data")`. The `filter` argument does not exist in Python 3.10 before 3.10.12 and in Python 3.11 before 3.11.4, so the member type check is necessary on those versions.

**Verification.** Two verifiers examined the weakness and both confirmed it at medium with no change to the attack path. Each ran the function with Python 3.12.3 and saw the file outside the destination. The writer of this entry repeated the test with a standalone snippet on Python 3.12.3 and got the same result, and `filter="data"` refused the archive. One verifier added the Python version limits of the `filter` argument. A second path, in which a user who can write the remote output directory replaces the archive between the two steps, is not confirmed because the mode of that directory was not checked.

<a id="dat-05"></a>
### DAT-05 · Medium · The upload job copies each local path that a segment index row names to an object key that the row also names

- Severity: Medium. Status: Verified. Category: trust-in-external-data.
- Components: Market data sync: sync.py upload-db (read_database_segment_rows, build_database_upload_plan, execute_database_upload_plan); Generated unit algo-mm-catalog-upload and its timer (src/algo_trading/deployment/services.py, staging.py); Segment index table market_data_segments (src/algo_trading/market_data/metadata_db.py)
- Locations: `src/algo_trading/market_data/sync.py:416`, `src/algo_trading/market_data/sync.py:421`, `src/algo_trading/market_data/sync.py:433`, `src/algo_trading/market_data/sync.py:494`, `src/algo_trading/market_data/sync.py:609`, `src/algo_trading/deployment/services.py:485`, `src/algo_trading/deployment/services.py:521`, `src/algo_trading/market_data/metadata_db.py:98`

The upload job reads `local_path` and `object_key` from each segment index row and gives them to `rclone copyto`. No code compares the path with the market data root or the key with the colo data prefix. The job runs on a timer as the service user, which owns each strategy `secrets.env`, so the job is a file read as the service user that needs no other defect in the job. A party that can write rows in the segment index and can read the bucket thus gets strategy private keys, which breaks the documented rule that the service group never reads secrets.

**Attacker.** A party that can write rows in the segment index and can read the object storage bucket. The weakest position is an operator account in the service group on a prod host, without sudo. Other positions are a compromised service account on the prod host of a different colo, on a research host that runs the hourly market stats job, or on a control host that holds the database URL and the rclone config.

**Preconditions.** The target prod host sets MARKET_DATA_SEGMENTS_DATABASE_URL, which is the documented setup. The upload timer runs: the deployment helper enables it on each install of the services. The attacker has a segment index URL with write access and has the object storage credentials. The deployment helper installs the two files that hold them with mode 0640 and the service group, and the documents make each operator account a member of that group. A default research host holds the rclone config, but it holds the segment index URL only when it runs the market stats job. A party with no credentials (a network position, a Venue, an anonymous caller) cannot write rows.

**Attack path.**

1. The attacker reads the segment index URL from the shared env file and the object storage credentials from the rclone config. The service group can read the two files (src/algo_trading/deployment/staging.py:279, src/algo_trading/deployment/hosts.py:351).
2. The attacker reads the size of one strategy `secrets.env` with `stat`. The documented mode of the strategy directory is 0750 for the service group (docs/operations/users-and-permissions.md:52), so `stat` works on the 0600 file.
3. The attacker inserts a row in `market_data_segments` with the colo of the target prod host, the status `upload_pending`, `local_path` equal to the path of the `secrets.env`, `byte_size` equal to the file size, and an `object_key` that the attacker selects. The table has no constraint on these columns (src/algo_trading/market_data/metadata_db.py:98-99).
4. The timer starts the generated script on the prod host as the service user in one sync interval or less (default 5 minutes). The script runs `sync.py upload-db --execute` with no `--verify-local-sha256` and no market data root (src/algo_trading/deployment/services.py:485-490).
5. The query selects rows by `colo` and `status` only (src/algo_trading/market_data/sync.py:595-596). `read_database_segment_rows` copies `local_path` and `object_key` from the row (sync.py:609-610).
6. `build_database_upload_plan` accepts the row because the path exists and its size is equal to `byte_size` (sync.py:416-423). It does not require a regular file below the market data root. It builds the destination from the row key with no check against the colo data prefix (sync.py:433).
7. `execute_database_upload_plan` runs `rclone copyto <local_path> <remote>/<object_key>` (sync.py:494). The service user owns `secrets.env`, so the read is successful.
8. The attacker downloads the object with the object storage credentials.
9. Variant for an attacker on a different host: this attacker cannot use `stat`. The attacker names a directory, for example the documented parent of the strategy directories, with `byte_size` 4096 on ext4, or inserts one row for each candidate size, each with a different `object_key`. Python accepts a directory in the two checks. The rclone documentation says that `copyto` with a directory source copies the tree; no verifier ran rclone.

**Impact.** The attacker reads each file that the service user can read on the target prod host: each strategy `secrets.env` (private key and RPC URL), the shared env file, the rclone config, and the home directory of the service user. With a key that owns the account, the attacker can move funds and gas. With a trade-scoped key (for example a Kuru Relay trading key or an API wallet), the attacker cannot withdraw but can send hostile orders that cause a loss. The copy stays in the bucket, so each holder of bucket credentials can read it. A party with only write access to the segment index, and no bucket access, gets no data, but it can make a prod host put secrets in the bucket and can replace archive objects of each colo with local files, because `object_key` has no prefix check. No alert shows such a row (docs/architecture/segment-index.md:117).

**Evidence.**

- `src/algo_trading/market_data/sync.py:609`: `local_path=row["local_path"],` The local path comes from the segment index row. Line 610 does the same for `object_key`.
- `src/algo_trading/market_data/sync.py:416`: `local_path = Path(row.local_path)` The plan uses the path as given. Line 417 checks only `exists()`. No code compares the path with the market data root or requires a regular file. The function has no market data root argument (lines 404-410).
- `src/algo_trading/market_data/sync.py:421`: `if actual_size != row.byte_size:` The size check is the only content check by default. The hash check at line 424 runs only with `verify_local_sha256`.
- `src/algo_trading/market_data/sync.py:433`: `remote_path=store.remote_path(row.object_key),` The destination comes from the row. `remote_path` (line 67) only joins the parts and removes slashes at the ends. It does not apply the colo data prefix.
- `src/algo_trading/market_data/sync.py:494`: `pool.submit(runner, [rclone_bin, "copyto", action.local_path, action.remote_path])` The job copies the named path to the named key.
- `src/algo_trading/deployment/services.py:485`: `f" {shlex.quote(config.python_bin)} scripts/market_data/sync.py upload-db \\",` The generated script (lines 485-490) passes `--remote`, `--colo`, `--table-name`, `--rclone-bin`, and `--execute` only. The unit runs as the service user (line 521, `f"User={config.user}",`) and has no sandbox directive (lines 511-529).

**Existing mitigations.** The query selects only rows of the colo of the host (sync.py:595), but the writer sets that column. The size must be equal to `byte_size`, but a group member reads the size with `stat`, and a remote writer can try many sizes or name a directory. The option `--verify-local-sha256` (sync.py:946) blocks the simple variants: the attacker cannot give the hash of a file that the attacker cannot read, and a directory row raises an error in `file_sha256` (src/algo_trading/_hashing.py:25). The generated script does not set this option. Spool ingestion accepts only paths below the market data root (src/algo_trading/market_data/catalog.py:146, metadata_db.py:470), but the upload does not validate the rows that it reads. `secrets.env` has mode 0600, but the upload runs as its owner. The example rclone config sets a private ACL (control-repo-example/deploy/rclone.conf.example:7), so a reader needs object storage credentials. The two credential files are not world-readable.

**Recommendation.** Make the path check the primary fix. Add a market data root argument to the `upload-db` parser (sync.py:927) and pass `"$MARKET_DATA_ROOT"` from the generated script in src/algo_trading/deployment/services.py:485-490. In `build_database_upload_plan`, compute the local path from the market data root and the object key, and do not use the stored `local_path`. Resolve symbolic links, then refuse a path that is not a regular file below the resolved root, and refuse a row whose `object_key` is not below the colo data prefix. Do the type check before the hash check, and always compare the SHA-256. In `catalog_upload_unit`, run the data jobs as a user that cannot read the strategy directories, or add `InaccessiblePaths=/data/runtime` and `ProtectHome=yes`. Give each prod host a database role that can write only the rows of its colo, and object storage credentials that can write only its colo prefix. Give research hosts and the Data Dashboard a read-only database role, and change docs/quickstart.md:114 to say so. Do not keep a segment index URL with write access in a file that the service group can read.

**Verification.** Five verifier verdicts cover two of the four reports, and all five confirm the code path and each quoted line. Four give medium and one keeps high; this entry uses medium because each route needs an account in the service group or a compromised service account on a host of the installation. The verifiers corrected three points: a default research host does not hold the segment index URL, the hash option does block the simple variants when it is set, and fund movement depends on the key type. No verifier ran rclone, so the directory variant relies on the rclone documentation.

**Related entries.** [DAT-01](#dat-01), [DAT-06](#dat-06), [DEP-01](09-deploy.md#dep-01), [DEP-03](09-deploy.md#dep-03), [WEB-05](10-web.md#web-05)

<a id="dat-06"></a>
### DAT-06 · Medium · The database URL templates use sslmode=require, and the psql helper does not require server authentication

- Severity: Medium. Status: Verified. Category: configuration-default.
- Components: Generated env file template (src/algo_trading/deployment/services.py); .env.example and docs/quickstart.md; psql helper (src/algo_trading/market_data/psql.py); Database upload plan (src/algo_trading/market_data/sync.py)
- Locations: `src/algo_trading/deployment/services.py:638`, `src/algo_trading/deployment/services.py:640`, `.env.example:6`, `docs/quickstart.md:115`, `docs/quickstart.md:116`, `src/algo_trading/market_data/psql.py:55`, `src/algo_trading/market_data/psql.py:29`, `src/algo_trading/market_data/sync.py:416`

Each Postgres URL template in the repository ends with `sslmode=require`. The psql helper copies the URL options to libpq variables and sets no minimum. With this mode, libpq encrypts the connection but does not verify the server certificate or the host name, so an attacker on the network path can act as the database server. The attacker gets the database password or a live session, and then controls the segment index and the market stats.

**Attacker.** An attacker on the network path between a host (prod host, research host, or control host) and the managed Postgres database. An attacker who controls name resolution for the database host has the same position.

**Preconditions.** The operator uses a URL in the form of the templates: `sslmode=require`, no `sslrootcert`, and no `channel_binding=require`. The connection URL of the provider can contain stricter options, and the repository cannot show which options a given installation uses. The attacker can intercept the connection that `psql` opens from a host.

**Attack path.**

1. The operator copies the URL form from the generated env file template, `.env.example`, or the quickstart into the env file of a host.
2. A job that uses the database (the segment upload job or the market stats job) starts `psql`. `libpq_env_from_database_url` copies `sslmode=require` to `PGSSLMODE` and the password to `PGPASSWORD`. The function does not refuse a weak mode.
3. The attacker intercepts the connection and completes the TLS handshake with an arbitrary certificate. libpq does not verify the certificate or the host name in this mode. This is libpq behavior from the PostgreSQL documentation, not repository code.
4. The attacker requests cleartext password authentication, and libpq sends the password because no `channel_binding=require` setting is in effect. As an alternative, the attacker relays the login to the real server and keeps the session.
5. The attacker connects to the real database and reads and changes the rows of the segment index and the market stats.
6. The attacker writes false index rows. The upload job reads `local_path` and `object_key` from index rows and gives them to `rclone copyto` with no check that the local path is below the market data root. Thus the attacker selects which local file replaces which archived object.

**Impact.** The attacker gets the database credential. The quickstart tells the operator to use the same URL for all services, so one capture is sufficient. The attacker changes the segment index and the market stats that the Data Dashboard shows and that research fetch reads. Through false index rows, the attacker makes the upload job replace an archived object with a different local file, which is an integrity effect on the archive. The copy goes to the object storage of the operator and needs a row with the exact file size, so the attacker cannot read the copied file without a second access. The database holds no key material.

**Evidence.**

- `src/algo_trading/deployment/services.py:638`: `f"# {DEFAULT_MARKET_DATA_SEGMENTS_DATABASE_URL_ENV}=postgresql://user:password@host/db?sslmode=require",` The generated env file template gives the weak mode for the segment index URL. Line 640 gives the same form for the market stats URL. The values are placeholders.
- `.env.example:6`: `MARKET_STATS_DATABASE_URL=postgresql://user:password@host/db?sslmode=require` The checked-in env file example gives the same form with placeholder values.
- `docs/quickstart.md:115`: `MARKET_DATA_SEGMENTS_DATABASE_URL=postgresql://user:password@host/db?sslmode=require` The quickstart gives the same form. Line 114 tells the operator to use the same database URL for the services.
- `src/algo_trading/market_data/psql.py:29`: `"sslmode": "PGSSLMODE",` The helper maps the URL option to the libpq variable. The map at lines 18-32 has no `require_auth` key, so the helper drops that option without a message.
- `src/algo_trading/market_data/psql.py:58`: `env[env_name] = value` The loop at lines 55-58 copies each known option with no check of its value and sets no default.
- `src/algo_trading/market_data/sync.py:416`: `local_path = Path(row.local_path)` The upload plan takes the local path from an index row. Lines 417-423 check only that the file exists and that its size is equal to `byte_size`. Line 433 takes the remote path from `row.object_key`.

**Existing mitigations.** The connection has encryption against a passive reader. The helper passes `sslrootcert` and `channel_binding` to libpq when the URL contains them (src/algo_trading/market_data/psql.py:20 and :30), so a strict URL works without a code change. The helper keeps the password out of the argument list (psql.py:49). The Data Dashboard uses the HTTPS driver (data-dashboard/lib/hourly-stats-core.js:86), so `sslmode` has no effect there. The `DATABASE_URL` examples at docs/quickstart.md:112 and docs/operations/dashboard.md:22 are thus weak examples only because the quickstart tells the operator to use the same URL for the psql jobs. The upload plan skips a row when the file size is different from `byte_size` (src/algo_trading/market_data/sync.py:420-423).

**Recommendation.** Change the templates at src/algo_trading/deployment/services.py:638 and :640, .env.example:6, and docs/quickstart.md:115-116 to `sslmode=verify-full` with `sslrootcert=system` and `channel_binding=require`. Tell the operator that `sslrootcert=system` needs libpq 16 or later, and that an older client needs the path of a CA file. In `libpq_env_from_database_url`, refuse a URL for a host that is not local when `sslmode` is absent or weaker than `verify-full`. Add `require_auth` (variable `PGREQUIREAUTH`) to `LIBPQ_QUERY_ENV`, and stop with an error when the URL has an unknown option. In `build_database_upload_plan`, refuse a `local_path` that is not below the market data root.

**Verification.** Two verifiers examined the weakness and both confirmed it at medium with changes. They corrected the impact (the file copy through `rclone copyto` is an integrity effect, not a data leak, and it needs an exact size match), the role of the two Data Dashboard URL examples, and the precondition about `channel_binding`. The libpq behavior for `sslmode=require` comes from the PostgreSQL documentation and was not tested against a server.

**Related entries.** [DAT-05](#dat-05), [WEB-05](10-web.md#web-05)

<a id="dat-07"></a>
### DAT-07 · Low · Catalog directory names come from segment index rows and segment headers with no validation

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: src/algo_trading/market_data/catalog.py (PartitionKey.catalog_dir, write_manifest, classify_partition, header_instrument); src/algo_trading/market_data/metadata_db.py (_partition_key_from_row, write_manifests_from_segments_csv)
- Locations: `src/algo_trading/market_data/catalog.py:42`, `src/algo_trading/market_data/catalog.py:264`, `src/algo_trading/market_data/catalog.py:238`, `src/algo_trading/market_data/catalog.py:311`, `src/algo_trading/market_data/metadata_db.py:855`, `src/algo_trading/market_data/metadata_db.py:857`, `src/algo_trading/market_data/metadata_db.py:518`

`write_manifest` builds the manifest directory from the exchange and instrument strings of a `PartitionKey`, and no code checks these strings for a slash, a `..` part, or an absolute path. The strings come from segment index rows (`_partition_key_from_row`) or from the instrument in a segment header or sidecar (`classify_partition`). A crafted instrument value makes the manifest export or the catalog build create directories and write a file with the fixed name `manifest.json` outside the catalog root, as the service user.

**Impact.** The service user creates directories and a file `manifest.json` with a fixed JSON shape at `<path>/default/<date>/`, where the attacker selects `<path>`. A path that the user cannot write stops the export for that date. The exchange value becomes upper case, thus the instrument field is the practical carrier. A crafted header value on one recording host reaches each host that exports manifests for that colo and date.

**Evidence.**

- `src/algo_trading/market_data/catalog.py:42`: `return root / self.exchange / self.instrument / self.channel / self.date` The path uses the strings directly. An absolute instrument value replaces the catalog root, and a `..` part stays in the path.
- `src/algo_trading/market_data/metadata_db.py:857`: `instrument = row["venue_symbol"]` The key takes the instrument from the index row with no pattern check. Line 855 takes it from `instrument_id` in the same way.

**Recommendation.** Validate `exchange` and `instrument` with a strict pattern in `PartitionKey` (for example in a `__post_init__` check) or in `catalog_dir` in src/algo_trading/market_data/catalog.py. Refuse a slash, a backslash, a `..` part, and a control character. In `write_manifest`, resolve the manifest directory and refuse it if it is not below `catalog_root`. Refuse index rows, headers, and sidecars that do not match.

**Verification.** One verifier examined the weakness and confirmed the sink, the two input paths, and the severity low. The verifier removed the claim about the manifest of a different colo (the local catalog has no colo directory), added the path from a crafted header through `segment_row` into the segment index, and noted that the instrument field is the practical carrier. A second reviewer reported the same weakness with no verdict.

<a id="dat-08"></a>
### DAT-08 · Low · Fetched segments have no integrity anchor outside the bucket, and the hash check is optional

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: src/algo_trading/market_data/sync.py (build_fetch_partition_plan, execute_fetch_plan); src/algo_trading/market_data/fetch_batch.py (download_segment_batch); src/algo_trading/signal_sampling/historical_research.py (research fetch)
- Locations: `src/algo_trading/market_data/sync.py:694`, `src/algo_trading/market_data/sync.py:695`, `src/algo_trading/market_data/sync.py:680`, `src/algo_trading/market_data/sync.py:765`, `src/algo_trading/market_data/sync.py:746`, `src/algo_trading/market_data/sync.py:719`, `src/algo_trading/market_data/fetch_batch.py:92`

The fetch takes the expected SHA-256 of each segment from a manifest that it downloads from the same bucket as the segments, and it skips the check when the manifest entry has no hash. A party that can write the bucket can thus replace a segment and its manifest entry, and the research fetch accepts the changed data. The `legacy-market.json` sidecar copy has no check, and no code compares `byte_size`.

**Impact.** Signal sampling, strategy simulation, and fitted parameters can come from forged market data, and an operator can then move incorrect parameters to a live strategy. The segment index holds the hash that the recording host calculated, but the fetch uses it only when a local manifest from `export-manifests` is present and the caller does not refresh it. No code sets the segment status `verified`.

**Evidence.**

- `src/algo_trading/market_data/sync.py:695`: `if local_path.exists() and (not expected_hash or file_sha256(local_path) == expected_hash):` With no hash in the manifest, the plan accepts a local file of any content. The hash comes from the manifest at line 694.
- `src/algo_trading/market_data/sync.py:765`: `if action.kind == "download_segment" and action.sha256:` The download check runs only when the manifest gives a hash. src/algo_trading/market_data/fetch_batch.py:92 has the same condition for a batch.

**Recommendation.** In `build_fetch_partition_plan` (src/algo_trading/market_data/sync.py), refuse a manifest entry with no `sha256` or `byte_size`, and compare `byte_size` after the download. Make the research clients build manifests from the segment index with `export-manifests`, as the market stats job does, or sign each manifest on the recording host and verify the signature before use. Add a hash for the sidecar to the manifest and check it in `execute_fetch_plan`. Add the verification step that sets the status `verified`.

**Verification.** One verifier examined the weakness and confirmed the optional hash check, the manifest source, the unchecked sidecar, and the severity low. The verifier corrected the market stats claim: that job anchors the segments of its stats date to the segment index, so only its warmup segments, a run with a manifest refresh, and sidecars stay open; the research paths are fully open.

**Related entries.** [DAT-01](#dat-01), [DEP-10](09-deploy.md#dep-10), [REC-07](07-recorders.md#rec-07)

<a id="dat-09"></a>
### DAT-09 · Low · On-chain replay uses the receive time, the block position, and the snapshot time from rows without range checks, so one value stops a feed with no error or makes replay read all history

- Severity: Low. Status: Verified. Category: input-validation.
- Components: crates/market_data/src/replay/receive_time.rs (`ReceiveClock::stamp`, `restamp`); crates/market_data/src/replay/onchain.rs (shared on-chain replay reader); crates/market_data/src/onchain/files.rs (snapshot selection)
- Locations: `crates/market_data/src/replay/receive_time.rs:76`, `crates/market_data/src/replay/receive_time.rs:63`, `crates/market_data/src/replay/onchain.rs:167`, `crates/market_data/src/replay/onchain.rs:178`, `crates/market_data/src/replay/onchain.rs:124`, `crates/market_data/src/onchain/files.rs:35`

Three row values have no upper or lower limit in on-chain replay. A receive time far in the future becomes the floor of the feed, so each later packet stays deferred and the feed gives no more packets (KURU1, KURU2, Crystal, Perpl, UNIV3, UNIV4). In the shared reader for KURU2, Crystal, UNIV3, and UNIV4, a row with a very large block position makes each later window drop its rows, and a book snapshot with an old time makes replay discover and keep all segments from that time; for KURU2 and Crystal a negative snapshot time also becomes a very large packet time. The replay ends with no error and the Engine keeps a book that does not change.

**Impact.** Signal samples and simulated fills after the crafted row use a stale book, and no error shows because the end coverage check reads file names only. In the receive time and snapshot time cases, memory use grows with the length of the replay.

**Evidence.**

- `crates/market_data/src/replay/receive_time.rs:76`: `(Some(received), floor) => received.max(floor.unwrap_or(0)),` The receive time from the row becomes the floor of the feed (line 80) with no upper limit. Line 63 then defers each packet whose new time is at or after the window end.
- `crates/market_data/src/replay/onchain.rs:167`: `&& floor.is_none_or(|floor| V::row_position(row) > floor)` Line 178 sets `state.last_position` from the last row, so one very large position drops each later row. Line 124 sets `incremental_start` from the snapshot time without a lookback limit.

**Recommendation.** In `ReceiveClock::stamp` in crates/market_data/src/replay/receive_time.rs, accept a receive time only when it is in a set tolerance after the block time; if it is not, use the block time and report the row. Return an error when packets remain in `clock.deferred` at the end of a replay or when their count is above a limit. In crates/market_data/src/replay/onchain.rs, refuse a row whose position is far above the positions of the rows near it. In `newest_snapshot_at_or_before` in crates/market_data/src/onchain/files.rs, refuse a book snapshot whose time is negative, outside the window of its file name, or older than a set lookback. In the Crystal seed, refuse a negative snapshot block number.

**Verification.** One verifier examined the weakness and confirmed all three cases and the quotes at severity low. The verifier corrected the venue scope (the block position and snapshot time cases apply to the four venues of the shared reader, not to KURU1 and Perpl), limited the negative snapshot time conversion to KURU2 and Crystal, and added that Crystal does not refuse a negative snapshot block number.

<a id="dat-10"></a>
### DAT-10 · Low · Perpl replay takes price and size decimals from the segment header or sidecar with no upper limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/perpl/config.rs (MarketConfig::from_definition, parse_legacy_market); crates/market_data/src/perpl/avro.rs (scaled_biguint_to_f64); crates/market_data/src/evm_abi.rs (pow10_biguint); crates/venues/src/perpl/definition.rs (decimals from getPerpetualInfo)
- Locations: `crates/market_data/src/perpl/config.rs:159`, `crates/market_data/src/perpl/config.rs:188`, `crates/market_data/src/perpl/avro.rs:646`, `crates/market_data/src/evm_abi.rs:45`, `crates/market_data/src/perpl/book.rs:356`, `crates/venues/src/perpl/definition.rs:155`

`MarketConfig::from_definition` and `parse_legacy_market` copy `price_decimals` and `size_decimals` as `u32` values with no range check. Replay then computes `10^decimals` as a big integer for each order row, so a very large value uses hundreds of megabytes and much CPU for each row, and replay does not complete. A value of some hundreds makes the scale infinite as `f64`, and each price and size becomes 0 with no error.

**Impact.** Feed replay, signal sampling, or strategy simulation of one Perpl instrument does not complete or uses all memory. A smaller crafted value gives zero prices and sizes with no error, which gives wrong research results.

**Evidence.**

- `crates/market_data/src/perpl/config.rs:159`: `price_decimals: definition.price_decimals,` The config copies the header value with no range check. Line 160 does the same for `size_decimals`.
- `crates/market_data/src/evm_abi.rs:45`: `BigUint::from(10u32).pow(exponent)` `scaled_biguint_to_f64` at crates/market_data/src/perpl/avro.rs:646 calls this again for each order row.

**Recommendation.** Refuse decimals above 38 in `MarketConfig::from_definition` and `parse_legacy_market` (crates/market_data/src/perpl/config.rs); `from_definition` must then return a `Result`. Apply the same limit to the `decimals` closure in crates/venues/src/perpl/definition.rs:154, which also covers a hostile RPC node. Compute the scale one time for each market and keep it in `MarketConfig`.

**Verification.** One verifier examined the weakness and confirmed the missing limit, the per-row power, the memory sizes, and the severity low. The verifier narrowed the sidecar precondition and added the resolver and `scaled_decimal_value` as a related recorder-side location, but did not trace the full recorder call path. A second reviewer also claimed that a header `market_id` can make replay read the directory of a different market; no verifier examined that claim, and this entry does not include it.

<a id="dat-11"></a>
### DAT-11 · Low · Replay does not detect a missing segment in the middle of a range, and the simulation Feed stays valid through the hole

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: Replay segment discovery and coverage checks (crates/market_data/src/avro_files.rs); Replay readers (crates/market_data/src/replay/)
- Locations: `crates/market_data/src/avro_files.rs:416`, `crates/market_data/src/avro_files.rs:442`, `crates/market_data/src/replay/level_archive.rs:82`, `crates/market_data/src/replay/onchain.rs:135`, `crates/market_data/src/replay/mod.rs:386`, `crates/runtime/src/bin/strategy_simulation/run.rs:642`, `docs/architecture/feed-validity.md:61`, `docs/architecture/recording.md:6`

The function discover_avro_files returns the segments whose names overlap the replay range, and it does not compare the stop time of one segment with the start time of the next segment. The coverage checks read the two ends of the range only, and a continuous replay checks the end only for its last window. A strategy simulation or a signal sampling run thus gives results for a period that the archive does not contain, and the Feed stays valid because the stale and gapped states apply to live only.

**Impact.** Research results include a period with no data and show no error. For a level venue, the book stays unchanged until the first book snapshot after the hole. For an on-chain order-by-order venue, the book loses the placements, cancels, and fills of the hole and stays wrong for the remaining range, because a continuing replay does not seed again. An operator can move parameters from such a result to a live strategy. A person who can remove a segment can usually also replace one, so the added power for an attacker is small. There is no direct effect on live funds or keys.

**Evidence.**

- `crates/market_data/src/avro_files.rs:442`: `if window_overlaps(` Discovery keeps each segment that overlaps the range. The function then sorts the paths and returns them. No line compares adjacent segments.
- `crates/market_data/src/replay/mod.rs:386`: `require_end_coverage && window_end_ns == end_ns,` A continuous replay requires end coverage only for its last window. A middle window with no segment gives no packets and no error.

**Recommendation.** In discover_avro_files, or in each replay reader, compare the stop time of each segment with the start time of the next segment. For on-chain venues, refuse a hole, because their segment names are contiguous by design. For live-only venues, report each hole in the run summary and make the Feed unseeded for the hole, so that the simulation cancels orders and seeds again from the next book snapshot. Apply the same check to the Hyperliquid, HelloTrade, Databento, and Perpl readers.

**Verification.** One verifier examined the weakness and confirmed the code facts and the severity low. The verifier corrected these points: KURU2 writes stderr lines after a hole, only the strategy simulation requests the range end check, a recorder stop causes a hole only for live-only venues, and the wrong book for the remaining range applies only to on-chain order-by-order venues.

<a id="dat-12"></a>
### DAT-12 · Low · Replay takes the market identity and the units from the first header or sidecar that names the instrument, with no authentication and no cross-check

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: crates/market_data/src/replay/recorded_markets.rs (`header_naming`, `sidecar_naming`, `names`, `newest_header_under`); crates/market_data/src/kuru2/replay.rs and the other venue replay readers; crates/market_data/src/replay/size_rules.rs; src/algo_trading/market_data/sync.py (sidecar copy)
- Locations: `crates/market_data/src/replay/recorded_markets.rs:173`, `crates/market_data/src/replay/recorded_markets.rs:249`, `crates/market_data/src/replay/recorded_markets.rs:206`, `crates/market_data/src/replay/recorded_markets.rs:231`, `crates/market_data/src/kuru2/replay.rs:107`, `crates/market_data/src/kuru2/replay.rs:138`, `crates/market_data/src/avro_decode.rs:124`

`header_naming` and `sidecar_naming` return the first market directory whose newest `avro` file header or `legacy-market.json` sidecar has an `instrument` field equal to the requested instrument ID. Two market directories that name the same instrument are not an error, the file does not need a window name, and the on-chain readers discard the directory name and take the address or market ID and the price and size units from that definition. One small added file thus changes the data or the units that replay and the simulated order size rules use for an instrument, and the segments of that instrument and their hashes do not change.

**Impact.** Signal sampling tables, fitted models, and strategy simulation results are wrong and no error shows. The file can also hide a market, so that replay reports that no market is recorded. The process keeps the answer for its full life. There is no direct loss of funds.

**Evidence.**

- `crates/market_data/src/replay/recorded_markets.rs:173`: `market_dirs(stream_root).into_iter().find_map(|dir| {` The first market directory in name sequence whose newest header passes `names` wins. No code refuses a second match.
- `crates/market_data/src/replay/recorded_markets.rs:249`: `.map(|name| algo_mm_core::canonical_id(name) == instrument)` `names` compares only the `instrument` field. It does not compare the native ID in the definition with the directory name.

**Recommendation.** In `header_naming` and `sidecar_naming` in crates/market_data/src/replay/recorded_markets.rs, return an error when two market directories of a stream name the same instrument, and refuse a definition whose native ID does not agree with the directory name. In `newest_header_under`, use only files with a window name. Read the `market_definition` of the segments in the replay window and fail when they do not agree with the found definition. Record a hash for each sidecar in the catalog and check it in the fetch in src/algo_trading/market_data/sync.py. State in docs/architecture/market-definitions.md that an archive from a different party is input that is not trusted.

**Verification.** One verifier examined the weakness and confirmed all code facts at severity low, with no corrections. The verifier added that the hash manifest comes from the same object storage, so the added effect of this weakness for a party with write access there is small.

**Related entries.** [DAT-17](#dat-17), [DAT-22](#dat-22)

<a id="dat-13"></a>
### DAT-13 · Low · Signal sampling writes text cells into the sample table without quotes

- Severity: Low. Status: Verified. Category: injection.
- Components: crates/signal_sampling CSV output (sample table); crates/signals `BlockchainAttr` Signal; crates/market_data on-chain recorders and replay (KURU2, Crystal, UNIV3, UNIV4)
- Locations: `crates/signal_sampling/src/formatting.rs:170`, `crates/signal_sampling/src/output.rs:82`, `crates/signal_sampling/src/output.rs:86`, `crates/signals/src/signals/blockchain_attr.rs:89`, `crates/market_data/src/evm_rpc.rs:392`, `crates/market_data/src/kuru2/events.rs:98`, `crates/market_data/src/kuru2/store.rs:259`

`write_signal_value` appends a `SignalValue::Text` value to the sample table row without quotes or an escape. A `BlockchainAttr` Signal with the transaction hash attribute returns the hash text that the segment stores, and the recorders for KURU2, Crystal, UNIV3, and UNIV4 keep the RPC text without a hexadecimal check. A comma or a line break in that text moves columns or adds rows, and a first character `=` makes a formula cell. The attacker must control the recorded data, which already permits changed prices and trades, thus the added effect is limited.

**Impact.** The sample table can contain forged rows and moved columns, and model fitting and market statistics read sample tables. A spreadsheet program can evaluate an injected formula cell on the workstation of the person who opens the table.

**Evidence.**

- `crates/signal_sampling/src/formatting.rs:170`: `SignalValue::Text(value) => out.push_str(value),` The text goes into the row with no quotes and no escape. `write_csv_line_to` writes the row bytes at crates/signal_sampling/src/output.rs:82 and 86.
- `crates/market_data/src/kuru2/events.rs:98`: `transaction_hash: log.transaction_hash.to_ascii_lowercase(),` The recorder only changes the RPC text to lower case. Replay copies the stored text (crates/market_data/src/kuru2/store.rs:259) and `BlockchainAttr` returns it as text (crates/signals/src/signals/blockchain_attr.rs:89).

**Recommendation.** In `write_signal_value` (crates/signal_sampling/src/formatting.rs:164), quote `SignalValue::Text` cells as RFC 4180 specifies and put a single quote before a first character `=`, `+`, `-`, or `@`. In the recorder parsers (for example crates/market_data/src/kuru2/events.rs:98) and in replay (for example crates/market_data/src/kuru2/store.rs:259), accept a transaction hash only if it is `0x` and 64 hexadecimal digits.

**Verification.** One verifier examined the weakness and confirmed all code facts and severity low, with no corrections. The verifier added that the output cells and the lookahead cells both use the same writer and that KURU and Perpl are not affected.

**Related entries.** [DAT-29](#dat-29)

<a id="dat-14"></a>
### DAT-14 · Low · The post-trade CSV writer does not neutralize spreadsheet formulas in text cells

- Severity: Low. Status: Verified. Category: injection.
- Components: crates/post_trade CSV writer (post-trade output of the strategy process and of strategy simulation); crates/venues EVM transport (transaction hash text from the RPC node)
- Locations: `crates/post_trade/src/csv_writer.rs:159`, `crates/post_trade/src/csv.rs:757`, `crates/post_trade/src/csv.rs:758`, `crates/post_trade/src/csv.rs:804`, `crates/post_trade/src/csv.rs:575`, `crates/venues/src/evm/transport.rs:660`, `crates/venues/src/evm/transport.rs:688`, `crates/venues/src/crystal/venue/reconcile.rs:205`

`write_csv_field` adds quotes only for a comma, a quote, or a line break. It does not change a text field that starts with `=`, `+`, `-`, or `@`. The EVM transport keeps the `transactionHash` text of the RPC node without a format check, and the Crystal passive fill path writes that text into the fill ID and transaction hash cells. An Actor ID from a strategy file also goes to this writer without a character rule. A spreadsheet program can then evaluate the cell as a formula on the operator workstation.

**Impact.** A formula cell can send sheet data (prices, sizes, positions) to an attacker URL or show a hostile link. The effect is on the operator workstation and needs an operator action. An RPC node in this position can already supply false fills, which is a larger effect.

**Evidence.**

- `crates/post_trade/src/csv_writer.rs:162`: `.any(|byte| matches!(byte, b',' | b'"' | b'\n' | b'\r'))` The only condition that changes a field. There is no rule for a first character `=`, `+`, `-`, or `@`.
- `crates/venues/src/evm/transport.rs:660`: `let tx = string(log, "transactionHash")?.to_owned();` The transport keeps the RPC text. `string` (transport.rs:881) only checks that the value is JSON text. The text goes to the fill ID at crates/venues/src/crystal/venue/reconcile.rs:205 and to the CSV at crates/post_trade/src/csv.rs:757.

**Recommendation.** In `write_csv_field` (crates/post_trade/src/csv_writer.rs:159), put a single quote before a text field that starts with `=`, `+`, `-`, `@`, a tab, or a carriage return. Do not change numeric fields. In crates/venues/src/evm/transport.rs (lines 660 and 688), accept a `transactionHash` only if it is `0x` and 64 hexadecimal digits. In `validate_actors` (crates/config/src/validation.rs:353), apply `is_valid_component_id` to each Actor ID.

**Verification.** One verifier examined the weakness and confirmed the writer and source facts with severity low. The verifier removed the Crystal `Accepted` event and the Crystal venue order ID as sinks, because the pending key is a locally computed hash, and limited the live attacker to the RPC node or the path to it.

**Related entries.** [DAT-03](#dat-03)

<a id="dat-15"></a>
### DAT-15 · Low · The remote research client copies and reads results from the research host with no size limit

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: RemoteHistoricalResearchClient result copy and extraction (src/algo_trading/signal_sampling/historical_research.py); read_json (src/algo_trading/_config.py)
- Locations: `src/algo_trading/signal_sampling/historical_research.py:1202`, `src/algo_trading/signal_sampling/historical_research.py:1191`, `src/algo_trading/signal_sampling/historical_research.py:567`, `src/algo_trading/signal_sampling/historical_research.py:718`, `src/algo_trading/signal_sampling/historical_research.py:576`, `src/algo_trading/signal_sampling/historical_research.py:734`, `src/algo_trading/signal_sampling/historical_research.py:362`, `src/algo_trading/_config.py:20`

The remote research client copies results.tar.gz and samples.csv from the research host with scp and no size check. It extracts archive members with no check of the member size or type, and it loads all of summary.json into memory. A party that controls the research host can send a small gzip archive that expands to many gigabytes, which fills the disk or the memory of the control host.

**Impact.** The disk of the control host fills, or the Python process uses all memory. The research run fails, and other tools on the control host can fail until the operator removes the files. No secret leaks, and no file outside the output paths changes.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:1202`: `shutil.copyfileobj(source, target)` The client copies the full archive member to the local output directory and does not read TarInfo.size.
- `src/algo_trading/_config.py:20`: `return json.load(handle)` The client loads all of summary.json into memory (callers at historical_research.py:576, :734, and :1217).

**Recommendation.** In _extract_archive_file, get the member with `archive.getmember(name)`, accept only a regular file, and refuse a `TarInfo.size` above a limit before the copy. Check the size of the downloaded archive and of summary.json before `_read_json`. For samples.csv, read the remote size through SSH before the scp copy and refuse a size above a limit.

**Verification.** One verifier examined the weakness and confirmed each quote, each line number, and the mitigations, with severity low and no corrections. The verifier noted an adjacent path of the same type: the subprocess runner captures all remote stdout and stderr in memory; the writer of this entry did not examine that path.

<a id="dat-16"></a>
### DAT-16 · Low · The remote simulation job directory uses start_ns and end_ns from the spec without validation

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: RemoteHistoricalResearchClient.run_simulation and run_simulation_batch (src/algo_trading/signal_sampling/historical_research.py); _remote_simulation_job_id; _scp_to_argv
- Locations: `src/algo_trading/signal_sampling/historical_research.py:1144`, `src/algo_trading/signal_sampling/historical_research.py:488`, `src/algo_trading/signal_sampling/historical_research.py:514`, `src/algo_trading/signal_sampling/historical_research.py:517`, `src/algo_trading/signal_sampling/historical_research.py:610`, `src/algo_trading/signal_sampling/historical_research.py:811`

The remote simulation job ID contains start_ns and end_ns from a JSON object spec with no filter, and only the instrument goes through _safe_remote_name. A string value with '..' parts selects an arbitrary directory on the research host, and the client then uploads strategy.json and simulation.json with spec-controlled content to that directory as the SSH user (root by default). An scp client that uses the legacy SCP protocol also lets the remote shell expand the path, because _scp_to_argv does not quote it.

**Impact.** The write is limited to two file names, strategy.json and simulation.json, in a directory that the spec selects. On a host that has the research role and the prod role, this can replace a strategy config file with the same name, and the change has an effect when the strategy starts again. The remote prefetch or the simulator then refuses the string time, so no simulation output goes to that directory. With a legacy scp client, a '$(...)' part of the path runs as a command on the research host.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:1144`: `f"{spec.get('start_ns')}_{spec.get('end_ns')}"` The two spec values go into the job ID with no filter. Line 1141 filters only the instrument.
- `src/algo_trading/signal_sampling/historical_research.py:811`: `argv.extend([str(local_path), f"{self.config.ssh_target}:{remote_path}"])` The scp destination contains the remote path without a quote. The path comes from the job ID through _posix_join at line 488.

**Recommendation.** In _remote_simulation_job_id, convert start_ns and end_ns to integers before the job ID is built, or pass the complete job ID through _safe_remote_name. In run_simulation and run_simulation_batch, refuse a remote_dir that is not a direct child of remote_output_root. In _scp_to_argv and _scp_from_argv, quote the remote path, or use sftp for the copy.

**Verification.** One verifier examined the weakness and confirmed the missing filter, the directory selection, and the scp path without a quote. The verifier limited the write to strategy.json and simulation.json, because the prefetch or the simulator refuses the string time before other files are written, and added that no code path in the repository passes an untrusted JSON object to the remote client.

<a id="dat-17"></a>
### DAT-17 · Low · UNIV3 replay uses the pool address from a segment header as a directory name with no format check

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: crates/market_data/src/univ3/mod.rs (Univ3Market::from_definition); crates/market_data/src/clmm/venue.rs (partition_root); crates/market_data/src/clmm/replay.rs (market)
- Locations: `crates/market_data/src/univ3/mod.rs:56`, `crates/market_data/src/univ3/protocol.rs:38`, `crates/market_data/src/clmm/venue.rs:112`, `crates/market_data/src/clmm/replay.rs:104`

`Univ3Market::from_definition` checks only the decimals and the tick spacing, and it keeps `pool_address` from the segment header as text. Replay joins this text to the market data root as the market directory, so an absolute path or a path with `..` parts makes replay read Avro files from a directory outside the root. Replay only reads files with the expected schema and writes nothing, and the author of the crafted segment already controls its rows, thus the direct effect is small.

**Impact.** Replay of a UNIV3 instrument reads snapshot and incremental segments from a directory that the header selects. Data at that location replays as the instrument, and error text can show paths at that location.

**Evidence.**

- `crates/market_data/src/univ3/mod.rs:56`: `pool_address: definition.pool_address.to_ascii_lowercase(),` The function copies the header value with no address format check.
- `crates/market_data/src/clmm/venue.rs:112`: `root.join(P::ROOT_DIR).join(dataset).join(pool.dir())` The value becomes a path component. `Path::join` with an absolute path replaces the root.

**Recommendation.** In `Univ3Market::from_definition` (crates/market_data/src/univ3/mod.rs), parse `pool_address` with `parse_contract_address` and keep the normalized hex text. In `market` (crates/market_data/src/clmm/replay.rs), keep the directory name that `recorded_market` returns and refuse a definition whose pool address does not agree with it.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low, with no correction. The verifier said that info is also a defensible value. A second reviewer reported the same weakness with no verdict.

**Related entries.** [DAT-12](#dat-12)

<a id="dat-18"></a>
### DAT-18 · Low · A JSON simulation spec makes the remote research client upload a local JSON file that the spec selects to the research host

- Severity: Low. Status: Verified. Category: information-disclosure.
- Components: RemoteHistoricalResearchClient.run_simulation and run_simulation_batch (src/algo_trading/signal_sampling/historical_research.py)
- Locations: `src/algo_trading/signal_sampling/historical_research.py:887`, `src/algo_trading/signal_sampling/historical_research.py:914`, `src/algo_trading/signal_sampling/historical_research.py:516`, `src/algo_trading/signal_sampling/historical_research.py:664`, `src/algo_trading/signal_sampling/historical_research.py:514`

When a simulation spec is a JSON object with no `strategy` object, the remote research client reads the file that `strategy_path` names, with no limit on the directory and no strategy config validation. The client copies the content to the job directory on the research host with scp, sets no file mode, and does not remove the file. A person who supplies a crafted spec and can read files on the research host gets the content of one JSON file from the control host.

**Impact.** The content of one JSON file on the control host goes to the research host and stays there. If the file holds a credential, a reader on the research host gets that credential. The attack needs two positions and an operator action, thus the impact is limited.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:887`: `return _read_json(path)` The client reads the path from the spec with no directory limit and no content validation. Line 914 does the same for each batch case.
- `src/algo_trading/signal_sampling/historical_research.py:516`: `runner(self._scp_to_argv(strategy_path, remote_strategy_path))` The client copies the content to the research host. Line 514 makes the remote directory with `mkdir -p` and no mode.

**Recommendation.** In simulation_strategy_payload and simulation_case_strategy_payloads, do not read `strategy_path` from a JSON spec without a check. Require the strategy as an object, or validate the content as a strategy config before the upload. In run_simulation and run_simulation_batch, make the remote job directory with mode 0700 (`mkdir -m 700` or `umask 077`) and remove it after the copy back.

**Verification.** One verifier examined the weakness and confirmed each quote and line number, with severity low and no corrections. The verifier noted that each caller in the repository gives a typed object, thus the finding is near the limit between low and info.

**Related entries.** [DEP-02](09-deploy.md#dep-02), [DEP-09](09-deploy.md#dep-09)

<a id="dat-19"></a>
### DAT-19 · Low · A recursive writer schema in a segment causes unlimited recursion in the decoder and a stack overflow that aborts the process

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/avro_decode.rs (`Compiler::compile`, `Decoder`, `Fields`); crates/market_data/src/replay/mod.rs (replay reader threads)
- Locations: `crates/market_data/src/avro_decode.rs:228`, `crates/market_data/src/avro_decode.rs:400`, `crates/market_data/src/avro_decode.rs:392`, `crates/market_data/src/avro_decode.rs:495`, `crates/market_data/src/replay/mod.rs:376`

`Compiler::compile` accepts a record type that refers to itself, and the decoder has no depth limit. A crafted segment with a skipped field of type `["null","L"]` in record `L` and a long run of the byte 0x02 makes the decoder go one level deeper for each byte. The replay reader threads use the default stack size, so the stack overflows and the Rust runtime aborts the full process.

**Impact.** Signal sampling, strategy simulation, and feed replay stop with an abort and not with an error result. The stack guard page prevents memory corruption. No test run confirms the result.

**Evidence.**

- `crates/market_data/src/avro_decode.rs:228`: `// Reserve the slot first so a recursive reference finds it.` The compiler accepts a recursive schema by design, so the plan can contain a cycle.
- `crates/market_data/src/avro_decode.rs:400`: `self.at(branch).deserialize_any(visitor)` The union branch calls the decoder again with no depth count. `Fields::next_value_seed` (line 495) makes a new `Decoder` for each record field.

**Recommendation.** In `Compiler::compile` in crates/market_data/src/avro_decode.rs, refuse a `Schema::Ref` to a record that is not complete, if no recorder schema uses a recursive type. As an alternative, add a depth count to `Decoder` and return an error above a small limit, for example 64.

**Verification.** One verifier examined the weakness and confirmed each code fact at severity low. The verifier corrected that compression is not necessary, said that refusal of a recursive reference is the smaller change, and did not read every recorder schema file to confirm that none is recursive.

<a id="dat-20"></a>
### DAT-20 · Low · Example notebooks read the SSH host config from a sibling directory outside the checkout

- Severity: Low. Status: Verified. Category: trust-in-external-data.
- Components: examples/build_strategy.ipynb (find_deploy_dir); examples/run_sims.ipynb (find_deploy_dir); src/algo_trading/signal_sampling/historical_research.py (RemoteHistoricalResearchConfig.from_deployment_files)
- Locations: `examples/build_strategy.ipynb:97`, `examples/run_sims.ipynb:49`, `src/algo_trading/signal_sampling/historical_research.py:257`, `src/algo_trading/signal_sampling/historical_research.py:801`, `src/algo_trading/signal_sampling/historical_research.py:808`, `src/algo_trading/signal_sampling/historical_research.py:815`, `src/algo_trading/signal_sampling/historical_research.py:251`

`find_deploy_dir` in the two example notebooks falls back to `<parent of the checkout>/algo-trading/deploy` for the host config and the services config. `from_deployment_files` copies `host` and `ssh_args` from the host config with no check, and the client puts them into its `ssh` and `scp` commands. A local user who can create that sibling directory can supply an OpenSSH `ProxyCommand` option, which runs a command as the operator when a job cell runs, or can name a host that then receives the job spec files.

**Impact.** Command execution as the operator on the machine that runs the notebook, or the transfer of job spec files to a host of the attacker.

**Evidence.**

- `examples/build_strategy.ipynb:97`: `" repo_root.parent / \"algo-trading\" / \"deploy\",\n",` Raw notebook line. The third candidate is a directory outside the checkout. examples/run_sims.ipynb:49 has the same line.
- `src/algo_trading/signal_sampling/historical_research.py:801`: `argv = ["ssh", *self.config.ssh_args]` The arguments from the host config (lines 255-258) go into the ssh command with no check. Lines 808 and 815 do the same for scp.

**Recommendation.** Replace `find_deploy_dir` in examples/build_strategy.ipynb and examples/run_sims.ipynb with `research_deploy_files` from src/algo_trading/deployment/research_files.py, as the research scripts do, and remove the `repo_root.parent / "algo-trading" / "deploy"` candidate.

**Verification.** One verifier examined the weakness and confirmed it at severity low with medium confidence. The verifier added the precondition that no legitimate deploy files exist in an earlier candidate, added the scp locations, and corrected the disclosure: the client sends the job spec files with scp.

**Related entries.** [DEP-11](09-deploy.md#dep-11)

<a id="dat-21"></a>
### DAT-21 · Low · Segment recovery and compaction write through fixed temporary names and follow symbolic links

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: crates/market_data/src/avro_files.rs (rewrite_readable_rows); crates/market_data/src/rotating_writer.rs (recover_unfinalized_files); crates/market_data/src/segment_compaction.rs; crates/market_data/src/onchain/files.rs; crates/market_data_backfill/src/bin/finalize_market_data_files.rs
- Locations: `crates/market_data/src/avro_files.rs:163`, `crates/market_data/src/avro_files.rs:168`, `crates/market_data/src/avro_files.rs:177`, `crates/market_data/src/rotating_writer.rs:224`, `crates/market_data/src/segment_compaction.rs:81`, `crates/market_data/src/segment_compaction.rs:393`, `crates/market_data/src/onchain/files.rs:224`, `crates/market_data_backfill/src/bin/finalize_market_data_files.rs:104`

`rewrite_readable_rows` opens the fixed name `<start>.avro.recovering` with create and truncate, so the open follows a symbolic link at that name and overwrites the link target with an Avro container that copies the schema and user metadata of the crafted input file. The recovery walk at recorder start also enters a symbolic link to a directory, and compaction and the on-chain `.partial` writer use the same open pattern. The attack needs an operator to extract an untrusted recording tree with its links and then to run the repair tool with `--apply --unfinalized-only` on it or to record into it.

**Impact.** The attacker truncates and overwrites one file that the operator or the service user can write, and controls part of the new content through the copied header metadata. In a linked directory, recovery at recorder start renames, rewrites, or removes files with the name `<digits>.avro` in a different tree.

**Evidence.**

- `crates/market_data/src/avro_files.rs:163`: `let rewritten = path.with_extension("avro.recovering");` The temporary name is fixed. Lines 164-168 open it with `.create(true)`, `.truncate(true)`, and `.write(true)`, which follows a symbolic link.
- `crates/market_data/src/rotating_writer.rs:224`: `if path.is_dir() {` `Path::is_dir` follows symbolic links, so the recovery walk enters a linked directory.

**Recommendation.** In `rewrite_readable_rows` (crates/market_data/src/avro_files.rs), remove an old temporary file and then open with `create_new(true)`, or open with `O_NOFOLLOW`. Apply the same rule to the `.avro.compacting` and temporary files in crates/market_data/src/segment_compaction.rs:75 and :393, and to the `.partial` file in crates/market_data/src/onchain/files.rs:217. In `recover_unfinalized_files` (crates/market_data/src/rotating_writer.rs), use `entry.file_type()` and ignore symbolic links.

**Verification.** One verifier examined the weakness and confirmed the open pattern, the two call paths, the directory walk, and the severity low, with no correction. The verifier did not confirm the type of the Avro metadata value from the library source, and did not confirm the example of a usable key line in an `authorized_keys` file; the overwrite and truncate of the link target do not depend on these two parts.

**Related entries.** [REC-37](07-recorders.md#rec-37)

<a id="dat-22"></a>
### DAT-22 · Low · The market lookup reads segment headers with `apache_avro::Reader`, which reserves memory from an entry count in the file

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/replay/recorded_markets.rs (`header_definition`, `newest_header_under`, `header_naming`); apache-avro 0.18 dependency
- Locations: `crates/market_data/src/replay/recorded_markets.rs:290`, `crates/market_data/src/replay/recorded_markets.rs:214`, `crates/market_data/src/replay/recorded_markets.rs:173`, `Cargo.toml:48`

`header_definition` opens each file with the extension `avro` in a market directory with `apache_avro::Reader::new`, and the lookup does not require a window name. apache-avro 0.18.0 accepts a header map count up to 512 MiB and reserves a hash map for that count before it reads an entry. A crafted file of 9 bytes thus requests approximately 80 GB, and on a host with less memory and swap the allocation fails and the Rust runtime aborts the replay process.

**Impact.** Replay stops with an abort before it reads data, for each instrument whose market directory sorts after the directory with the file, and for an instrument that the stream does not hold. On a host with much memory the result is an error and the lookup continues. The size of the reservation is a calculation from the dependency source and no test run confirms it.

**Evidence.**

- `crates/market_data/src/replay/recorded_markets.rs:290`: `let reader = apache_avro::Reader::new(fs::File::open(path).ok()?).ok()?;` The `.ok()?` handles a reader error but cannot catch an abort from a failed allocation.
- `Cargo.toml:48`: `apache-avro = { version = "0.18", features = ["zstandard"] }` The repository does not call `apache_avro::max_allocation_bytes`, so the default limit of 512 MiB applies to the count.

**Recommendation.** In `header_definition` in crates/market_data/src/replay/recorded_markets.rs, read the header with the header reader in crates/market_data/src/avro_decode.rs, which reads from a slice and reserves nothing, and set a limit on the header size. In `newest_header_under`, use only files with a window name. Apply the same change to the other `Reader::new` calls on archive files, such as `readable_rows` in crates/market_data/src/avro_files.rs, or call `apache_avro::max_allocation_bytes` with a small value at process start.

**Verification.** One verifier examined the weakness, read the apache-avro 0.18.0 source, and confirmed the code facts and the magnitude of the reservation at severity low. The verifier made one precision: the affected instruments are those whose market directory sorts after the directory with the file, and those that the stream does not hold.

**Related entries.** [DAT-12](#dat-12)

<a id="dat-23"></a>
### DAT-23 · Low · The remote research config has a fixed default bucket

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: RemoteHistoricalResearchConfig and from_deployment_files (src/algo_trading/signal_sampling/historical_research.py); --remote help text in src/algo_trading/market_stats
- Locations: `src/algo_trading/signal_sampling/historical_research.py:269`, `src/algo_trading/signal_sampling/historical_research.py:228`, `src/algo_trading/signal_sampling/historical_research.py:760`, `src/algo_trading/deployment/services.py:126`, `src/algo_trading/market_stats/hourly_market_stats.py:643`, `src/algo_trading/market_stats/hourly_spread.py:417`, `src/algo_trading/market_stats/hourly_volume.py:357`

RemoteHistoricalResearchConfig has a fixed default rclone remote and bucket name that is not a placeholder, and from_deployment_files uses it silently when the services config has no rclone_remote. An external developer whose rclone remote has the same name as the example config then prefetches market data for research jobs from a bucket that the developer does not own, if that bucket permits the read. The party that controls the bucket then controls the market data in the research results.

**Impact.** Research results of an external developer can contain market data from a third party. The disclosure part is information only: the storage provider name is in public documents already, and the bucket name is the only new fact.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:269`: `remote=str(services_config.get("rclone_remote", "hetzner:algo-trading")),` A missing rclone_remote key gives the fixed bucket and no error.
- `src/algo_trading/signal_sampling/historical_research.py:228`: `remote: str = "hetzner:algo-trading"` The class default applies to each direct construction without 'remote'. The remote prefetch passes this value as --remote (lines 759-760).

**Recommendation.** Remove the two defaults in src/algo_trading/signal_sampling/historical_research.py (the field default at line 228 and the fallback at line 269). Make from_deployment_files raise an error when rclone_remote is absent. Use a placeholder bucket name in the --remote help text of hourly_market_stats.py:643, hourly_spread.py:417, and hourly_volume.py:357.

**Verification.** One verifier examined the weakness and confirmed the two defaults, the optional config key, and the silent fallback. The verifier added two help text locations, rated the disclosure part as information only, required that the two defaults be removed, and did not confirm a link to a different file-write weakness, so this entry counts only the third-party market data.

**Related entries.** [DIS-14](12-disclosure.md#dis-14)

<a id="dat-24"></a>
### DAT-24 · Low · The segment decoder does not compare an array item count with the remaining input, so items of zero bytes give a loop that does not end in practical time

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/avro_decode.rs (`block_len`, `Blocks::has_next`, `Decoder::deserialize_any`)
- Locations: `crates/market_data/src/avro_decode.rs:323`, `crates/market_data/src/avro_decode.rs:541`, `crates/market_data/src/avro_decode.rs:359`, `crates/market_data/src/avro_decode.rs:383`, `crates/market_data/src/avro_decode.rs:458`, `crates/market_data/src/avro_decode.rs:118`

The decoder takes the writer schema from the segment header and has no allow list. `block_len` returns an array block count without a comparison with the remaining input, and an item of type `null` (or a `fixed` of size 0, or a record with no fields) reads no input. A crafted segment smaller than 1 KB with a skipped field of such an array and a count of 2^63-1 keeps a replay reader thread in a loop, so signal sampling, strategy simulation, and feed replay do not complete.

**Impact.** The replay does not end and each affected feed uses one CPU core. The effect is a bounded denial of service of research tools. No test run confirms the result, and the behavior of a release build depends on the optimizer.

**Evidence.**

- `crates/market_data/src/avro_decode.rs:323`: `usize::try_from(count.unsigned_abs()).context("Avro block count overflows")` `block_len` returns the count from the file. No code compares it with the remaining input.
- `crates/market_data/src/avro_decode.rs:541`: `self.remaining -= 1;` `has_next` counts down and returns `Ok(true)` with no input check. A `Node::Null` item (line 359) reads no bytes.

**Recommendation.** In `Blocks::has_next` or `block_len` in crates/market_data/src/avro_decode.rs, refuse a count above a fixed maximum. As a more exact control, calculate the minimum encoded size of each node when `Compiler` builds the plan, refuse an array or map whose item size can be zero, and refuse a count that is larger than the remaining bytes. An alternative is to accept only writer schemas that agree with the checked-in recorder schemas.

**Verification.** One verifier examined the weakness and confirmed each code fact from the source at severity low. The verifier added that the recorder case needs write access to the archive of the recording host, and that the result is not confirmed by a run because the rules forbid cargo.

<a id="dat-25"></a>
### DAT-25 · Low · The segment decoder sets no limit on the decompressed size of a block or on the file size

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: crates/market_data/src/avro_decode.rs (segment decode for replay and for on-chain recorder resume); crates/market_data/src/replay/segments.rs
- Locations: `crates/market_data/src/avro_decode.rs:151`, `crates/market_data/src/avro_decode.rs:54`, `crates/market_data/src/avro_decode.rs:121`, `crates/market_data/src/avro_decode.rs:146`, `crates/market_data/src/replay/segments.rs:95`, `crates/market_data/src/kuru2/store.rs:337`

`read_rows_while` loads a full segment into memory and `Header::next_block` decompresses each block with the codec that the file header names, with no limit on the file size or on the decompressed size. A small crafted segment with a `zstandard` or `deflate` block that expands to many gigabytes can use memory until the kernel stops the replay process. The usual result is a failed replay job; an effect on recorders or strategies needs a prod host that also runs research jobs, and the recorder resume path needs write access to the market data tree of the recording host.

**Impact.** A replay job fails because the kernel stops the process with the largest memory use. On a prod host that also runs research jobs, the job competes for memory with recorders and strategy processes until the kernel stops it. A crafted book snapshot file in the tree of an on-chain recorder stops the recorder start after a restart. No funds, keys, or trading inputs are at risk.

**Evidence.**

- `crates/market_data/src/avro_decode.rs:151`: `self.codec.decompress(block)?;` The block is decompressed with the codec from the file header. No output limit applies. The unlimited output buffer is behavior of the apache-avro 0.18.0 dependency (Cargo.lock:278-279), which the repository does not contain.
- `crates/market_data/src/avro_decode.rs:54`: `std::fs::read(path).with_context(|| format!("failed to open {}", path.display()))?;` The decoder loads the full file with no size check before the read.

**Recommendation.** In `Header::next_block` (crates/market_data/src/avro_decode.rs), decompress through a reader that stops at a hard limit of some tens of megabytes for each block; recorders write blocks of `AVRO_BLOCK_SIZE` (1 MB, crates/market_data/src/avro_files.rs:255). In `read_rows_while`, refuse a file that is not a regular file or that is larger than a set size before `std::fs::read`. Run replay jobs with a memory limit (`MemoryMax` or `ulimit -v`).

**Verification.** Two verifiers examined the weakness and both confirmed the code path: the unlimited file read, the codec from the file header, and the unlimited decompression. Both lowered the severity from medium to low because each attacker position is strong and the usual impact is a failed replay job; one verifier could not read the dependency source, thus the unlimited output of `Codec::decompress` is dependency behavior that the repository does not show.

<a id="dat-26"></a>
### DAT-26 · Info · A crafted segment header stops the catalog and segment index tools with an error that no code catches

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: src/algo_trading/market_data/avro_header.py; src/algo_trading/market_data/catalog.py; src/algo_trading/market_data/metadata_db.py
- Locations: `src/algo_trading/market_data/avro_header.py:49`, `src/algo_trading/market_data/catalog.py:302`, `src/algo_trading/market_data/catalog.py:309`, `src/algo_trading/market_data/catalog.py:111`, `src/algo_trading/market_data/metadata_db.py:485`, `src/algo_trading/market_data/metadata_db.py:424`

The header reader reads a metadata key or value with the length from the file before it examines the length. A very large length raises MemoryError or OverflowError, and deeply nested JSON in `market_definition` raises RecursionError; the callers catch none of these. The catalog build and the local scan stop, and a spool event that names the file stops the complete ingest batch on each run until an operator removes the event.

**Impact.** The catalog build and the local scan stop. In the spool case, the run inserts no row into the segment index and acknowledges no event, so no new segment is registered or uploaded until an operator removes the event. There is no direct attack, because the recorder writes the header from typed data.

**Evidence.**

- `src/algo_trading/market_data/avro_header.py:49`: `data = handle.read(length)` The read uses the length from the file. The check of the length is on the next line.
- `src/algo_trading/market_data/catalog.py:302`: `except (OSError, ValueError):` The handler does not catch MemoryError, OverflowError, or RecursionError. Line 309 catches only ValueError and AttributeError.

**Recommendation.** In `_read_bytes` in src/algo_trading/market_data/avro_header.py, refuse a negative length and a length above a fixed limit before the read, and set a limit for the metadata entry count. In `header_instrument` in src/algo_trading/market_data/catalog.py, also catch MemoryError, OverflowError, and RecursionError, and treat the file as a file with no market definition.

**Verification.** One verifier examined the weakness and confirmed it at severity info with a standalone Python check. The verifier added that a length of 2\*\*63 or more raises OverflowError, that the spool case stops the complete batch, and that the local scan sink is at metadata_db.py:424.

<a id="dat-27"></a>
### DAT-27 · Info · A signal sampling spec can use memory and disk space with no limit

- Severity: Info. Status: Verified. Category: denial-of-service.
- Components: signal_sampling row buffer (crates/signal_sampling/src/output.rs, crates/signal_sampling/src/process.rs); signal_sampling samplers and lookaheads (crates/signal_sampling/src/samplers.rs, crates/signal_sampling/src/lookaheads.rs); signal_sampling trace mode (crates/signal_sampling/src/trace.rs)
- Locations: `crates/signal_sampling/src/output.rs:39`, `crates/signal_sampling/src/process.rs:975`, `crates/signal_sampling/src/samplers.rs:278`, `crates/signal_sampling/src/lookaheads.rs:345`, `crates/signal_sampling/src/util.rs:42`, `crates/signal_sampling/src/trace.rs:198`, `crates/signal_sampling/src/trace.rs:200`, `crates/signal_sampling/src/trace.rs:236`

`signal_sampling` has no limit for rows, pending rows, trace frames, or output bytes. One row with a lookahead that cannot resolve, for example a `TradeCountLookahead` with a very large `length`, holds all later rows in memory until the run ends, and a `ClockSampler` with `interval_ms` 1 on a long time range makes a row for each millisecond. The trace mode loads all packets, keeps a frame for each update, and builds the full JSON text in memory. The person who runs the tool supplies the spec and no privilege boundary is crossed, thus this is an observation with no direct attack.

**Impact.** The run can use all memory or fill the output disk of the host where it runs. Other work on that host can stop. The tool is a local research process, and the Signal Viewer builds its trace one time from a spec that it writes itself.

**Evidence.**

- `crates/signal_sampling/src/output.rs:39`: `if !finished && row.pending_lookaheads != 0 {` `write_ready_csv` stops at the first row with a pending lookahead (line 40 is `break;`). All later rows stay in `self.rows`, which crates/signal_sampling/src/process.rs:975 fills with no limit on the row count.
- `crates/signal_sampling/src/trace.rs:236`: `serde_json::to_string_pretty(&output).context("failed to serialize signal trace")` The trace mode loads the full packet stream (line 198), collects all frames in a `Vec` (line 200), and builds the full JSON text in memory.

**Recommendation.** Add optional limits to the signal sampling spec or the command line: a maximum row count, a maximum count of pending rows in the buffer that `write_ready_csv` drains, a maximum count of trace frames in `run_json`, and a maximum count of output bytes. Stop the run with an error when it gets to a limit. Write the trace JSON to the output as a stream and not as one string.

**Verification.** One verifier examined the weakness and confirmed all code facts and the severity info with no corrections. The verifier found no limit for rows, frames, or output bytes in crates/signal_sampling/src and confirmed that the docs state the behavior.

<a id="dat-28"></a>
### DAT-28 · Info · A simulation case name that starts with a hyphen becomes a tar option on the research host

- Severity: Info. Status: Verified. Category: injection.
- Components: RemoteHistoricalResearchClient.run_simulation_batch (src/algo_trading/signal_sampling/historical_research.py); _safe_remote_case_dir; _remote_tar_command
- Locations: `src/algo_trading/signal_sampling/historical_research.py:1019`, `src/algo_trading/signal_sampling/historical_research.py:1184`, `src/algo_trading/signal_sampling/historical_research.py:1017`, `src/algo_trading/signal_sampling/historical_research.py:699`

The function `_safe_remote_case_dir` keeps a leading hyphen in a simulation case name, and `_remote_tar_command` puts the case directories on the tar command line without a `--` separator. GNU tar thus reads a name such as `--remove-files` as an option, deletes the outputs of that job on the research host, and the job fails on the control host. No path to command execution exists, because the filter changes `=`, `/`, and `:` to `_`, and the fixed `-z` option conflicts with a second compression program.

**Impact.** The tar command deletes the regenerable outputs of the same job in its job directory on the research host, or the job fails. There is no command execution and no effect on other jobs.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:1019`: `).strip("._")` The strip set has no hyphen, so a leading hyphen stays in the case directory name. The adjacent `_safe_remote_name` at line 1152 strips `._-`.
- `src/algo_trading/signal_sampling/historical_research.py:1184`: `*filenames,` The case directory names follow `-C remote_dir` with no `--` separator. The `shlex.quote` call at line 1186 stops shell injection, but not option injection.

**Recommendation.** In `_safe_remote_case_dir` (historical_research.py:1019), change the strip set to `"._-"`, as `_safe_remote_name` does. In `_remote_tar_command`, put `"--"` before `*filenames` (historical_research.py:1184), or prefix each name with `./`. Optionally, make `_simulation_case_name` reject a name that starts with a hyphen.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity info. The verifier tested the argument shape with GNU tar and found no command execution path; the verifier added that short-option names such as `-I<program>` also pass the filter but tar refuses them, and that `--remove-files` deletes only the outputs of the same job.

<a id="dat-29"></a>
### DAT-29 · Info · Feed replay prints strings from segments to the terminal without removal of control characters

- Severity: Info. Status: Verified. Category: injection.
- Components: crates/market_data/src/bin/feed_replay/update.rs; crates/market_data/src/bin/feed_replay/formatting.rs; crates/market_data/src/kuru2/store.rs; crates/market_data/src/crystal/store.rs
- Locations: `crates/market_data/src/bin/feed_replay/update.rs:43`, `crates/market_data/src/bin/feed_replay/formatting.rs:8`, `crates/market_data/src/bin/feed_replay/output.rs:56`, `crates/market_data/src/kuru2/store.rs:259`, `crates/market_data/src/crystal/store.rs:229`, `crates/market_data/src/bin/feed_replay/update.rs:142`

The KURU2 and Crystal row types read `transaction_hash` and other identifiers as free strings with no format check, and `feed_replay` prints them with plain `Display` formatting. A crafted segment can thus put terminal escape sequences into the output and change or hide lines on the operator terminal. There is no effect on funds, keys, or trading inputs.

**Impact.** The crafted text can change or hide lines on the operator terminal, or set the window title. The tool is a manual research tool.

**Evidence.**

- `crates/market_data/src/bin/feed_replay/update.rs:43`: `optional_display(attrs.transaction_hash.as_deref()),` The hash string from the segment goes to the output text through `to_string` (formatting.rs:8), with no escape.
- `crates/market_data/src/kuru2/store.rs:259`: `transaction_hash: row.transaction_hash.clone(),` The row string is copied with no hex check. Crystal does the same at crates/market_data/src/crystal/store.rs:229.

**Recommendation.** Check that `transaction_hash` and other identifier strings are hex when `from_stored_event` in crates/market_data/src/kuru2/store.rs and the Crystal equivalent convert a row. In `update_to_string` in crates/market_data/src/bin/feed_replay/update.rs, replace control characters in all strings that come from segments, including the Crystal `maker`, before output.

**Verification.** One verifier examined the weakness and confirmed it at severity info. The verifier added that Crystal has the same pattern and that other row strings, such as the Crystal `maker`, also print without a filter, so the fix must cover all strings from segments.

**Related entries.** [DAT-13](#dat-13)

<a id="dat-30"></a>
### DAT-30 · Info · Replay of level-archive, Hyperliquid, and Databento segments accepts prices and sizes that are not finite

- Severity: Info. Status: Verified. Category: input-validation.
- Components: crates/market_data/src/replay/level_archive.rs; crates/market_data/src/replay/hyperliquid.rs; crates/market_data/src/replay/databento.rs; crates/simulator/src/simulator/level_queue.rs
- Locations: `crates/market_data/src/replay/level_archive.rs:210`, `crates/market_data/src/replay/level_archive.rs:183`, `crates/market_data/src/replay/hyperliquid.rs:266`, `crates/market_data/src/replay/hyperliquid.rs:273`, `crates/market_data/src/replay/databento.rs:235`, `crates/simulator/src/simulator/level_queue.rs:304`

The replay readers copy Avro `double` prices and sizes into book updates with no check for NaN or infinite values, although the recorders refuse such values at record time. A crafted or damaged segment thus gives a replayed book with wrong level order and wrong signal samples with no error. In a strategy simulation on a level venue, a level quantity that goes from finite to infinite to finite while a simulated order rests there makes `f64::clamp` panic in the level queue model.

**Impact.** Signal samples and simulated fills from the replay are wrong with no error, or the offline strategy simulation stops with a panic. Live trading bots do not use this path. A person who supplies a segment already controls each price and size in it, so the gap is a missing integrity check.

**Evidence.**

- `crates/market_data/src/replay/level_archive.rs:210`: `.map(|level| FeedBookLevel::aggregate(level.price, level.size))` The reader passes the row values on with no finite check. The Hyperliquid reader does the same at hyperliquid.rs:266.
- `crates/simulator/src/simulator/level_queue.rs:304`: `next_ahead -= (share * canceled).clamp(least, most);` `least` is NaN after an infinite level quantity, and `f64::clamp` panics on a NaN bound.

**Recommendation.** In the row conversion of crates/market_data/src/replay/level_archive.rs, hyperliquid.rs, and databento.rs, check that each price and size is finite and has a valid sign, and return an error that names the segment when a value fails. Use `total_cmp` in `HyperliquidBookState::sort`.

**Verification.** Two verifiers examined the weakness, one for each member, and each confirmed it at severity info. One verifier corrected the panic condition: the simulated order must join the level while the quantity is finite, and in the other case the queue position holds NaN with no panic; the same path also applies to level changes.

**Related entries.** [RSK-23](06-risk.md#rsk-23)

<a id="dat-31"></a>
### DAT-31 · Info · The Kuru backpopulate script sends ClickHouse Basic credentials on a cleartext http URL

- Severity: Info. Status: Verified. Category: network-transport.
- Components: scripts/market_data/backpopulate_missing_kuru_data.py
- Locations: `scripts/market_data/backpopulate_missing_kuru_data.py:196`, `scripts/market_data/backpopulate_missing_kuru_data.py:227`

`ClickHouseHistoryClient` accepts the scheme http and adds an Authorization header with Basic credentials to each query. If an operator sets `CLICKHOUSE_URL` to an http URL for a remote server, an attacker on the network path reads the credential and can change the answers that set the block range of the backfill. The script is a manual tool for a retired venue.

**Impact.** The ClickHouse credential leaks. Changed answers change the block range of the backfill. There is no effect on funds or signing keys.

**Evidence.**

- `scripts/market_data/backpopulate_missing_kuru_data.py:196`: `if parsed.scheme not in {"http", "https"} or not parsed.netloc:` The scheme http passes the check.
- `scripts/market_data/backpopulate_missing_kuru_data.py:227`: `request.add_header("Authorization", f"Basic {token}")` The client adds the credential to each request, with no check of the scheme or the host.

**Recommendation.** In `ClickHouseHistoryClient.__init__` in scripts/market_data/backpopulate_missing_kuru_data.py, refuse an http URL when a user name is set, unless the host is a loopback address.

**Verification.** One verifier examined the weakness and confirmed the code facts at severity info. The verifier added that an http URL is a likely operator choice, because the default ClickHouse HTTP interface is cleartext.

<a id="dat-32"></a>
### DAT-32 · Info · The segment compactor accepts any path from a spool event

- Severity: Info. Status: Verified. Category: path-traversal.
- Components: crates/market_data/src/segment_compaction.rs; src/algo_trading/deployment/segment_compaction.py
- Locations: `crates/market_data/src/segment_compaction.rs:361`, `crates/market_data/src/segment_compaction.rs:362`, `crates/market_data/src/segment_compaction.rs:369`, `crates/market_data/src/segment_compaction.rs:75`, `crates/market_data/src/segment_compaction.rs:91`

`compact_event` uses an absolute `local_path` from a spool event as it is, and joins a relative path to the market data root with no check for `..`. A party that can write the compaction spool can make the compactor rewrite an Avro file outside the market data root, create a `.avro.compacting` file beside it, and replace the target through a rename, which can change its owner and mode. In the default deployment, only the service user can write the spool, so the compactor gives no new privilege.

**Impact.** The compactor rewrites Avro files outside the market data root and its log shows if a path exists and is an Avro file. The rows stay the same byte for byte, so the direct damage is small. An event that fails stays in the queue and the compactor tries it again at least each 5 seconds.

**Evidence.**

- `crates/market_data/src/segment_compaction.rs:361`: `path if path.is_absolute() => path.to_path_buf(),` An absolute path from the event is used with no check. Line 362 joins a relative path with no check.
- `crates/market_data/src/segment_compaction.rs:369`: `} = compact_segment(&segment, config.level)?` The compactor rewrites the file at that path and renames the new file over it (line 91).

**Recommendation.** In `compact_event` in crates/market_data/src/segment_compaction.rs, make the path canonical and accept it only when it is below `config.market_data_root`, is a regular file, and has a `<start>_<end>.avro` name. Move an event that fails many times to a rejected directory.

**Verification.** One verifier examined the weakness and confirmed it at severity info with no correction. The verifier added that the rename can change the owner and mode of a target that a different user owned.

<a id="dat-33"></a>
### DAT-33 · Info · The simulator section of a simulation spec ignores unknown keys, so a misspelled latency key gives zero latency

- Severity: Info. Status: Verified. Category: input-validation.
- Components: Simulation spec parser (crates/runtime/src/bin/strategy_simulation/spec.rs); strategy_simulation runner (crates/runtime/src/bin/strategy_simulation/run.rs)
- Locations: `crates/runtime/src/bin/strategy_simulation/spec.rs:394`, `crates/runtime/src/bin/strategy_simulation/spec.rs:397`, `crates/runtime/src/bin/strategy_simulation/run.rs:610`

`SimulatorSpec` does not have the `#[serde(deny_unknown_fields)]` attribute that the other spec structures have, and each latency field has `#[serde(default)]`. A misspelled key in a `simulator` or `simulators` entry, for example `submit_latency_ms`, is ignored without a message, and the strategy simulation runs with zero latency. The result is optimistic, and an operator can make a decision about a Strategy from a wrong result. This is a correctness defect of the parser with no direct attack.

**Impact.** The strategy simulation lets orders rest and cancel with no delay. The docs call zero latency an optimistic event-ordering smoke test (docs/concepts/execution-and-simulator-semantics.md:115). The defect does not touch live trading, keys, or a production host.

**Evidence.**

- `crates/runtime/src/bin/strategy_simulation/spec.rs:394`: `pub(crate) struct SimulatorSpec {` The derive at line 393 is `#[derive(Clone, Debug, Deserialize)]` with no `deny_unknown_fields`. The attribute is at lines 19, 59, 98, and 412 of the same file only. The latency fields at lines 396-403 have `#[serde(default)]`.
- `crates/runtime/src/bin/strategy_simulation/run.rs:610`: `OrderBookExchangeSimulatorConfig::new(` `simulator_from_spec` gives the default values of `submit_latency_to_md_ms` and `cancel_latency_to_md_ms` (lines 611-612) to the exchange simulator.

**Recommendation.** Add `#[serde(deny_unknown_fields)]` to `SimulatorSpec` in crates/runtime/src/bin/strategy_simulation/spec.rs. Add a test that a misspelled key in a `simulator` entry and in a `simulators` entry is refused, as the tests for the other spec structures do. Print the effective latencies of each simulator in the run summary.

**Verification.** One verifier examined the weakness and confirmed all code facts, the locations, and the recommendation. The verifier changed the severity from low to info, because no attacker gets more than an explicit latency of 0 gives, and classified the defect as parser correctness and not as a weakness with an attack path.
