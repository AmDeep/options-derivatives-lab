use crate::math::require_finite;
use crate::options::{OptionInputs, OptionKind};

pub fn vasicek_zero_coupon_price(
    short_rate: f64,
    mean_reversion: f64,
    long_run_mean: f64,
    rate_volatility: f64,
    maturity: f64,
) -> Result<f64, String> {
    require_finite(
        &[
            short_rate,
            mean_reversion,
            long_run_mean,
            rate_volatility,
            maturity,
        ],
        "Vasicek inputs",
    )?;
    if mean_reversion <= 0.0 || rate_volatility < 0.0 || maturity < 0.0 {
        return Err("mean reversion must be positive; volatility and maturity non-negative".into());
    }
    let a = mean_reversion;
    let sigma = rate_volatility;
    let b = (1.0 - (-a * maturity).exp()) / a;
    let log_a = (long_run_mean - sigma * sigma / (2.0 * a * a)) * (b - maturity)
        - sigma * sigma * b * b / (4.0 * a);
    Ok((log_a - b * short_rate).exp())
}

pub fn hjm_one_factor_drift(
    volatility_at_maturity: f64,
    integrated_volatility: f64,
) -> Result<f64, String> {
    require_finite(
        &[volatility_at_maturity, integrated_volatility],
        "HJM inputs",
    )?;
    Ok(volatility_at_maturity * integrated_volatility)
}

pub fn digital_option_price(
    i: OptionInputs,
    kind: OptionKind,
    cash_payout: f64,
) -> Result<f64, String> {
    require_finite(&[cash_payout], "digital payout")?;
    if cash_payout < 0.0
        || i.spot <= 0.0
        || i.strike <= 0.0
        || i.volatility < 0.0
        || i.maturity < 0.0
    {
        return Err("invalid digital option inputs".into());
    }
    if i.maturity == 0.0 || i.volatility == 0.0 {
        let forward = i.spot * ((i.rate - i.dividend_yield) * i.maturity).exp();
        let exercised = match kind {
            OptionKind::Call => forward > i.strike,
            OptionKind::Put => forward < i.strike,
        };
        return Ok(if exercised {
            cash_payout * (-i.rate * i.maturity).exp()
        } else {
            0.0
        });
    }
    let sigma_root_t = i.volatility * i.maturity.sqrt();
    let d2 = ((i.spot / i.strike).ln()
        + (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * i.maturity)
        / sigma_root_t;
    let probability = match kind {
        OptionKind::Call => crate::math::normal_cdf(d2),
        OptionKind::Put => crate::math::normal_cdf(-d2),
    };
    Ok(cash_payout * (-i.rate * i.maturity).exp() * probability)
}

pub fn margrabe_exchange_option(
    asset_one: f64,
    asset_two: f64,
    dividend_one: f64,
    dividend_two: f64,
    correlation: f64,
    volatility_one: f64,
    volatility_two: f64,
    maturity: f64,
) -> Result<f64, String> {
    require_finite(
        &[
            asset_one,
            asset_two,
            dividend_one,
            dividend_two,
            correlation,
            volatility_one,
            volatility_two,
            maturity,
        ],
        "exchange-option inputs",
    )?;
    if asset_one <= 0.0
        || asset_two <= 0.0
        || volatility_one < 0.0
        || volatility_two < 0.0
        || !(-1.0..=1.0).contains(&correlation)
        || maturity < 0.0
    {
        return Err("invalid exchange-option input range".into());
    }
    let variance = volatility_one * volatility_one + volatility_two * volatility_two
        - 2.0 * correlation * volatility_one * volatility_two;
    let vol = variance.max(0.0).sqrt();
    if maturity == 0.0 || vol == 0.0 {
        return Ok((asset_one * (-dividend_one * maturity).exp()
            - asset_two * (-dividend_two * maturity).exp())
        .max(0.0));
    }
    let vol_root_t = vol * maturity.sqrt();
    let d1 = ((asset_one / asset_two).ln()
        + (dividend_two - dividend_one + 0.5 * vol * vol) * maturity)
        / vol_root_t;
    let d2 = d1 - vol_root_t;
    Ok(
        asset_one * (-dividend_one * maturity).exp() * crate::math::normal_cdf(d1)
            - asset_two * (-dividend_two * maturity).exp() * crate::math::normal_cdf(d2),
    )
}

pub fn heating_degree_day_payoff(
    daily_mean_temperatures: &[f64],
    base_temperature: f64,
    strike_degree_days: f64,
    amount_per_degree_day: f64,
    payout_cap: f64,
) -> Result<f64, String> {
    require_finite(
        &[
            base_temperature,
            strike_degree_days,
            amount_per_degree_day,
            payout_cap,
        ],
        "weather derivative inputs",
    )?;
    require_finite(daily_mean_temperatures, "daily temperatures")?;
    if daily_mean_temperatures.is_empty()
        || strike_degree_days < 0.0
        || amount_per_degree_day < 0.0
        || payout_cap < 0.0
    {
        return Err(
            "temperatures non-empty; strike, unit payout, and cap non-negative required".into(),
        );
    }
    let degree_days: f64 = daily_mean_temperatures
        .iter()
        .map(|t| (base_temperature - t).max(0.0))
        .sum();
    Ok(((degree_days - strike_degree_days).max(0.0) * amount_per_degree_day).min(payout_cap))
}
