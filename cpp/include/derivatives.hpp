#pragma once

#include <cstddef>
#include <cstdint>
#include <utility>
#include <vector>

namespace derivatives_lab {

enum class OptionKind { Call, Put };

struct OptionInputs {
    double spot;
    double strike;
    double rate;
    double dividend_yield;
    double volatility;
    double maturity;
};

struct Greeks {
    double delta;
    double gamma;
    double vega;
    double theta;
    double rho;
};

struct Estimate {
    double price;
    double standard_error;
};

struct MarginResult {
    double variation_pnl;
    double ending_balance;
    double margin_call;
};

double normal_pdf(double x);
double normal_cdf(double x);
double option_payoff(OptionKind kind, double spot_at_expiry, double strike);
double black_scholes(const OptionInputs& inputs, OptionKind kind);
Greeks black_scholes_greeks(const OptionInputs& inputs, OptionKind kind);
double black76(double forward, double strike, double rate, double volatility, double maturity, OptionKind kind);
double implied_volatility(const OptionInputs& inputs, OptionKind kind, double target_price);
double binomial_price(const OptionInputs& inputs, OptionKind kind, std::size_t steps, bool american);

double equity_forward_price(double spot, double rate, double dividend_yield, double maturity);
double commodity_forward_price(double spot, double rate, double storage_yield, double convenience_yield, double maturity);
double forward_value(double spot, double strike, double rate, double dividend_yield, double maturity);
double bond_price(const std::vector<std::pair<double, double>>& cashflows, double continuously_compounded_rate);
std::pair<double, double> duration_convexity(
    const std::vector<std::pair<double, double>>& cashflows,
    double continuously_compounded_rate);
double par_swap_rate(const std::vector<double>& discount_factors, const std::vector<double>& year_fractions);
double payer_swap_npv(
    double notional,
    double fixed_rate,
    const std::vector<double>& discount_factors,
    const std::vector<double>& year_fractions);
double minimum_variance_hedge_ratio(double covariance, double futures_variance);
double simple_interest_amount(double notional, double annual_rate, double elapsed_days, double year_basis_days);
MarginResult settle_margin(
    double initial_balance,
    double maintenance_margin,
    double initial_futures_price,
    double settlement_price,
    double contracts,
    double contract_multiplier);
double quanto_adjusted_expectation(
    double spot,
    double foreign_rate,
    double dividend_yield,
    double asset_volatility,
    double fx_volatility,
    double correlation,
    double maturity);

std::pair<double, double> historical_var_es(const std::vector<double>& losses, double confidence);
double ewma_variance(const std::vector<double>& returns, double decay);
double garch_next_variance(double omega, double alpha, double beta, double last_variance, double last_return);
double delta_gamma_pnl(double delta, double gamma, double spot_change);
bool loss_budget_check(double max_stress_loss, double capital_budget);

double survival_probability(double hazard_rate, double maturity);
double default_probability(double hazard_rate, double maturity);
double flat_cds_spread(double hazard_rate, double recovery_rate);
double tranche_loss(double portfolio_loss_fraction, double attachment, double detachment, double notional);
double cva_from_expected_exposure(
    const std::vector<double>& expected_positive_exposure,
    const std::vector<double>& discount_factors,
    double hazard_rate,
    double recovery_rate,
    const std::vector<double>& time_steps);
double vasicek_zero_coupon_price(
    double short_rate,
    double mean_reversion,
    double long_run_mean,
    double rate_volatility,
    double maturity);
double hjm_one_factor_drift(double volatility_at_maturity, double integrated_volatility);
double digital_option_price(const OptionInputs& inputs, OptionKind kind, double cash_payout);
double margrabe_exchange_option(
    double asset_one,
    double asset_two,
    double dividend_one,
    double dividend_two,
    double correlation,
    double volatility_one,
    double volatility_two,
    double maturity);
double heating_degree_day_payoff(
    const std::vector<double>& daily_mean_temperatures,
    double base_temperature,
    double strike_degree_days,
    double amount_per_degree_day,
    double payout_cap);

Estimate european_call(const OptionInputs& inputs, std::size_t antithetic_pairs, std::uint64_t seed);
Estimate asian_arithmetic_call(
    const OptionInputs& inputs,
    std::size_t paths,
    std::size_t steps,
    std::uint64_t seed);
Estimate down_and_out_call(
    const OptionInputs& inputs,
    double barrier,
    std::size_t paths,
    std::size_t steps,
    std::uint64_t seed);

}  // namespace derivatives_lab
