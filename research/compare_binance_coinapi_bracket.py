"""Flag CoinAPI ETHUSDT rows whose best bid or ask is NOT within the bracket
[min, max] of the bracketing Binance USDM snapshots (the latest before and the
earliest after the CoinAPI timestamp). Show the count and the worst offenders.

Rows where either bracket side is missing (first/last CoinAPI rows of the day
with no Binance snapshot on the relevant side) are reported separately and
excluded from the exception count.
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


def main() -> None:
    print("loading CoinAPI CSV ...")
    csv_rows = load_csv_rows()
    print(f"  {len(csv_rows):,} rows")

    print("loading Binance snapshots ...")
    avro_tob: list[tuple[int, float, float]] = list(iter_avro_top_of_book())
    avro_tob.sort(key=lambda r: r[0])
    n_avro = len(avro_tob)
    print(f"  {n_avro:,} snapshots")

    j = 0
    matched = 0
    no_bracket = 0
    in_bracket = 0
    exceptions = []  # full info for sorting later
    bid_only_exc = 0
    ask_only_exc = 0
    both_exc = 0

    for c_t, c_bid, c_ask in csv_rows:
        while j < n_avro and avro_tob[j][0] < c_t:
            j += 1
        before = avro_tob[j - 1] if j > 0 else None
        after = avro_tob[j] if j < n_avro else None
        if before is None or after is None:
            no_bracket += 1
            continue
        matched += 1

        bt, bb, ba = before
        at, ab_, aa = after
        bid_lo, bid_hi = (bb, ab_) if bb <= ab_ else (ab_, bb)
        ask_lo, ask_hi = (ba, aa) if ba <= aa else (aa, ba)

        bid_in = bid_lo <= c_bid <= bid_hi
        ask_in = ask_lo <= c_ask <= ask_hi

        if bid_in and ask_in:
            in_bracket += 1
            continue

        # exception
        out_bid_usd = 0.0 if bid_in else (bid_lo - c_bid if c_bid < bid_lo else c_bid - bid_hi)
        out_ask_usd = 0.0 if ask_in else (ask_lo - c_ask if c_ask < ask_lo else c_ask - ask_hi)
        mid_c = (c_bid + c_ask) / 2
        out_bid_bps = out_bid_usd / mid_c * 10000
        out_ask_bps = out_ask_usd / mid_c * 10000
        worst_bps = max(out_bid_bps, out_ask_bps)

        if not bid_in and not ask_in:
            both_exc += 1
        elif not bid_in:
            bid_only_exc += 1
        else:
            ask_only_exc += 1

        exceptions.append({
            "c_t": c_t,
            "c_bid": c_bid,
            "c_ask": c_ask,
            "before": (bt, bb, ba),
            "after": (at, ab_, aa),
            "bid_in": bid_in,
            "ask_in": ask_in,
            "out_bid_usd": out_bid_usd,
            "out_ask_usd": out_ask_usd,
            "out_bid_bps": out_bid_bps,
            "out_ask_bps": out_ask_bps,
            "worst_bps": worst_bps,
        })

    print()
    print(f"CoinAPI rows with both bracket sides available: {matched:,}")
    print(f"  {no_bracket:,} rows missing one or both bracket sides (excluded)")
    print(f"  in-bracket (both bid and ask): {in_bracket:,} "
          f"({100*in_bracket/matched:.2f}%)")
    print(f"  exceptions (bid out, ask out, or both): {len(exceptions):,} "
          f"({100*len(exceptions)/matched:.2f}%)")
    print(f"     bid only out:  {bid_only_exc:,}")
    print(f"     ask only out:  {ask_only_exc:,}")
    print(f"     both out:      {both_exc:,}")

    exceptions.sort(key=lambda e: e["worst_bps"], reverse=True)
    top = exceptions[:25]
    print()
    print(f"top {len(top)} exceptions by max(out_bid_bps, out_ask_bps):")
    header = (f"  {'coinapi time':<28}  {'worst_bps':>9}  "
              f"{'out_bid_$':>9}  {'out_ask_$':>9}  side  "
              f"{'c_bid':>9}/{'c_ask':<9}  {'before_b/a':>22}  {'after_b/a':>22}")
    print(header)
    for e in top:
        ts = datetime.fromtimestamp(e['c_t']/1e9, tz=timezone.utc).isoformat(timespec="milliseconds")
        bt, bb, ba = e["before"]
        at, ab_, aa = e["after"]
        side = "BOTH" if (not e["bid_in"] and not e["ask_in"]) else ("BID" if not e["bid_in"] else "ASK")
        b_str = f"{bb:.2f}/{ba:.2f}"
        a_str = f"{ab_:.2f}/{aa:.2f}"
        print(f"  {ts:<28}  {e['worst_bps']:>9.3f}  "
              f"{e['out_bid_usd']:>9.4f}  {e['out_ask_usd']:>9.4f}  {side:<4}  "
              f"{e['c_bid']:>9.2f}/{e['c_ask']:<9.2f}  {b_str:>22}  {a_str:>22}")


if __name__ == "__main__":
    main()
