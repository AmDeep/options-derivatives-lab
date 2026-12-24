use crate::options::{OptionInputs, OptionKind};

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub price: f64,
    pub standard_error: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct XorShift64 {
    state: u64,
    spare_normal: Option<f64>,
}

impl XorShift64 {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
            spare_normal: None,
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn uniform_open(&mut self) -> f64 {
        // Map to (0,1), avoiding log(0) in Box-Muller.
        ((self.next_u64() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64)
    }

    pub fn normal(&mut self) -> f64 {
        if let Some(value) = self.spare_normal.take() {
            return value;
        }
        let radius = (-2.0 * self.uniform_open().ln()).sqrt();
        let angle = 2.0 * std::f64::consts::PI * self.uniform_open();
        self.spare_normal = Some(radius * angle.sin());
        radius * angle.cos()
    }
}

fn summarize_pair_means(values: &[f64]) -> Estimate {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let sample_variance = if values.len() > 1 {
        values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)
    } else {
        0.0
    };
    Estimate {
        price: mean,
        standard_error: (sample_variance / n).sqrt(),
    }
}

pub fn european_call(
    i: OptionInputs,
    antithetic_pairs: usize,
    seed: u64,
) -> Result<Estimate, String> {
    if antithetic_pairs == 0
        || i.spot <= 0.0
        || i.strike <= 0.0
        || i.volatility < 0.0
        || i.maturity < 0.0
    {
        return Err("invalid Monte Carlo inputs or zero paths".into());
    }
    let mut rng = XorShift64::new(seed);
    let drift = (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * i.maturity;
    let diffusion = i.volatility * i.maturity.sqrt();
    let discount = (-i.rate * i.maturity).exp();
    let pair_means: Vec<f64> = (0..antithetic_pairs)
        .map(|_| {
            let z = rng.normal();
            let up = i.spot * (drift + diffusion * z).exp();
            let down = i.spot * (drift - diffusion * z).exp();
            0.5 * (discount * (up - i.strike).max(0.0) + discount * (down - i.strike).max(0.0))
        })
        .collect();
    Ok(summarize_pair_means(&pair_means))
}

pub fn asian_arithmetic_call(
    i: OptionInputs,
    paths: usize,
    steps: usize,
    seed: u64,
) -> Result<Estimate, String> {
    if paths == 0
        || steps == 0
        || i.spot <= 0.0
        || i.strike <= 0.0
        || i.volatility < 0.0
        || i.maturity < 0.0
    {
        return Err("invalid Asian option simulation inputs".into());
    }
    let mut rng = XorShift64::new(seed);
    let dt = i.maturity / steps as f64;
    let drift = (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * dt;
    let diffusion = i.volatility * dt.sqrt();
    let discount = (-i.rate * i.maturity).exp();
    let mut payoffs = Vec::with_capacity(paths);
    for _ in 0..paths {
        let mut spot = i.spot;
        let mut sum = spot;
        for _ in 0..steps {
            spot *= (drift + diffusion * rng.normal()).exp();
            sum += spot;
        }
        let average = sum / (steps + 1) as f64;
        payoffs.push(discount * (average - i.strike).max(0.0));
    }
    Ok(summarize_pair_means(&payoffs))
}

pub fn down_and_out_call(
    i: OptionInputs,
    barrier: f64,
    paths: usize,
    steps: usize,
    seed: u64,
) -> Result<Estimate, String> {
    if barrier <= 0.0
        || paths == 0
        || steps == 0
        || i.spot <= 0.0
        || i.strike <= 0.0
        || i.volatility < 0.0
        || i.maturity < 0.0
    {
        return Err("invalid barrier option simulation inputs".into());
    }
    let mut rng = XorShift64::new(seed);
    let dt = i.maturity / steps as f64;
    let drift = (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * dt;
    let diffusion = i.volatility * dt.sqrt();
    let discount = (-i.rate * i.maturity).exp();
    let mut payoffs = Vec::with_capacity(paths);
    for _ in 0..paths {
        let mut spot = i.spot;
        let mut alive = spot > barrier;
        for _ in 0..steps {
            spot *= (drift + diffusion * rng.normal()).exp();
            alive &= spot > barrier;
        }
        payoffs.push(if alive {
            discount * (spot - i.strike).max(0.0)
        } else {
            0.0
        });
    }
    Ok(summarize_pair_means(&payoffs))
}

pub fn monte_carlo_payoff(
    i: OptionInputs,
    kind: OptionKind,
    paths: usize,
    seed: u64,
) -> Result<Estimate, String> {
    if paths == 0 {
        return Err("paths must be positive".into());
    }
    match kind {
        OptionKind::Call => european_call(i, paths, seed),
        OptionKind::Put => {
            let mut rng = XorShift64::new(seed);
            let drift =
                (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * i.maturity;
            let diffusion = i.volatility * i.maturity.sqrt();
            let discount = (-i.rate * i.maturity).exp();
            let pair_means: Vec<f64> = (0..paths)
                .map(|_| {
                    let z = rng.normal();
                    let up = i.spot * (drift + diffusion * z).exp();
                    let down = i.spot * (drift - diffusion * z).exp();
                    0.5 * (discount * (i.strike - up).max(0.0)
                        + discount * (i.strike - down).max(0.0))
                })
                .collect();
            Ok(summarize_pair_means(&pair_means))
        }
    }
}
