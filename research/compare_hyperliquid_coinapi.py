"""Compare local Hyperliquid ETH avro against CoinAPI 1s top-20 CSV for 2026-06-22.

Joins each CoinAPI row to the nearest avro top-of-book update (either L2Book or Bbo
event), the same way the Binance comparison does.
"""

from __future__ import annotations

import csv
from datetime import datetime, timezone
from pathlib import Path

import fastavro

AVRO_DIR = Path("/Users/kevinz/gm/algo-trading/data/hyperliquid/events/ETH/2026/06/22")
COINAPI_CSV = Path(
    "/Users/kevinz/gm/kuru-vault-strategy/market_data/HYPERLIQUID_PERP_ETH_USDC_20260622.csv"
)
DAY_START_NS = 1782086400 * 1_000_000_000
DAY_END_NS = 1782172800 * 1_000_000_000
CSV_LEVELS = 20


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


def load_csv_top_of_book() -> list[tuple[int, float, float]]:
    out: list[tuple[int, float, float]] = []
    with COINAPI_CSV.open(newline="") as fh:
        reader = csv.DictReader(fh)
        for row in reader:
            t_ns = parse_iso_ns(row["time_exchange"])
            best_ask = float(row["ask0"]) if row.get("ask0") else None
            best_bid = float(row["bid0"]) if row.get("bid0") else None
            if best_ask is None or best_bid is None:
                continue
            out.append((t_ns, best_ask, best_bid))
    out.sort(key=lambda r: r[0])
    return out


def iter_avro_tob():
    """Yield (timestamp_ns, best_ask, best_bid) from L2Book and Bbo events."""
    files = sorted(AVRO_DIR.glob("*.avro"))
    for path in files:
        with path.open("rb") as fh:
            reader = fastavro.reader(fh)
            for rec in reader:
                kind = rec.get("eventType")
                payload = rec["payload"]
                ts = rec["timestampNs"]
                if kind == "L2Book":
                    asks = payload.get("asks") or []
                    bids = payload.get("bids") or []
                    if not asks or not bids:
                        continue
                    best_ask = min(lvl["price"] for lvl in asks)
                    best_bid = max(lvl["price"] for lvl in bids)
                    yield ts, best_ask, best_bid
                elif kind == "Bbo":
                    ask_lvl = payload.get("ask")
                    bid_lvl = payload.get("bid")
                    if not ask_lvl or not bid_lvl:
                        continue
                    yield ts, ask_lvl["price"], bid_lvl["price"]
                # Trade: skip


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
    csv_rows = load_csv_top_of_book()
    print(f"  {len(csv_rows)} rows, span {csv_rows[0][0]}..{csv_rows[-1][0]}")

    print("loading avro top-of-book events (L2Book + Bbo) ...")
    avro_tob: list[tuple[int, float, float]] = list(iter_avro_tob())
    avro_tob.sort(key=lambda r: r[0])
    print(f"  {len(avro_tob)} tob updates, span {avro_tob[0][0]}..{avro_tob[-1][0]}")

    ask_diffs: list[float] = []
    bid_diffs: list[float] = []
    bps_diffs: list[float] = []
    skew_ns_list: list[int] = []
    largest: list[tuple[float, str, float, float, float, float, int]] = []
    j = 0
    n_avro = len(avro_tob)
    matched = 0
    for c_t, c_best_ask, c_best_bid in csv_rows:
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

        item = (
            abs(bps),
            datetime.fromtimestamp(c_t / 1e9, tz=timezone.utc).isoformat(timespec="milliseconds"),
            c_best_bid,
            c_best_ask,
            a_best_bid,
            a_best_ask,
            a_t - c_t,
        )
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
    print(f"matched {matched:,} CoinAPI rows to their nearest avro top-of-book update")
    print()

    qs = [0.5, 0.9, 0.95, 0.99, 0.999, 1.0]
    print("|skew| ms (CoinAPI <-> nearest avro):")
    qv = quantiles(abs_skew_ms, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.2f}" for q in qs))

    print("|best ask diff| USD:")
    qv = quantiles(abs_ask, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_ask)/len(abs_ask):.4f}  zero-matches={abs_ask.count(0.0):,}/{len(abs_ask):,} ({100*abs_ask.count(0.0)/len(abs_ask):.1f}%)")

    print("|best bid diff| USD:")
    qv = quantiles(abs_bid, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bid)/len(abs_bid):.4f}  zero-matches={abs_bid.count(0.0):,}/{len(abs_bid):,} ({100*abs_bid.count(0.0)/len(abs_bid):.1f}%)")

    print("|mid diff| bps:")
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
