use derivatives_lab::{
    advanced, binomial, credit, market, monte_carlo,
    options::{self, OptionInputs, OptionKind},
    risk,
};

fn main() -> Result<(), String> {
    let inputs = OptionInputs {
        spot: 100.0,
        strike: 100.0,
        rate: 0.05,
        dividend_yield: 0.02,
        volatility: 0.20,
        maturity: 1.0,
    };
    let call = options::black_scholes(inputs, OptionKind::Call)?;
    let put = options::black_scholes(inputs, OptionKind::Put)?;
    let greeks = options::black_scholes_greeks(inputs, OptionKind::Call)?;
    let tree_put = binomial::price(inputs, OptionKind::Put, 400, true)?;
    let mc = monte_carlo::european_call(inputs, 40_000, 0x5eed)?;
    let forward = market::equity_forward_price(100.0, 0.05, 0.02, 1.0)?;
    let discounts: Vec<f64> = (1..=5).map(|year| (-0.04 * year as f64).exp()).collect();
    let accruals = vec![1.0; 5];
    let swap_rate = market::par_swap_rate(&discounts, &accruals)?;
    let cds_bp = credit::flat_cds_spread(0.02, 0.40)? * 10_000.0;
    let vasicek_bond = advanced::vasicek_zero_coupon_price(0.03, 0.15, 0.04, 0.01, 5.0)?;
    let digital_call = advanced::digital_option_price(inputs, OptionKind::Call, 1.0)?;
    let exchange_option =
        advanced::margrabe_exchange_option(100.0, 95.0, 0.02, 0.01, 0.3, 0.20, 0.25, 1.0)?;
    let heating_degree_day_payout =
        advanced::heating_degree_day_payoff(&[5.0, 0.0, -2.0], 18.0, 10.0, 100.0, 5000.0)?;
    let day_count_interest = market::simple_interest_amount(100_000.0, 0.06, 30.0, 360.0)?;
    let losses: Vec<f64> = (1..=20).map(|n| n as f64 / 100.0).collect();
    let (var95, es95) = risk::historical_var_es(&losses, 0.95)?;

    println!("metric,value");
    println!("black_scholes_call,{call:.10}");
    println!("black_scholes_put,{put:.10}");
    println!("call_delta,{:.10}", greeks.delta);
    println!("call_gamma,{:.10}", greeks.gamma);
    println!("call_vega,{:.10}", greeks.vega);
    println!("american_put_crr_400,{tree_put:.10}");
    println!("equity_forward_1y,{forward:.10}");
    println!("par_swap_rate_5y,{swap_rate:.10}");
    println!("flat_hazard_cds_spread_bp,{cds_bp:.10}");
    println!("vasicek_5y_zero_coupon,{vasicek_bond:.10}");
    println!(
        "hjm_one_factor_drift,{:.10}",
        advanced::hjm_one_factor_drift(0.01, 0.04)?
    );
    println!("digital_call_cash_1,{digital_call:.10}");
    println!("margrabe_exchange_option,{exchange_option:.10}");
    println!("synthetic_heating_degree_day_payout,{heating_degree_day_payout:.10}");
    println!("synthetic_30_360_interest,{day_count_interest:.10}");
    println!("synthetic_historical_var95,{var95:.10}");
    println!("synthetic_historical_es95,{es95:.10}");
    println!("mc_call_80k_paths,{:.10}", mc.price);
    println!("mc_call_standard_error,{:.10}", mc.standard_error);
    Ok(())
}
