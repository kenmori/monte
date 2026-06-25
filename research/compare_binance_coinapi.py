"""Compare local Binance USDM ETHUSDT avro against CoinAPI 1s top-50 CSV for 2026-06-22."""

from __future__ import annotations

import csv
from datetime import datetime, timezone
from pathlib import Path

import fastavro

AVRO_DIR = Path("/Users/kevinz/gm/algo-trading/data/binance/usdm/events/ETHUSDT/2026/06/22")
COINAPI_CSV = Path(
    "/Users/kevinz/gm/kuru-vault-strategy/market_data/BINANCEFTS_PERP_ETH_USDT_20260622.csv"
)
DAY_START_NS = 1782086400 * 1_000_000_000
DAY_END_NS = 1782172800 * 1_000_000_000
SAMPLE_COUNT = 96  # ~ every 15 min
LEVELS_TO_COMPARE = 20  # Binance writer captures top-20


def parse_iso_ns(value: str) -> int:
    # CoinAPI uses ".NNNNNNNZ" — Python only supports microseconds. Drop trailing digit.
    if value.endswith("Z"):
        value = value[:-1] + "+00:00"
    # Cut nanoseconds down to microseconds if needed.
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


def load_csv_snapshots() -> list[tuple[int, list[tuple[float, float]], list[tuple[float, float]]]]:
    """Return list of (time_exchange_ns, asks, bids) where asks/bids are (price, size) lists."""
    out: list[tuple[int, list[tuple[float, float]], list[tuple[float, float]]]] = []
    with COINAPI_CSV.open(newline="") as fh:
        reader = csv.DictReader(fh)
        for row in reader:
            t_ns = parse_iso_ns(row["time_exchange"])
            asks: list[tuple[float, float]] = []
            bids: list[tuple[float, float]] = []
            for i in range(50):
                p = row.get(f"ask{i}")
                q = row.get(f"askq{i}")
                if p and q:
                    asks.append((float(p), float(q)))
                p = row.get(f"bid{i}")
                q = row.get(f"bidq{i}")
                if p and q:
                    bids.append((float(p), float(q)))
            out.append((t_ns, asks, bids))
    out.sort(key=lambda r: r[0])
    return out


def iter_avro_snapshots():
    """Yield (timestamp_ns, asks_sorted_asc, bids_sorted_desc) for every Snapshot event."""
    files = sorted(AVRO_DIR.glob("*.avro"))
    for path in files:
        with path.open("rb") as fh:
            reader = fastavro.reader(fh)
            for rec in reader:
                if rec.get("eventType") != "Snapshot":
                    continue
                payload = rec["payload"]
                bids = [(lvl["price"], lvl["size"]) for lvl in payload["bids"]]
                asks = [(lvl["price"], lvl["size"]) for lvl in payload["asks"]]
                # Binance partial-book streams are already ordered (asks asc, bids desc) but enforce.
                asks.sort(key=lambda x: x[0])
                bids.sort(key=lambda x: -x[0])
                yield rec["timestampNs"], asks, bids


def find_le(sorted_list, key_ns: int, key_fn):
    """Return rightmost element whose key <= key_ns. Linear in worst case; we'll precompute index."""
    lo, hi = 0, len(sorted_list)
    while lo < hi:
        mid = (lo + hi) // 2
        if key_fn(sorted_list[mid]) <= key_ns:
            lo = mid + 1
        else:
            hi = mid
    return sorted_list[lo - 1] if lo > 0 else None


def quantiles(values, qs):
    if not values:
        return {q: float("nan") for q in qs}
    s = sorted(values)
    out = {}
    for q in qs:
        idx = min(len(s) - 1, max(0, int(round(q * (len(s) - 1)))))
        out[q] = s[idx]
    return out


