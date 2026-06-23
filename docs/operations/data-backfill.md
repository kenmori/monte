# Data Backfill

Audience: data operators and market-data engineers.

Status: current workflow overview.

Backfill writes normalized historical market data so replay, SignalDump, and
strategy simulation can consume the same format as live capture.

Useful entry points:

- `scripts/market_data_backfill.py`
- `scripts/market_data_sync.py`
- `scripts/market_data_catalog.py`
- exchange-specific Rust writer binaries under `crates/historical_data/src/bin`

Common flow:

1. backfill or capture data into `MARKET_DATA_ROOT`.
2. finalize any open files if needed.
3. refresh the catalog.
4. sync local files to object storage.
5. run feed replay or SignalDump to verify.

For on-chain feeds, see the backpopulation notes in
[Live Deployment Design](../architecture/live-deployment-design.md).

## Backfill source types

`market_data_backfill.py` supports two source types:

- **Chain-log sources** (`kuru`, `perpl`) warm up the order book from an RPC
  block range. They require `--replay-start-block`/`--seed-checkpoint` (or
  `--no-warmup`) and translate the write window into block bounds.
- **API sources** (`lighter`) backfill a wall-clock window directly from the
  venue REST API. They take no block range and no RPC warmup: the writer pages
  `/api/v1/trades` for the requested `[start, end)` window. Historical order
  book deltas are not exposed over REST, so an API backfill is trades-only for
  the requested window; live order book snapshots/deltas come from websocket
  capture.

## Lighter time-range backfill

Lighter is an API-based zk-rollup orderbook DEX. To backfill to the start of the
current UTC day, run the writer binary over the REST trades window (no block
range, no RPC):

```sh
python3 scripts/market_data_backfill.py run \
  --exchange lighter \
  --start "$(date -u +%Y-%m-%dT00:00:00Z)" \
  --end   "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  --market-data-root "$MARKET_DATA_ROOT" \
  --catalog-root "$CATALOG_ROOT" \
  --avro-codec zstandard
```

The plan stages files under a run-scoped staging root, finalizes them to
`STARTNS_STOPNS.avro`, promotes closed segments into `MARKET_DATA_ROOT/lighter`,
and refreshes the catalog. Add `--remote "$RCLONE_REMOTE"` to also upload, or
`--skip-catalog`/`--skip-upload` to stop after promotion. Use `plan` instead of
`run` to print the writer command and environment without executing it.

Markets come from `crates/historical_data/config/lighter-market-data.json`. Each
entry resolves its numeric Lighter market index from `base` through
`/api/v1/orderBooks` at startup, so a base that is not yet listed is skipped with
a warning rather than failing the run.
