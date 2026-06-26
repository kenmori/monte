from __future__ import annotations

import contextlib
import io
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest

from algo_trading.market_data.backfill import (
    BackfillRequest,
    build_backfill_plan,
    execute_backfill_plan,
    main,
)


class MarketDataBackfillTests(unittest.TestCase):
    def test_requires_explicit_warmup_source(self) -> None:
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            request = BackfillRequest(
                exchange="kuru",
                write_start_ns=100,
                write_end_ns=200,
                market_data_root=root / "market_data",
                staging_root=root / "staging",
                repo_root=Path("."),
                end_block=20,
            )

            with self.assertRaisesRegex(ValueError, "seed-checkpoint or --replay-start-block"):
                build_backfill_plan(request)

    def test_kuru_plan_uses_shared_backfill_shape_with_exchange_env(self) -> None:
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            request = BackfillRequest(
                exchange="kuru",
                write_start_ns=100,
                write_end_ns=200,
                market_data_root=root / "market_data",
                staging_root=root / "staging",
                repo_root=Path("/repo"),
                binary_dir=Path("/repo/target/release"),
                replay_start_block=10,
                end_block=20,
                avro_codec="null",
                skip_catalog=True,
            )

            plan = build_backfill_plan(request)

            self.assertEqual(
                plan.writer_command,
                ("/repo/target/release/kuru_historical_market_data_writer",),
            )
            self.assertEqual(
                plan.finalize_command,
                (
                    "/repo/target/release/finalize_market_data_files",
                    "--root",
                    str(plan.staging_market_data_root),
                    "--apply",
                ),
            )
            self.assertEqual(plan.writer_env["MARKET_DATA_ROOT"], str(plan.staging_market_data_root))
            self.assertEqual(plan.writer_env["KURU_MARKET_DATA_CONFIG"], "/repo/crates/market_data/config/kuru-market-data.json")
            self.assertEqual(plan.writer_env["MARKET_DATA_CONFIG"], plan.writer_env["KURU_MARKET_DATA_CONFIG"])
            self.assertEqual(plan.writer_env["START_BLOCK"], "10")
            self.assertEqual(plan.writer_env["END_BLOCK"], "20")
            self.assertNotIn("FOLLOW", plan.writer_env)
            self.assertEqual(plan.writer_env["AVRO_CODEC"], "null")

    def test_perpl_plan_uses_same_backfill_shape(self) -> None:
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            request = BackfillRequest(
                exchange="perpl",
                write_start_ns=100,
                write_end_ns=200,
                market_data_root=root / "market_data",
                staging_root=root / "staging",
                repo_root=Path("/repo"),
                replay_start_block=10,
                end_block=20,
                skip_catalog=True,
            )

            plan = build_backfill_plan(request)

            self.assertEqual(
                plan.writer_command,
                (
                    "cargo",
                    "run",
                    "-q",
                    "-p",
                    "algo-mm-market-data-backfill",
                    "--bin",
                    "perpl_backfill",
                ),
            )
            self.assertEqual(plan.writer_env["PERPL_MARKET_DATA_CONFIG"], "/repo/crates/market_data/config/perpl-market-data.json")
            self.assertNotIn("FOLLOW", plan.writer_env)

    def test_lighter_plan_uses_time_range_backfill_shape(self) -> None:
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            request = BackfillRequest(
                exchange="lighter",
                write_start_ns=100,
                write_end_ns=200,
                market_data_root=root / "market_data",
                staging_root=root / "staging",
                repo_root=Path("/repo"),
                binary_dir=Path("/repo/target/release"),
                avro_codec="null",
                skip_catalog=True,
            )

            plan = build_backfill_plan(request)

            # Lighter shares the writer/finalize command and staging shape with
            # the chain-log sources, so promotion, finalize, and catalog steps
            # treat its output identically.
            self.assertEqual(
                plan.writer_command,
                ("/repo/target/release/lighter_market_data_writer",),
            )
            self.assertEqual(
                plan.finalize_command,
                (
                    "/repo/target/release/finalize_market_data_files",
                    "--root",
                    str(plan.staging_market_data_root),
                    "--apply",
                ),
            )
            self.assertEqual(plan.writer_env["MARKET_DATA_ROOT"], str(plan.staging_market_data_root))
            self.assertEqual(
                plan.writer_env["LIGHTER_MARKET_DATA_CONFIG"],
                "/repo/crates/historical_data/config/lighter-market-data.json",
            )
            self.assertEqual(
                plan.writer_env["MARKET_DATA_CONFIG"],
                plan.writer_env["LIGHTER_MARKET_DATA_CONFIG"],
            )
            self.assertEqual(plan.writer_env["AVRO_CODEC"], "null")

            # Unlike Kuru/Perpl, Lighter backfills a wall-clock window from REST,
            # so it carries the write window and no RPC block range.
            self.assertEqual(plan.writer_env["WRITE_START_NS"], "100")
            self.assertEqual(plan.writer_env["WRITE_END_NS"], "200")
            self.assertNotIn("START_BLOCK", plan.writer_env)
            self.assertNotIn("END_BLOCK", plan.writer_env)
            self.assertNotIn("CONFIRMATIONS", plan.writer_env)
            self.assertIsNone(plan.replay_start_block)
            self.assertIsNone(plan.end_block)

    def test_lighter_plan_does_not_require_warmup_source(self) -> None:
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            request = BackfillRequest(
                exchange="lighter",
                write_start_ns=100,
                write_end_ns=200,
                market_data_root=root / "market_data",
                staging_root=root / "staging",
                repo_root=Path("/repo"),
                skip_catalog=True,
            )

            # No --seed-checkpoint / --replay-start-block, and no RPC client:
            # an API time-range backfill must plan without block warmup.
            plan = build_backfill_plan(request)
            self.assertIsNone(plan.end_block)

    def test_execute_promotes_closed_segments_from_staging(self) -> None:
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            request = BackfillRequest(
                exchange="kuru",
                write_start_ns=100,
                write_end_ns=200,
                market_data_root=root / "market_data",
                staging_root=root / "staging",
                repo_root=Path("."),
                replay_start_block=10,
                end_block=20,
                skip_catalog=True,
            )
            plan = build_backfill_plan(request)

            def fake_runner(argv: list[str]) -> subprocess.CompletedProcess[str]:
                if "kuru_historical_market_data_writer" in argv:
                    path = (
                        plan.staging_market_data_root
                        / "kuru"
                        / "incremental"
                        / "addr"
                        / "2026"
                        / "06"
                        / "20"
                        / "100_150.avro"
                    )
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(b"closed")
                return subprocess.CompletedProcess(argv, 0, "", "")

            result = execute_backfill_plan(plan, runner=fake_runner)

            target = (
                root
                / "market_data"
                / "kuru"
                / "incremental"
                / "addr"
                / "2026"
                / "06"
                / "20"
                / "100_150.avro"
            )
            self.assertEqual(target.read_bytes(), b"closed")
            self.assertEqual(result.promotion.copied, (str(target),))
            self.assertEqual(result.finalizer.returncode, 0)

    def test_cli_plan_outputs_json(self) -> None:
        with TemporaryDirectory() as tmp:
            stdout = io.StringIO()
            with contextlib.redirect_stdout(stdout):
                rc = main(
                    [
                        "plan",
                        "--exchange",
                        "perpl",
                        "--start",
                        "2026-06-20T00:00:00Z",
                        "--end",
                        "2026-06-20T00:01:00Z",
                        "--market-data-root",
                        str(Path(tmp) / "market_data"),
                        "--replay-start-block",
                        "100",
                        "--end-block",
                        "200",
                    ]
                )

            self.assertEqual(rc, 0)
            payload = json.loads(stdout.getvalue())
            self.assertEqual(payload["exchange"], "perpl")
            self.assertEqual(payload["replay_start_block"], 100)
            self.assertEqual(payload["end_block"], 200)


if __name__ == "__main__":
    unittest.main()
