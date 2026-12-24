#include "derivatives.hpp"

#include <cmath>
#include <cstdlib>
#include <iostream>
#include <stdexcept>
#include <vector>

namespace {
void close(double actual, double expected, double tolerance, const char* label) {
    if (std::abs(actual - expected) > tolerance) {
        std::cerr << label << ": actual=" << actual << " expected=" << expected
                  << " tolerance=" << tolerance << "\n";
        std::exit(1);
    }
}
}

int main() {
    using namespace derivatives_lab;
    const OptionInputs i{100.0, 100.0, 0.05, 0.02, 0.20, 1.0};
    close(black_scholes(i, OptionKind::Call), 9.227005508154036, 2e-5, "BS call");
    close(black_scholes(i, OptionKind::Put), 6.330080627549918, 2e-5, "BS put");
    const double parity = i.spot * std::exp(-i.dividend_yield * i.maturity)
        - i.strike * std::exp(-i.rate * i.maturity);
    close(black_scholes(i, OptionKind::Call) - black_scholes(i, OptionKind::Put),
        parity, 1e-10, "put-call parity");
    const Greeks greeks = black_scholes_greeks(i, OptionKind::Call);
    close(greeks.delta, 0.586851146134764, 1e-7, "delta");
    close(greeks.gamma, 0.018950578755008, 2e-8, "gamma");
    close(implied_volatility(i, OptionKind::Call, black_scholes(i, OptionKind::Call)),
        0.20, 1e-7, "implied volatility");
    close(binomial_price(i, OptionKind::Call, 800, false),
        black_scholes(i, OptionKind::Call), 0.02, "CRR convergence");
    if (binomial_price(i, OptionKind::Put, 200, true) < binomial_price(i, OptionKind::Put, 200, false)) {
        std::cerr << "American put must not be worth less than European put\n";
        return 1;
    }
    close(equity_forward_price(100.0, 0.05, 0.02, 1.0), 103.0454533953517, 1e-10, "equity forward");
    std::vector<double> dfs;
    for (int year = 1; year <= 5; ++year) {
        dfs.push_back(std::exp(-0.04 * year));
    }
    const std::vector<double> accruals(5, 1.0);
    close(par_swap_rate(dfs, accruals), 0.04081077419238824, 1e-10, "par swap rate");
    close(simple_interest_amount(100000.0, 0.06, 30.0, 360.0), 500.0, 1e-12, "day-count localized test");
    const auto [var, es] = historical_var_es({0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.07, 0.08, 0.09, 0.10}, 0.90);
    close(var, 0.09, 1e-12, "historical VaR");
    close(es, 0.095, 1e-12, "historical ES");
    close(flat_cds_spread(0.02, 0.40), 0.012, 1e-12, "flat CDS spread");
    close(tranche_loss(0.30, 0.10, 0.30, 100.0), 100.0, 1e-12, "tranche loss");
    const std::vector<std::pair<double, double>> cashflows{{1.0, 5.0}, {2.0, 105.0}};
    const auto [duration, convexity] = duration_convexity(cashflows, 0.05);
    if (bond_price(cashflows, 0.05) <= 0.0 || duration <= 0.0 || convexity <= 0.0) {
        std::cerr << "bond metrics must be positive for this cashflow schedule\n";
        return 1;
    }
    close(minimum_variance_hedge_ratio(0.018, 0.01), 1.8, 1e-12, "minimum-variance hedge ratio");
    close(ewma_variance({0.01, -0.02, 0.015}, 0.94), 0.00012442, 1e-12, "EWMA variance");
    if (!loss_budget_check(100.0, 120.0)) {
        std::cerr << "loss within capital budget should pass\n";
        return 1;
    }
    if (cva_from_expected_exposure({100.0, 120.0}, {0.98, 0.95}, 0.02, 0.40, {1.0, 2.0}) <= 0.0) {
        std::cerr << "CVA must be positive for positive exposure and default risk\n";
        return 1;
    }
    const MarginResult margin = settle_margin(1000.0, 500.0, 100.0, 94.0, 1.0, 100.0);
    close(margin.variation_pnl, -600.0, 1e-12, "variation PnL");
    close(margin.ending_balance, 400.0, 1e-12, "ending margin balance");
    close(margin.margin_call, 600.0, 1e-12, "margin call");
    const Estimate mc = european_call(i, 40000, 0x5eed);
    if (std::abs(mc.price - black_scholes(i, OptionKind::Call)) > 4.0 * mc.standard_error + 0.02) {
        std::cerr << "Monte Carlo price is outside four standard errors\n";
        return 1;
    }
    const double vasicek = vasicek_zero_coupon_price(0.03, 0.15, 0.04, 0.01, 5.0);
    if (!(vasicek > 0.0 && vasicek < 1.0)) {
        std::cerr << "Vasicek zero-coupon price is outside (0, 1)\n";
        return 1;
    }
    close(hjm_one_factor_drift(0.01, 0.04), 0.0004, 1e-14, "HJM drift");
    const double digital = digital_option_price(i, OptionKind::Call, 1.0);
    if (!(digital > 0.0 && digital < std::exp(-i.rate * i.maturity))) {
        std::cerr << "Digital call price outside discounted payout bounds\n";
        return 1;
    }
    if (margrabe_exchange_option(100.0, 95.0, 0.02, 0.01, 0.3, 0.2, 0.25, 1.0) <= 0.0) {
        std::cerr << "Exchange option must have positive value for this scenario\n";
        return 1;
    }
    close(heating_degree_day_payoff({5.0, 0.0, -2.0}, 18.0, 10.0, 100.0, 5000.0),
        4100.0, 1e-12, "heating-degree-day payoff");
    std::cout << "C++ tests passed\n";
    return 0;
}
