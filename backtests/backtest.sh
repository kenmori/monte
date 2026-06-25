#!/usr/bin/env bash
# Run the multi-venue strategy backtest for a named strategy folder.
#
# Usage: bash backtest.sh <strategy_folder_name>
#
# Reads backtests/<folder>/params.json and writes results into the same folder
# (trades.csv, fills.csv, pnl_summary.json, per_venue_pnl.json, spec.used.json).

set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "usage: bash backtest.sh <strategy_folder_name>" >&2
  exit 2
fi

STRATEGY_NAME="$1"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
STRATEGY_DIR="$SCRIPT_DIR/$STRATEGY_NAME"
PARAMS_FILE="$STRATEGY_DIR/params.json"
MARKET_DATA_ROOT="${MARKET_DATA_ROOT:-$REPO_ROOT/data}"

if [[ ! -d "$STRATEGY_DIR" ]]; then
  echo "error: $STRATEGY_DIR does not exist" >&2
  exit 1
fi
if [[ ! -f "$PARAMS_FILE" ]]; then
  echo "error: $PARAMS_FILE not found" >&2
  exit 1
fi

cd "$REPO_ROOT"

echo "==> building multi_venue_strategy_backtest (release)"
cargo build --release --bin multi_venue_strategy_backtest

echo "==> running backtest for $STRATEGY_NAME"
echo "    spec:             $PARAMS_FILE"
echo "    output dir:       $STRATEGY_DIR"
echo "    market data root: $MARKET_DATA_ROOT"

MARKET_DATA_ROOT="$MARKET_DATA_ROOT" \
  "$REPO_ROOT/target/release/multi_venue_strategy_backtest" \
    --spec "$PARAMS_FILE" \
    --output-dir "$STRATEGY_DIR" \
    --market-data-root "$MARKET_DATA_ROOT"

echo "==> results written to $STRATEGY_DIR"
ls -1 "$STRATEGY_DIR"
