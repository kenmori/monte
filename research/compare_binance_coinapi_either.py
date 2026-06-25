"""Reconcile CoinAPI vs local Binance USDM ETHUSDT avro for 2026-06-22.

For each CoinAPI row, look at the LATEST Binance snapshot with t <= c_t (before)
and the EARLIEST Binance snapshot with t >= c_t (after). The row "reconciles"
if either Binance snapshot has the same best bid AND best ask price as CoinAPI.

For diff reporting, we take the closer of the two Binance candidates by
|mid diff bps| -- i.e., whichever feed was closer to publishing the same update.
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
    out = []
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
    for path in sorted(AVRO_DIR.glob("*.avro")):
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
    n_avro = len(avro_tob)
    print(f"  {n_avro:,} snapshots")

    j = 0  # walking pointer: avro_tob[j] is first snapshot with t > c_t once j is advanced
    matched = 0
    reconciled = 0
    bid_diffs_best: list[float] = []
    ask_diffs_best: list[float] = []
    bps_diffs_best: list[float] = []
    skew_ms_list: list[float] = []
    largest: list[tuple] = []  # (|bps_best|, ts, c_bid, c_ask, before, after, picked, reconciled)

    for c_t, c_bid, c_ask in csv_rows:
        while j < n_avro and avro_tob[j][0] < c_t:
            j += 1
        # j is now the index of the first snapshot with t >= c_t (or n_avro if none).
        before = avro_tob[j - 1] if j > 0 else None
        after = avro_tob[j] if j < n_avro else None
        if before is None and after is None:
            continue
        matched += 1

        def diffs(snap):
            if snap is None:
                return None
            t_s, b, a = snap
            mid_s = (b + a) / 2
            mid_c = (c_bid + c_ask) / 2
            return {
                "t_ns": t_s,
                "bid": b,
                "ask": a,
                "bid_diff": b - c_bid,
                "ask_diff": a - c_ask,
                "bps": (mid_s - mid_c) / mid_c * 10000,
                "skew_ms": (t_s - c_t) / 1e6,
                "exact_match": (b == c_bid and a == c_ask),
            }

        d_before = diffs(before)
        d_after = diffs(after)

        # Did either candidate match exactly?
        is_reconciled = bool(
            (d_before and d_before["exact_match"]) or (d_after and d_after["exact_match"])
        )
        if is_reconciled:
            reconciled += 1

        # Closer candidate by |bps| for diff reporting; if equal, prefer the smaller |skew|.
        candidates = [d for d in (d_before, d_after) if d is not None]
        picked = min(candidates, key=lambda d: (abs(d["bps"]), abs(d["skew_ms"])))
        bid_diffs_best.append(picked["bid_diff"])
        ask_diffs_best.append(picked["ask_diff"])
        bps_diffs_best.append(picked["bps"])
        skew_ms_list.append(picked["skew_ms"])

        item = (
            abs(picked["bps"]),
            datetime.fromtimestamp(c_t / 1e9, tz=timezone.utc).isoformat(timespec="milliseconds"),
            c_bid,
            c_ask,
            d_before,
            d_after,
            picked,
            is_reconciled,
        )
        if len(largest) < 20:
            largest.append(item)
            largest.sort(key=lambda x: x[0], reverse=True)
        elif item[0] > largest[-1][0]:
            largest[-1] = item
            largest.sort(key=lambda x: x[0], reverse=True)

    abs_bid = [abs(x) for x in bid_diffs_best]
    abs_ask = [abs(x) for x in ask_diffs_best]
    abs_bps = [abs(x) for x in bps_diffs_best]
    abs_skew = [abs(x) for x in skew_ms_list]

    qs = [0.5, 0.9, 0.95, 0.99, 0.999, 1.0]

    print()
    print(f"matched {matched:,} / {len(csv_rows):,} CoinAPI rows  "
          f"(reconciled exactly via before-or-after: {reconciled:,} = "
          f"{100 * reconciled / matched:.2f}%)")
    print()

    print(f"|skew ms| (CoinAPI ↔ picked Binance snapshot):")
    qv = quantiles(abs_skew, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.1f}" for q in qs))
    print(f"  mean={sum(abs_skew)/len(abs_skew):.1f}")

    print(f"|best bid diff| USD (closer of before/after):")
    qv = quantiles(abs_bid, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bid)/len(abs_bid):.4f}  zero={abs_bid.count(0.0):,}/{len(abs_bid):,} "
          f"({100*abs_bid.count(0.0)/len(abs_bid):.1f}%)")

    print(f"|best ask diff| USD (closer of before/after):")
    qv = quantiles(abs_ask, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_ask)/len(abs_ask):.4f}  zero={abs_ask.count(0.0):,}/{len(abs_ask):,} "
          f"({100*abs_ask.count(0.0)/len(abs_ask):.1f}%)")

    print(f"|mid diff| bps (closer of before/after):")
    qv = quantiles(abs_bps, qs)
    print("  " + "  ".join(f"p{int(q*1000)/10:g}={qv[q]:.4f}" for q in qs))
    print(f"  mean={sum(abs_bps)/len(abs_bps):.4f}")

    print()
    print("top 20 |mid diff| bps (closer of before/after) -- '*' = reconciled exactly on the other side:")
    print(f"  {'coinapi time':<28}  {'|bps|':>7}  {'pick':<6}  {'skew_ms':>7}  "
          f"{'c_bid':>9}/{'c_ask':<9}  {'before(b/a)':>22}  {'after(b/a)':>22}  rec")
    for ab, ts, cb, ca, db, da, picked, rec in largest:
        which = "BEFORE" if (db is picked) else "AFTER"
        b_str = f"{db['bid']:.2f}/{db['ask']:.2f}" if db else "          --"
        a_str = f"{da['bid']:.2f}/{da['ask']:.2f}" if da else "          --"
        print(f"  {ts:<28}  {ab:>7.3f}  {which:<6}  {picked['skew_ms']:>7.0f}  "
              f"{cb:>9.2f}/{ca:<9.2f}  {b_str:>22}  {a_str:>22}  {'*' if rec else ''}")


if __name__ == "__main__":
    main()
