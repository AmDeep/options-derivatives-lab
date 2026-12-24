use crate::math::{normal_cdf, normal_pdf, require_finite};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
    Call,
    Put,
}

#[derive(Clone, Copy, Debug)]
pub struct OptionInputs {
    pub spot: f64,
    pub strike: f64,
    pub rate: f64,
    pub dividend_yield: f64,
    pub volatility: f64,
    pub maturity: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Greeks {
    pub delta: f64,
    pub gamma: f64,
    pub vega: f64,
    pub theta: f64,
    pub rho: f64,
}

fn validate(i: OptionInputs) -> Result<(), String> {
    require_finite(
        &[
            i.spot,
            i.strike,
            i.rate,
            i.dividend_yield,
            i.volatility,
            i.maturity,
        ],
        "option inputs",
    )?;
    if i.spot <= 0.0 || i.strike <= 0.0 || i.volatility < 0.0 || i.maturity < 0.0 {
        return Err(
            "spot and strike must be positive; volatility and maturity non-negative".into(),
        );
    }
    Ok(())
}

fn discounted_intrinsic(i: OptionInputs, kind: OptionKind) -> f64 {
    let forward = i.spot * ((i.rate - i.dividend_yield) * i.maturity).exp();
    let payoff = match kind {
        OptionKind::Call => (forward - i.strike).max(0.0),
        OptionKind::Put => (i.strike - forward).max(0.0),
    };
    (-i.rate * i.maturity).exp() * payoff
}

pub fn black_scholes(i: OptionInputs, kind: OptionKind) -> Result<f64, String> {
    validate(i)?;
    if i.maturity == 0.0 || i.volatility == 0.0 {
        return Ok(discounted_intrinsic(i, kind));
    }
    let root_t = i.maturity.sqrt();
    let sigma_root_t = i.volatility * root_t;
    let d1 = ((i.spot / i.strike).ln()
        + (i.rate - i.dividend_yield + 0.5 * i.volatility * i.volatility) * i.maturity)
        / sigma_root_t;
    let d2 = d1 - sigma_root_t;
    let spot_pv = i.spot * (-i.dividend_yield * i.maturity).exp();
    let strike_pv = i.strike * (-i.rate * i.maturity).exp();
    Ok(match kind {
        OptionKind::Call => spot_pv * normal_cdf(d1) - strike_pv * normal_cdf(d2),
        OptionKind::Put => strike_pv * normal_cdf(-d2) - spot_pv * normal_cdf(-d1),
    })
}

pub fn black_scholes_greeks(i: OptionInputs, kind: OptionKind) -> Result<Greeks, String> {
    validate(i)?;
    if i.maturity == 0.0 || i.volatility == 0.0 {
        return Err("Greeks are undefined at zero maturity or zero volatility".into());
    }
    let root_t = i.maturity.sqrt();
    let sigma_root_t = i.volatility * root_t;
    let d1 = ((i.spot / i.strike).ln()
        + (i.rate - i.dividend_yield + 0.5 * i.volatility * i.volatility) * i.maturity)
        / sigma_root_t;
    let d2 = d1 - sigma_root_t;
    let spot_discount = (-i.dividend_yield * i.maturity).exp();
    let strike_discount = (-i.rate * i.maturity).exp();
    let density = normal_pdf(d1);
    let (delta, theta, rho) = match kind {
        OptionKind::Call => (
            spot_discount * normal_cdf(d1),
            -i.spot * spot_discount * density * i.volatility / (2.0 * root_t)
                - i.rate * i.strike * strike_discount * normal_cdf(d2)
                + i.dividend_yield * i.spot * spot_discount * normal_cdf(d1),
            i.strike * i.maturity * strike_discount * normal_cdf(d2),
        ),
        OptionKind::Put => (
            spot_discount * (normal_cdf(d1) - 1.0),
            -i.spot * spot_discount * density * i.volatility / (2.0 * root_t)
                + i.rate * i.strike * strike_discount * normal_cdf(-d2)
                - i.dividend_yield * i.spot * spot_discount * normal_cdf(-d1),
            -i.strike * i.maturity * strike_discount * normal_cdf(-d2),
        ),
    };
    Ok(Greeks {
        delta,
        gamma: spot_discount * density / (i.spot * sigma_root_t),
        vega: i.spot * spot_discount * density * root_t,
        theta,
        rho,
    })
}

pub fn black76(
    forward: f64,
    strike: f64,
    rate: f64,
    volatility: f64,
    maturity: f64,
    kind: OptionKind,
) -> Result<f64, String> {
    require_finite(
        &[forward, strike, rate, volatility, maturity],
        "Black-76 inputs",
    )?;
    if forward <= 0.0 || strike <= 0.0 || volatility < 0.0 || maturity < 0.0 {
        return Err(
            "forward and strike must be positive; volatility and maturity non-negative".into(),
        );
    }
    let discount = (-rate * maturity).exp();
    if maturity == 0.0 || volatility == 0.0 {
        let payoff = match kind {
            OptionKind::Call => (forward - strike).max(0.0),
            OptionKind::Put => (strike - forward).max(0.0),
        };
        return Ok(discount * payoff);
    }
    let sigma_root_t = volatility * maturity.sqrt();
    let d1 = ((forward / strike).ln() + 0.5 * volatility * volatility * maturity) / sigma_root_t;
    let d2 = d1 - sigma_root_t;
    Ok(match kind {
        OptionKind::Call => discount * (forward * normal_cdf(d1) - strike * normal_cdf(d2)),
        OptionKind::Put => discount * (strike * normal_cdf(-d2) - forward * normal_cdf(-d1)),
    })
}

pub fn implied_volatility(
    i: OptionInputs,
    kind: OptionKind,
    target_price: f64,
) -> Result<f64, String> {
    validate(i)?;
    require_finite(&[target_price], "target price")?;
    if target_price < 0.0 || i.maturity == 0.0 {
        return Err("target price must be non-negative and maturity positive".into());
    }
    let mut low = 1e-8;
    let mut high = 5.0;
    let low_price = black_scholes(
        OptionInputs {
            volatility: low,
            ..i
        },
        kind,
    )?;
    let high_price = black_scholes(
        OptionInputs {
            volatility: high,
            ..i
        },
        kind,
    )?;
    if target_price < low_price - 1e-10 || target_price > high_price + 1e-10 {
        return Err("target price is outside the supported implied-volatility bracket".into());
    }
    for _ in 0..100 {
        let mid = 0.5 * (low + high);
        let price = black_scholes(
            OptionInputs {
                volatility: mid,
                ..i
            },
            kind,
        )?;
        if price < target_price {
            low = mid;
        } else {
            high = mid;
        }
    }
    Ok(0.5 * (low + high))
}

pub fn payoff(kind: OptionKind, spot_at_expiry: f64, strike: f64) -> Result<f64, String> {
    require_finite(&[spot_at_expiry, strike], "payoff inputs")?;
    if spot_at_expiry < 0.0 || strike < 0.0 {
        return Err("spot and strike must be non-negative".into());
    }
    Ok(match kind {
        OptionKind::Call => (spot_at_expiry - strike).max(0.0),
        OptionKind::Put => (strike - spot_at_expiry).max(0.0),
    })
}
