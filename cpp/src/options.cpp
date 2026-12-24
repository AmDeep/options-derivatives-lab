#include "derivatives.hpp"

#include <algorithm>
#include <cmath>
#include <stdexcept>

namespace derivatives_lab {
namespace {
constexpr double kPi = 3.141592653589793238462643383279502884;

void validate_option(const OptionInputs& i) {
    if (!std::isfinite(i.spot) || !std::isfinite(i.strike) || !std::isfinite(i.rate) ||
        !std::isfinite(i.dividend_yield) || !std::isfinite(i.volatility) || !std::isfinite(i.maturity)) {
        throw std::invalid_argument("option inputs must be finite");
    }
    if (i.spot <= 0.0 || i.strike <= 0.0 || i.volatility < 0.0 || i.maturity < 0.0) {
        throw std::invalid_argument("spot and strike must be positive; volatility and maturity non-negative");
    }
}

double discounted_intrinsic(const OptionInputs& i, OptionKind kind) {
    const double forward = i.spot * std::exp((i.rate - i.dividend_yield) * i.maturity);
    const double payoff = kind == OptionKind::Call
        ? std::max(forward - i.strike, 0.0)
        : std::max(i.strike - forward, 0.0);
    return std::exp(-i.rate * i.maturity) * payoff;
}

}  // namespace

double normal_pdf(double x) {
    return std::exp(-0.5 * x * x) / std::sqrt(2.0 * kPi);
}

// Abramowitz-Stegun 7.1.26; duplicated in Rust to keep parity independent of
// platform-specific erf implementations.
double normal_cdf(double x) {
    const double z = std::abs(x);
    const double t = 1.0 / (1.0 + 0.2316419 * z);
    const double polynomial = t * (0.319381530 + t * (-0.356563782 +
        t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    const double upper_tail = normal_pdf(z) * polynomial;
    return x >= 0.0 ? 1.0 - upper_tail : upper_tail;
}

double option_payoff(OptionKind kind, double spot_at_expiry, double strike) {
    if (!std::isfinite(spot_at_expiry) || !std::isfinite(strike) ||
        spot_at_expiry < 0.0 || strike < 0.0) {
        throw std::invalid_argument("spot and strike must be finite and non-negative");
    }
    return kind == OptionKind::Call
        ? std::max(spot_at_expiry - strike, 0.0)
        : std::max(strike - spot_at_expiry, 0.0);
}

double black_scholes(const OptionInputs& i, OptionKind kind) {
    validate_option(i);
    if (i.maturity == 0.0 || i.volatility == 0.0) {
        return discounted_intrinsic(i, kind);
    }
    const double root_t = std::sqrt(i.maturity);
    const double sigma_root_t = i.volatility * root_t;
    const double d1 = (std::log(i.spot / i.strike) +
        (i.rate - i.dividend_yield + 0.5 * i.volatility * i.volatility) * i.maturity) / sigma_root_t;
    const double d2 = d1 - sigma_root_t;
    const double spot_pv = i.spot * std::exp(-i.dividend_yield * i.maturity);
    const double strike_pv = i.strike * std::exp(-i.rate * i.maturity);
    return kind == OptionKind::Call
        ? spot_pv * normal_cdf(d1) - strike_pv * normal_cdf(d2)
        : strike_pv * normal_cdf(-d2) - spot_pv * normal_cdf(-d1);
}

Greeks black_scholes_greeks(const OptionInputs& i, OptionKind kind) {
    validate_option(i);
    if (i.maturity == 0.0 || i.volatility == 0.0) {
        throw std::invalid_argument("Greeks are undefined at zero maturity or zero volatility");
    }
    const double root_t = std::sqrt(i.maturity);
    const double sigma_root_t = i.volatility * root_t;
    const double d1 = (std::log(i.spot / i.strike) +
        (i.rate - i.dividend_yield + 0.5 * i.volatility * i.volatility) * i.maturity) / sigma_root_t;
    const double d2 = d1 - sigma_root_t;
    const double spot_discount = std::exp(-i.dividend_yield * i.maturity);
    const double strike_discount = std::exp(-i.rate * i.maturity);
    const double density = normal_pdf(d1);
    double delta;
    double theta;
    double rho;
    if (kind == OptionKind::Call) {
        delta = spot_discount * normal_cdf(d1);
        theta = -i.spot * spot_discount * density * i.volatility / (2.0 * root_t)
            - i.rate * i.strike * strike_discount * normal_cdf(d2)
            + i.dividend_yield * i.spot * spot_discount * normal_cdf(d1);
        rho = i.strike * i.maturity * strike_discount * normal_cdf(d2);
    } else {
        delta = spot_discount * (normal_cdf(d1) - 1.0);
        theta = -i.spot * spot_discount * density * i.volatility / (2.0 * root_t)
            + i.rate * i.strike * strike_discount * normal_cdf(-d2)
            - i.dividend_yield * i.spot * spot_discount * normal_cdf(-d1);
        rho = -i.strike * i.maturity * strike_discount * normal_cdf(-d2);
    }
    return Greeks{
        delta,
        spot_discount * density / (i.spot * sigma_root_t),
        i.spot * spot_discount * density * root_t,
        theta,
        rho
    };
}

double black76(double forward, double strike, double rate, double volatility, double maturity, OptionKind kind) {
    if (!std::isfinite(forward) || !std::isfinite(strike) || !std::isfinite(rate) ||
        !std::isfinite(volatility) || !std::isfinite(maturity) ||
        forward <= 0.0 || strike <= 0.0 || volatility < 0.0 || maturity < 0.0) {
        throw std::invalid_argument("invalid Black-76 inputs");
    }
    const double discount = std::exp(-rate * maturity);
    if (maturity == 0.0 || volatility == 0.0) {
        return discount * (kind == OptionKind::Call
            ? std::max(forward - strike, 0.0)
            : std::max(strike - forward, 0.0));
    }
    const double sigma_root_t = volatility * std::sqrt(maturity);
    const double d1 = (std::log(forward / strike) + 0.5 * volatility * volatility * maturity) / sigma_root_t;
    const double d2 = d1 - sigma_root_t;
    return kind == OptionKind::Call
        ? discount * (forward * normal_cdf(d1) - strike * normal_cdf(d2))
        : discount * (strike * normal_cdf(-d2) - forward * normal_cdf(-d1));
}

double implied_volatility(const OptionInputs& i, OptionKind kind, double target_price) {
    validate_option(i);
    if (!std::isfinite(target_price) || target_price < 0.0 || i.maturity == 0.0) {
        throw std::invalid_argument("target price must be non-negative and maturity positive");
    }
    double low = 1e-8;
    double high = 5.0;
    OptionInputs low_inputs = i;
    OptionInputs high_inputs = i;
    low_inputs.volatility = low;
    high_inputs.volatility = high;
    const double low_price = black_scholes(low_inputs, kind);
    const double high_price = black_scholes(high_inputs, kind);
    if (target_price < low_price - 1e-10 || target_price > high_price + 1e-10) {
        throw std::invalid_argument("target price is outside the supported implied-volatility bracket");
    }
    for (int n = 0; n < 100; ++n) {
        const double mid = 0.5 * (low + high);
        OptionInputs test = i;
        test.volatility = mid;
        if (black_scholes(test, kind) < target_price) {
            low = mid;
        } else {
            high = mid;
        }
    }
    return 0.5 * (low + high);
}

double binomial_price(const OptionInputs& i, OptionKind kind, std::size_t steps, bool american) {
    validate_option(i);
    if (steps == 0) {
        throw std::invalid_argument("binomial steps must be positive");
    }
    if (i.maturity == 0.0 || i.volatility == 0.0) {
        return black_scholes(i, kind);
    }
    const double dt = i.maturity / static_cast<double>(steps);
    const double up = std::exp(i.volatility * std::sqrt(dt));
    const double down = 1.0 / up;
    const double growth = std::exp((i.rate - i.dividend_yield) * dt);
    const double probability = (growth - down) / (up - down);
    if (probability < 0.0 || probability > 1.0) {
        throw std::invalid_argument("CRR risk-neutral probability outside [0, 1]");
    }
    const double discount = std::exp(-i.rate * dt);
    std::vector<double> values(steps + 1, 0.0);
    for (std::size_t up_moves = 0; up_moves <= steps; ++up_moves) {
        const double spot = i.spot * std::pow(up, static_cast<double>(up_moves))
            * std::pow(down, static_cast<double>(steps - up_moves));
        values[up_moves] = option_payoff(kind, spot, i.strike);
    }
    for (std::size_t level = steps; level-- > 0;) {
        for (std::size_t up_moves = 0; up_moves <= level; ++up_moves) {
            const double continuation = discount *
                (probability * values[up_moves + 1] + (1.0 - probability) * values[up_moves]);
            if (american) {
                const double spot = i.spot * std::pow(up, static_cast<double>(up_moves))
                    * std::pow(down, static_cast<double>(level - up_moves));
                values[up_moves] = std::max(continuation, option_payoff(kind, spot, i.strike));
            } else {
                values[up_moves] = continuation;
            }
        }
    }
    return values[0];
}

}  // namespace derivatives_lab
