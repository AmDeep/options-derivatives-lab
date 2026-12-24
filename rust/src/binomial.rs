use crate::options::{payoff, OptionInputs, OptionKind};

pub fn price(
    i: OptionInputs,
    kind: OptionKind,
    steps: usize,
    american: bool,
) -> Result<f64, String> {
    if steps == 0 || i.maturity < 0.0 || i.spot <= 0.0 || i.strike <= 0.0 || i.volatility < 0.0 {
        return Err("steps must be positive; market inputs must be valid".into());
    }
    if i.maturity == 0.0 || i.volatility == 0.0 {
        return Ok(crate::options::black_scholes(i, kind)?);
    }
    let dt = i.maturity / steps as f64;
    let up = (i.volatility * dt.sqrt()).exp();
    let down = 1.0 / up;
    let growth = ((i.rate - i.dividend_yield) * dt).exp();
    let probability = (growth - down) / (up - down);
    if !(0.0..=1.0).contains(&probability) {
        return Err(
            "CRR risk-neutral probability is outside [0, 1]; increase steps or check inputs".into(),
        );
    }
    let discount = (-i.rate * dt).exp();
    let mut values = vec![0.0; steps + 1];
    for up_moves in 0..=steps {
        let spot = i.spot * up.powi(up_moves as i32) * down.powi((steps - up_moves) as i32);
        values[up_moves] = payoff(kind, spot, i.strike)?;
    }
    for level in (0..steps).rev() {
        for up_moves in 0..=level {
            let continuation = discount
                * (probability * values[up_moves + 1] + (1.0 - probability) * values[up_moves]);
            if american {
                let spot = i.spot * up.powi(up_moves as i32) * down.powi((level - up_moves) as i32);
                values[up_moves] = continuation.max(payoff(kind, spot, i.strike)?);
            } else {
                values[up_moves] = continuation;
            }
        }
    }
    Ok(values[0])
}