def main() -> None:
    print("loading CoinAPI CSV ...")
    csv_rows = load_csv_snapshots()
    print(f"  {len(csv_rows)} rows, span {csv_rows[0][0]}..{csv_rows[-1][0]}")

    print("loading avro Snapshot events (top-of-book only) ...")
    # Memory-light: only keep best bid/ask per snapshot for the join scan.
    avro_tob: list[tuple[int, float | None, float | None]] = []
    for t_ns, asks, bids in iter_avro_snapshots():
        best_ask = asks[0][0] if asks else None
        best_bid = bids[0][0] if bids else None
        avro_tob.append((t_ns, best_ask, best_bid))
    avro_tob.sort(key=lambda r: r[0])
    print(f"  {len(avro_tob)} snapshots, span {avro_tob[0][0]}..{avro_tob[-1][0]}")

    # For each CoinAPI row, find the avro snapshot with the closest timestamp
    # (either side). Two-pointer walk since both are sorted.
    ask_diffs: list[float] = []
    bid_diffs: list[float] = []
    bps_diffs: list[float] = []
    skew_ns_list: list[int] = []
    largest: list[tuple[float, str, float, float, float, float, int]] = []  # (|bps|, ts, c_bid, c_ask, a_bid, a_ask, skew_ns)
    j = 0
    n_avro = len(avro_tob)
    matched = 0
    for c_t, c_asks, c_bids in csv_rows:
        if not c_asks or not c_bids:
            continue
        # Advance j so that avro_tob[j].t is the first one >= c_t.
        while j < n_avro and avro_tob[j][0] < c_t:
            j += 1
        if j == 0:
            best = avro_tob[0]
        elif j == n_avro:
            best = avro_tob[-1]
        else:
            after = avro_tob[j]
            before = avro_tob[j - 1]
            best = after if (after[0] - c_t) < (c_t - before[0]) else before
        a_t, a_best_ask, a_best_bid = best
        if a_best_ask is None or a_best_bid is None:
            continue
        c_best_ask = c_asks[0][0]
        c_best_bid = c_bids[0][0]
        ask_diff = a_best_ask - c_best_ask
        bid_diff = a_best_bid - c_best_bid
        mid_c = (c_best_ask + c_best_bid) / 2
        mid_a = (a_best_ask + a_best_bid) / 2
        bps = (mid_a - mid_c) / mid_c * 10000

        ask_diffs.append(ask_diff)
        bid_diffs.append(bid_diff)
        bps_diffs.append(bps)
        skew_ns_list.append(a_t - c_t)
        matched += 1

        item = (abs(bps), datetime.fromtimestamp(c_t / 1e9, tz=timezone.utc).isoformat(timespec="milliseconds"),
                c_best_bid, c_best_ask, a_best_bid, a_best_ask, a_t - c_t)
        if len(largest) < 10:
            largest.append(item)
            largest.sort(reverse=True)
        elif item[0] > largest[-1][0]:
            largest[-1] = item
            largest.sort(reverse=True)

    abs_ask = [abs(x) for x in ask_diffs]
    abs_bid = [abs(x) for x in bid_diffs]
    abs_bps = [abs(x) for x in bps_diffs]
    abs_skew_ms = [abs(x) / 1e6 for x in skew_ns_list]

    print()
    print(f"matched {matched:,} CoinAPI rows to their nearest avro snapshot")
    print()

    qs = [0.5, 0.9, 0.95, 0.99, 0.999, 1.0]
    print(f"|skew| ms (CoinAPI ↔ nearest avro):")
    qv = quantiles(abs_skew_ms, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.2f}" for q in qs))

    print(f"|best ask diff| USD:")
    qv = quantiles(abs_ask, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_ask)/len(abs_ask):.4f}  zero-matches={abs_ask.count(0.0):,}/{len(abs_ask):,} ({100*abs_ask.count(0.0)/len(abs_ask):.1f}%)")

    print(f"|best bid diff| USD:")
    qv = quantiles(abs_bid, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bid)/len(abs_bid):.4f}  zero-matches={abs_bid.count(0.0):,}/{len(abs_bid):,} ({100*abs_bid.count(0.0)/len(abs_bid):.1f}%)")

    print(f"|mid diff| bps:")
    qv = quantiles(abs_bps, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bps)/len(abs_bps):.4f}")

    print()
    print("top 10 |mid diff| bps:")
    print(f"  {'csv time':<28}  {'|bps|':>7}  {'skew_ms':>8}  {'c_bid':>9}/{'c_ask':<9}  {'a_bid':>9}/{'a_ask':<9}")
    for item in largest:
        ab, ts, cb, ca, ab_, aa, sk = item
        print(f"  {ts:<28}  {ab:>7.3f}  {sk/1e6:>8.0f}  {cb:>9.2f}/{ca:<9.2f}  {ab_:>9.2f}/{aa:<9.2f}")


if __name__ == "__main__":
    main()
