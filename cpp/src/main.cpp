#include "derivatives.hpp"

#include <cmath>
#include <iomanip>
#include <iostream>
#include <vector>

int main() {
    using namespace derivatives_lab;
    const OptionInputs inputs{100.0, 100.0, 0.05, 0.02, 0.20, 1.0};
    const double call = black_scholes(inputs, OptionKind::Call);
    const double put = black_scholes(inputs, OptionKind::Put);
    const Greeks greeks = black_scholes_greeks(inputs, OptionKind::Call);
    const double tree_put = binomial_price(inputs, OptionKind::Put, 400, true);
    const Estimate mc = european_call(inputs, 40000, 0x5eed);
    const double forward = equity_forward_price(100.0, 0.05, 0.02, 1.0);
    std::vector<double> discounts;
    for (int year = 1; year <= 5; ++year) {
        discounts.push_back(std::exp(-0.04 * year));
    }
    const std::vector<double> accruals(5, 1.0);
    const double swap_rate = par_swap_rate(discounts, accruals);
    const double cds_bp = flat_cds_spread(0.02, 0.40) * 10000.0;
    const double vasicek_bond = vasicek_zero_coupon_price(0.03, 0.15, 0.04, 0.01, 5.0);
    const double digital_call = digital_option_price(inputs, OptionKind::Call, 1.0);
    const double exchange_option = margrabe_exchange_option(100.0, 95.0, 0.02, 0.01, 0.3, 0.20, 0.25, 1.0);
    const double heating_degree_day_payout = heating_degree_day_payoff({5.0, 0.0, -2.0}, 18.0, 10.0, 100.0, 5000.0);
    const double day_count_interest = simple_interest_amount(100000.0, 0.06, 30.0, 360.0);
    std::vector<double> losses;
    for (int n = 1; n <= 20; ++n) {
        losses.push_back(static_cast<double>(n) / 100.0);
    }
    const auto [var95, es95] = historical_var_es(losses, 0.95);

    std::cout << std::fixed << std::setprecision(10);
    std::cout << "metric,value\n";
    std::cout << "black_scholes_call," << call << "\n";
    std::cout << "black_scholes_put," << put << "\n";
    std::cout << "call_delta," << greeks.delta << "\n";
    std::cout << "call_gamma," << greeks.gamma << "\n";
    std::cout << "call_vega," << greeks.vega << "\n";
    std::cout << "american_put_crr_400," << tree_put << "\n";
    std::cout << "equity_forward_1y," << forward << "\n";
    std::cout << "par_swap_rate_5y," << swap_rate << "\n";
    std::cout << "flat_hazard_cds_spread_bp," << cds_bp << "\n";
    std::cout << "vasicek_5y_zero_coupon," << vasicek_bond << "\n";
    std::cout << "hjm_one_factor_drift," << hjm_one_factor_drift(0.01, 0.04) << "\n";
    std::cout << "digital_call_cash_1," << digital_call << "\n";
    std::cout << "margrabe_exchange_option," << exchange_option << "\n";
    std::cout << "synthetic_heating_degree_day_payout," << heating_degree_day_payout << "\n";
    std::cout << "synthetic_30_360_interest," << day_count_interest << "\n";
    std::cout << "synthetic_historical_var95," << var95 << "\n";
    std::cout << "synthetic_historical_es95," << es95 << "\n";
    std::cout << "mc_call_80k_paths," << mc.price << "\n";
    std::cout << "mc_call_standard_error," << mc.standard_error << "\n";
    return 0;
}
