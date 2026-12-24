use std::f64::consts::PI;

pub fn normal_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * PI).sqrt()
}

// Abramowitz-Stegun 7.1.26; duplicated in C++ to keep parity independent of
// platform-specific erf implementations.
pub fn normal_cdf(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.231_641_9 * z);
    let polynomial = t
        * (0.319_381_530
            + t * (-0.356_563_782
                + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let upper_tail = normal_pdf(z) * polynomial;
    if x >= 0.0 {
        1.0 - upper_tail
    } else {
        upper_tail
    }
}

pub fn require_finite(values: &[f64], label: &str) -> Result<(), String> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(format!("{label} must contain only finite numbers"))
    }
}
