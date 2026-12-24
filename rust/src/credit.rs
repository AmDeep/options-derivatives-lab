use crate::math::require_finite;

pub fn survival_probability(hazard_rate: f64, maturity: f64) -> Result<f64, String> {
    require_finite(&[hazard_rate, maturity], "credit inputs")?;
    if hazard_rate < 0.0 || maturity < 0.0 {
        return Err("hazard rate and maturity must be non-negative".into());
    }
    Ok((-hazard_rate * maturity).exp())
}

pub fn default_probability(hazard_rate: f64, maturity: f64) -> Result<f64, String> {
    Ok(1.0 - survival_probability(hazard_rate, maturity)?)
}

pub fn flat_cds_spread(hazard_rate: f64, recovery_rate: f64) -> Result<f64, String> {
    require_finite(&[hazard_rate, recovery_rate], "CDS inputs")?;
    if hazard_rate < 0.0 || !(0.0..=1.0).contains(&recovery_rate) {
        return Err("hazard must be non-negative and recovery in [0, 1]".into());
    }
    // Flat-hazard, continuous-premium approximation; not a full market CDS pricer.
    Ok(hazard_rate * (1.0 - recovery_rate))
}

pub fn tranche_loss(
    portfolio_loss_fraction: f64,
    attachment: f64,
    detachment: f64,
    notional: f64,
) -> Result<f64, String> {
    require_finite(
        &[portfolio_loss_fraction, attachment, detachment, notional],
        "tranche inputs",
    )?;
    if !(0.0..=1.0).contains(&portfolio_loss_fraction)
        || !(0.0..=1.0).contains(&attachment)
        || !(0.0..=1.0).contains(&detachment)
        || attachment >= detachment
        || notional < 0.0
    {
        return Err("invalid tranche attachment, detachment, loss, or notional".into());
    }
    Ok(notional
        * ((portfolio_loss_fraction - attachment).max(0.0) / (detachment - attachment)).min(1.0))
}

pub fn cva_from_expected_exposure(
    expected_positive_exposure: &[f64],
    discount_factors: &[f64],
    hazard_rate: f64,
    recovery_rate: f64,
    time_steps: &[f64],
) -> Result<f64, String> {
    let n = expected_positive_exposure.len();
    if n == 0 || discount_factors.len() != n || time_steps.len() != n {
        return Err("exposure, discount, and time arrays must have equal non-zero length".into());
    }
    require_finite(expected_positive_exposure, "exposures")?;
    require_finite(discount_factors, "discount factors")?;
    require_finite(time_steps, "time steps")?;
    if hazard_rate < 0.0 || !(0.0..=1.0).contains(&recovery_rate) {
        return Err("invalid hazard or recovery rate".into());
    }
    let lgd = 1.0 - recovery_rate;
    let mut previous_survival = 1.0;
    let mut cva = 0.0;
    for ((&epe, &df), &time) in expected_positive_exposure
        .iter()
        .zip(discount_factors)
        .zip(time_steps)
    {
        let survival = survival_probability(hazard_rate, time)?;
        let default_in_period = (previous_survival - survival).max(0.0);
        cva += lgd * epe.max(0.0) * df * default_in_period;
        previous_survival = survival;
    }
    Ok(cva)
}
