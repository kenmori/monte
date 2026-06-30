// Phase 3b stub binary. Mirrors the other `*_market_data_writer` binaries in
// shape; the underlying `algo_mm_market_data::kuru_vault::run_from_env` is
// itself a stub that bails until alloy / keccak deps are available. See the
// module-level docs on `algo_mm_market_data::kuru_vault` for what's needed
// to finish the live-capture path.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    algo_mm_market_data::kuru_vault::run_from_env().await
}
