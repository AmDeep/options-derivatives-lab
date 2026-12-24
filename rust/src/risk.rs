use crate::math::require_finite;

pub fn historical_var_es(losses: &[f64], confidence: f64) -> Result<(f64, f64), String> {
    require_finite(losses, "losses")?;
    require_finite(&[confidence], "confidence")?;
    if losses.is_empty() || !(0.0..1.0).contains(&confidence) {
        return Err("losses must be non-empty and confidence must be in (0, 1)".into());
    }
    let mut sorted = losses.to_vec();
    sorted.sort_by(f64::total_cmp);
    let index = ((confidence * sorted.len() as f64).ceil() as usize)
        .saturating_sub(1)
        .min(sorted.len() - 1);
    let var = sorted[index];
    let tail = &sorted[index..];
    let es = tail.iter().sum::<f64>() / tail.len() as f64;
    Ok((var, es))
}

pub fn ewma_variance(returns: &[f64], decay: f64) -> Result<f64, String> {
    require_finite(returns, "returns")?;
    require_finite(&[decay], "EWMA decay")?;
    if returns.is_empty() || !(0.0..1.0).contains(&decay) {
        return Err("returns must be non-empty and decay must be in (0, 1)".into());
    }
    let mut variance = returns[0] * returns[0];
    for &r in &returns[1..] {
        variance = decay * variance + (1.0 - decay) * r * r;
    }
    Ok(variance)
}

pub fn garch_next_variance(
    omega: f64,
    alpha: f64,
    beta: f64,
    last_variance: f64,
    last_return: f64,
) -> Result<f64, String> {
    require_finite(
        &[omega, alpha, beta, last_variance, last_return],
        "GARCH inputs",
    )?;
    if omega < 0.0 || alpha < 0.0 || beta < 0.0 || alpha + beta >= 1.0 || last_variance < 0.0 {
        return Err("GARCH requires non-negative parameters and alpha + beta < 1".into());
    }
    Ok(omega + alpha * last_return * last_return + beta * last_variance)
}

pub fn delta_gamma_pnl(delta: f64, gamma: f64, spot_change: f64) -> Result<f64, String> {
    require_finite(&[delta, gamma, spot_change], "scenario inputs")?;
    Ok(delta * spot_change + 0.5 * gamma * spot_change * spot_change)
}

pub fn loss_budget_check(max_stress_loss: f64, capital_budget: f64) -> Result<bool, String> {
    require_finite(&[max_stress_loss, capital_budget], "loss budget inputs")?;
    if max_stress_loss < 0.0 || capital_budget < 0.0 {
        return Err("loss and budget must be non-negative magnitudes".into());
    }
    Ok(max_stress_loss <= capital_budget)
}
