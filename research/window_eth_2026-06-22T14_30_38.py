"""Print top-of-book for CoinAPI and Binance ETHUSDT in a 6s window around 14:30:38.369 UTC, 2026-06-22."""

from __future__ import annotations

import csv
from datetime import datetime, timezone
from pathlib import Path

import fastavro

AVRO_DIR = Path("/Users/kevinz/gm/algo-trading/data/binance/usdm/events/ETHUSDT/2026/06/22")
COINAPI_CSV = Path(
    "/Users/kevinz/gm/kuru-vault-strategy/market_data/BINANCEFTS_PERP_ETH_USDT_20260622.csv"
)

CENTER_NS = 1_782_138_638_369_000_000  # 2026-06-22T14:30:38.369Z
WINDOW_NS = 3 * 1_000_000_000          # +/- 3 seconds
LO_NS = CENTER_NS - WINDOW_NS
HI_NS = CENTER_NS + WINDOW_NS


def parse_iso_ns(value: str) -> int:
    if value.endswith("Z"):
        value = value[:-1] + "+00:00"
    if "." in value:
        head, frac = value.split(".", 1)
        sign_idx = max(frac.find("+"), frac.find("-"))
        if sign_idx >= 0:
            digits, tz = frac[:sign_idx], frac[sign_idx:]
        else:
            digits, tz = frac, ""
        digits = (digits + "000000")[:6]
        value = f"{head}.{digits}{tz}"
    dt = datetime.fromisoformat(value).astimezone(timezone.utc)
    return int(dt.timestamp() * 1_000_000_000)


def fmt_ts(ns: int) -> str:
    return datetime.fromtimestamp(ns / 1e9, tz=timezone.utc).isoformat(timespec="milliseconds")


def load_coinapi() -> list[tuple[int, float, float, float, float]]:
    out = []
    with COINAPI_CSV.open(newline="") as fh:
        reader = csv.DictReader(fh)
        for row in reader:
            t_ns = parse_iso_ns(row["time_exchange"])
            if t_ns < LO_NS or t_ns > HI_NS:
                continue
            try:
                bid_px = float(row["bid0"])
                bid_q = float(row["bidq0"])
                ask_px = float(row["ask0"])
                ask_q = float(row["askq0"])
            except (KeyError, ValueError):
                continue
            out.append((t_ns, bid_px, bid_q, ask_px, ask_q))
    out.sort(key=lambda r: r[0])
    return out


def load_binance() -> list[tuple[int, float, float, float, float]]:
    out = []
    for path in sorted(AVRO_DIR.glob("*.avro")):
        # File names encode the segment range as <start_ns>_<stop_ns>.avro; skip files entirely outside.
        try:
            name = path.stem
            start_s, stop_s = name.split("_")
            seg_start = int(start_s)
            seg_stop = int(stop_s)
            if seg_stop < LO_NS or seg_start > HI_NS:
                continue
        except ValueError:
            pass
        with path.open("rb") as fh:
            reader = fastavro.reader(fh)
            for rec in reader:
                if rec.get("eventType") != "Snapshot":
                    continue
                ts = rec["timestampNs"]
                if ts < LO_NS or ts > HI_NS:
                    continue
                payload = rec["payload"]
                bids = payload["bids"]
                asks = payload["asks"]
                if not bids or not asks:
                    continue
                best_bid = max(bids, key=lambda lvl: lvl["price"])
                best_ask = min(asks, key=lambda lvl: lvl["price"])
                out.append((ts, best_bid["price"], best_bid["size"], best_ask["price"], best_ask["size"]))
    out.sort(key=lambda r: r[0])
    return out


def print_rows(rows, label: str) -> None:
    print(f"=== {label}: {len(rows)} rows in window [{fmt_ts(LO_NS)}, {fmt_ts(HI_NS)}] ===")
    print(f"  {'timestamp':<28}  {'bid0_px':>9}  {'bid0_qty':>10}  {'ask0_px':>9}  {'ask0_qty':>10}")
    for t_ns, bp, bq, ap, aq in rows:
        marker = "  <--" if t_ns == CENTER_NS else ""
        print(f"  {fmt_ts(t_ns):<28}  {bp:>9.2f}  {bq:>10.3f}  {ap:>9.2f}  {aq:>10.3f}{marker}")


def main() -> None:
    print(f"center: {fmt_ts(CENTER_NS)}  window: +/- 3s\n")
    coinapi = load_coinapi()
    binance = load_binance()
    print_rows(coinapi, "CoinAPI")
    print()
    print_rows(binance, "Binance (local capture)")


if __name__ == "__main__":
    main()
