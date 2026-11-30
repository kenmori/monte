# Deployment, hosts, and local privilege

This file has the findings with the prefix `DEP` of the security review of commit `471d225f`. [README.md](README.md) has the summary, the method, and the meaning of each field.

| ID | Severity | Status | Finding |
| --- | --- | --- | --- |
| [DEP-01](#dep-01) | Medium | Verified | One service user builds the checkout and runs each recorder, LiveViewer, each job, and each strategy process, and no unit has a sandbox |
| [DEP-02](#dep-02) | Medium | Verified | Remote research jobs run code from the checkout of the service user as the SSH user, which is root by default |
| [DEP-03](#dep-03) | Medium | Verified | The deployment helper makes the shared env file and the rclone config readable by the service group, which contains the operator accounts |
| [DEP-04](#dep-04) | Medium | Verified | ship-release installs binaries from the build host on each target host with no integrity check |
| [DEP-05](#dep-05) | Medium | Verified | ship-release keeps the release bundle at a fixed path in /tmp on the control host, and the target hosts do not verify the binaries |
| [DEP-06](#dep-06) | Low | Verified | A local user can hold the archive lock or the spool ingest lock, because the lock files are world-readable |
| [DEP-07](#dep-07) | Low | Verified | Documented manual steps create secret files with default modes, and the deploy helper does not correct an env file that exists |
| [DEP-08](#dep-08) | Low | Verified | Hosts pull the branch head before the commit check, and no step pins or verifies the commit that is built |
| [DEP-09](#dep-09) | Low | Verified | Remote research jobs leave strategy configs and results on the research host with default file modes |
| [DEP-10](#dep-10) | Low | Verified | Research hosts get the same object storage credentials as prod hosts |
| [DEP-11](#dep-11) | Low | Verified | Run output files get their modes from the process umask, and the open and the mode change follow symbolic links |
| [DEP-12](#dep-12) | Low | Verified | The documented procedure to edit strategy files makes root write into a directory that the service user owns |
| [DEP-13](#dep-13) | Low | Verified | The documents use fixed file names in /tmp for inputs and outputs of operator commands |
| [DEP-14](#dep-14) | Low | Verified | The bundle transfer reads a path that the build host service user controls and uses a fixed file name in /tmp on the control host |
| [DEP-15](#dep-15) | Low | Not verified | ssh_args and host values from host configs and dispatch configs go to ssh and scp with no check, so a config value runs a command on the control host |
| [DEP-16](#dep-16) | Low | Not verified | The documented rebuild command runs the build as the service user on the terminal of root, and no step makes sure that sudo uses a pty |
| [DEP-17](#dep-17) | Low | Not verified | The documents do not tell operators to keep the deploy key read-only or to verify the GitHub host key |
| [DEP-18](#dep-18) | Low | Not verified | The host deploy helper accepts a repo_url with credentials and shows it in the plan output, in process arguments, and in a world-readable .git/config |
| [DEP-19](#dep-19) | Info | Verified | An example builds a remote shell command with Python repr quoting |
| [DEP-20](#dep-20) | Info | Verified | The host bootstrap runs chown -R as root on trees that the service user controls |
| [DEP-21](#dep-21) | Info | Verified | The example host configs give the same object storage credential file to the prod host and to the research host |
| [DEP-22](#dep-22) | Info | Not verified | Deployment generators write services config values into systemd units and job scripts with no character check, and the deploy helper does not call validate_deployment |

<a id="dep-01"></a>
### DEP-01 · Medium · One service user builds the checkout and runs each recorder, LiveViewer, each job, and each strategy process, and no unit has a sandbox

- Severity: Medium. Status: Verified. Category: key-management.
- Components: Generated systemd units (src/algo_trading/deployment/services.py, segment_compaction.py, spool_ingest.py, market_stats_job.py); On-host release build (src/algo_trading/deployment/hosts.py, scripts/deployment/build-release.sh); Documented account model and strategy unit template (docs/operations/users-and-permissions.md, docs/operations/deployment.md)
- Locations: `docs/operations/users-and-permissions.md:3`, `docs/operations/users-and-permissions.md:54`, `docs/operations/users-and-permissions.md:80`, `src/algo_trading/deployment/services.py:384`, `src/algo_trading/deployment/services.py:387`, `src/algo_trading/deployment/services.py:427`, `scripts/deployment/build-release.sh:60`, `docs/operations/deployment.md:266`

The documented deployment uses one service user for all work on a prod host. This user builds the checkout, runs each recorder, LiveViewer, and each job, and runs each strategy process. The same user owns each `secrets.env` file (mode 0600) and the `target/release` directory, and no generated unit or unit template has a systemd sandbox directive. Thus code execution or a file read in one component of low value gives the private key of each strategy on the host.

**Attacker.** A party that runs code or reads files as the service user in a process that is not the strategy process. Examples: a malicious venue, RPC node, or data vendor that exploits a defect in a recorder; a party that exploits the LiveViewer HTTP server; a supply-chain attacker with a build script or a procedural macro in a dependency of the release build; a compromised Python dependency of a job; an operator account that has the documented `sudo -u algo` right.

**Preconditions.** The host follows the documented layout. The attacker gets code execution or a file read as the service user. For a recorder, LiveViewer, or a job, this needs a second defect in that component. The review did not find such a defect. For the build path, the operator builds the release on the prod host. For the operator path, the account has the `sudo -u algo` rule that the deployment document describes.

**Attack path.**

1. The attacker gets code execution or a file read as the service user in a recorder, in LiveViewer, or in a job. Each generated unit sets `User=` to the service user (src/algo_trading/deployment/services.py:384, src/algo_trading/deployment/services.py:427).
2. The process opens `/data/runtime/<strategy>/<id>/secrets.env`. The file has the service user as owner and mode 0600, so each process of that user can read it (docs/operations/users-and-permissions.md:54).
3. The attacker gets the private key and the RPC URL of each strategy on the host, and signs transactions or venue requests from a different machine.
4. The process can also replace `target/release/algo_mm_bot`, because the service user owns the checkout and its `target/` directory. Each strategy unit starts this binary (docs/operations/users-and-permissions.md:84).
5. Each unit also loads the same `EnvironmentFile` (src/algo_trading/deployment/services.py:387). Thus the process also holds the database URLs, the vendor key, and the venue API credentials that the document tells the operator to put in that file (docs/operations/deployment.md:153).
6. Other path: the release build runs `cargo build --release` as the service user on the host (scripts/deployment/build-release.sh:60). A build script or a procedural macro of a dependency then runs with the same access.
7. Other path: an operator account with `sudo -u algo` can read each secrets file. The account document says that the group never reads secrets and that operator accounts have no sudo (docs/operations/users-and-permissions.md:12, docs/operations/users-and-permissions.md:41), but the deployment document describes this sudo right for rebuilds (docs/operations/deployment.md:266).

**Impact.** One compromise of a recorder, LiveViewer, a job, or a build step gives all strategy private keys on the host, and thus the funds that these keys control. The attacker also gets the credentials in the shared environment file and can replace the binaries that the strategy units start. The impact is smaller for keys that cannot withdraw, for example Kuru Relay trading keys, API wallets, and API keys.

**Evidence.**

- `docs/operations/users-and-permissions.md:3`: `` - **One service user runs everything.** `algo` (`user` and `group` in the `` The document states the model. Line 4 continues: the user owns the checkout, the data, and the process of each unit.
- `docs/operations/users-and-permissions.md:54`: `` | `secrets.env` | `algo:algo` | `0600` | Private key and RPC URL. Never group-readable. | `` The secrets file of each strategy has the service user as owner. Mode 0600 does not separate processes of the same user.
- `src/algo_trading/deployment/services.py:384`: `f"User={config.user}",` The recorder unit runs as the service user. The LiveViewer unit (line 427) and the job units (lines 521 and 581, and the units in segment_compaction.py:108, spool_ingest.py:53, market_stats_job.py:341) use the same value. No unit has a sandbox directive.
- `docs/operations/users-and-permissions.md:84`: `ExecStart=/srv/algo-mm/target/release/algo_mm_bot \` The strategy unit template has `User=algo` (line 80) and starts a binary from a directory that the service user can write. The template has no sandbox directive.
- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The build runs as the service user on the host. The script refuses root and tells the operator to use the service user (line 32).
- `docs/operations/deployment.md:266`: `` operator account needs no root to rebuild, only `sudo -u algo`. `` This sudo right gives the operator account read access to each secrets file.

**Existing mitigations.** `secrets.env` has mode 0600, so the operator group cannot read it. Strategy units use `UMask=0077`. The service user has no login shell (src/algo_trading/deployment/hosts.py:564). Root does not run code from the checkout during a deploy (src/algo_trading/deployment/staging.py:3). The recorders are Rust programs and open no listening port. A search of the repository finds no `NoNewPrivileges`, `ProtectSystem`, `ProtectHome`, `PrivateTmp`, `ReadWritePaths`, `InaccessiblePaths`, or `LoadCredential` line.

**Recommendation.** Run each strategy process as its own system user, and let that user own only its `secrets.env`. Run the recorders, LiveViewer, and the jobs as a different user that cannot read `/data/runtime`. Build as a build user, or on a host that holds no keys, and install the binaries as root-owned files in a path that the runtime users cannot write. In `recorder_unit`, `viewer_unit`, the job unit functions, and the strategy unit template in docs/operations/users-and-permissions.md, add `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, and `ReadWritePaths=` for the data and spool directories. As a first step, add `InaccessiblePaths=/data/runtime` to each unit that is not a strategy unit. Give each unit only its variables, with a per-unit `EnvironmentFile` or `LoadCredential=`. Remove the `sudo -u algo` statement for operator accounts from docs/operations/deployment.md, or say that this right gives access to the keys. With one user for each strategy process, create the wallet lock directory as root with a shared group, and do not use the mode 1777 default of crates/runtime/src/wallet_lock.rs:132. Note the limit: user separation does not protect against a compromised dependency that is linked into `algo_mm_bot`, because that code runs in the process that holds the key.

**Verification.** Three verifiers examined two of the six reports and confirmed all quoted lines and the absence of sandbox directives. Two verifiers gave medium for the full design, and one gave low for the recorder-only report because it has no direct attack path. The entry keeps medium, because the impact is all signing keys on the host and the documented `sudo -u algo` right needs no second defect. The verifiers added the conflict between the two documents and the limit of user separation for dependencies of the strategy binary.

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

<a id="dep-03"></a>
### DEP-03 · Medium · The deployment helper makes the shared env file and the rclone config readable by the service group, which contains the operator accounts

- Severity: Medium. Status: Verified. Category: secret-exposure.
- Components: Deployment helper (src/algo_trading/deployment/staging.py, hosts.py, market_stats_job.py); Unit generators (src/algo_trading/deployment/services.py, spool_ingest.py, segment_compaction.py); Operations documents (docs/operations/deployment.md, users-and-permissions.md, host-roles.md)
- Locations: `src/algo_trading/deployment/staging.py:279`, `src/algo_trading/deployment/hosts.py:351`, `src/algo_trading/deployment/market_stats_job.py:430`, `src/algo_trading/deployment/services.py:387`, `src/algo_trading/deployment/services.py:638`, `docs/operations/deployment.md:154`, `docs/operations/users-and-permissions.md:12`, `docs/operations/host-roles.md:353`

The deployment helper installs the shared env file and the rclone config with mode 0640, owner root, and the service group. The documents tell the installer to put the Postgres URLs, RPC URLs, the Databento key, and venue API credentials in the env file, and to add each operator account to the service group. Thus an account that the documents describe as read-only gets infrastructure credentials that give write access to the segment index, the market stats, and object storage. One document says that the group never reads secrets, so an installer does not expect this exposure.

**Attacker.** A local user who is a member of the service group: an operator account without sudo, or an attacker who controls such an account.

**Preconditions.** The deployment helper installs the host. The installer fills in the env file as step 8 of the deployment document tells. A root user adds the operator account to the service group, as the permissions document tells.

**Attack path.**

1. The deployment helper installs the env file with `install -m 0640 -o root -g <service group>` (src/algo_trading/deployment/staging.py:279). A host that runs only the market stats job gets the same mode and group (src/algo_trading/deployment/market_stats_job.py:430).
2. The deployment helper installs the rclone config with mode 0640, owner root, and the service group (src/algo_trading/deployment/hosts.py:351-353).
3. The installer puts the segment index URL, the market stats database URL, RPC URLs, the Databento key, and venue API credentials in the env file (docs/operations/deployment.md:153-164). The template also has the NATS URL (src/algo_trading/deployment/services.py:632) and Postgres URLs with a password field (src/algo_trading/deployment/services.py:638).
4. A root user adds the operator account to the service group (docs/operations/users-and-permissions.md:35).
5. The group member reads the two files with a usual read command.
6. The group member uses the database URLs and the object storage keys from a different machine. The group member changes or deletes rows of the segment index and the market stats, and deletes or replaces segments in object storage.

**Impact.** A read-only operator account gets write access to the segment index, the market stats database, and the object storage archive. It also gets the data vendor key, RPC provider keys, venue API credentials of recorders, and the NATS credentials where the NATS URL contains them. The integrity of recorded market data and of the data that the Data Dashboard and research read is at risk. Signing keys are not in these files: the strategy `secrets.env` has mode 0600 (docs/operations/users-and-permissions.md:54). Each generated unit also loads the same env file, but all units run as one service user, so this adds small exposure.

**Evidence.**

- `src/algo_trading/deployment/staging.py:279`: `f"{become}install -m 0640 -o root -g {shlex.quote(services_config.group)} "` The env file gets group read access for the service group.
- `src/algo_trading/deployment/hosts.py:351`: `mode="0640",` The rclone config gets the same mode. Lines 352-353 set owner root and the service group.
- `src/algo_trading/deployment/services.py:387`: `f"EnvironmentFile={config.env_file}",` Each recorder unit loads the shared env file. The other generated units do the same (services.py:430, 523, 583; spool_ingest.py:55; segment_compaction.py:111; market_stats_job.py:343).
- `docs/operations/deployment.md:154`: `` `/etc/algo-mm/algo-mm.env`, readable by the `algo` group, and never `` The document states the group read access as a design choice. Lines 156-164 list the credentials to put in the file.
- `docs/operations/users-and-permissions.md:7`: `` member of the `algo` group: it can read records, configs, logs, and market `` Operator accounts are members of the service group.
- `docs/operations/users-and-permissions.md:12`: `` - **Secrets are the one thing the group never reads:** `secrets.env` is `` This statement is correct for `secrets.env` only. It is misleading for the env file and the rclone config.

**Existing mitigations.** The two files are not world-readable, and root owns them. A local user who is not in the service group cannot read them. The strategy `secrets.env`, which holds the private key, has mode 0600 (docs/operations/users-and-permissions.md:54). The documents keep operator accounts out of sudo (docs/operations/users-and-permissions.md:41).

**Recommendation.** In `install_services_commands` (src/algo_trading/deployment/staging.py:279) and in the install commands of src/algo_trading/deployment/market_stats_job.py:430, install the env file with `-m 0600 -o root -g root`. systemd reads `EnvironmentFile=` before it changes to the unit user, so the units do not need group read access. The install runs only when the file is absent, so add a step that sets owner root and mode 0600 on an existing file. In src/algo_trading/deployment/hosts.py:351-353, install the rclone config with the service user as owner and mode 0600, because the upload scripts run as that user. This change stops the documented research use of `/etc/algo-mm/rclone.conf` by operator accounts (docs/operations/host-roles.md:353), so give research a different object storage credential that is read-only. Correct docs/operations/deployment.md:154 and docs/operations/users-and-permissions.md:12 so that they agree. A split of the env file for each unit gives little isolation while all units run as one user. For isolation between units, use different users or systemd `LoadCredential=`.

**Verification.** Two verifiers examined one member and confirmed the file modes, the documented content of the env file, and the group membership of operator accounts. They kept severity medium. They added the NATS URL to the impact, added the other units that load the file, said that the shared load by each unit adds small exposure, and corrected the recommendation (root-owned 0600 env file, service-user-owned rclone config, read-only credential for research). The other three members have no verdict and describe the same weakness.

<a id="dep-04"></a>
### DEP-04 · Medium · ship-release installs binaries from the build host on each target host with no integrity check

- Severity: Medium. Status: Verified. Category: supply-chain.
- Components: Release ship plan (src/algo_trading/deployment/release_ship.py); Release build script (scripts/deployment/build-release.sh); Deployment document (docs/operations/deployment.md)
- Locations: `src/algo_trading/deployment/release_ship.py:169`, `src/algo_trading/deployment/release_ship.py:181`, `src/algo_trading/deployment/release_ship.py:147`, `src/algo_trading/deployment/release_ship.py:152`, `src/algo_trading/deployment/release_ship.py:87`, `scripts/deployment/build-release.sh:60`, `scripts/deployment/build-release.sh:82`, `docs/operations/deployment.md:276`

The release ship plan builds the binaries on a build host, copies a bundle to each target host, and installs the binaries there. The only check that uses bundle content compares the text of the COMMIT file with the branch at origin. No step binds the binaries to that commit. The documents recommend a research host as the build host, so control of the service user on a research host becomes code execution as the service user on each prod host in the plan.

**Attacker.** A person or process that controls the service user on the build host. Examples: a compromised research job, or an operator account that can use `sudo -u <service user>` on that host (docs/operations/deployment.md:266).

**Preconditions.** The operator uses a research host as the build host, as the deployment document recommends. The attacker can write in the home directory of the service user or below the `target/` directory of the checkout on the build host. An operator runs `ship-release.py --execute`.

**Attack path.**

1. The attacker gets control of the service user on the build host.
2. The attacker changes the build output. The attacker can replace the toolchain in `$HOME/.cargo` that the build runs (scripts/deployment/build-release.sh:60), replace a staged binary (scripts/deployment/build-release.sh:82), or replace the bundle file that `tar` writes (src/algo_trading/deployment/release_ship.py:77).
3. An operator runs the plan. The plan downloads the bundle to the control host (src/algo_trading/deployment/release_ship.py:87) and uploads it to each target host (src/algo_trading/deployment/release_ship.py:117).
4. On each target host, the install script extracts the bundle as the service user (src/algo_trading/deployment/release_ship.py:147) and runs `ldd` on each bundled file (src/algo_trading/deployment/release_ship.py:152).
5. The script reads the commit from the COMMIT file of the bundle (src/algo_trading/deployment/release_ship.py:148) and checks only that this commit is an ancestor of the branch at origin (src/algo_trading/deployment/release_ship.py:169). No step compares the binaries with a digest, a signature, or a second build.
6. The script moves each bundled file into `target/release` (src/algo_trading/deployment/release_ship.py:181). Each recorder unit starts its binary from that directory at its next restart (src/algo_trading/deployment/services.py:402).

**Impact.** Attacker code runs as the service user on each target host in the plan. On a prod host, that user owns each strategy `secrets.env` with mode 0600, which holds the private key (docs/operations/users-and-permissions.md:54). The attacker can thus get signing keys, and a direct fund loss is possible. A research host becomes part of the trust base of the production keys.

**Evidence.**

- `scripts/deployment/build-release.sh:60`: `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` The build uses the toolchain in the home directory of the service user.
- `src/algo_trading/deployment/release_ship.py:77`: `[f"tar -czf {BUNDLE_FILE} -C {STAGE_DIR} COMMIT bin"],` The service user of the build host writes the bundle in a tree that it owns.
- `src/algo_trading/deployment/release_ship.py:148`: `f'commit=$(cat {incoming}/COMMIT)',` The commit that the target host checks comes from the bundle.
- `src/algo_trading/deployment/release_ship.py:169`: `f'if ! git merge-base --is-ancestor "$commit" {remote_branch_q}; then',` This is the only check that uses bundle content. It does not examine the binaries.
- `src/algo_trading/deployment/release_ship.py:181`: `' mv -f "$exe" target/release/',` The script installs each bundled file.
- `docs/operations/deployment.md:276`: `another host with the same layout, usually a [research host](#research-host),` The document recommends a host with lower trust as the build host.

**Existing mitigations.** The transfer uses SSH. Each target host gets the bundle in a staging directory with mode 0700 (src/algo_trading/deployment/staging.py:118), and the service user reads it on standard input (src/algo_trading/deployment/release_ship.py:193-197). The commit must be on the configured branch at origin, and the checkout moves only by fast-forward (src/algo_trading/deployment/release_ship.py:169-173). The build host refuses to stage a checkout with uncommitted changes (scripts/deployment/build-release.sh:52-58). That check examines only the git working tree, not the toolchain or the staged files. The plan restarts no unit.

**Recommendation.** Build releases on a dedicated build host, or with a dedicated build account, that runs no research job and no market stats job and gives no `sudo -u <service user>` to operator accounts. Change docs/operations/deployment.md:276 so that it does not recommend a research host. As an alternative, make the builds reproducible and compare the bundles of two independent builders in `install_bundle_script` before the `mv` step. A SHA-256 digest that is recorded after the build is not sufficient alone: the service user runs the build, so the digest also covers a binary that a changed toolchain or dependency cache made.

**Verification.** Two verifiers examined one member, confirmed the path from the build host service user to the installed binaries, and kept severity medium because the attack needs a compromised service account and an operator action. They corrected the recommendation (a digest alone is not sufficient) and reduced the symbolic link sub-claim to a hardening point, which is a separate entry. One verifier said that `ldd` can run code from a crafted file at install time; this depends on the `ldd` version, because the `ldd` script on the review machine starts the system loader and does not run the file directly. The second member has no verdict and describes the same weakness.

<a id="dep-05"></a>
### DEP-05 · Medium · ship-release keeps the release bundle at a fixed path in /tmp on the control host, and the target hosts do not verify the binaries

- Severity: Medium. Status: Verified. Category: file-permissions.
- Components: Release ship plan (src/algo_trading/deployment/release_ship.py)
- Locations: `src/algo_trading/deployment/release_ship.py:41`, `src/algo_trading/deployment/release_ship.py:88`, `src/algo_trading/deployment/release_ship.py:117`, `src/algo_trading/deployment/release_ship.py:169`, `src/algo_trading/deployment/release_ship.py:181`, `src/algo_trading/deployment/release_ship.py:237`, `src/algo_trading/deployment/release_ship.py:103`

The ship-release plan downloads the release bundle to the fixed path `/tmp/algo-mm-release.tar.gz` on the control host, and then uploads this file to each target prod host. A second local account can own this path before the run and replace the bundle between the download and an upload. The install script on the target checks only the commit value and the shared libraries, so the binaries of the attacker go into `target/release` and run as the service user.

**Attacker.** A local user without privileges on the control host, or a compromised account with a different UID on that host.

**Preconditions.** The control host has a second local account. The operator runs ship-release with the default `--local-bundle` value. The attacker prepares the path before the run. The variant with a directory needs no special kernel setting. The variants with a file or a symbolic link that exists need a system that does not protect files in sticky directories, for example macOS, or Linux with `fs.protected_regular` and `fs.protected_symlinks` set to 0.

**Attack path.**

1. Before the operator runs the plan, the attacker creates `/tmp/algo-mm-release.tar.gz` as a directory that all users can write.
2. The download action runs scp with this path as the destination (src/algo_trading/deployment/release_ship.py:84). scp finds a directory and writes the bundle into it as `ship-release.tar.gz`. The Linux settings `fs.protected_regular` and `fs.protected_symlinks` do not apply to a new file in a directory that the attacker owns.
3. The attacker owns the entry in `/tmp`, so the sticky bit lets the attacker rename the directory. The attacker then creates a regular file at the fixed path. The file is a bundle with a valid `COMMIT` value and changed binaries.
4. Each upload action opens the path for read and sends the file of the attacker to a target host (src/algo_trading/deployment/release_ship.py:117). `fs.protected_regular` applies only to an open that can create a file. The plan has one upload for each target, so the time window is long.
5. The install script on each target checks `ldd` and checks that the commit is an ancestor of the remote branch (src/algo_trading/deployment/release_ship.py:169). It does not verify the binaries. It moves each binary into `target/release` (src/algo_trading/deployment/release_ship.py:181).
6. At the next unit restart, the binaries run as the service user. This user can read the `secrets.env` file of each strategy on the host.
7. Other paths, only on a system without the sticky-directory protections: the attacker creates the path as a file that all users can write, or as a symbolic link, before the download. On Debian and Ubuntu defaults, these two variants only stop the plan.

**Impact.** The attacker gets code execution as the service user on each target prod host, with access to the signing keys and the credentials of that user. With the symbolic link variant, the download can overwrite a file of the operator. The plan does not remove the local bundle after the run.

**Evidence.**

- `src/algo_trading/deployment/release_ship.py:41`: `DEFAULT_LOCAL_BUNDLE = "/tmp/algo-mm-release.tar.gz"` The local bundle path is fixed and is in a directory that all users can write. Line 237 makes it the default of `--local-bundle`.
- `src/algo_trading/deployment/release_ship.py:88`: `local_bundle,` The download action (lines 81 to 91) gives this path to scp as the destination.
- `src/algo_trading/deployment/release_ship.py:117`: `argv=tuple(_scp_argv(host, local_bundle, f"{host.ssh_target}:{upload}")),` Each target gets one upload that reads the same path again. No digest check is between the download and the upload.
- `src/algo_trading/deployment/release_ship.py:169`: `f'if ! git merge-base --is-ancestor "$commit" {remote_branch_q}; then',` The target checks the commit value from the bundle. The attacker can copy a valid value. The check does not cover the binaries.
- `src/algo_trading/deployment/release_ship.py:181`: `' mv -f "$exe" target/release/',` The install script moves each binary from the bundle into the directory that the units start from.
- `src/algo_trading/deployment/release_ship.py:103`: `f"rm -rf {shlex.quote(stage.remote_dir)}",` The cleanup list (lines 95 to 105) has only remote actions. The local bundle stays in `/tmp`.

**Existing mitigations.** On Linux with `fs.protected_regular` and `fs.protected_symlinks` set, scp fails on a file or a link in `/tmp` that a different user owns. These settings do not stop the directory variant. The option `--local-bundle` lets the operator set a different path. The staging directory on each target host has mode 0700 and a random name (src/algo_trading/deployment/staging.py:118). The install script refuses a commit that is not on the configured branch.

**Recommendation.** In src/algo_trading/deployment/release_ship.py, remove `DEFAULT_LOCAL_BUNDLE` and keep the bundle in the private local directory of `Staging`: create it with `staging.create_local_dir_argv` (`mkdir -m 0700` on a random name, src/algo_trading/deployment/staging.py:91) and add `staging.remove_local_dir_argv` to the cleanup actions. Make the build action print a SHA-256 of the bundle through SSH. Compare this digest with the local file before each upload, and compare it again in `install_bundle_script` before the `mv` step. Make `--local-bundle` refuse a path whose parent directory other users can write.

**Verification.** One verifier examined the weakness and confirmed it with changes. The verifier added the directory variant, which works with the default Debian and Ubuntu settings, increased the severity from low to medium, and corrected the recommendation (`Staging` uses `mkdir -m 0700`, not `tempfile.mkdtemp`). The verifier did not run the directory variant; the analysis comes from the scp and kernel behavior.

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

<a id="dep-07"></a>
### DEP-07 · Low · Documented manual steps create secret files with default modes, and the deploy helper does not correct an env file that exists

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: Generated services bundle README (src/algo_trading/deployment/services.py); Env file install (src/algo_trading/deployment/staging.py); docs/operations/nats-server.md; control-repo-example/README.md
- Locations: `src/algo_trading/deployment/services.py:688`, `src/algo_trading/deployment/staging.py:278`, `docs/operations/nats-server.md:223`, `control-repo-example/README.md:34`

The README in each generated services bundle tells the operator to copy the env file template with `sudo cp`, which gives a root-owned file with mode 0644 when the umask is 022. The deploy helper installs the env file with mode 0640 only when the file does not exist, so it does not correct the mode or the owner of a file that exists. The NATS document and the control repository example also tell the operator to create a per-unit NATS env file and an rclone config, and they give no owner and no mode.

**Impact.** A local user reads infrastructure credentials or NATS credentials. For the per-unit NATS env file, this defeats NATS authentication against local users.

**Evidence.**

- `src/algo_trading/deployment/services.py:688`: `sudo cp etc/algo-mm.env.example {config.env_file}` The bundle README command creates the env file with the default mode of cp, not with a restricted mode.
- `src/algo_trading/deployment/staging.py:278`: `f"test -f {shlex.quote(services_config.env_file)} || "` The helper runs the install with mode 0640 (line 279) only when the env file does not exist. A file that exists keeps its mode and owner.

**Recommendation.** In bundle_readme (src/algo_trading/deployment/services.py:688), replace `sudo cp` with `sudo install -m 0640 -o root -g <service group>`, which agrees with the helper. In src/algo_trading/deployment/staging.py, add a command after the `test -f ... || install` step that sets the owner and mode of the env file on each run (chown root:&lt;group>, chmod 0640). Apply the same change to the equivalent pattern in src/algo_trading/deployment/market_stats_job.py. In docs/operations/nats-server.md and control-repo-example/README.md, give an owner and a mode for each secret file (for example 0640 root:&lt;service group> for the NATS env file and 0600 for deploy/rclone.conf).

**Verification.** One verifier examined the weakness and confirmed all quotes, line numbers, and the severity low. The verifier corrected the recommendation: mode 0640 with owner root and the service group agrees with the helper and the deployment document, and mode 0600 root:root does not agree with the documented design.

<a id="dep-08"></a>
### DEP-08 · Low · Hosts pull the branch head before the commit check, and no step pins or verifies the commit that is built

- Severity: Low. Status: Verified. Category: supply-chain.
- Components: Host deploy plan (src/algo_trading/deployment/hosts.py, staging.py); Release build and ship (scripts/deployment/build-release.sh, src/algo_trading/deployment/release_ship.py); Spool ingestion timer (src/algo_trading/deployment/spool_ingest.py)
- Locations: `src/algo_trading/deployment/hosts.py:623`, `src/algo_trading/deployment/hosts.py:263`, `src/algo_trading/deployment/staging.py:143`, `src/algo_trading/deployment/staging.py:129`, `scripts/deployment/build-release.sh:47`, `src/algo_trading/deployment/release_ship.py:70`, `src/algo_trading/deployment/release_ship.py:169`, `src/algo_trading/deployment/spool_ingest.py:31`

When the host config sets repo_url, the deploy plan pulls the branch head into the host checkout as the service user and only then compares the host HEAD with the commit of the control host. A failed check stops the plan but does not reset the checkout, and on a host that installs services the spool ingestion timer runs Python from that checkout each minute with no build and no restart. build-release.sh --pull and ship-release also build the branch head, accept each commit on the branch, and verify no signature, so the operator has no pin on the commit that runs.

**Impact.** Code from a commit that the operator did not select runs on a prod host as the service user. The commit check stops the bundle install but not this execution. This is a defense-in-depth gap, because the operator usually pulls the same branch head on the control host before a deploy.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:623`: `f"&& git checkout {branch} && {git} pull --ff-only origin {branch}; "` The host checkout moves to the branch head before the commit check at hosts.py:263-275, which only compares HEAD and exits with 1.
- `src/algo_trading/deployment/release_ship.py:169`: `f'if ! git merge-base --is-ancestor "$commit" {remote_branch_q}; then',` The target accepts each commit that is on the remote branch. No step verifies a signature.

**Recommendation.** In _repo_checkout_command (src/algo_trading/deployment/hosts.py), fetch and then check out the exact commit of the control host checkout, not the branch head. Give build-release.sh and ship-release an explicit commit argument. Add an option that runs `git verify-commit` or `git verify-tag` before the build. Make staging.local_commit refuse a control host checkout with uncommitted changes.

**Verification.** One verifier examined the weakness and confirmed each code fact at severity low, with no correction. The verifier made clear that the commit check has a consistency purpose, that the timer step applies only to a host that installs services, and that the checkout action runs only when the host config sets repo_url.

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

<a id="dep-10"></a>
### DEP-10 · Low · Research hosts get the same object storage credentials as prod hosts

- Severity: Low. Status: Verified. Category: authorization.
- Components: Example host configs (control-repo-example/deploy/hosts); rclone config install (src/algo_trading/deployment/hosts.py); docs/operations/host-roles.md; docs/operations/deployment.md
- Locations: `control-repo-example/deploy/hosts/fal1/research-host.json:9`, `control-repo-example/deploy/hosts/fal0/production-host.json:11`, `control-repo-example/README.md:34`, `src/algo_trading/deployment/hosts.py:351`, `docs/operations/host-roles.md:162`, `docs/operations/deployment.md:214`

The example research host config and the example prod host config point to the same rclone config, and the README tells the user to make one deploy/rclone.conf for all hosts. The deploy helper installs that file on a research host with mode 0640 and the service group. Prod hosts upload with this key, so a party with root, service-user, or service-group access on a research host can overwrite or delete segments and manifests in the market data archive, although the documents state that a research host never writes to object storage.

**Impact.** The attacker changes or deletes the market data archive that research, model fits, and the stats job read. The impact is on the integrity and availability of market data, not on keys or funds.

**Evidence.**

- `control-repo-example/deploy/hosts/fal1/research-host.json:9`: `"local_rclone_config_path": "../../rclone.conf.example",` The research host example uses the same rclone config path as the prod host example (control-repo-example/deploy/hosts/fal0/production-host.json:11).
- `docs/operations/host-roles.md:162`: `- No NATS, recorders, strategies, LiveViewer, or upload timers. It never` The sentence continues on line 163 with "writes to object storage." Only the absence of upload timers supports this statement. The credential does not enforce it.

**Recommendation.** Show two rclone config files in control-repo-example: one with a read-only key for research hosts and one with a write key for prod hosts. Point `local_rclone_config_path` in control-repo-example/deploy/hosts/fal1/research-host.json at the read-only file, and change step 4 of control-repo-example/README.md to match. State the read-only key requirement in docs/operations/host-roles.md, and recommend object versioning or object lock on the bucket.

**Verification.** One verifier examined the weakness and confirmed each cited location, the absence of an instruction to use a different key on research hosts, and the severity low. The verifier made no corrections.

<a id="dep-11"></a>
### DEP-11 · Low · Run output files get their modes from the process umask, and the open and the mode change follow symbolic links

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

<a id="dep-12"></a>
### DEP-12 · Low · The documented procedure to edit strategy files makes root write into a directory that the service user owns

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

<a id="dep-13"></a>
### DEP-13 · Low · The documents use fixed file names in /tmp for inputs and outputs of operator commands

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

<a id="dep-14"></a>
### DEP-14 · Low · The bundle transfer reads a path that the build host service user controls and uses a fixed file name in /tmp on the control host

- Severity: Low. Status: Verified. Category: file-permissions.
- Components: Release ship plan (src/algo_trading/deployment/release_ship.py)
- Locations: `src/algo_trading/deployment/release_ship.py:87`, `src/algo_trading/deployment/release_ship.py:41`

The plan downloads the bundle with scp as the SSH user from a tree that the service user of the build host owns, so a symbolic link there makes scp read a file that only the SSH user can read. The content goes to the control host and to the staging directory of each target host, not back to the attacker, and `tar` then fails. The default local bundle path is a fixed name in the shared `/tmp` directory of the control host.

**Impact.** The direct impact is limited. A root-only file of the build host can go to the control host, where the attacker on the build host cannot read it. A second local user of the control host can interfere with the bundle file.

**Evidence.**

- `src/algo_trading/deployment/release_ship.py:87`: `f"{build_host.ssh_target}:{build_repo}/{BUNDLE_FILE}",` scp reads the bundle as the SSH user from the checkout that the service user owns.
- `src/algo_trading/deployment/release_ship.py:41`: `DEFAULT_LOCAL_BUNDLE = "/tmp/algo-mm-release.tar.gz"` The default local path is a fixed name in a shared directory.

**Recommendation.** In the download action of the plan (src/algo_trading/deployment/release_ship.py:81-91), read the bundle as the service user, for example with `sudo -u <service user> cat` through SSH, not with scp as the SSH user. Replace `DEFAULT_LOCAL_BUNDLE` with a file in a new private directory, for example from `tempfile.mkdtemp`.

**Verification.** Two verifiers examined the symbolic link sub-claim and refuted it as a disclosure to the attacker. One rated it info and one rated it a low hardening point. One verifier added the fixed `/tmp` name, which no second verifier examined.

<a id="dep-15"></a>
### DEP-15 · Low · ssh_args and host values from host configs and dispatch configs go to ssh and scp with no check, so a config value runs a command on the control host

- Severity: Low (as reported). Status: Not verified. Category: injection.
- Components: deployment and research tools (src/algo_trading/deployment, src/algo_trading/signal_sampling, src/algo_trading/market_data)
- Locations: `src/algo_trading/deployment/hosts.py:115`, `src/algo_trading/deployment/hosts.py:773`, `src/algo_trading/deployment/hosts.py:787`, `src/algo_trading/deployment/release_ship.py:208`, `src/algo_trading/signal_sampling/historical_research.py:255`, `src/algo_trading/signal_sampling/historical_research.py:801`, `src/algo_trading/signal_sampling/historical_dispatch.py:115`, `src/algo_trading/signal_sampling/historical_dispatch.py:638`

**Impact.** Command execution as the operator on the control host. This account holds the SSH access to each prod host, the control repo, and the object storage and database credentials of the operator. The other config fields give the config author code execution on the target hosts only; this field moves the attack to the operator workstation.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:115`: `` `ssh_args=tuple(str(arg) for arg in data.get("ssh_args", [])),` ``
- `hosts.py:773`: `` `argv = ["ssh", *host_config.ssh_args]` ``

**Recommendation.** Accept only a fixed set of SSH options in ssh_args (for example BatchMode, ConnectTimeout, IdentityFile, StrictHostKeyChecking=yes, UserKnownHostsFile, ProxyJump) and refuse ProxyCommand, LocalCommand, PermitLocalCommand, and unknown options. Validate host and user against a strict pattern and put `--` before the target. Document that a host config is equal to code for the control host.

**Verification.** No verifier examined this report.

<a id="dep-16"></a>
### DEP-16 · Low · The documented rebuild command runs the build as the service user on the terminal of root, and no step makes sure that sudo uses a pty

- Severity: Low (as reported). Status: Not verified. Category: privilege-escalation.
- Components: deployment documentation and scripts/deployment/build-release.sh
- Locations: `docs/operations/deployment.md:248`, `docs/operations/deployment.md:251`, `docs/operations/users-and-permissions.md:38`, `scripts/deployment/build-release.sh:60`, `scripts/deployment/build-release.sh:47`

**Impact.** The service user, or a dependency build script, becomes root on the host. The documents state that root never runs code from the checkout (users-and-permissions.md:50), thus an operator does not expect this path.

**Evidence.**

- `docs/operations/deployment.md:247-248`: `` `Whoever SSHes in, root included, runs them through `sudo -u algo -H`:` docs/operations/deployment.md:251 `sudo -u algo -H /srv/algo-mm/scripts/deployment/build-release.sh --pull` docs/operations/users-and-permissions.md:38 `Run commands as the service user with `sudo -u algo -H`, as the deploy helper does, never by giving it a shell.` scripts/deployment/build-release.sh:60 `"$HOME/.cargo/bin/cargo" build --release $PACKAGES --bins` docs/operations/deployment.md:59 `The helper targets Debian or Ubuntu.` (no release, no sudo setting). A search of docs/, src/algo_trading/deployment, and scripts/deployment finds no use_pty, setsid, or legacy_tiocsti text. Related index findings with a different path to root: deployment-tooling-3, deployment-tooling-12, deployment-tooling-15. ``

**Recommendation.** State the requirement in the documents and in the script header: `Defaults use_pty` in sudoers and dev.tty.legacy_tiocsti=0, or run the build with no controlling terminal (for example `sudo -u algo -H setsid -w ...`, or a systemd-run transient unit, or the deployment helper). The script can refuse to continue when its standard input is a terminal that sudo did not create.

**Verification.** No verifier examined this report.

<a id="dep-17"></a>
### DEP-17 · Low · The documents do not tell operators to keep the deploy key read-only or to verify the GitHub host key

- Severity: Low (as reported). Status: Not verified. Category: supply-chain.
- Components: deployment documentation (docs/operations/deployment.md, docs/operations/users-and-permissions.md)
- Locations: `docs/operations/deployment.md:145`, `docs/operations/deployment.md:263`, `docs/operations/deployment.md:270`, `docs/operations/users-and-permissions.md:34`, `control-repo-example/deploy/hosts/fal0/production-host.json:8`

**Impact.** Attacker code runs as the service user on each host that pulls and builds, and in the strategy processes that hold private keys. Case A changes a compromise of one host into a compromise of all hosts.

**Evidence.**

- `docs/operations/deployment.md:145-148`: `` `A private repository needs the deploy key in the service user's home, ~algo/.ssh/algo-trading-deploy, with github.com in ~algo/.ssh/known_hosts. ... install the key by hand and run it again.` docs/operations/deployment.md:270 `The deploy key and known_hosts entry are installed by hand.` docs/operations/users-and-permissions.md:34 `Owns /srv/algo-mm, its target/, the Rust toolchain, and the deploy key. Runs every recorder, job, and strategy unit.` control-repo-example/deploy/hosts/fal0/production-host.json:8 `"git_ssh_command": "ssh -i ~/.ssh/algo-trading-deploy -o IdentitiesOnly=yes",` A search of docs/, control-repo-example/, src/algo_trading/deployment, and scripts/deployment finds no text about read-only deploy keys, host key fingerprints, ssh-keyscan, or StrictHostKeyChecking. ``

**Recommendation.** In the deployment guide, tell operators to create the deploy key without write access and to use a different key for each host. Give the published GitHub SSH host key fingerprints (or the known_hosts lines) and tell operators to compare them. Pin and verify the commit that a host builds (see deployment-tooling-8).

**Verification.** No verifier examined this report.

<a id="dep-18"></a>
### DEP-18 · Low · The host deploy helper accepts a repo_url with credentials and shows it in the plan output, in process arguments, and in a world-readable .git/config

- Severity: Low (as reported). Status: Not verified. Category: secret-exposure.
- Components: Deployment helper, repository checkout step (src/algo_trading/deployment/hosts.py)
- Locations: `src/algo_trading/deployment/hosts.py:117`, `src/algo_trading/deployment/hosts.py:611`, `src/algo_trading/deployment/hosts.py:621`, `src/algo_trading/deployment/hosts.py:626`, `src/algo_trading/deployment/hosts.py:525`, `src/algo_trading/deployment/hosts.py:566`

**Impact.** The repository token leaks to each local user of the host. The token gives read access to a private repository, for example a private fork. If the token has write scope, the attacker can push to the branch that hosts pull and build, which gives code execution as the service user (see deployment-tooling-8 for the pull-and-build path). The token scope limits the impact.

**Evidence.**

- `src/algo_trading/deployment/hosts.py:117`: `` `repo_url=_optional_str(data.get("repo_url")),` src/algo_trading/deployment/hosts.py:611 `repo_url = shlex.quote(host_config.repo_url)` src/algo_trading/deployment/hosts.py:621 `f"{git} clone --branch {branch} {repo_url} {repo_path_q}; "` src/algo_trading/deployment/hosts.py:626 `f"cd {repo_path_q} && git remote set-url origin {repo_url}",` src/algo_trading/deployment/hosts.py:525 `{"host": host_config.label, **plan.to_dict(), "control_repo": control.to_dict()},` src/algo_trading/deployment/hosts.py:566 `f"{become}install -d -m 0755 {dirs}",` docs/operations/deployment.md:88-90 `For a public checkout, use the HTTPS URL and remove git_ssh_command. A private repository needs a deploy key; see step 7.` The index has the same weakness class for the NATS URL (sweep-secret-exposure-7, sweep-network-20). No finding in the index names repo_url credentials. ``

**Recommendation.** In HostDeployConfig.from_dict, refuse a repo_url whose parsed URL has a user name with a password, or a token as the user name of an http or https URL. Tell the operator to use a deploy key or a git credential helper. Remove URL credentials from the printed plan.

**Verification.** No verifier examined this report.

<a id="dep-19"></a>
### DEP-19 · Info · An example builds a remote shell command with Python repr quoting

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

<a id="dep-20"></a>
### DEP-20 · Info · The host bootstrap runs chown -R as root on trees that the service user controls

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

<a id="dep-21"></a>
### DEP-21 · Info · The example host configs give the same object storage credential file to the prod host and to the research host

- Severity: Info. Status: Verified. Category: key-management.
- Components: control-repo-example host configs; docs/operations/host-roles.md
- Locations: `control-repo-example/deploy/hosts/fal1/research-host.json:9`, `control-repo-example/deploy/hosts/fal0/production-host.json:11`, `docs/operations/host-roles.md:162`

The example research host config and the example prod host config name the same rclone config file. The documentation says that a research host never writes to object storage, but no document tells the reader to give the research host a read-only object storage key. An external developer who copies the examples puts a write-capable key on a host that only reads.

**Impact.** A compromise of a research host can then give write and delete access to the market data archive. The examples contain only a placeholder file, so the real permissions depend on the key that the operator supplies.

**Evidence.**

- `control-repo-example/deploy/hosts/fal1/research-host.json:9`: `"local_rclone_config_path": "../../rclone.conf.example",` The research host example uses the same file as the prod host example (control-repo-example/deploy/hosts/fal0/production-host.json:11).
- `docs/operations/host-roles.md:162`: `- No NATS, recorders, strategies, LiveViewer, or upload timers. It never` The sentence continues on line 163: "writes to object storage." The role needs no write permission.

**Recommendation.** Add a second example file (for example `rclone.readonly.conf.example`) and name it in control-repo-example/deploy/hosts/fal1/research-host.json. State in docs/operations/host-roles.md that research hosts and control hosts get a read-only object storage key and that only prod hosts hold the write key.

**Verification.** No verifier examined this part. The writer of this entry confirmed only the three cited lines. The permissions of a real key and the effect on a real installation are not confirmed.

<a id="dep-22"></a>
### DEP-22 · Info · Deployment generators write services config values into systemd units and job scripts with no character check, and the deploy helper does not call validate_deployment

- Severity: Info (as reported). Status: Not verified. Category: injection.
- Components: src/algo_trading/deployment/services.py; src/algo_trading/deployment/market_stats_job.py; src/algo_trading/deployment/hosts.py
- Locations: `src/algo_trading/deployment/services.py:398`, `src/algo_trading/deployment/services.py:384`, `src/algo_trading/deployment/services.py:402`, `src/algo_trading/deployment/market_stats_job.py:243`, `src/algo_trading/deployment/market_stats_job.py:272`, `src/algo_trading/deployment/hosts.py:501`, `src/algo_trading/deployment/services.py:715`, `src/algo_trading/deployment/services.py:720`

The unit builders write the user, group, repo path, env file, extra environment keys and values, and binary name from the services config into unit text as raw strings, so a line break in a value adds a unit directive to a file that root installs. The market stats job script takes output_format inside double quotes without shlex.quote and takes database_url_env inside a parameter expansion; the checks for these values run only in the validate command, not in the generate command or in the host deploy helper. The author of a committed services config can already set the user, the repo path, and the binaries, so this gives no new privilege: it is a robustness gap against the stated goal that a config name cannot reach root as a path or a shell word.

**Impact.** No new privilege. A typing error or an unusual value can add directives to a root-installed unit, or can add shell syntax to a job script that runs as the service user.

**Evidence.**

- `src/algo_trading/deployment/services.py:398`: `lines.append(f"Environment={key}={value}")` The extra environment key and value go into the unit text with no check for a line break.
- `src/algo_trading/deployment/hosts.py:501`: `errors = colo_errors(services_config, colos) + cpu_isolation.errors(services_config)` The host deploy helper runs only these two checks. It does not call validate_deployment, which has the output_format and table name checks.

**Recommendation.** Refuse line breaks and control characters in each string in DeploymentConfig.from_dict. Limit extra_env keys to capital letters, digits, and underscore. Call validate_deployment in the main function of hosts.py before build_host_deploy_plan, and in the generate command of services.py before generate_deployment, and stop on an error. In hourly_market_stats_script, quote output_format or refuse a value that is not csv or json, and check database_url_env against an identifier pattern.

**Verification.** One verifier examined one of the three member findings and confirmed each code fact and the severity info, with no corrections. The other two members have no verdict; the writer of this entry read the cited lines and found that the code supports the statements that this entry uses.
