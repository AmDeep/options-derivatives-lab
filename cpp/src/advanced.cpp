#include "derivatives.hpp"

#include <algorithm>
#include <cmath>
#include <stdexcept>
#include <string>

namespace derivatives_lab {
namespace {
void require_finite(std::initializer_list<double> values, const char* label) {
    for (double value : values) {
        if (!std::isfinite(value)) {
            throw std::invalid_argument(std::string(label) + " must contain finite values");
        }
    }
}

void validate_simulation_option(const OptionInputs& i) {
    require_finite({i.spot, i.strike, i.rate, i.dividend_yield, i.volatility, i.maturity}, "option inputs");
    if (i.spot <= 0.0 || i.strike <= 0.0 || i.volatility < 0.0 || i.maturity < 0.0) {
        throw std::invalid_argument("invalid option input range");
    }
}
}

double vasicek_zero_coupon_price(
    double short_rate,
    double mean_reversion,
    double long_run_mean,
    double rate_volatility,
    double maturity) {
    require_finite({short_rate, mean_reversion, long_run_mean, rate_volatility, maturity}, "Vasicek inputs");
    if (mean_reversion <= 0.0 || rate_volatility < 0.0 || maturity < 0.0) {
        throw std::invalid_argument("mean reversion must be positive; volatility and maturity non-negative");
    }
    const double b = (1.0 - std::exp(-mean_reversion * maturity)) / mean_reversion;
    const double log_a = (long_run_mean - rate_volatility * rate_volatility /
        (2.0 * mean_reversion * mean_reversion)) * (b - maturity)
        - rate_volatility * rate_volatility * b * b / (4.0 * mean_reversion);
    return std::exp(log_a - b * short_rate);
}

double hjm_one_factor_drift(double volatility_at_maturity, double integrated_volatility) {
    require_finite({volatility_at_maturity, integrated_volatility}, "HJM inputs");
    return volatility_at_maturity * integrated_volatility;
}

double digital_option_price(const OptionInputs& i, OptionKind kind, double cash_payout) {
    validate_simulation_option(i);
    require_finite({cash_payout}, "digital payout");
    if (cash_payout < 0.0) {
        throw std::invalid_argument("digital payout must be non-negative");
    }
    if (i.maturity == 0.0 || i.volatility == 0.0) {
        const double forward = i.spot * std::exp((i.rate - i.dividend_yield) * i.maturity);
        const bool exercised = kind == OptionKind::Call ? forward > i.strike : forward < i.strike;
        return exercised ? cash_payout * std::exp(-i.rate * i.maturity) : 0.0;
    }
    const double sigma_root_t = i.volatility * std::sqrt(i.maturity);
    const double d2 = (std::log(i.spot / i.strike) +
        (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * i.maturity) / sigma_root_t;
    const double probability = kind == OptionKind::Call ? normal_cdf(d2) : normal_cdf(-d2);
    return cash_payout * std::exp(-i.rate * i.maturity) * probability;
}

double margrabe_exchange_option(
    double asset_one,
    double asset_two,
    double dividend_one,
    double dividend_two,
    double correlation,
    double volatility_one,
    double volatility_two,
    double maturity) {
    require_finite({asset_one, asset_two, dividend_one, dividend_two, correlation,
        volatility_one, volatility_two, maturity}, "exchange-option inputs");
    if (asset_one <= 0.0 || asset_two <= 0.0 || volatility_one < 0.0 ||
        volatility_two < 0.0 || correlation < -1.0 || correlation > 1.0 || maturity < 0.0) {
        throw std::invalid_argument("invalid exchange-option input range");
    }
    const double variance = volatility_one * volatility_one + volatility_two * volatility_two
        - 2.0 * correlation * volatility_one * volatility_two;
    const double volatility = std::sqrt(std::max(variance, 0.0));
    const double pv_one = asset_one * std::exp(-dividend_one * maturity);
    const double pv_two = asset_two * std::exp(-dividend_two * maturity);
    if (maturity == 0.0 || volatility == 0.0) {
        return std::max(pv_one - pv_two, 0.0);
    }
    const double vol_root_t = volatility * std::sqrt(maturity);
    const double d1 = (std::log(asset_one / asset_two)
        + (dividend_two - dividend_one + 0.5 * volatility * volatility) * maturity) / vol_root_t;
    const double d2 = d1 - vol_root_t;
    return pv_one * normal_cdf(d1) - pv_two * normal_cdf(d2);
}

double heating_degree_day_payoff(
    const std::vector<double>& temperatures,
    double base_temperature,
    double strike_degree_days,
    double amount_per_degree_day,
    double payout_cap) {
    require_finite({base_temperature, strike_degree_days, amount_per_degree_day, payout_cap}, "weather derivative inputs");
    if (temperatures.empty() || strike_degree_days < 0.0 || amount_per_degree_day < 0.0 || payout_cap < 0.0) {
        throw std::invalid_argument("non-empty temperatures and non-negative strike, unit payout, and cap required");
    }
    double degree_days = 0.0;
    for (double temperature : temperatures) {
        if (!std::isfinite(temperature)) {
            throw std::invalid_argument("temperatures must be finite");
        }
        degree_days += std::max(base_temperature - temperature, 0.0);
    }
    return std::min(std::max(degree_days - strike_degree_days, 0.0) * amount_per_degree_day, payout_cap);
}

}  // namespace derivatives_lab
