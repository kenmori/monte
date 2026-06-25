"""Reconcile CoinAPI vs local Binance USDM ETHUSDT avro for 2026-06-22.

Join each CoinAPI row to the LATEST Binance snapshot whose timestamp is <=
the CoinAPI timestamp (i.e. nearest update before).
"""

from __future__ import annotations

import csv
from datetime import datetime, timezone
from pathlib import Path

import fastavro

AVRO_DIR = Path("/Users/kevinz/gm/algo-trading/data/binance/usdm/events/ETHUSDT/2026/06/22")
COINAPI_CSV = Path(
    "/Users/kevinz/gm/kuru-vault-strategy/market_data/BINANCEFTS_PERP_ETH_USDT_20260622.csv"
)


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


def load_csv_rows() -> list[tuple[int, float, float]]:
    """Return list of (t_ns, best_bid, best_ask) sorted by time."""
    out: list[tuple[int, float, float]] = []
    with COINAPI_CSV.open(newline="") as fh:
        reader = csv.DictReader(fh)
        for row in reader:
            t_ns = parse_iso_ns(row["time_exchange"])
            try:
                bid = float(row["bid0"])
                ask = float(row["ask0"])
            except (KeyError, ValueError):
                continue
            out.append((t_ns, bid, ask))
    out.sort(key=lambda r: r[0])
    return out


def iter_avro_top_of_book():
    """Yield (timestamp_ns, best_bid, best_ask) for every Snapshot."""
    files = sorted(AVRO_DIR.glob("*.avro"))
    for path in files:
        with path.open("rb") as fh:
            reader = fastavro.reader(fh)
            for rec in reader:
                if rec.get("eventType") != "Snapshot":
                    continue
                payload = rec["payload"]
                bids = payload["bids"]
                asks = payload["asks"]
                if not bids or not asks:
                    continue
                best_bid = max(lvl["price"] for lvl in bids)
                best_ask = min(lvl["price"] for lvl in asks)
                yield rec["timestampNs"], best_bid, best_ask


def quantiles(values, qs):
    if not values:
        return {q: float("nan") for q in qs}
    s = sorted(values)
    return {q: s[min(len(s) - 1, max(0, int(round(q * (len(s) - 1)))))] for q in qs}


def main() -> None:
    print("loading CoinAPI CSV ...")
    csv_rows = load_csv_rows()
    print(f"  {len(csv_rows):,} rows")

    print("loading Binance snapshots ...")
    avro_tob: list[tuple[int, float, float]] = list(iter_avro_top_of_book())
    avro_tob.sort(key=lambda r: r[0])
    print(f"  {len(avro_tob):,} snapshots")

    # Two-pointer scan: maintain `j` so that avro_tob[j-1] is the latest
    # snapshot whose t <= c_t.
    j = 0
    n_avro = len(avro_tob)
    matched = 0
    dropped_no_before = 0
    bid_diffs: list[float] = []
    ask_diffs: list[float] = []
    bps_diffs: list[float] = []
    lag_ms_list: list[float] = []
    largest: list[tuple[float, str, float, float, float, float, float]] = []

    for c_t, c_bid, c_ask in csv_rows:
        while j < n_avro and avro_tob[j][0] <= c_t:
            j += 1
        if j == 0:
            dropped_no_before += 1
            continue
        b_t, b_bid, b_ask = avro_tob[j - 1]

        ask_diff = b_ask - c_ask
        bid_diff = b_bid - c_bid
        mid_c = (c_ask + c_bid) / 2
        mid_b = (b_ask + b_bid) / 2
        bps = (mid_b - mid_c) / mid_c * 10000
        lag_ms = (c_t - b_t) / 1e6

        bid_diffs.append(bid_diff)
        ask_diffs.append(ask_diff)
        bps_diffs.append(bps)
        lag_ms_list.append(lag_ms)
        matched += 1

        item = (
            abs(bps),
            datetime.fromtimestamp(c_t / 1e9, tz=timezone.utc).isoformat(timespec="milliseconds"),
            c_bid,
            c_ask,
            b_bid,
            b_ask,
            lag_ms,
        )
        if len(largest) < 20:
            largest.append(item)
            largest.sort(reverse=True)
        elif item[0] > largest[-1][0]:
            largest[-1] = item
            largest.sort(reverse=True)

    abs_bid = [abs(x) for x in bid_diffs]
    abs_ask = [abs(x) for x in ask_diffs]
    abs_bps = [abs(x) for x in bps_diffs]

    qs = [0.5, 0.9, 0.95, 0.99, 0.999, 1.0]

    print()
    print(f"matched {matched:,} / {len(csv_rows):,} CoinAPI rows "
          f"({dropped_no_before:,} dropped, no Binance snapshot before)")
    print()

    qv = quantiles(lag_ms_list, qs)
    print(f"lag ms (CoinAPI t - Binance t, always >= 0):")
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.1f}" for q in qs))
    print(f"  mean={sum(lag_ms_list)/len(lag_ms_list):.1f}")

    qv = quantiles(abs_bid, qs)
    print(f"|best bid diff| USD:")
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bid)/len(abs_bid):.4f}  zero={abs_bid.count(0.0):,}/{len(abs_bid):,} "
          f"({100*abs_bid.count(0.0)/len(abs_bid):.1f}%)")

    qv = quantiles(abs_ask, qs)
    print(f"|best ask diff| USD:")
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_ask)/len(abs_ask):.4f}  zero={abs_ask.count(0.0):,}/{len(abs_ask):,} "
          f"({100*abs_ask.count(0.0)/len(abs_ask):.1f}%)")

    qv = quantiles(abs_bps, qs)
    print(f"|mid diff| bps:")
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bps)/len(abs_bps):.4f}")

    print()
    print("top 20 |mid diff| bps:")
    print(f"  {'coinapi time':<28}  {'|bps|':>7}  {'lag_ms':>7}  "
          f"{'c_bid':>9}/{'c_ask':<9}  {'b_bid':>9}/{'b_ask':<9}")
    for ab, ts, cb, ca, bb, ba, lag in largest:
        print(f"  {ts:<28}  {ab:>7.3f}  {lag:>7.0f}  "
              f"{cb:>9.2f}/{ca:<9.2f}  {bb:>9.2f}/{ba:<9.2f}")


if __name__ == "__main__":
    main()
