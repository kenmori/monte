//! One-off diagnostic: scan recorded market data for an instrument over a
//! time window and report trade counts + price distribution.

use algo_mm_core::{InstrumentId, Side};
use algo_mm_market_data::replay::HistoricalMarketDataReader;
use anyhow::Result;
use std::env;
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!(
            "usage: inspect_trades <instrument> <start_ns> <end_ns>"
        );
        std::process::exit(1);
    }
    let instrument = InstrumentId::from(args[1].as_str());
    let start_ns: u64 = args[2].parse()?;
    let end_ns: u64 = args[3].parse()?;
    let reader = HistoricalMarketDataReader::new(Some(PathBuf::from("data")), None)?;
    let packets = reader.load_packets(&instrument, start_ns, end_ns)?;

    let mut books = 0usize;
    let mut trades = 0usize;
    let mut buy_trades = 0usize;
    let mut sell_trades = 0usize;
    let (mut min_buy, mut max_buy) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_sell, mut max_sell) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut total_volume = 0f64;
    let mut sample_count = 0usize;

    for packet in &packets {
        for update in packet.updates() {
            if update.as_book_update().is_some() {
                books += 1;
            }
            if let Some(trade) = update.as_trade_update() {
                trades += 1;
                total_volume += trade.size;
                match trade.side {
                    Side::Buy => {
                        buy_trades += 1;
                        if trade.price < min_buy { min_buy = trade.price; }
                        if trade.price > max_buy { max_buy = trade.price; }
                    }
                    Side::Sell => {
                        sell_trades += 1;
                        if trade.price < min_sell { min_sell = trade.price; }
                        if trade.price > max_sell { max_sell = trade.price; }
                    }
                }
                if sample_count < 5 {
                    let side = if trade.side == Side::Buy { "BUY" } else { "SELL" };
                    println!(
                        "  trade@ts={} {} px={:.4} size={:.4}",
                        trade.timestamp, side, trade.price, trade.size
                    );
                    sample_count += 1;
                }
            }
        }
    }

    println!("{} packets, {} book updates, {} trades", packets.len(), books, trades);
    println!(
        "  BUY  trades: {} (px range [{:.4}, {:.4}])",
        buy_trades, min_buy, max_buy
    );
    println!(
        "  SELL trades: {} (px range [{:.4}, {:.4}])",
        sell_trades, min_sell, max_sell
    );
    println!("  total traded volume: {:.4}", total_volume);
    Ok(())
}
