use crate::math::require_finite;

pub fn equity_forward_price(
    spot: f64,
    rate: f64,
    dividend_yield: f64,
    maturity: f64,
) -> Result<f64, String> {
    require_finite(&[spot, rate, dividend_yield, maturity], "forward inputs")?;
    if spot <= 0.0 || maturity < 0.0 {
        return Err("spot must be positive and maturity non-negative".into());
    }
    Ok(spot * ((rate - dividend_yield) * maturity).exp())
}

pub fn commodity_forward_price(
    spot: f64,
    rate: f64,
    storage_yield: f64,
    convenience_yield: f64,
    maturity: f64,
) -> Result<f64, String> {
    require_finite(
        &[spot, rate, storage_yield, convenience_yield, maturity],
        "commodity forward inputs",
    )?;
    if spot <= 0.0 || maturity < 0.0 {
        return Err("spot must be positive and maturity non-negative".into());
    }
    Ok(spot * ((rate + storage_yield - convenience_yield) * maturity).exp())
}

pub fn forward_value(
    spot: f64,
    strike: f64,
    rate: f64,
    dividend_yield: f64,
    maturity: f64,
) -> Result<f64, String> {
    require_finite(
        &[spot, strike, rate, dividend_yield, maturity],
        "forward value inputs",
    )?;
    if spot <= 0.0 || strike <= 0.0 || maturity < 0.0 {
        return Err("spot and delivery price must be positive; maturity non-negative".into());
    }
    Ok(spot * (-dividend_yield * maturity).exp() - strike * (-rate * maturity).exp())
}

pub fn bond_price(
    cashflows: &[(f64, f64)],
    continuously_compounded_rate: f64,
) -> Result<f64, String> {
    require_finite(&[continuously_compounded_rate], "bond rate")?;
    let mut value = 0.0;
    for &(time, amount) in cashflows {
        require_finite(&[time, amount], "cashflow")?;
        if time < 0.0 {
            return Err("cashflow times must be non-negative".into());
        }
        value += amount * (-continuously_compounded_rate * time).exp();
    }
    Ok(value)
}

pub fn duration_convexity(
    cashflows: &[(f64, f64)],
    continuously_compounded_rate: f64,
) -> Result<(f64, f64), String> {
    let pv = bond_price(cashflows, continuously_compounded_rate)?;
    if pv <= 0.0 {
        return Err("duration requires positive present value".into());
    }
    let duration = cashflows
        .iter()
        .map(|(time, amount)| time * amount * (-continuously_compounded_rate * time).exp())
        .sum::<f64>()
        / pv;
    let convexity = cashflows
        .iter()
        .map(|(time, amount)| time * time * amount * (-continuously_compounded_rate * time).exp())
        .sum::<f64>()
        / pv;
    Ok((duration, convexity))
}

pub fn par_swap_rate(discount_factors: &[f64], year_fractions: &[f64]) -> Result<f64, String> {
    if discount_factors.is_empty() || discount_factors.len() != year_fractions.len() {
        return Err(
            "discount factors and accrual fractions must have equal non-zero length".into(),
        );
    }
    let last_df = *discount_factors.last().unwrap();
    let mut annuity = 0.0;
    for (&df, &alpha) in discount_factors.iter().zip(year_fractions) {
        require_finite(&[df, alpha], "swap schedule")?;
        if df <= 0.0 || alpha <= 0.0 {
            return Err("discount factors and accrual fractions must be positive".into());
        }
        annuity += df * alpha;
    }
    Ok((1.0 - last_df) / annuity)
}

pub fn payer_swap_npv(
    notional: f64,
    fixed_rate: f64,
    discount_factors: &[f64],
    year_fractions: &[f64],
) -> Result<f64, String> {
    require_finite(&[notional, fixed_rate], "swap inputs")?;
    if notional <= 0.0
        || fixed_rate < 0.0
        || discount_factors.is_empty()
        || discount_factors.len() != year_fractions.len()
    {
        return Err("invalid notional, fixed rate, or schedule".into());
    }
    let annuity: f64 = discount_factors
        .iter()
        .zip(year_fractions)
        .map(|(df, a)| df * a)
        .sum();
    let floating_leg = 1.0 - discount_factors[discount_factors.len() - 1];
    Ok(notional * (floating_leg - fixed_rate * annuity))
}

pub fn minimum_variance_hedge_ratio(covariance: f64, futures_variance: f64) -> Result<f64, String> {
    require_finite(&[covariance, futures_variance], "hedge inputs")?;
    if futures_variance <= 0.0 {
        return Err("futures variance must be positive".into());
    }
    Ok(covariance / futures_variance)
}

pub fn simple_interest_amount(
    notional: f64,
    annual_rate: f64,
    elapsed_days: f64,
    year_basis_days: f64,
) -> Result<f64, String> {
    require_finite(
        &[notional, annual_rate, elapsed_days, year_basis_days],
        "day-count inputs",
    )?;
    if notional < 0.0 || annual_rate < 0.0 || elapsed_days < 0.0 || year_basis_days <= 0.0 {
        return Err(
            "notional, rate, and elapsed days must be non-negative; year basis positive".into(),
        );
    }
    Ok(notional * annual_rate * elapsed_days / year_basis_days)
}

#[derive(Clone, Copy, Debug)]
pub struct MarginResult {
    pub variation_pnl: f64,
    pub ending_balance: f64,
    pub margin_call: f64,
}

pub fn settle_margin(
    initial_balance: f64,
    maintenance_margin: f64,
    initial_futures_price: f64,
    settlement_price: f64,
    contracts: f64,
    contract_multiplier: f64,
) -> Result<MarginResult, String> {
    require_finite(
        &[
            initial_balance,
            maintenance_margin,
            initial_futures_price,
            settlement_price,
            contracts,
            contract_multiplier,
        ],
        "margin inputs",
    )?;
    if initial_balance < 0.0 || maintenance_margin < 0.0 || contract_multiplier <= 0.0 {
        return Err(
            "balances and maintenance margin must be non-negative; multiplier positive".into(),
        );
    }
    let variation_pnl =
        (settlement_price - initial_futures_price) * contracts * contract_multiplier;
    let ending_balance = initial_balance + variation_pnl;
    let margin_call = if ending_balance < maintenance_margin {
        (initial_balance - ending_balance).max(0.0)
    } else {
        0.0
    };
    Ok(MarginResult {
        variation_pnl,
        ending_balance,
        margin_call,
    })
}

pub fn quanto_adjusted_expectation(
    spot: f64,
    foreign_rate: f64,
    dividend_yield: f64,
    asset_volatility: f64,
    fx_volatility: f64,
    correlation: f64,
    maturity: f64,
) -> Result<f64, String> {
    require_finite(
        &[
            spot,
            foreign_rate,
            dividend_yield,
            asset_volatility,
            fx_volatility,
            correlation,
            maturity,
        ],
        "quanto inputs",
    )?;
    if spot <= 0.0
        || asset_volatility < 0.0
        || fx_volatility < 0.0
        || !(-1.0..=1.0).contains(&correlation)
        || maturity < 0.0
    {
        return Err("invalid quanto input range".into());
    }
    // Convention: FX is domestic currency per foreign currency unit; payoff
    // uses a fixed conversion rate. This returns the adjusted foreign-asset
    // expectation factor, not a complete trade valuation.
    let adjusted_drift =
        foreign_rate - dividend_yield - correlation * asset_volatility * fx_volatility;
    Ok(spot * (adjusted_drift * maturity).exp())
}
