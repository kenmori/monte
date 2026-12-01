# Deployment, hosts, and local privilege

This file has the findings with the prefix `DEP` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [DEP-01](#dep-01) | Medium | Verified | One service user builds the checkout and runs each recorder, LiveViewer, each job, and each strategy process, and no unit has a sandbox |
| [DEP-02](#dep-02) | Medium | Verified | Remote research jobs run code from the checkout of the service user as the SSH user, which is root by default |
| [DEP-03](#dep-03) | Medium | Verified | The deployment helper makes the shared env file and the rclone config readable by the service group, which contains the operator accounts |
| [DEP-04](#dep-04) | Medium | Verified | ship-release installs binaries from the build host on target hosts with no integrity check |
| [DEP-05](#dep-05) | Medium | Verified | ship-release keeps the release bundle at a fixed path in /tmp on the control host, and the target hosts do not verify the binaries |
| [DEP-06](#dep-06) | Low | Verified | A local user can hold the archive lock or the spool ingest lock, because the lock files are world-readable |
| [DEP-07](#dep-07) | Low | Verified | Documented manual steps create secret files with default modes, and the deploy helper does not correct an env file that exists |
| [DEP-08](#dep-08) | Low | Verified | Hosts pull the branch head before the commit check, and no step pins or verifies the commit that is built |
| [DEP-09](#dep-09) | Low | Verified | Remote research jobs leave strategy configs and results on the research host with default file modes |
| [DEP-10](#dep-10) | Low | Verified | Research hosts get the same object storage credentials as prod hosts |
| [DEP-11](#dep-11) | Low | Verified | The deployment and research tools pass ssh_args and host values from config files to ssh and scp with no check |
| [DEP-12](#dep-12) | Low | Verified | The host bootstrap sets no host firewall, and no document gives a rule for inbound ports |
| [DEP-13](#dep-13) | Low | Verified | The host deploy helper accepts a repo_url with credentials and shows it in the plan output, in process arguments, and in a world-readable .git/config |
| [DEP-14](#dep-14) | Low | Verified | The services.py generate command writes a CPU isolation drop-in outside the output directory for a crafted strategy unit name |
| [DEP-15](#dep-15) | Low | Verified | Run output files get their modes from the process umask, and the open and the mode change follow symbolic links |
| [DEP-16](#dep-16) | Low | Verified | The deployment documents do not tell operators to keep the deploy key read-only, to use one key for each host, or to verify the GitHub host key |
| [DEP-17](#dep-17) | Low | Verified | The documented manual rebuild command runs the build as the service user on the terminal of the caller, and no step makes sure that sudo uses a pty |
| [DEP-18](#dep-18) | Low | Verified | The documented procedure to edit strategy files makes root write into a directory that the service user owns |
| [DEP-19](#dep-19) | Low | Verified | The documents use fixed file names in /tmp for inputs and outputs of operator commands |
| [DEP-20](#dep-20) | Low | Verified | The generated systemd units and slice drop-ins set no memory limit, and the strategy unit template has no protection from the out-of-memory killer |
| [DEP-21](#dep-21) | Info | Verified | An example builds a remote shell command with Python repr quoting |
| [DEP-22](#dep-22) | Info | Verified | Deployment generators write services config strings into systemd units and job scripts with no character check, and the host deploy helper does not call validate_deployment |
| [DEP-23](#dep-23) | Info | Verified | The host bootstrap runs chown -R as root on trees that the service user controls |
| [DEP-24](#dep-24) | Info | Verified | The download step of ship-release reads the bundle as the SSH user from a path that the build host service user controls |

<a id="dep-01"></a>
### DEP-01 · Medium · One service user builds the checkout and runs each recorder, LiveViewer, each job, and each strategy process, and no unit has a sandbox

- Severity: Medium. Status: Verified. Category: key-management.
- Components: Generated systemd units (src/algo_trading/deployment/services.py, segment_compaction.py, spool_ingest.py, market_stats_job.py); On-host release build (src/algo_trading/deployment/hosts.py, scripts/deployment/build-release.sh); Documented account model and strategy unit template (docs/operations/users-and-permissions.md, docs/operations/deployment.md)
- Locations: `docs/operations/users-and-permissions.md:3`, `docs/operations/users-and-permissions.md:54`, `docs/operations/users-and-permissions.md:80`, `src/algo_trading/deployment/services.py:384`, `src/algo_trading/deployment/services.py:387`, `src/algo_trading/deployment/services.py:427`, `scripts/deployment/build-release.sh:60`, `docs/operations/deployment.md:266`

The documented deployment uses one service user for all work on a prod host. This user builds the checkout, runs each recorder, LiveViewer, and each job, and runs each strategy process. The same user owns each secrets.env file (mode 0600) and the target/release directory, and no generated unit or unit template has a systemd sandbox directive. Thus code execution, a file read, or a file write as this user in one component of low value gives the private key of each strategy on the host.

**Attacker.** A party that runs code, reads files, or writes files as the service user outside the strategy process. Examples: a malicious venue, RPC node, or data vendor that exploits a defect in a recorder; a party that exploits the viewer server; a supply-chain attacker with a build script or a procedural macro in a dependency of the release build; a compromised Python dependency of a job; a party with segment index and object storage credentials that uses a job; an operator account that has the `sudo -u algo` right from the deployment document.

**Preconditions.** The host follows the documented layout. The attacker gets code execution, a file read, or a file write as the service user. For a recorder or the viewer server, this needs a defect in that component. For the jobs, two other weaknesses in this report give this position to a party that holds the segment index URL and the object storage credentials: the upload job copies each local path that a segment index row names, and a fetch writes each segment to the path that a manifest gives. For the build path, the operator builds the release on the prod host, which is the default of the host config (src/algo_trading/deployment/hosts.py:62). For the operator path, the account has the `sudo -u algo` rule that the deployment document describes.

**Attack path.**

1. The attacker gets code execution, a file read, or a file write as the service user in a recorder, in the viewer server, or in a job. Each generated unit sets User= to the service user (src/algo_trading/deployment/services.py:384, :427, :521, :581).
2. The process opens the secrets.env of a strategy. The file has the service user as owner and mode 0600, so each process of that user can read it (docs/operations/users-and-permissions.md:54).
3. The attacker gets the private key and the RPC URL of each strategy on the host, and signs transactions or venue requests from a different machine.
4. The process can also replace target/release/algo_mm_bot, because the service user owns the checkout and its target/ directory (docs/operations/users-and-permissions.md:34). Each strategy unit starts this binary (users-and-permissions.md:84).
5. Each unit also loads the same EnvironmentFile (src/algo_trading/deployment/services.py:387). Thus the process also holds the database URLs, the vendor key, and the venue API credentials that the deployment document puts in that file (docs/operations/deployment.md:153-164).
6. Job path, file read: the upload job runs as the service user (services.py:521) and copies each local path that a segment index row names to an object key that the row also names (src/algo_trading/market_data/sync.py:416, :433, :494). A party that can write segment index rows and read the bucket reads each secrets.env in this way, with no code execution.
7. Job path, file write: a fetch writes each segment to the path that a manifest gives (src/algo_trading/market_data/sync.py:693, :764). The market stats job in fetch mode runs this fetch as the service user (src/algo_trading/deployment/market_stats_job.py:341). A party that controls the manifest path and the bucket content writes a file as that user, for example a Python module in the checkout.
8. Build path: the release build runs `cargo build --release` as the service user on the host (scripts/deployment/build-release.sh:60). A build script or a procedural macro of a dependency then runs with the same access.
9. Operator path: an operator account with `sudo -u algo` acts as the service user and reads each secrets file with no other defect. The permissions document says that the group never reads secrets and that operator accounts stay out of sudo (docs/operations/users-and-permissions.md:12, :41), but the deployment document describes this sudo right for rebuilds (docs/operations/deployment.md:266).

**Impact.** One compromise of a recorder, the viewer server, a job, or a build step gives all strategy private keys on the host, and thus the funds that these keys control. The attacker also gets the credentials in the shared environment file and can replace the binaries that the strategy units start. The impact is smaller for keys that cannot withdraw, for example Kuru Relay trading keys, API wallets, and API keys. The model also makes other weaknesses more severe: each weakness that gives a file read or a file write as the service user in a job becomes a path to the signing keys.

**Evidence.**

- `docs/operations/users-and-permissions.md:3`: `` - **One service user runs everything.** `algo` (`user` and `group` in the `` The document states the model. Line 4 continues: the user owns the checkout, the data, and the process of each unit.
- `docs/operations/users-and-permissions.md:54`: `` | `secrets.env` | `algo:algo` | `0600` | Private key and RPC URL. Never group-readable. | `` The secrets file of each strategy has the service user as owner. Mode 0600 does not separate processes of the same user.
- `src/algo_trading/deployment/services.py:384`: `f"User={config.user}",` The recorder unit runs as the service user. The LiveViewer unit (line 427) and the job units (lines 521 and 581, segment_compaction.py:108, spool_ingest.py:53, market_stats_job.py:341) use the same value. No unit has a sandbox directive.
- `docs/operations/users-and-permissions.md:84`: `ExecStart=/srv/algo-mm/target/release/algo_mm_bot \` The strategy unit template has `User=algo` (line 80) and starts a binary from a directory that the service user can write. The template has no sandbox directive.
- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The build runs as the service user on the host. The script refuses root and tells the operator to use the service user (line 32).
- `docs/operations/deployment.md:266`: `` operator account needs no root to rebuild, only `sudo -u algo`. `` This sudo right lets the operator account act as the service user, which can read each secrets file.

**Existing mitigations.** secrets.env has mode 0600, so a member of the service group cannot read it directly. Strategy units use UMask=0077 (docs/operations/users-and-permissions.md:82). The service user has no login shell (src/algo_trading/deployment/hosts.py:564). Root does not run code from the checkout during a deploy (src/algo_trading/deployment/staging.py:3). The recorders are Rust programs and open no listening port. The permissions document tells the installer to keep operator accounts out of sudo (users-and-permissions.md:41); the deployment document contradicts it (deployment.md:266). A search of the repository finds no NoNewPrivileges, ProtectSystem, ProtectHome, PrivateTmp, ReadWritePaths, InaccessiblePaths, or LoadCredential line.

**Recommendation.** Run each strategy process as its own system user, and let that user own only its secrets.env. Run the recorders, the viewer server, and the jobs as a different user that cannot read /data/runtime. Build as a build user, or on a host that holds no keys, and install the binaries as root-owned files in a path that the runtime users cannot write. In recorder_unit, viewer_unit, catalog_upload_unit, the other job unit functions, and the strategy unit template in docs/operations/users-and-permissions.md, add NoNewPrivileges=yes, ProtectSystem=strict, ProtectHome=yes, PrivateTmp=yes, and ReadWritePaths= for the data and spool directories. As a first step, add InaccessiblePaths=/data/runtime to each unit that is not a strategy unit; this step also stops the read of secrets.env through the upload job. Give each unit only its variables, with a root-owned EnvironmentFile of mode 0600 for each unit or with LoadCredential=. Remove the `sudo -u algo` statement for operator accounts from docs/operations/deployment.md:266, or say there that this right gives access to the keys. With one user for each strategy process, create the wallet lock directory as root with a shared group, and do not use the mode 1777 default of crates/runtime/src/wallet_lock.rs:132. Note the limit: user separation does not protect against a compromised dependency that is linked into algo_mm_bot, because that code runs in the process that holds the key. A separate signer process closes this limit. Keep the key in a small process that has its own system user and no network access, and let algo_mm_bot send typed requests to it through a Unix socket. The signer process checks each request against a policy before it signs: the configured venue contract, the chain ID, a transaction value of zero, the fee caps, and the order size caps. `EvmLocalSigner::sign_eip1559` (crates/venues/src/evm/signer.rs:57) and `EvmLocalSigner::sign_digest` (crates/venues/src/evm/signer.rs:46) are the two functions that make each signature with an EVM key, so they are the place for this boundary; Lighter has its own signer. A request must carry the typed fields and not only a digest, because a policy cannot check a digest. With this change, code that runs in the strategy process cannot read the key, and it gets only the signatures that the policy permits.

**Verification.** Three verifiers examined two of the six reports and confirmed all quoted lines and the absence of sandbox directives. Two verifiers gave medium for the full design, and one gave low for the recorder-only report because that report has no direct attack path; the entry keeps medium, because the impact is all signing keys on the host and the documented `sudo -u algo` right needs no second defect. The verifiers added the conflict between the two documents about sudo and the limit of user separation for dependencies of the strategy binary. The two job paths come from other verified weaknesses of this review; the writer of this entry confirmed their code citations.

**Related entries.** [DAT-01](08-data-files.md#dat-01), [DAT-05](08-data-files.md#dat-05), [DEP-03](#dep-03)

<a id="dep-02"></a>
### DEP-02 · Medium · Remote research jobs run code from the checkout of the service user as the SSH user, which is root by default

- Severity: Medium. Status: Verified. Category: privilege-escalation.
- Components: RemoteHistoricalResearchClient and RemoteHistoricalResearchConfig (src/algo_trading/signal_sampling/historical_research.py); Example host configs (control-repo-example/deploy/hosts); Remote mode of the market stats scripts (src/algo_trading/market_stats/hourly_market_stats.py); Operations documentation (docs/operations/host-roles.md, docs/operations/users-and-permissions.md, docs/operations/deployment.md)
- Locations: `src/algo_trading/signal_sampling/historical_research.py:253`, `src/algo_trading/signal_sampling/historical_research.py:222`, `src/algo_trading/signal_sampling/historical_research.py:804`, `src/algo_trading/signal_sampling/historical_research.py:753`, `src/algo_trading/signal_sampling/historical_research.py:785`, `src/algo_trading/signal_sampling/historical_research.py:795`, `control-repo-example/deploy/hosts/fal1/research-host.json:3`, `src/algo_trading/market_stats/hourly_market_stats.py:789`

The remote research client connects to a research host or prod host as the `ssh_user` of the host config. The default is root, and the two example host configs set root. The client then runs a Python script and release binaries from the checkout, which the service user owns, with no change of user. The deployment code and the documentation state that root never runs code from the checkout, so this path breaks a documented rule and lets the service user become root.

**Attacker.** A compromised service account (the service user) on a research host, or on a prod host that also takes research jobs. A supply-chain attacker whose code is in a dependency of the research binaries, or whose build script runs during a build as the service user.

**Preconditions.** The host config has `ssh_user` root. This is the code default and the value in the two example host configs. An operator sends a research job to the host, which is a routine task. For the local path, the attacker can write in the checkout as the service user.

**Attack path.**

1. The deploy helper gives the checkout to the service user with `chown -R` (src/algo_trading/deployment/hosts.py:644-648). The generated units set only `User=` and `Group=`, so a compromised service process can write in the checkout.
2. The attacker changes a file in the checkout: `scripts/signal_sampling/historical_research.py`, a module below `src/`, or `target/release/signal_sampling` or `target/release/strategy_simulation`.
3. An operator on a control host calls `sample_signals`, `run_simulation`, or `run_simulation_batch` on `RemoteHistoricalResearchClient`.
4. `from_deployment_files` copies `ssh_user` from the host config, with the default root (historical_research.py:253). `_ssh_argv` sends the command to `<user>@<host>` and adds no `sudo -u` (historical_research.py:800-805).
5. The client runs `cd <repo_path> && (RCLONE_CONFIG=... PYTHONPATH=src python3 scripts/signal_sampling/historical_research.py prefetch ...)` (historical_research.py:751-780 and 1169-1170).
6. The client then runs `target/release/signal_sampling --spec ...` or `target/release/strategy_simulation --config ...` as a relative path in the checkout (historical_research.py:782-798).
7. The changed file runs as root.
8. Alternative path without a local attacker: a malicious dependency in the release binaries runs as root in each research job. A build script of a compromised dependency can also write in the checkout during a build as the service user, and the next research job runs the changed file as root.

**Impact.** The service user becomes root on the host. On a host that is only a research host, the attacker gets full control of the host. On a prod host, the service user already owns each `secrets.env` with mode 0600 (docs/operations/users-and-permissions.md:54), so root does not add the signing keys. Root adds persistence, control of systemd units, and access to the files of other accounts. Each research job also runs all its code and dependencies as root without need, and parses segments from object storage as root.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:253`: `user=_optional_str(host_config.get("ssh_user", "root")),` The research client takes its SSH user from the deploy field `ssh_user`. The default is root. The class default at line 222 is also root.
- `src/algo_trading/signal_sampling/historical_research.py:804`: `argv.extend([self.config.ssh_target, command])` The SSH command goes to the SSH user directly. The file contains no `sudo` text and does not read the `become` setting.
- `src/algo_trading/signal_sampling/historical_research.py:753`: `"scripts/signal_sampling/historical_research.py",` The fetch step runs a Python script from the checkout. Line 778 adds `PYTHONPATH=src`, so modules below `src/` in the checkout also load.
- `src/algo_trading/signal_sampling/historical_research.py:785`: `f"{self.config.signal_sampling_command} --spec {shlex.quote(remote_spec_path)}"` The default command is `target/release/signal_sampling` (line 231), a relative path in the checkout. Line 795 does the same for `strategy_simulation`.
- `control-repo-example/deploy/hosts/fal1/research-host.json:3`: `"ssh_user": "root",` The example research host config sets root. The example prod host config has the same value at control-repo-example/deploy/hosts/fal0/production-host.json:3.
- `docs/operations/users-and-permissions.md:50`: `` | `/srv/algo-mm` (checkout) | `algo:algo` | helper default | The service user pulls and builds. Root never runs code from it. | `` The documentation states the opposite rule. src/algo_trading/deployment/staging.py:3-5 and docs/operations/deployment.md:451-453 state the same rule.

**Existing mitigations.** The deploy helper obeys the rule: `_as_service_user` runs pulls and builds through `sudo -u <service user> -H sh -c` (src/algo_trading/deployment/hosts.py:581-591). `build-release.sh` refuses to run as root (scripts/deployment/build-release.sh:31-34). A research job needs an SSH key for the host, and SSH uses `BatchMode=yes` by default. The research client uses none of the user controls. An operator cannot easily select a different user: the service user has the shell `/usr/sbin/nologin` (hosts.py:564), the service user owns the market data tree, and the bootstrap step does not create `/data/historical_outputs` (hosts.py:677-693).

**Recommendation.** In `RemoteHistoricalResearchClient`, put each remote command that runs checkout code (`_remote_prefetch_command`, `_remote_signal_sampling_command`, `_remote_simulation_command`) in `sudo -u <service user> -H sh -c ...`, as `_as_service_user` does in src/algo_trading/deployment/hosts.py. As an alternative, add a separate host config key for the research SSH user and make `from_deployment_files` refuse root. Add the default `remote_output_root` (`/data/historical_outputs`) to `_bootstrap_dirs` and `_service_writable_dirs` with service-user ownership, so that a job does not need root. Create each job directory with mode 0700 in place of the plain `mkdir -p` at historical_research.py:321. Apply the same user change to `remote_hourly_market_stats_command` in src/algo_trading/market_stats/hourly_market_stats.py. Update docs/operations/host-roles.md and the example host configs.

**Verification.** Two verifiers examined the weakness and confirmed each step of the path at severity medium. They corrected three points: the remote mode of the market stats script has no root default because `--remote-user` is optional (hourly_market_stats.py:679-682), root on a prod host does not add signing keys because the service user already owns `secrets.env`, and a malicious dependency reaches root without a local attacker. The verifiers did not examine the statement of one reviewer that the job directory from the plain `mkdir -p` is readable by other local users; this entry keeps it only as a hardening step in the recommendation.

**Related entries.** [DAT-01](08-data-files.md#dat-01), [DAT-18](08-data-files.md#dat-18), [DEP-09](#dep-09), [DEP-10](#dep-10), [REC-07](07-recorders.md#rec-07)

<a id="dep-03"></a>
### DEP-03 · Medium · The deployment helper makes the shared env file and the rclone config readable by the service group, which contains the operator accounts

- Severity: Medium. Status: Verified. Category: secret-exposure.
- Components: Deployment helper (src/algo_trading/deployment/staging.py, hosts.py, market_stats_job.py); Unit generators (src/algo_trading/deployment/services.py, spool_ingest.py, segment_compaction.py); Operations documents (docs/operations/deployment.md, users-and-permissions.md, host-roles.md)
- Locations: `src/algo_trading/deployment/staging.py:279`, `src/algo_trading/deployment/hosts.py:351`, `src/algo_trading/deployment/market_stats_job.py:430`, `src/algo_trading/deployment/services.py:387`, `docs/operations/deployment.md:154`, `docs/operations/users-and-permissions.md:7`, `docs/operations/users-and-permissions.md:12`, `docs/operations/host-roles.md:353`

The deployment helper installs the shared env file and the rclone config with mode 0640, owner root, and the service group. The documents tell the installer to put the Postgres URLs, RPC URLs, the Databento key, and venue API credentials in the env file, and to add each operator account to the service group. Thus an account that the documents give read access only gets infrastructure credentials with write access to the segment index, the market stats, and object storage. One document says that the group never reads secrets, so an installer does not expect this exposure.

**Attacker.** A local user who is a member of the service group and has no sudo right: an operator account, or an attacker who controls such an account.

**Preconditions.** The deployment helper installs the host. The installer fills in the env file as step 8 of the deployment document tells. A root user adds the operator account to the service group, as the permissions document tells. No sudo right is necessary.

**Attack path.**

1. The deployment helper installs the env file with `install -m 0640 -o root -g <service group>` (src/algo_trading/deployment/staging.py:279). A host that runs only the market stats job gets the same mode and group (src/algo_trading/deployment/market_stats_job.py:430).
2. The deployment helper installs the rclone config with mode 0640, owner root, and the service group (src/algo_trading/deployment/hosts.py:351-353).
3. The installer puts the segment index URL, the market stats database URL, RPC URLs, the Databento key, and venue API credentials in the env file (docs/operations/deployment.md:153-164). The template also has the NATS URL of the recorders (src/algo_trading/deployment/services.py:632) and Postgres URLs with a password field (services.py:638).
4. A root user adds the operator account to the service group (docs/operations/users-and-permissions.md:35).
5. The group member reads the two files with a usual read command.
6. The group member uses the database URLs and the object storage keys from a different machine. The group member changes or deletes rows of the segment index and the market stats, and deletes or replaces segments in object storage.

**Impact.** An operator account with documented read access only gets write access to the segment index, the market stats database, and the object storage archive. It also gets the data vendor key, RPC provider keys, venue API credentials of recorders, and the NATS credentials where the NATS URL contains them. The integrity of recorded market data and of the data that the Data Dashboard and research read is at risk. The two files hold no signing key: the strategy secrets.env has mode 0600 (docs/operations/users-and-permissions.md:54). But the segment index URL and the object storage keys are the starting position of other weaknesses in this report. For example, the upload job runs as the service user and copies each local path that a segment index row names to object storage (src/algo_trading/market_data/sync.py:416, :433, :494), which gives the group member a read of each secrets.env. Each generated unit also loads the same env file, but all units run as one service user, so this adds small exposure.

**Evidence.**

- `src/algo_trading/deployment/staging.py:279`: `f"{become}install -m 0640 -o root -g {shlex.quote(services_config.group)} "` The env file gets group read access for the service group. Line 278 runs the install only when the file is absent.
- `src/algo_trading/deployment/hosts.py:351`: `mode="0640",` The rclone config gets the same mode. Lines 352-353 set owner root and the service group.
- `src/algo_trading/deployment/services.py:387`: `f"EnvironmentFile={config.env_file}",` Each recorder unit loads the shared env file through systemd. The other generated units do the same (services.py:430, 523, 583; spool_ingest.py:55; segment_compaction.py:111; market_stats_job.py:343).
- `docs/operations/deployment.md:154`: `` `/etc/algo-mm/algo-mm.env`, readable by the `algo` group, and never `` The document states the group read access as a design choice. Lines 156-164 list the credentials to put in the file.
- `docs/operations/users-and-permissions.md:7`: `` member of the `algo` group: it can read records, configs, logs, and market `` Operator accounts are members of the service group. Line 8 says that they can write none of these.
- `docs/operations/users-and-permissions.md:12`: `` - **Secrets are the one thing the group never reads:** `secrets.env` is `` This statement is correct for secrets.env only. It is misleading for the env file and the rclone config.

**Existing mitigations.** The two files are not world-readable, and root owns them. A local user who is not in the service group cannot read them. The strategy secrets.env, which holds the private key, has mode 0600 (docs/operations/users-and-permissions.md:54). The documents do not agree about sudo for operator accounts: the permissions document tells the installer to keep operator accounts out of sudo (users-and-permissions.md:41), but the deployment document says that an operator account needs `sudo -u algo` to rebuild (docs/operations/deployment.md:266). An account with that right acts as the service user and reads much more than these two files. This weakness needs no sudo right, so the sudo rule is not a mitigation for it.

**Recommendation.** In install_services_commands (src/algo_trading/deployment/staging.py:278-280) and in install_market_stats_job_commands (src/algo_trading/deployment/market_stats_job.py:429-431), install the env file with `-m 0600 -o root -g root`. systemd reads EnvironmentFile= as root before it changes to the unit user, and the only other reader in the deployment code is the grep of env_file_roots_check, which the helper runs with root rights (staging.py:228). Thus no unit needs group read access. The install runs only when the file is absent, so add a step that sets owner root and mode 0600 on a file that exists. Mode 0640 with the service group is the current design (docs/operations/deployment.md:154) and is the cause of this weakness, so do not keep it for a file that holds credentials. Use the new owner and mode in each documented manual command that creates this file, for example the `sudo cp` line of bundle_readme (src/algo_trading/deployment/services.py:688). In src/algo_trading/deployment/hosts.py:351-353, install the rclone config with the service user as owner and mode 0600, because the upload scripts run as that user. This change stops the documented research use of /etc/algo-mm/rclone.conf by operator accounts (docs/operations/host-roles.md:353), so give research a different object storage credential that is read-only. Correct docs/operations/deployment.md:154 and docs/operations/users-and-permissions.md:12 so that they agree, and make the two documents agree about the `sudo -u algo` right. A split of the env file for each unit gives little isolation while all units run as one user. For isolation between units, use different users or systemd LoadCredential=.

**Verification.** Two verifiers examined one of the four reports and confirmed the file modes, the documented content of the env file, and the group membership of operator accounts, with severity medium. They added the NATS URL to the impact, added the other units that load the file, said that the shared load by each unit adds small exposure, and corrected the recommendation (root-owned 0600 env file, rclone config owned by the service user, read-only credential for research). The other three reports have no verdict and describe the same weakness; one of them also describes a missing scheme check on the Databento backfill URL, which is a different weakness and is not in this entry.

**Related entries.** [DAT-05](08-data-files.md#dat-05), [DEP-01](#dep-01), [DEP-07](#dep-07), [SUP-20](11-supply-chain.md#sup-20), [WEB-05](10-web.md#web-05)

<a id="dep-04"></a>
### DEP-04 · Medium · ship-release installs binaries from the build host on target hosts with no integrity check

- Severity: Medium. Status: Verified. Category: supply-chain.
- Components: Release ship plan (src/algo_trading/deployment/release_ship.py); scripts/deployment/build-release.sh; docs/operations/deployment.md
- Locations: `src/algo_trading/deployment/release_ship.py:181`, `src/algo_trading/deployment/release_ship.py:169`, `src/algo_trading/deployment/release_ship.py:148`, `src/algo_trading/deployment/release_ship.py:152`, `src/algo_trading/deployment/release_ship.py:77`, `scripts/deployment/build-release.sh:60`, `docs/operations/deployment.md:276`, `docs/operations/deployment.md:266`

The release ship plan builds the binaries on one host and installs them on each target host. The target host checks only the text of the COMMIT file in the bundle. No step binds the binaries to that commit with a digest, a signature, or a second build. The documentation recommends a research host as the build host, so control of the service user on a research host becomes code execution as the service user on each prod host in the plan.

**Attacker.** A compromised service account on the build host, or a person or process that can act as the service user there. The documentation says that an operator account can use `sudo -u algo` to rebuild.

**Preconditions.** The operator uses a lower-trust host (for example a research host) as the build host. The attacker can write in the home directory of the service user or below the `target/` directory of the checkout on the build host. An operator runs `ship-release.py --execute`.

**Attack path.**

1. The plan runs `build-release.sh --pull --stage` on the build host as the service user. The script runs the toolchain in the home directory of that user (scripts/deployment/build-release.sh:60).
2. The script copies the binaries and writes the COMMIT file into `target/ship-release` (scripts/deployment/build-release.sh:82, scripts/deployment/build-release.sh:85). The service user then makes `target/ship-release.tar.gz` (src/algo_trading/deployment/release_ship.py:77).
3. The attacker changes the toolchain or the dependency sources in the home directory of the service user before the build. As an alternative, the attacker replaces a staged binary or the tar file after the build. The check for uncommitted changes examines only the git working tree (scripts/deployment/build-release.sh:52).
4. The plan copies the tar file to the control host and then to each target host (src/algo_trading/deployment/release_ship.py:87, src/algo_trading/deployment/release_ship.py:117).
5. On each target host, the install script extracts the bundle as the service user and reads the commit from the bundle (src/algo_trading/deployment/release_ship.py:147, src/algo_trading/deployment/release_ship.py:148). It runs `ldd` on each file (src/algo_trading/deployment/release_ship.py:152).
6. The script checks only that the commit text is an ancestor of the configured branch at origin (src/algo_trading/deployment/release_ship.py:169). The attacker keeps the correct COMMIT file, so the check passes.
7. The script moves each file into `target/release` (src/algo_trading/deployment/release_ship.py:181). Each unit starts the attacker binary from that directory at its next restart (src/algo_trading/deployment/services.py:402).

**Impact.** Attacker code runs as the service user on each target prod host. The service user owns each strategy `secrets.env`, which holds the private key (docs/operations/users-and-permissions.md:54). The result can be a loss of the signing keys and a direct fund loss. One research host thus becomes part of the trust base of all prod hosts in the plan. On a target host with a glibc version before 2.27, `ldd` can also start the ELF interpreter that a crafted file names, so the code can run at install time. A current glibc `ldd` uses the system loader.

**Evidence.**

- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The build uses the toolchain in the home directory of the service user of the build host.
- `src/algo_trading/deployment/release_ship.py:77`: `[f"tar -czf {BUNDLE_FILE} -C {STAGE_DIR} COMMIT bin"],` The service user of the build host makes the bundle. No digest or signature goes with it.
- `src/algo_trading/deployment/release_ship.py:152`: `' missing=$(ldd "$exe" 2>&1 | grep "not found" || true)',` The target host runs ldd on each bundled file before the commit check.
- `src/algo_trading/deployment/release_ship.py:169`: `f'if ! git merge-base --is-ancestor "$commit" {remote_branch_q}; then',` The only check on bundle content uses the text of the COMMIT file. It does not examine the binaries.
- `src/algo_trading/deployment/release_ship.py:181`: `' mv -f "$exe" target/release/',` Each bundled file goes into the directory from which the units start.
- `docs/operations/deployment.md:276`: `another host with the same layout, usually a [research host](#research-host),` The documentation recommends a research host as the build host.

**Existing mitigations.** The transfer uses SSH. Each target host receives the bundle in an owner-only staging directory with a random name (src/algo_trading/deployment/staging.py:118). The bundle commit must be on the configured branch at origin, and the checkout moves only by fast-forward (src/algo_trading/deployment/release_ship.py:169, src/algo_trading/deployment/release_ship.py:173). The build host refuses to stage a checkout with uncommitted changes (scripts/deployment/build-release.sh:52). The plan restarts no service. These controls do not bind the binaries to the commit.

**Recommendation.** Build releases on a dedicated build host that runs no research job and no stats job, and give no `sudo -u <service user>` to operator accounts on that host. Change docs/operations/deployment.md:276 to say this. As an alternative, make the build reproducible, build on two independent hosts, and make `install_bundle_script` compare a SHA-256 of each binary from the two builds before the `mv -f` step. A digest that only the build host service user makes is not sufficient, because that user controls the toolchain and the dependency sources. Replace the `ldd` check in `install_bundle_script` with a check that does not start the dynamic loader on an unverified file, or do the check after the verification.

**Verification.** Two verifiers examined the weakness and confirmed it at medium. They corrected the recommendation (a digest from the build host service user is not sufficient) and added the `ldd` step and the access of the service user to `secrets.env`. The writer of this entry limited the `ldd` statement to old glibc versions, because a current `ldd` uses the system loader.

**Related entries.** [DEP-05](#dep-05)

<a id="dep-05"></a>
### DEP-05 · Medium · ship-release keeps the release bundle at a fixed path in /tmp on the control host, and the target hosts do not verify the binaries

- Severity: Medium. Status: Verified. Category: file-permissions.
- Components: Release ship plan (src/algo_trading/deployment/release_ship.py)
- Locations: `src/algo_trading/deployment/release_ship.py:41`, `src/algo_trading/deployment/release_ship.py:88`, `src/algo_trading/deployment/release_ship.py:117`, `src/algo_trading/deployment/release_ship.py:237`, `src/algo_trading/deployment/release_ship.py:169`, `src/algo_trading/deployment/release_ship.py:181`, `src/algo_trading/deployment/staging.py:91`

The release ship plan downloads the bundle to the fixed path `/tmp/algo-mm-release.tar.gz` on the control host and reads this path again for the upload to each target host. A second local user of the control host can put a different bundle at the path between the download and an upload. The target hosts check only the commit text in the bundle, so they install the binaries of the attacker. The plan also does not remove the bundle after the run.

**Attacker.** A local user without privileges on the control host, or a compromised account with a different UID on that host.

**Preconditions.** The control host has a second local account. The documentation says that a control host is a laptop or a cloud development VM (docs/operations/host-roles.md:190). The operator runs `ship-release.py --execute` with the default `--local-bundle`. The attacker replaces the path before an upload action reads it.

**Attack path.**

1. Before the run, the attacker creates `/tmp/algo-mm-release.tar.gz` as a directory that all users can write.
2. The download action runs scp with this path as the destination (src/algo_trading/deployment/release_ship.py:88). scp finds a directory and writes the bundle into it as a new file. The kernel settings `fs.protected_regular` and `fs.protected_symlinks` do not apply to a new file in a directory of the attacker.
3. During the download, the attacker renames the directory. The attacker owns this entry in /tmp, so the sticky bit permits the rename. The attacker then creates a regular file at the fixed path. The file is a bundle with a COMMIT value that is on the configured branch and with changed binaries.
4. Each upload action opens the fixed path only to read it and sends the file of the attacker to a target host (src/algo_trading/deployment/release_ship.py:117). The plan has one upload for each target host.
5. On each target host, the install script checks that the commit text is an ancestor of the branch at origin (src/algo_trading/deployment/release_ship.py:169). It does not examine the binaries.
6. The script moves each binary into `target/release` (src/algo_trading/deployment/release_ship.py:181). Each unit starts the binary as the service user at its next restart.
7. Variant: on a system without the kernel protections (macOS, BSD, or Linux with the two settings at 0), the attacker creates the path as a file that all users can write and replaces the content after the download. A symbolic link at the path makes the download overwrite a file of the operator. With the protections, these two variants only stop the plan.

**Impact.** The binaries of the attacker run as the service user on each target prod host in the plan. The service user owns each strategy `secrets.env`, which holds the private key (docs/operations/users-and-permissions.md:54). The result can be a loss of the signing keys and a direct fund loss. The attacker can also stop each ship-release run.

**Evidence.**

- `src/algo_trading/deployment/release_ship.py:41`: `DEFAULT_LOCAL_BUNDLE = "/tmp/algo-mm-release.tar.gz"` The local bundle has a fixed name in a directory that all local users share.
- `src/algo_trading/deployment/release_ship.py:88`: `local_bundle,` The download action gives this path to scp as the destination.
- `src/algo_trading/deployment/release_ship.py:117`: `argv=tuple(_scp_argv(host, local_bundle, f"{host.ssh_target}:{upload}")),` Each upload action reads the same path again. No digest check comes before the upload.
- `src/algo_trading/deployment/release_ship.py:237`: `default=DEFAULT_LOCAL_BUNDLE,` The `--local-bundle` option uses the fixed path by default.
- `src/algo_trading/deployment/release_ship.py:181`: `' mv -f "$exe" target/release/',` The target host installs each file of the bundle. The only earlier check on bundle content is the commit text at line 169.
- `src/algo_trading/deployment/staging.py:91`: `return ["mkdir", "-m", "0700", staging.local_dir]` The services bundle of the host deploy uses a private local directory with a random name. The release bundle does not.

**Existing mitigations.** The `--local-bundle` option lets the operator set a private path (src/algo_trading/deployment/release_ship.py:236). The kernel settings `fs.protected_regular` and `fs.protected_symlinks` stop the variant with a file that exists and the variant with a symbolic link, but not the directory variant. Each target host uses an owner-only staging directory with a random name (src/algo_trading/deployment/staging.py:118). The commit check on the target host does not bind the binaries to the commit.

**Recommendation.** In `build_release_ship_plan`, keep the local bundle in `Staging.local_dir`. Create the directory with `create_local_dir_argv` (`mkdir -m 0700` on a random name) before the download, and add `remove_local_dir_argv` to the cleanup actions. Remove the `/tmp` default of `DEFAULT_LOCAL_BUNDLE` and `--local-bundle`. Add an action that gets the SHA-256 of the bundle from the build host through SSH, and compare it with the local file before each upload. This digest protects only the copy on the control host. It does not replace a trusted build host.

**Verification.** One verifier examined the weakness and confirmed it with changes. The verifier raised the severity from low to medium, because the directory variant works with the default Debian and Ubuntu kernel settings, and corrected the recommendation to the `mkdir -m 0700` staging directory. The verifier derived the directory variant from scp and kernel behavior and did not run it.

**Related entries.** [DEP-04](#dep-04), [DEP-24](#dep-24)

<a id="dep-06"></a>
### DEP-06 · Low · A local user can hold the archive lock or the spool ingest lock, because the lock files are world-readable

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Archive lock (crates/market_data/src/archive_lock.rs, crates/market_data/src/process_lock.rs); Generated spool ingestion script (src/algo_trading/deployment/spool_ingest.py); Generated recorder units (src/algo_trading/deployment/services.py)
- Locations: `crates/market_data/src/process_lock.rs:70`, `crates/market_data/src/process_lock.rs:92`, `crates/market_data/src/archive_lock.rs:64`, `crates/market_data/src/archive_lock.rs:43`, `src/algo_trading/deployment/spool_ingest.py:29`, `src/algo_trading/deployment/spool_ingest.py:30`, `src/algo_trading/deployment/hosts.py:566`, `src/algo_trading/deployment/services.py:384`

The recorders and the spool ingestion script create their lock files with no explicit mode below directories with mode 0755, and the generated units set no UMask, so each local user can open the files read-only. flock works on a read-only descriptor, so a local user who takes a lock on .writer.lock when a recorder exits makes each restart fail, and the venue has no recording and no live stream until the holder stops. A lock on .ingest.lock makes each ingestion run exit with status 0 and do no work, so no segment gets into the segment index and no upload occurs.

**Impact.** Recording and the live stream of a venue category stop while the attacker holds the lock. Strategies that read the feed cancel their orders and hold, and a live-only venue gets a gap that cannot be filled. The error text shows the old holder record of the recorder itself. In the ingest case the unit shows success while segment registration and upload stop.

**Evidence.**

- `crates/market_data/src/process_lock.rs:92`: `if unsafe { libc::flock(file.as_raw_fd(), operation | libc::LOCK_NB) } != 0 {` The lock file is opened at lines 70-75 with create(true) and no mode. A lock of a different user on a read-only descriptor makes this call fail with EWOULDBLOCK.
- `src/algo_trading/deployment/spool_ingest.py:30`: `"flock -n 9 || exit 0",` A held .ingest.lock ends the run with status 0 and no ingestion.

**Recommendation.** In try_lock (crates/market_data/src/process_lock.rs), create the lock file with OpenOptionsExt::mode(0o600) and correct the mode of an existing lock file at start. Add UMask=0027 or stricter to the generated recorder and ingestion units in src/algo_trading/deployment/services.py and spool_ingest.py. In the ingestion script, set umask 077 before the exec that creates .ingest.lock, and report an error when the lock stays held for more than one timer interval.

**Verification.** Two verifiers examined the weakness and confirmed it at severity low, with a standalone test that a flock on a read-only descriptor blocks an exclusive non-blocking claim. They corrected three points: a shared lock is sufficient, venues with category recorders hold the venue lock shared so the category lock is the target, and the UMask=0077 of strategy units is in documentation only. Two other reports of the same weakness have no verdict.

**Related entries.** [KEY-01](03-keys.md#key-01)

<a id="dep-07"></a>
### DEP-07 · Low · Documented manual steps create secret files with default modes, and the deploy helper does not correct an env file that exists

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: Generated services bundle README (src/algo_trading/deployment/services.py); Env file install (src/algo_trading/deployment/staging.py, market_stats_job.py); docs/operations/nats-server.md; control-repo-example/README.md
- Locations: `src/algo_trading/deployment/services.py:688`, `src/algo_trading/deployment/staging.py:278`, `src/algo_trading/deployment/staging.py:279`, `src/algo_trading/deployment/market_stats_job.py:429`, `docs/operations/nats-server.md:223`, `control-repo-example/README.md:34`

The README in each generated services bundle tells the operator to copy the env file template with `sudo cp`, which gives a root-owned file with mode 0644 when the umask is 022. The deploy helper installs the env file with a restricted mode only when the file does not exist, so it does not correct the mode or the owner of a file that exists. The NATS document and the control repo example also tell the operator to create a per-unit NATS env file and an rclone config, and they give no owner and no mode.

**Impact.** A local user reads the infrastructure credentials that the operator puts in the env file (database URLs, RPC URLs, a data vendor key), or the NATS credentials of a unit. For the per-unit NATS env file, this defeats NATS authentication against local users.

**Evidence.**

- `src/algo_trading/deployment/services.py:688`: `sudo cp etc/algo-mm.env.example {config.env_file}` The bundle README command creates the env file with the default mode of `cp`, not with a restricted mode.
- `src/algo_trading/deployment/staging.py:278`: `f"test -f {shlex.quote(services_config.env_file)} || "` The helper runs the install (line 279, mode 0640, owner root, service group) only when the env file does not exist. A file that exists keeps its mode and owner. src/algo_trading/deployment/market_stats_job.py:429-431 has the same pattern.

**Recommendation.** In `bundle_readme` (src/algo_trading/deployment/services.py:688), replace `sudo cp` with `sudo install -m 0600 -o root -g root`. In `install_services_commands` (src/algo_trading/deployment/staging.py) and `install_market_stats_job_commands` (src/algo_trading/deployment/market_stats_job.py), add a command after the `test -f ... || install` step that sets owner root:root and mode 0600 on the env file on each run. Mode 0600 with owner root is sufficient: systemd reads `EnvironmentFile=` before it changes to the unit user, the check in `env_file_roots_check` runs with the `become` prefix, and no code in the repository reads the file as the service user. The current helper mode (0640 with the service group) also lets each operator account in the service group read the file, so do not copy it into the manual steps; correct docs/operations/deployment.md:154 to agree. In docs/operations/nats-server.md, give owner root and mode 0600 for `/etc/algo-mm/nats-<unit>.env`, because a group-readable file gives the NATS identity of the unit to each operator account. In control-repo-example/README.md, tell the user to set mode 0600 on `deploy/rclone.conf`.

**Verification.** One verifier examined the weakness and confirmed all quotes, line numbers, and the severity low. The verifier said that mode 0600 with owner root works for a systemd `EnvironmentFile` but differs from the current helper mode and the deployment document (0640 with the service group); this entry recommends 0600 because the code shows no reader of the file other than systemd and root.

**Related entries.** [BUS-02](01-bus.md#bus-02), [BUS-08](01-bus.md#bus-08), [DEP-03](#dep-03), [SUP-20](11-supply-chain.md#sup-20)

<a id="dep-08"></a>
### DEP-08 · Low · Hosts pull the branch head before the commit check, and no step pins or verifies the commit that is built

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: Host deploy helper (src/algo_trading/deployment/hosts.py, src/algo_trading/deployment/staging.py); Release build and ship-release (scripts/deployment/build-release.sh, src/algo_trading/deployment/release_ship.py); Spool ingestion timer (src/algo_trading/deployment/spool_ingest.py)
- Locations: `src/algo_trading/deployment/hosts.py:623`, `src/algo_trading/deployment/hosts.py:263`, `src/algo_trading/deployment/staging.py:143`, `scripts/deployment/build-release.sh:47`, `src/algo_trading/deployment/release_ship.py:70`, `src/algo_trading/deployment/release_ship.py:169`, `src/algo_trading/deployment/spool_ingest.py:31`, `src/algo_trading/deployment/spool_ingest.py:67`

The host deploy helper has a commit check: it compares the HEAD of the host checkout with the HEAD of the control host checkout. The check runs after the helper pulls the branch head on the host, and a failed check does not reset the checkout, thus the spool ingestion timer runs Python from the new commit as the service user one minute later. build-release.sh --pull and ship-release build the branch head and compare it with no commit that the operator selected, no step verifies a commit signature, and staging.local_commit reads only HEAD, thus uncommitted changes on the control host are not refused.

**Impact.** Code from a commit that the operator did not examine can run on a production host as the service user. The commit check stops the bundle install and the helper build, but it does not stop this execution from the checkout.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:623`: `f"&& git checkout {branch} && {git} pull --ff-only origin {branch}; "` The checkout action pulls the branch head as the service user. The plan adds this action at hosts.py:235-242, before the commit check at hosts.py:263-275.
- `src/algo_trading/deployment/staging.py:143`: `f'head=$(git -C {repo} rev-parse HEAD) && if [ "$head" != {expected} ]; then '` The commit check only compares the host HEAD with the expected commit and exits with 1. It does not put the checkout back at the earlier commit.

**Recommendation.** In _repo_checkout_command (src/algo_trading/deployment/hosts.py), run git fetch and then check out the exact commit from staging.local_commit(), in place of git pull of the branch head. Give scripts/deployment/build-release.sh and ship-release (src/algo_trading/deployment/release_ship.py) an explicit commit argument, and build only that commit. Add an option that runs git verify-commit or git verify-tag before the build. Make staging.local_commit refuse a control host checkout with uncommitted changes.

**Verification.** One verifier examined the weakness and confirmed each code fact and the severity low. The verifier added two clarifications: the commit check has a consistency purpose in the documentation, and the spool ingestion step applies only to a host that installs services and only when the host config sets repo_url.

**Related entries.** [DEP-16](#dep-16), [SUP-02](11-supply-chain.md#sup-02)

<a id="dep-09"></a>
### DEP-09 · Low · Remote research jobs leave strategy configs and results on the research host with default file modes

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: RemoteHistoricalResearchClient (src/algo_trading/signal_sampling/historical_research.py)
- Locations: `src/algo_trading/signal_sampling/historical_research.py:321`, `src/algo_trading/signal_sampling/historical_research.py:514`, `src/algo_trading/signal_sampling/historical_research.py:516`, `src/algo_trading/signal_sampling/historical_research.py:650`, `src/algo_trading/signal_sampling/historical_research.py:230`, `src/algo_trading/signal_sampling/historical_research.py:222`

The remote research client makes each job directory below /data/historical_outputs with `mkdir -p` and no mode, copies the spec and the strategy configs there with scp, and the job writes its samples, simulation results, and summary there. No command in the client sets a umask, changes a mode, or removes the directory, so with the usual umask 022 each local account on the research host can list and read the files of all past jobs. The files also collect on the disk without limit.

**Impact.** Strategy configs, signal definitions, and simulation results (actions, fills, PnL summary) are readable by each local account. This is confidential research data, not key material.

**Evidence.**

- `src/algo_trading/signal_sampling/historical_research.py:514`: `runner(self._ssh_argv(f"mkdir -p {shlex.quote(remote_dir)}"))` The directory gets the mode from the remote umask. Line 321 and the batch path at lines 648-662 have the same pattern.
- `src/algo_trading/signal_sampling/historical_research.py:516`: `runner(self._scp_to_argv(strategy_path, remote_strategy_path))` The strategy config goes into the job directory, and no command removes it.

**Recommendation.** In historical_research.py, put `umask 077` at the start of each remote command and make the job directory with `mkdir -p -m 0700` (lines 321, 514, and 650). Remove the remote job directory after the copy back to the control host, or install a retention job for remote_output_root.

**Verification.** One verifier examined the weakness and confirmed each quoted line at severity low with no correction. The verifier added that the batch path has the same pattern, that the attacker can list the root directory so a guess of the job ID is not necessary, and that the ownership mitigation applies only to the default SSH user. A second report of the same weakness has no verdict.

**Related entries.** [DAT-18](08-data-files.md#dat-18), [DEP-02](#dep-02)

<a id="dep-10"></a>
### DEP-10 · Low · Research hosts get the same object storage credentials as prod hosts

- Severity: Low. Status: Verified. Category: authorization.
- Components: Example host configs (control-repo-example/deploy/hosts); rclone config install (src/algo_trading/deployment/hosts.py); Host role documentation (docs/operations/host-roles.md, docs/operations/deployment.md)
- Locations: `control-repo-example/deploy/hosts/fal1/research-host.json:9`, `control-repo-example/deploy/hosts/fal0/production-host.json:11`, `control-repo-example/README.md:34`, `control-repo-example/AGENTS.md:52`, `src/algo_trading/deployment/hosts.py:351`, `docs/operations/host-roles.md:162`, `docs/operations/deployment.md:212`

The two example host configs point the prod host and the research host to the same rclone config file, and the README tells the operator to make one `deploy/rclone.conf`. A prod host uploads with this key, so the key can write, and the deployment helper installs it on the research host as `/etc/algo-mm/rclone.conf` with mode 0640 and the service group. The documents state that a research host never writes to object storage (docs/operations/host-roles.md:162), but only the absence of upload timers supports this statement, not the permission of the key.

**Impact.** The attacker overwrites or deletes segments and manifests in the market data archive of each colo. Research, model fits, and the market stats job read this archive, so they then use false or incomplete data. The impact is on the integrity and availability of recorded market data, not on signing keys or funds.

**Evidence.**

- `control-repo-example/deploy/hosts/fal1/research-host.json:9`: `"local_rclone_config_path": "../../rclone.conf.example",` The research host config uses the same rclone config file as the prod host config (control-repo-example/deploy/hosts/fal0/production-host.json:11).
- `docs/operations/host-roles.md:162`: `- No NATS, recorders, strategies, LiveViewer, or upload timers. It never` The sentence continues on line 163: "writes to object storage." The helper installs the rclone config on the research host although `install_services` is false (docs/operations/deployment.md:212, src/algo_trading/deployment/hosts.py:326).

**Recommendation.** Make a read-only object storage key for research hosts and keep the write key only on prod hosts. Add a second example file (for example `deploy/rclone-readonly.conf.example`) and set `local_rclone_config_path` in control-repo-example/deploy/hosts/fal1/research-host.json to it. Change control-repo-example/README.md step 4, control-repo-example/AGENTS.md, and docs/operations/host-roles.md to describe the two keys, and recommend object versioning or object lock on the bucket.

**Verification.** One verifier examined the weakness and confirmed each cited location and the severity low, with no correction. A second reviewer reported the same shared credential file without a verdict; the code supports the statement that each control host also keeps the file.

**Related entries.** [DAT-01](08-data-files.md#dat-01), [DAT-08](08-data-files.md#dat-08), [DEP-02](#dep-02), [REC-07](07-recorders.md#rec-07)

<a id="dep-11"></a>
### DEP-11 · Low · The deployment and research tools pass ssh_args and host values from config files to ssh and scp with no check

- Severity: Low. Status: Verified. Category: injection.
- Components: Deployment helper (src/algo_trading/deployment); Research and dispatch tools (src/algo_trading/signal_sampling); Availability sync (src/algo_trading/market_data)
- Locations: `src/algo_trading/deployment/hosts.py:115`, `src/algo_trading/deployment/hosts.py:773`, `src/algo_trading/deployment/hosts.py:787`, `src/algo_trading/deployment/release_ship.py:208`, `src/algo_trading/signal_sampling/historical_research.py:801`, `src/algo_trading/signal_sampling/historical_dispatch.py:638`, `src/algo_trading/market_data/availability.py:291`, `src/algo_trading/deployment/hosts.py:159`

The tools copy each `ssh_args` item from a host config or a dispatch config into the `ssh` and `scp` argv and do no check of the option. An item such as `-o ProxyCommand=<command>` makes OpenSSH run the command as the operator on the control host before it connects. The config author already controls the target hosts through other fields, so this is a hardening gap for a trusted input: it extends the effect of a bad config to the operator workstation.

**Impact.** The config author runs a command as the operator on the control host. This account has the SSH access to the prod hosts and the control repo. A second path uses a `host` value that starts with `-o` with an empty user, because no `--` comes before the target; this path works only with an OpenSSH client older than 9.6, and only for `ssh`, not for `scp`.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:115`: `ssh_args=tuple(str(arg) for arg in data.get("ssh_args", [])),` The parser copies each item as a string. No check of the option follows. The research config and the dispatch config do the same.
- `src/algo_trading/deployment/hosts.py:773`: `argv = ["ssh", *host_config.ssh_args]` The items go directly after `ssh`. The same pattern is in the scp argv, the release ship tool, the research client, the dispatch tool, and the availability sync.

**Recommendation.** Add one shared validator for `ssh_args` and call it in `HostDeployConfig.from_dict`, in the research config parser, and in the dispatch config parser. Accept only a fixed set of options (for example BatchMode, ConnectTimeout, IdentityFile, StrictHostKeyChecking=yes, UserKnownHostsFile, ProxyJump). Refuse ProxyCommand, LocalCommand, PermitLocalCommand, and each unknown option. Check `host` and the user against a strict pattern, refuse an empty user or a host that starts with `-`, and put `--` before the target in each `_ssh_argv` function. State in the deployment documents that a host config is equal to code for the control host.

**Verification.** One verifier examined the weakness and confirmed the `ssh_args` path with low severity. The verifier corrected two claims: the option-like `host` path works only with an OpenSSH client older than 9.6 and not for `scp`, and only three of the tools print a plan. The writer of this entry confirmed the cited lines.

**Related entries.** [DAT-20](08-data-files.md#dat-20)

<a id="dep-12"></a>
### DEP-12 · Low · The host bootstrap sets no host firewall, and no document gives a rule for inbound ports

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: Deployment helper bootstrap (src/algo_trading/deployment/hosts.py, services.py); Operations documents (docs/core-workflow/live-viewer/README.md)
- Locations: `src/algo_trading/deployment/hosts.py:30`, `src/algo_trading/deployment/hosts.py:558`, `src/algo_trading/deployment/services.py:324`, `docs/core-workflow/live-viewer/README.md:82`, `src/algo_trading/signal_sampling/signal_viewer_sim.py:765`, `scripts/notebooks/start_notebook_server.sh:168`

The bootstrap installs packages and makes the service user, but it installs no firewall package and adds no inbound filter rule, and no document makes such a rule a requirement. The loopback bind address is thus the only control in front of services that have no authentication: the Live Viewer strategy control, NATS, the Signal Viewer, and the notebook server. One bind value that is not loopback, which the services config accepts and a Live Viewer document shows as `0.0.0.0:8787`, opens the service to each network caller on a host with a public address and no provider filter.

**Impact.** A defense-in-depth gap. If an operator binds the Live Viewer to all addresses, a caller that sends no `Origin` header passes the origin check (crates/live_viewer/src/http.rs:357) and can send strategy control requests. The defaults are loopback, so the direct effect needs an operator action.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:558`: `f"{env_become}DEBIAN_FRONTEND=noninteractive apt-get install -y {package_list}",` The bootstrap installs `DEFAULT_PACKAGES` (hosts.py:30), which has no firewall package. No subsequent command adds a filter rule.
- `src/algo_trading/deployment/services.py:324`: `if ":" not in viewer.bind:` This is the only check of `viewer_service.bind`. A value such as `0.0.0.0:8787` passes.

**Recommendation.** Add a bootstrap step in src/algo_trading/deployment/hosts.py that sets a default-deny inbound rule with SSH as the only open port, or add a section to docs/operations/deployment.md that makes this rule a requirement and gives the commands. In the services config validation, refuse a `viewer_service.bind` host that is not loopback unless the config has an explicit override key. Replace the `--bind 0.0.0.0:8787` example at docs/core-workflow/live-viewer/README.md:82 with a loopback address.

**Verification.** One verifier examined the weakness and confirmed each cited line and the low severity, with no correction. The verifier added one mitigation, the `--read-only` flag of the Live Viewer.

**Related entries.** [CTL-02](02-control.md#ctl-02), [CTL-03](02-control.md#ctl-03)

<a id="dep-13"></a>
### DEP-13 · Low · The host deploy helper accepts a repo_url with credentials and shows it in the plan output, in process arguments, and in a world-readable .git/config

- Severity: Low. Status: Verified. Category: secret-exposure.
- Components: src/algo_trading/deployment/hosts.py
- Locations: `src/algo_trading/deployment/hosts.py:117`, `src/algo_trading/deployment/hosts.py:621`, `src/algo_trading/deployment/hosts.py:626`, `src/algo_trading/deployment/hosts.py:177`, `src/algo_trading/deployment/hosts.py:453`, `src/algo_trading/deployment/hosts.py:566`

HostDeployConfig.from_dict copies repo_url with no check for a user name, password, or token in the URL. If an operator puts a token in an HTTPS repo_url, the token goes into the committed host config, the printed plan, the placeholder error text, the arguments of the ssh, sudo, and git processes, and the .git/config of a checkout in a directory with mode 0755. A local user on the host or the control host can then read the token; the token scope limits the impact.

**Impact.** The repository token leaks to each local user of the host. The token gives read access to a private repository; a token with write scope also lets the attacker push to the branch that hosts pull and build, which gives code execution as the service user.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:117`: `repo_url=_optional_str(data.get("repo_url")),` The loader accepts the URL with no check of its content. The only content test is the placeholder test at line 452, and line 453 prints the full URL.
- `src/algo_trading/deployment/hosts.py:626`: `f"cd {repo_path_q} && git remote set-url origin {repo_url}",` The URL is on the command line of git clone (line 621) and of git remote set-url, and git stores it in .git/config. Line 177 puts each action argv in the printed plan.

**Recommendation.** In HostDeployConfig.from_dict, parse repo_url and refuse an http or https URL that has a user name or a password. Remove URL credentials from the output of the plan to_dict method and from the placeholder error at hosts.py:453. In docs/operations/deployment.md, tell the operator to use a deploy key or a git credential helper and not a URL with a token.

**Verification.** One verifier confirmed the weakness at severity low with high confidence and found each quote and line number correct. The verifier added two exposure points: the placeholder error that prints the full URL, and the line that puts the argv in the printed plan.

<a id="dep-14"></a>
### DEP-14 · Low · The services.py generate command writes a CPU isolation drop-in outside the output directory for a crafted strategy unit name

- Severity: Low. Status: Verified. Category: path-traversal.
- Components: src/algo_trading/deployment/cpu_isolation.py; src/algo_trading/deployment/services.py; src/algo_trading/deployment/staging.py
- Locations: `src/algo_trading/deployment/cpu_isolation.py:235`, `src/algo_trading/deployment/cpu_isolation.py:100`, `src/algo_trading/deployment/services.py:715`, `src/algo_trading/deployment/cpu_isolation.py:158`, `src/algo_trading/deployment/staging.py:184`

CpuIsolation.from_dict accepts each string as a key of cpu_isolation.strategies, and write_dropins uses the key as a directory name. The generate command does not call validate_deployment, thus a key that is an absolute path or has '../' parts makes directories and writes cpu-isolation.conf outside the output directory. The file name and the file content are fixed, thus the result is a stray file in a directory that the operator account can write, not code execution.

**Impact.** The operator account makes directories and writes a file with the fixed name cpu-isolation.conf and fixed content in a directory of the attacker's choice whose name ends in `.d`. The possible result is damage to a config directory that reads each file in it.

**Evidence.**

- `src/algo_trading/deployment/cpu_isolation.py:235`: `path = systemd_dir / directory / DROPIN_FILE_NAME` The directory name comes from the config key with no check. The next two lines make the parent directories and write the file.
- `src/algo_trading/deployment/services.py:715`: `written = generate_deployment(config, args.output_dir)` The generate command calls the generator directly after it loads the config. It does not call validate_deployment.

**Recommendation.** Apply STRATEGY_UNIT.fullmatch in CpuIsolation.from_dict, so each caller gets the check. Make the generate command in services.py main call validate_deployment and stop on an error. In staging.bundle_files, move the strategy unit check (staging.py:195-196) before the generate_deployment call (staging.py:184) as defense in depth.

**Verification.** One verifier confirmed the weakness at severity low, near the info boundary, and confirmed the pathlib behavior with a snippet. The verifier corrected one point: the check order in staging.bundle_files is not reachable today, because its only caller validates first, thus it is defense in depth and not a second attack path.

**Related entries.** [CTL-02](02-control.md#ctl-02), [DEP-22](#dep-22)

<a id="dep-15"></a>
### DEP-15 · Low · Run output files get their modes from the process umask, and the open and the mode change follow symbolic links

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: Post-trade sink (crates/post_trade/src/csv_writer.rs); Strategy log file (crates/runtime/src/bin/algo_mm_bot/strategy_control/log_file.rs); Output access (crates/runtime/src/output_access.rs)
- Locations: `crates/post_trade/src/csv_writer.rs:142`, `crates/runtime/src/bin/algo_mm_bot/strategy_control/log_file.rs:34`, `crates/runtime/src/output_access.rs:18`, `crates/runtime/src/output_access.rs:22`, `crates/runtime/src/bin/algo_mm_bot/strategy_control.rs:528`, `crates/runtime/src/lib.rs:516`, `crates/post_trade/src/csv_writer.rs:24`, `docs/operations/live-strategies.md:281`

The strategy process creates its output directory and its post-trade and strategy log files with no explicit mode, so a run outside a unit with umask 022 leaves fills, orders, and prices readable by each local user. The open uses create and append with no O_NOFOLLOW or create_new, and grant_group_read calls metadata and set_permissions on the path, so the two operations follow a symbolic link. In an output directory that a different account can write, the process appends log lines to the link target and adds group read to it.

**Impact.** Confidential trading records of a run become readable by all local users. In the link case, the first log lines can damage a file of the service user, and a member of the group of the target file gets read access to a file that the group must not read. The strategy process continues to trade.

**Evidence.**

- `crates/runtime/src/bin/algo_mm_bot/strategy_control/log_file.rs:34`: `let file = OpenOptions::new().create(true).append(true).open(path)?;` The open sets no mode, no create_new, and no O_NOFOLLOW. crates/post_trade/src/csv_writer.rs:142 has the same line.
- `crates/runtime/src/output_access.rs:22`: `std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode | added))?;` The mode change uses the path, follows a symbolic link, and only adds bits.

**Recommendation.** In open_append_file (crates/post_trade/src/csv_writer.rs) and StrategyLogFile::open, create each session file with OpenOptionsExt::mode(0o640), create_new, and custom_flags(libc::O_NOFOLLOW). Create the directory with DirBuilderExt::mode(0o750). Change grant_group_read to set the mode through the open file handle (File::set_permissions), not through the path.

**Verification.** One verifier examined the weakness and confirmed each code location and the two cases at severity low. The verifier added that fs.protected_symlinks limits the link case to a directory without the sticky bit, that the attacker must guess the process ID and the start second, and that only a member of the group of the target file gets a benefit from the mode change. Two other reports of the same weakness have no verdict; the code supports their statements that are used here.

<a id="dep-16"></a>
### DEP-16 · Low · The deployment documents do not tell operators to keep the deploy key read-only, to use one key for each host, or to verify the GitHub host key

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: Deployment documentation (docs/operations/deployment.md, docs/operations/users-and-permissions.md); Example host config (control-repo-example/deploy/hosts/fal0/production-host.json)
- Locations: `docs/operations/deployment.md:145`, `docs/operations/deployment.md:270`, `docs/operations/deployment.md:263`, `docs/operations/users-and-permissions.md:34`, `control-repo-example/deploy/hosts/fal0/production-host.json:8`, `src/algo_trading/deployment/hosts.py:621`

The deployment guide tells the operator to install a deploy key and a github.com known_hosts entry by hand in the home of the service user, which runs each recorder, job, and strategy unit. The documents do not tell the operator to create the key without write access, to use a different key for each host, or to compare the host key with the published GitHub fingerprints. A deploy key with write access, or an unverified host key, lets an attacker put commits on the branch that hosts pull; the host deploy helper compares the host HEAD with the control host HEAD only after the pull, and no step verifies a commit signature.

**Impact.** Attacker commits reach each host that pulls the branch, and code from the checkout runs as the service user, which also runs the strategy processes. With one shared key that has write access, a compromise of one host becomes a path to all hosts.

**Evidence.**

- `docs/operations/deployment.md:270`: `` The deploy key and `known_hosts` entry are installed by hand. `` The guide gives no instruction on key permissions, on one key for each host, or on host key fingerprints. A search of docs/, control-repo-example/, src/algo_trading/deployment, and scripts/deployment finds no such text.
- `docs/operations/users-and-permissions.md:34`: `` | `algo` (service user and group) | System user, `/usr/sbin/nologin`, home `0750`. Owns `/srv/algo-mm`, its `target/`, the Rust toolchain, and the deploy key. Runs every recorder, job, and strategy unit. | The deploy helper (`groupadd --system`, `useradd --system`). | `` The account that holds the deploy key is the account that runs each service, thus each service process can read the key.

**Recommendation.** In docs/operations/deployment.md (step 7 and the build section near line 262), tell operators to create the deploy key without write access and to use a different key for each host. Add the published GitHub SSH host key fingerprints, or the known_hosts lines, and tell operators to compare them before they add the entry. Add the same text to the service user row in docs/operations/users-and-permissions.md. In _repo_checkout_command (src/algo_trading/deployment/hosts.py), check out the exact commit of the control host checkout in place of the pull of the branch head.

**Verification.** One verifier examined the weakness and confirmed the quotes, the absence of hardening text, and the severity low. The verifier corrected one claim: the documents do not say that one key is on each host; they give one file name and no instruction to use a different key for each host. The verifier also added the pull at src/algo_trading/deployment/hosts.py:621 as a location.

**Related entries.** [DEP-08](#dep-08), [SUP-02](11-supply-chain.md#sup-02)

<a id="dep-17"></a>
### DEP-17 · Low · The documented manual rebuild command runs the build as the service user on the terminal of the caller, and no step makes sure that sudo uses a pty

- Severity: Low. Status: Verified. Category: privilege-escalation.
- Components: docs/operations/deployment.md; docs/operations/users-and-permissions.md; scripts/deployment/build-release.sh
- Locations: `docs/operations/deployment.md:251`, `docs/operations/deployment.md:248`, `docs/operations/users-and-permissions.md:38`, `scripts/deployment/build-release.sh:60`, `scripts/deployment/build-release.sh:47`

The documents tell each person, root included, to run the pull and the build through `sudo -u algo -H` from a login session. If the host sudo does not use a new pty and the kernel permits TIOCSTI, code that the service user controls, or a dependency build script, can put a command into the terminal input of the caller. The result is root only when root, or an account with full sudo, runs the command from an interactive terminal; in other cases the command runs as the operator account. The repository does not state the sudo and kernel settings as a requirement.

**Impact.** Code that runs as the service user gets the privileges of the account that started the command: root when root runs it. The documents state that root never runs code from the checkout, thus an operator does not expect this path.

**Evidence.**

- `docs/operations/deployment.md:251`: `sudo -u algo -H /srv/algo-mm/scripts/deployment/build-release.sh --pull` The documented manual command. Lines 247-248 say that each person who uses SSH, root included, runs the pull and the build this way.
- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The build runs code that the service user owns, and dependency build scripts, with the terminal of the caller as the controlling terminal. The script does not detach from the terminal.

**Recommendation.** In docs/operations/deployment.md and docs/operations/users-and-permissions.md, state the requirement `Defaults use_pty` in sudoers and dev.tty.legacy_tiocsti=0, or change the documented command to run without a controlling terminal (for example `sudo -u algo -H setsid -w ...` or a systemd-run transient unit). In scripts/deployment/build-release.sh, detach from the controlling terminal before the pull and the build.

**Verification.** One verifier confirmed the weakness at severity low with medium confidence and confirmed that the helper path has no terminal. The verifier added one precision: the injected input runs as root only when root or an account with full sudo runs the command; the sudo and kernel defaults of the target distributions are not confirmed from the repository.

<a id="dep-18"></a>
### DEP-18 · Low · The documented procedure to edit strategy files makes root write into a directory that the service user owns

- Severity: Low. Status: Verified. Category: privilege-escalation.
- Components: docs/operations/users-and-permissions.md (Editing A Strategy's Files)
- Locations: `docs/operations/users-and-permissions.md:125`, `docs/operations/users-and-permissions.md:120`, `docs/operations/users-and-permissions.md:52`

The document tells the operator to edit strategy files as root and to make a backup with `cp -p` into the run directory, which the service user owns. A compromised service user can put symbolic links at the backup names for future UTC seconds, and GNU cp then writes the content of strategy.json through the link to a root-owned file that exists and gives that file the owner and mode of the source. The service user becomes root on that prod host, but the attacker already controls the service user and needs an operator action and a link for the correct second.

**Impact.** The service user gets the content and the ownership of a root-owned file that it selects, and thus becomes root on one prod host. The increment is limited, because the service user already reads the secrets file of each strategy and controls the checkout that strategies run from.

**Evidence.**

- `docs/operations/users-and-permissions.md:125`: `cp -p "$dir/strategy.json" "$dir/strategy.json.bak-$(date -u +%Y%m%dT%H%M%SZ)"` Root writes to a destination name that can be predicted, in a directory that the service user owns. cp follows a symbolic link at the destination.
- `docs/operations/users-and-permissions.md:52`: `` | `/data/runtime/<strategy>/`, and each run directory under it | `algo:algo` | `0750` | Group can list and read the configs. | `` The service user owns the run directory. Line 120 tells the operator to edit as root.

**Recommendation.** In the section "Editing A Strategy's Files" of docs/operations/users-and-permissions.md, change the procedure to do the backup and the installs as the service user with `sudo -u algo -H`, which line 38 of the same document already prescribes for commands of the service user. If the backup stays a root command, use `cp -p --remove-destination` or `install` so that the command does not follow a link at the destination.

**Verification.** One verifier examined the weakness, confirmed the quotes, and reproduced the write through a symbolic link with GNU coreutils 9.4. The verifier removed the `chmod g+r` path (it only adds group read and is not the same weakness), added the need for one link for each UTC second, added the location of the `Edit as root` instruction, and kept the severity low.

<a id="dep-19"></a>
### DEP-19 · Low · The documents use fixed file names in /tmp for inputs and outputs of operator commands

- Severity: Low. Status: Verified. Category: configuration-default.
- Components: Documentation (docs/operations, docs/core-workflow); finalize_market_data_files (crates/market_data_backfill)
- Locations: `docs/operations/recorder-setup/repair.md:50`, `docs/operations/recorder-setup/repair.md:56`, `docs/operations/data-backfill/crystal.md:53`, `docs/operations/data-backfill/crystal.md:54`, `docs/operations/market-stats.md:169`, `docs/operations/recorder-setup/README.md:256`, `docs/core-workflow/signal-viewer.md:53`, `crates/market_data_backfill/src/bin/finalize_market_data_files.rs:21`

Several operator examples write a file to a fixed name in /tmp and then read it in a second command. A local user who makes the file first keeps control of its content: the kernel setting fs.protected_regular blocks only the write, and in the repair and Crystal backfill examples the two commands are in one code block with no `&&`, so the second command reads the file of the attacker after the redirect fails. The result is that the finalizer can rename segments that a recorder has open, a backfill can record a market that the attacker selects, or false rows can go into the market stats table.

**Impact.** The impact is limited to the integrity of one operator command: wrong segments finalized, a wrong instrument recorded in a bounded run, or false market stats rows that the Data Dashboard shows.

**Evidence.**

- `docs/operations/recorder-setup/repair.md:56`: `--skip-open-list /tmp/open-avro.txt` The file comes from a redirect at line 50 in the same code block. The skip list is the only protection for open segments (finalize_market_data_files.rs:21).
- `docs/operations/data-backfill/crystal.md:54`: `MARKET_DATA_RECORDED_INSTRUMENTS=/tmp/crystal-instruments.json \` The recorder reads the fixed path that the redirect at line 53 writes.

**Recommendation.** In each example (repair.md, crystal.md, market-stats.md, recorder-setup/README.md, signal-viewer.md, signal-sampling.md), make a private directory with `mktemp -d` and keep the files there. Connect the write command and the read command with `&&` so that a failed write stops the sequence.

**Verification.** One verifier examined the weakness, confirmed each quote, and raised the severity from info to low, because the attack works with the default kernel settings for the two examples that have the write and the read in one code block. The verifier also corrected the mitigation statement and added the consumer locations. Two other reports have no verdict; their claim about output tools that follow symbolic links is not used here.

<a id="dep-20"></a>
### DEP-20 · Low · The generated systemd units and slice drop-ins set no memory limit, and the strategy unit template has no protection from the out-of-memory killer

- Severity: Low. Status: Verified. Category: denial-of-service.
- Components: Generated systemd units and drop-ins (src/algo_trading/deployment); Strategy unit template (docs/operations/users-and-permissions.md)
- Locations: `src/algo_trading/deployment/services.py:403`, `src/algo_trading/deployment/cpu_weights.py:42`, `src/algo_trading/deployment/cpu_isolation.py:44`, `src/algo_trading/deployment/services.py:458`, `docs/operations/users-and-permissions.md:89`, `docs/operations/users-and-permissions.md:35`, `src/algo_trading/deployment/segment_compaction.py:118`, `src/algo_trading/deployment/hosts.py:30`

The deployment generator writes drop-ins for user.slice that set only CPUWeight and AllowedCPUs, and only the LiveViewer unit has a MemoryMax; the recorder units, the compactor unit, the nats-server drop-in, and the documented strategy unit template have no memory limit and no OOMScoreAdjust. A local account without sudo on a prod host can use all host memory (for example with files in /dev/shm or many small processes), and the kernel then selects a process by its badness score, which can be a recorder, the NATS server, or a strategy process. A strategy process that the kernel stops gets SIGKILL, thus the graceful shutdown and its cancels do not run, the unit has Restart=no, and resting orders stay on the venue with no management until an operator acts.

**Impact.** Each strategy and recorder on the host can stop. After a SIGKILL of a strategy process, resting orders stay on the venue at their last prices with no feed validity check, no drawdown check, and no position limit until an operator acts. A stop of the NATS server causes each strategy process to do a graceful shutdown with cancels and then to stay down. Recording and the live stream have gaps for each recorder that the kernel stops. With the default NATS config that has no authentication, a local account can also stop a strategy through the NATS port on the loopback address, but that path ends in a graceful shutdown; the memory path stays open when NATS authentication is on.

**Evidence.**

- `src/algo_trading/deployment/cpu_weights.py:42`: `("user.slice.d", "Slice", USER_SLICE_CPU_WEIGHT),` The user.slice drop-in sets only a CPU weight. The other user.slice drop-in (src/algo_trading/deployment/cpu_isolation.py:44) sets only AllowedCPUs. No drop-in sets MemoryMax, MemoryHigh, or TasksMax.
- `src/algo_trading/deployment/services.py:458`: `f"MemoryMax={VIEWER_MEMORY_MAX}",` The LiveViewer unit is the only unit with a memory limit. The comment at lines 455-457 names the risk of a global out-of-memory condition that stops a recorder. The recorder unit lines at 403-408 and the strategy unit template (docs/operations/users-and-permissions.md:78-91) have no memory line and no OOMScoreAdjust.

**Recommendation.** In src/algo_trading/deployment/cpu_weights.py (or a new drop-in module next to it), write MemoryMax or MemoryHigh, and TasksMax, into the user.slice.d drop-in. In recorder_unit (src/algo_trading/deployment/services.py) and compactor_unit (src/algo_trading/deployment/segment_compaction.py), add a MemoryMax line and a positive OOMScoreAdjust. Add a negative OOMScoreAdjust and MemoryMin to the algo-mm-strategy-.service.d and nats-server.service.d drop-ins and to the strategy unit template in docs/operations/users-and-permissions.md. Where a venue has a cancel-on-disconnect or scheduled cancel function, use it in the adapter, so that a SIGKILL does not leave resting orders. Say in docs/operations/users-and-permissions.md that an account on a prod host can stop trading.

**Verification.** One verifier examined the weakness and confirmed each code fact, the attack path, and the severity low. The verifier corrected the recorder unit location to line 403, replaced "the largest process" with the process that has the highest badness score, added the default task limit of systemd-logind as a mitigation, and added that the open NATS port gives a different stop path that ends in a graceful shutdown. No person ran the attack.

**Related entries.** [REC-12](07-recorders.md#rec-12), [REC-25](07-recorders.md#rec-25), [REC-29](07-recorders.md#rec-29)

<a id="dep-21"></a>
### DEP-21 · Info · An example builds a remote shell command with Python repr quoting

- Severity: Info. Status: Verified. Category: injection.
- Components: examples/profile_build_strategy_signal_sampling_5min.py
- Locations: `examples/profile_build_strategy_signal_sampling_5min.py:96`

The example quotes the remote directory with repr and not with shlex.quote. repr changes to double quotes when the text contains a single quote, and the remote shell expands a command substitution inside double quotes. No attack exists at this commit, because the remote directory is a fixed default output root plus a sanitized job name, but external developers copy examples and the default SSH user is root.

**Impact.** No direct attack at this commit. In copied code, the pattern can become command injection as the SSH user on the remote host.

**Evidence.**

- `examples/profile_build_strategy_signal_sampling_5min.py:96`: `remote_sampling._ssh_argv(f"mkdir -p {remote_dir!r}"),` repr is not shell quoting. The remote shell parses this command text.
- `src/algo_trading/signal_sampling/historical_research.py:321`: `runner(self._ssh_argv(f"mkdir -p {shlex.quote(remote_dir)}"))` The library uses shlex.quote for the same command.

**Recommendation.** In examples/profile_build_strategy_signal_sampling_5min.py line 96, replace {remote_dir!r} with {shlex.quote(remote_dir)}, as the library does.

**Verification.** One verifier examined the finding, confirmed the code facts and the repr behavior with a test, and confirmed the severity info. The verifier added one precision: the job name filter uses str.isalnum, which also accepts non-ASCII letters and digits, and this does not change the result.

<a id="dep-22"></a>
### DEP-22 · Info · Deployment generators write services config strings into systemd units and job scripts with no character check, and the host deploy helper does not call validate_deployment

- Severity: Info. Status: Verified. Category: injection.
- Components: src/algo_trading/deployment/services.py; src/algo_trading/deployment/market_stats_job.py; src/algo_trading/deployment/hosts.py
- Locations: `src/algo_trading/deployment/services.py:398`, `src/algo_trading/deployment/services.py:384`, `src/algo_trading/deployment/market_stats_job.py:243`, `src/algo_trading/deployment/market_stats_job.py:272`, `src/algo_trading/deployment/hosts.py:501`, `src/algo_trading/deployment/services.py:720`

The unit builders write user, group, repo_path, env_file, and extra_env keys and values into unit text as raw strings, thus a line break in a value adds a unit directive. hourly_market_stats_script puts output_format and database_url_env into the job script without shlex.quote, and only the validate command runs the checks in market_stats_job_errors; the generate command and the host deploy helper do not. There is no privilege boundary, because the author of a committed services config can already set the service user and the binaries; this is a robustness gap in files that root installs.

**Impact.** No new privilege. A typing error or an unusual value goes into root-installed unit files and job scripts without a check, against the goal stated in staging.py that a name from the config cannot reach the install as a path or a shell word.

**Evidence.**

- `src/algo_trading/deployment/services.py:398`: `lines.append(f"Environment={key}={value}")` The key and the value of extra_env go into the unit text with no check for a line break.
- `src/algo_trading/deployment/hosts.py:501`: `errors = colo_errors(services_config, colos) + cpu_isolation.errors(services_config)` The host deploy helper runs only these two checks before it builds the plan. validate_deployment has one call site, in the validate command (services.py:720).

**Recommendation.** Refuse line breaks and control characters in each string in DeploymentConfig.from_dict, and limit extra_env keys to capital letters, digits, and underscore. Check output_format and database_url_env in from_dict, or quote them in hourly_market_stats_script. Call validate_deployment in the generate command of services.py and in hosts.py before build_host_deploy_plan, and stop on an error.

**Verification.** One verifier confirmed one member at severity info with no correction and confirmed that validate_deployment has one call site. Two other members report the same weakness and have no verdict; the code supports the statements used here.

**Related entries.** [CTL-02](02-control.md#ctl-02), [DEP-14](#dep-14)

<a id="dep-23"></a>
### DEP-23 · Info · The host bootstrap runs chown -R as root on trees that the service user controls

- Severity: Info. Status: Verified. Category: privilege-escalation.
- Components: src/algo_trading/deployment/hosts.py
- Locations: `src/algo_trading/deployment/hosts.py:645`, `src/algo_trading/deployment/hosts.py:568`, `src/algo_trading/deployment/hosts.py:61`

With bootstrap enabled, which is the default, each run of the deploy helper runs chown -R as root on the checkout and on the service-writable data directories. A compromised service user can put a hard link to a root-owned file in the checkout, and the chown then gives that file to the service user, but only when the host has fs.protected_hardlinks set to 0. Debian and Ubuntu set it to 1, so this is a defense-in-depth observation and not a direct attack.

**Impact.** On a host without the kernel hard link protection, the service user gets ownership of a root-owned file and can become root.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:645`: `f"{host_config.become_prefix()}chown -R "` The recursive chown of the repo path as root. The checkout is on the root filesystem by default, so this is the relevant command for the hard link case.
- `src/algo_trading/deployment/hosts.py:568`: `f"{become}chown -R "` The recursive chown of the service-writable directories as root.

**Recommendation.** In _bootstrap_command and _repo_owner_command in hosts.py, change the owner only of directories that the bootstrap creates in the same run. For the repair of files that an earlier root build left, use a find command that selects only root-owned files with one link (for example -user root -links 1) and run chown -h on them. Also make the bootstrap check that fs.protected_hardlinks is 1 and stop if it is not.

**Verification.** One verifier examined the finding and confirmed each code fact and the severity info. The verifier clarified that the different-filesystem mitigation applies only to the data roots, so the chown of the checkout is the relevant command.

<a id="dep-24"></a>
### DEP-24 · Info · The download step of ship-release reads the bundle as the SSH user from a path that the build host service user controls

- Severity: Info. Status: Verified. Category: file-permissions.
- Components: Release ship plan (src/algo_trading/deployment/release_ship.py)
- Locations: `src/algo_trading/deployment/release_ship.py:87`, `src/algo_trading/deployment/hosts.py:48`

The download action uses scp as the SSH user (root by default) to read `target/ship-release.tar.gz` from a tree that the service user of the build host owns. If that user puts a symbolic link at the path after the tar step, the content of a root-only file of the build host goes to the bundle file on the control host, and the plan does not remove that file. The attacker on the build host does not receive the content, and the install on each target host fails, so this is a hardening point.

**Impact.** A copy of a root-only file of the build host stays on the control host. The plan stops at the install step. There is no direct gain for the attacker on the build host.

**Evidence.**

- `src/algo_trading/deployment/release_ship.py:87`: `f"{build_host.ssh_target}:{build_repo}/{BUNDLE_FILE}",` scp reads this path as the SSH user. The service user of the build host owns the directory.
- `src/algo_trading/deployment/hosts.py:48`: `ssh_user: str = "root"` The default SSH user is root.

**Recommendation.** In `build_release_ship_plan`, read the bundle as the service user. For example, replace the scp download with an SSH action that runs `cat` on the bundle through `_as_service_user` and writes the output to the local bundle file.

**Verification.** Two verifiers examined this sub-claim. Both refused it as a disclosure to the attacker. One verifier gave info and one gave low, and this entry uses the lower value.

**Related entries.** [DEP-05](#dep-05)
