use rand::Rng;
use std::error::Error;

struct MarketTick {
    price_mid: f64,
    price_ask: f64,
    volume: i64,
}

struct StrategyResult {
    total_cost: f64,
    total_shares: i64,
}

impl StrategyResult {
    fn new() -> Self { StrategyResult { total_cost: 0.0, total_shares: 0 } }
    fn vwap(&self) -> f64 {
        if self.total_shares == 0 { 0.0 } else { self.total_cost / self.total_shares as f64 }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut rng = rand::rng();
    let total_minutes = 300;

    let mut market_data = Vec::new();
    let mut current_price = 1000.0;
    let mut current_vol_trend = 1000.0;

    // 過去統計（予測カーブ）: U字型を想定
    let historical_curve: Vec<f64> = (0..total_minutes).map(|t| {
        let x = (t as f64 - 150.0) / 100.0;
        (x.powi(2) + 1.0) * 1000.0
    }).collect();
    let total_hist_vol: f64 = historical_curve.iter().sum();

    for t in 0..total_minutes {
        current_price += rng.random_range(-1.0..1.0);
        
        let volatility_shock = if t > 200 { 1.05 } else { 1.0 };
        current_vol_trend = current_vol_trend * rng.random_range(0.9..1.1) * volatility_shock;
        
        let actual_vol_f64 = if t > 200 {
            historical_curve[t] * 0.2 + current_vol_trend * 3.0
        } else {
            historical_curve[t] * rng.random_range(0.8..1.2)
        };

        let volume = actual_vol_f64 as i64;

        market_data.push(MarketTick {
            price_mid: current_price,
            price_ask: current_price + 0.5, 
            volume,
        });
    }

    let sum_pv: f64 = market_data.iter().map(|t| t.price_mid * t.volume as f64).sum();
    let sum_v: i64 = market_data.iter().map(|t| t.volume).sum();
    let benchmark_vwap = sum_pv / sum_v as f64;
    let round_lot = 100; // 100株単位でしか注文できない
    let target_shares = (sum_v as f64 * 0.05) as i64; // 市場の5%を買いたい
    
    let mut res_vwap = StrategyResult::new();
    let mut res_pov = StrategyResult::new();

    let hist_ratios: Vec<f64> = historical_curve.iter().map(|v| v / total_hist_vol).collect();

    for t in 0..total_minutes {
        let tick = &market_data[t];

        let ideal_qty = target_shares as f64 * hist_ratios[t];
        let order_qty = (ideal_qty / round_lot as f64).round() as i64 * round_lot;
        
        if order_qty > 0 {
            res_vwap.total_shares += order_qty;
            res_vwap.total_cost += order_qty as f64 * tick.price_ask;
        }

        let ideal_qty_pov = tick.volume as f64 * 0.05;
        let order_qty_pov = (ideal_qty_pov / round_lot as f64).round() as i64 * round_lot;

        if order_qty_pov > 0 {
            res_pov.total_shares += order_qty_pov;
            res_pov.total_cost += order_qty_pov as f64 * tick.price_ask;
        }
    }

    println!("Benchmark (Mid VWAP): {:.2}", benchmark_vwap);
    println!("--------------------------------------------------");
    println!("VWAP Strategy (Predictive)");
    println!("  Avg Price: {:.2}", res_vwap.vwap());
    println!("  Diff:      {:.2}", res_vwap.vwap() - benchmark_vwap);
    println!("--------------------------------------------------");
    println!("POV Strategy (Adaptive)");
    println!("  Avg Price: {:.2}", res_pov.vwap());
    println!("  Diff:      {:.2}", res_pov.vwap() - benchmark_vwap);
    println!("--------------------------------------------------");
    
    Ok(())
}