#include "derivatives.hpp"

#include <cmath>
#include <stdexcept>
#include <string>

namespace derivatives_lab {
namespace {
void require_finite(std::initializer_list<double> values, const char* label) {
    for (double value : values) {
        if (!std::isfinite(value)) {
            throw std::invalid_argument(std::string(label) + " must contain only finite numbers");
        }
    }
}
}

double equity_forward_price(double spot, double rate, double dividend_yield, double maturity) {
    require_finite({spot, rate, dividend_yield, maturity}, "forward inputs");
    if (spot <= 0.0 || maturity < 0.0) {
        throw std::invalid_argument("spot must be positive and maturity non-negative");
    }
    return spot * std::exp((rate - dividend_yield) * maturity);
}

double commodity_forward_price(double spot, double rate, double storage_yield, double convenience_yield, double maturity) {
    require_finite({spot, rate, storage_yield, convenience_yield, maturity}, "commodity forward inputs");
    if (spot <= 0.0 || maturity < 0.0) {
        throw std::invalid_argument("spot must be positive and maturity non-negative");
    }
    return spot * std::exp((rate + storage_yield - convenience_yield) * maturity);
}

double forward_value(double spot, double strike, double rate, double dividend_yield, double maturity) {
    require_finite({spot, strike, rate, dividend_yield, maturity}, "forward value inputs");
    if (spot <= 0.0 || strike <= 0.0 || maturity < 0.0) {
        throw std::invalid_argument("spot and delivery price must be positive; maturity non-negative");
    }
    return spot * std::exp(-dividend_yield * maturity) - strike * std::exp(-rate * maturity);
}

double bond_price(const std::vector<std::pair<double, double>>& cashflows, double rate) {
    require_finite({rate}, "bond rate");
    double value = 0.0;
    for (const auto& [time, amount] : cashflows) {
        require_finite({time, amount}, "cashflow");
        if (time < 0.0) {
            throw std::invalid_argument("cashflow times must be non-negative");
        }
        value += amount * std::exp(-rate * time);
    }
    return value;
}

std::pair<double, double> duration_convexity(
    const std::vector<std::pair<double, double>>& cashflows,
    double rate) {
    const double pv = bond_price(cashflows, rate);
    if (pv <= 0.0) {
        throw std::invalid_argument("duration requires positive present value");
    }
    double duration = 0.0;
    double convexity = 0.0;
    for (const auto& [time, amount] : cashflows) {
        const double discounted = amount * std::exp(-rate * time);
        duration += time * discounted;
        convexity += time * time * discounted;
    }
    return {duration / pv, convexity / pv};
}

double par_swap_rate(const std::vector<double>& dfs, const std::vector<double>& accruals) {
    if (dfs.empty() || dfs.size() != accruals.size()) {
        throw std::invalid_argument("discount factors and accruals must have equal non-zero length");
    }
    double annuity = 0.0;
    for (std::size_t n = 0; n < dfs.size(); ++n) {
        require_finite({dfs[n], accruals[n]}, "swap schedule");
        if (dfs[n] <= 0.0 || accruals[n] <= 0.0) {
            throw std::invalid_argument("discount factors and accrual fractions must be positive");
        }
        annuity += dfs[n] * accruals[n];
    }
    return (1.0 - dfs.back()) / annuity;
}

double payer_swap_npv(
    double notional,
    double fixed_rate,
    const std::vector<double>& dfs,
    const std::vector<double>& accruals) {
    require_finite({notional, fixed_rate}, "swap inputs");
    if (notional <= 0.0 || fixed_rate < 0.0 || dfs.empty() || dfs.size() != accruals.size()) {
        throw std::invalid_argument("invalid notional, fixed rate, or schedule");
    }
    double annuity = 0.0;
    for (std::size_t n = 0; n < dfs.size(); ++n) {
        annuity += dfs[n] * accruals[n];
    }
    const double floating_leg = 1.0 - dfs.back();
    return notional * (floating_leg - fixed_rate * annuity);
}

double minimum_variance_hedge_ratio(double covariance, double futures_variance) {
    require_finite({covariance, futures_variance}, "hedge inputs");
    if (futures_variance <= 0.0) {
        throw std::invalid_argument("futures variance must be positive");
    }
    return covariance / futures_variance;
}

double simple_interest_amount(double notional, double annual_rate, double elapsed_days, double year_basis_days) {
    require_finite({notional, annual_rate, elapsed_days, year_basis_days}, "day-count inputs");
    if (notional < 0.0 || annual_rate < 0.0 || elapsed_days < 0.0 || year_basis_days <= 0.0) {
        throw std::invalid_argument("notional, rate, and elapsed days non-negative; year basis positive");
    }
    return notional * annual_rate * elapsed_days / year_basis_days;
}

MarginResult settle_margin(
    double initial_balance,
    double maintenance_margin,
    double initial_futures_price,
    double settlement_price,
    double contracts,
    double contract_multiplier) {
    require_finite({initial_balance, maintenance_margin, initial_futures_price,
        settlement_price, contracts, contract_multiplier}, "margin inputs");
    if (initial_balance < 0.0 || maintenance_margin < 0.0 || contract_multiplier <= 0.0) {
        throw std::invalid_argument("balances and maintenance margin non-negative; multiplier positive");
    }
    const double pnl = (settlement_price - initial_futures_price) * contracts * contract_multiplier;
    const double ending = initial_balance + pnl;
    const double call = ending < maintenance_margin ? std::max(initial_balance - ending, 0.0) : 0.0;
    return MarginResult{pnl, ending, call};
}

double quanto_adjusted_expectation(
    double spot,
    double foreign_rate,
    double dividend_yield,
    double asset_volatility,
    double fx_volatility,
    double correlation,
    double maturity) {
    require_finite({spot, foreign_rate, dividend_yield, asset_volatility,
        fx_volatility, correlation, maturity}, "quanto inputs");
    if (spot <= 0.0 || asset_volatility < 0.0 || fx_volatility < 0.0 ||
        correlation < -1.0 || correlation > 1.0 || maturity < 0.0) {
        throw std::invalid_argument("invalid quanto input range");
    }
    // Convention: FX is domestic currency per foreign currency unit; payoff
    // uses a fixed conversion rate. This returns an expectation factor, not a
    // complete trade valuation.
    const double drift = foreign_rate - dividend_yield - correlation * asset_volatility * fx_volatility;
    return spot * std::exp(drift * maturity);
}

}  // namespace derivatives_lab
