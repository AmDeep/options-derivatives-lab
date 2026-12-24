pub mod advanced;
pub mod binomial;
pub mod credit;
pub mod market;
pub mod math;
pub mod monte_carlo;
pub mod options;
pub mod risk;

#[cfg(test)]
mod tests {
    use super::*;

    const SPOT: f64 = 100.0;
    const STRIKE: f64 = 100.0;
    const RATE: f64 = 0.05;
    const DIVIDEND: f64 = 0.02;
    const VOL: f64 = 0.20;
    const MATURITY: f64 = 1.0;

    fn inputs() -> options::OptionInputs {
        options::OptionInputs {
            spot: SPOT,
            strike: STRIKE,
            rate: RATE,
            dividend_yield: DIVIDEND,
            volatility: VOL,
            maturity: MATURITY,
        }
    }

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual={actual:.12}, expected={expected:.12}, tolerance={tolerance}"
        );
    }

    #[test]
    fn black_scholes_prices_match_reference_values() {
        close(
            options::black_scholes(inputs(), options::OptionKind::Call).unwrap(),
            9.227_005_508_154_036,
            2e-5,
        );
        close(
            options::black_scholes(inputs(), options::OptionKind::Put).unwrap(),
            6.330_080_627_549_918,
            2e-5,
        );
    }

    #[test]
    fn put_call_parity_holds() {
        let i = inputs();
        let call = options::black_scholes(i, options::OptionKind::Call).unwrap();
        let put = options::black_scholes(i, options::OptionKind::Put).unwrap();
        let lhs = call - put;
        let rhs = i.spot * (-i.dividend_yield * i.maturity).exp()
            - i.strike * (-i.rate * i.maturity).exp();
        close(lhs, rhs, 1e-10);
    }

    #[test]
    fn greeks_and_implied_volatility_are_consistent() {
        let i = inputs();
        let greeks = options::black_scholes_greeks(i, options::OptionKind::Call).unwrap();
        close(greeks.delta, 0.586_851_146_134_764, 1e-7);
        close(greeks.gamma, 0.018_950_578_755_008, 2e-8);
        let price = options::black_scholes(i, options::OptionKind::Call).unwrap();
        close(
            options::implied_volatility(i, options::OptionKind::Call, price).unwrap(),
            VOL,
            1e-7,
        );
    }

    #[test]
    fn crr_tree_converges_toward_european_price() {
        let analytic = options::black_scholes(inputs(), options::OptionKind::Call).unwrap();
        let tree = binomial::price(inputs(), options::OptionKind::Call, 800, false).unwrap();
        close(tree, analytic, 0.02);
    }

    #[test]
    fn american_put_is_at_least_the_european_put() {
        let i = inputs();
        let euro = binomial::price(i, options::OptionKind::Put, 200, false).unwrap();
        let american = binomial::price(i, options::OptionKind::Put, 200, true).unwrap();
        assert!(american + 1e-12 >= euro);
    }

    #[test]
    fn forward_and_swap_checks() {
        close(
            market::equity_forward_price(100.0, RATE, DIVIDEND, 1.0).unwrap(),
            103.045_453_395_351_7,
            1e-10,
        );
        let dfs: Vec<f64> = (1..=5).map(|year| (-0.04 * year as f64).exp()).collect();
        let accruals = vec![1.0; 5];
        close(
            market::par_swap_rate(&dfs, &accruals).unwrap(),
            0.040_810_774_192_388_2,
            1e-10,
        );
    }

    #[test]
    fn market_risk_and_credit_helpers_handle_small_scenarios() {
        let cashflows = [(1.0, 5.0), (2.0, 105.0)];
        let bond = market::bond_price(&cashflows, 0.05).unwrap();
        let (duration, convexity) = market::duration_convexity(&cashflows, 0.05).unwrap();
        assert!(bond > 0.0 && duration > 0.0 && convexity > 0.0);
        close(
            market::minimum_variance_hedge_ratio(0.018, 0.01).unwrap(),
            1.8,
            1e-12,
        );
        let margin = market::settle_margin(1000.0, 500.0, 100.0, 94.0, 1.0, 100.0).unwrap();
        close(margin.variation_pnl, -600.0, 1e-12);
        close(margin.ending_balance, 400.0, 1e-12);
        close(margin.margin_call, 600.0, 1e-12);
        close(
            risk::ewma_variance(&[0.01, -0.02, 0.015], 0.94).unwrap(),
            0.000_124_42,
            1e-12,
        );
        assert!(risk::garch_next_variance(0.000_002, 0.05, 0.90, 0.000_1, -0.02).unwrap() > 0.0);
        assert!(risk::loss_budget_check(100.0, 120.0).unwrap());
        let cva = credit::cva_from_expected_exposure(
            &[100.0, 120.0],
            &[0.98, 0.95],
            0.02,
            0.40,
            &[1.0, 2.0],
        )
        .unwrap();
        assert!(cva > 0.0 && cva < 10.0);
        assert!(
            market::quanto_adjusted_expectation(100.0, 0.03, 0.01, 0.2, 0.1, 0.4, 1.0).unwrap()
                > 100.0
        );
    }

    #[test]
    fn risk_and_credit_helpers_are_bounded() {
        let losses = [0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.07, 0.08, 0.09, 0.10];
        let (var, es) = risk::historical_var_es(&losses, 0.90).unwrap();
        close(var, 0.09, 1e-12);
        close(es, 0.095, 1e-12);
        close(credit::flat_cds_spread(0.02, 0.40).unwrap(), 0.012, 1e-12);
        close(
            credit::default_probability(0.02, 5.0).unwrap(),
            1.0 - (-0.1f64).exp(),
            1e-12,
        );
        close(
            credit::tranche_loss(0.30, 0.10, 0.30, 100.0).unwrap(),
            100.0,
            1e-12,
        );
    }

    #[test]
    fn monte_carlo_call_agrees_with_analytic_value_within_four_errors() {
        let i = inputs();
        let analytic = options::black_scholes(i, options::OptionKind::Call).unwrap();
        let result = monte_carlo::european_call(i, 40_000, 0x5eed).unwrap();
        assert!((result.price - analytic).abs() <= 4.0 * result.standard_error + 0.02);
    }

    #[test]
    fn short_rate_and_exotic_helpers_are_finite_and_well_behaved() {
        let bond = advanced::vasicek_zero_coupon_price(0.03, 0.15, 0.04, 0.01, 5.0).unwrap();
        assert!(bond > 0.0 && bond < 1.0);
        close(
            advanced::hjm_one_factor_drift(0.01, 0.04).unwrap(),
            0.0004,
            1e-14,
        );
        let digital =
            advanced::digital_option_price(inputs(), options::OptionKind::Call, 1.0).unwrap();
        assert!(digital > 0.0 && digital < (-RATE * MATURITY).exp());
        let exchange =
            advanced::margrabe_exchange_option(100.0, 95.0, 0.02, 0.01, 0.3, 0.2, 0.25, 1.0)
                .unwrap();
        assert!(exchange > 0.0);
        close(
            advanced::heating_degree_day_payoff(&[5.0, 0.0, -2.0], 18.0, 10.0, 100.0, 5000.0)
                .unwrap(),
            4100.0,
            1e-12,
        );
        close(
            market::simple_interest_amount(100_000.0, 0.06, 30.0, 360.0).unwrap(),
            500.0,
            1e-12,
        );
    }

    #[test]
    fn path_simulations_respect_contract_bounds() {
        let i = inputs();
        let vanilla = monte_carlo::european_call(i, 10_000, 7).unwrap();
        let barrier = monte_carlo::down_and_out_call(i, 80.0, 10_000, 32, 7).unwrap();
        let asian = monte_carlo::asian_arithmetic_call(i, 10_000, 32, 7).unwrap();
        assert!(barrier.price <= vanilla.price + 0.05);
        assert!(asian.price >= 0.0 && asian.price.is_finite());
    }
}
