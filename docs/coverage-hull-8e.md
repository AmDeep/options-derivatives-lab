# Eighth-edition section coverage ledger

This ledger is checked against Pearson's published eighth-edition table of
contents, linked in [sources](sources.md). It lists every numbered subsection
identifier without copying the book's section titles.

“Runnable” means the repository contains one or more local functions or
scenarios relevant to the chapter family. It does **not** mean that every
subsection is reproduced as a complete model. “Scope” records important
boundaries so that a simplified example is not mistaken for a market-ready
implementation.

| Chapter | Theme (paraphrased) | Subsection identifiers | Runnable local work | Scope |
|---:|---|---|---|---|
| 1 | Instrument and market foundations | 1.1–1.10 (10) | Option payoff; input validation; scenario CLI | Market history and product taxonomy are not modeled. |
| 2 | Futures contract operations | 2.1–2.11 (11) | Futures-style daily margin settlement; day-count input example | No exchange, clearinghouse, or contract database. |
| 3 | Futures hedging | 3.1–3.6 (6) | Minimum-variance hedge ratio; delta-gamma stress P&L | Hedge ratio is a supplied covariance/variance estimate. |
| 4 | Rates and discounting | 4.1–4.10 (10) | Discounted cash flows; duration/convexity; simple interest | No bootstrapped curve or day-count calendar engine. |
| 5 | Forward and futures valuation | 5.1–5.14 (14) | Equity and commodity forward prices and value | Carry inputs are supplied; no live basis or funding data. |
| 6 | Interest-rate futures | 6.1–6.5 (5) | Black-76 futures option pricing | No exchange-specific tick or delivery rules. |
| 7 | Swap valuation | 7.1–7.12 (12) | Par swap rate and payer-swap NPV | Flat discount factors are supplied; no curve construction. |
| 8 | Securitization and credit events | 8.1–8.4 (4) | Attachment/detachment tranche-loss calculation | No historical crisis case data or securitization waterfall engine. |
| 9 | Options contract operations | 9.1–9.12 (12) | Vanilla option pricing, payoff and Monte Carlo | No order book, broker, or transaction-cost model. |
| 10 | Equity option properties | 10.1–10.7 (7) | Put-call parity and European prices | Continuous rates/yields and lognormal assumptions. |
| 11 | Option position construction | 11.1–11.5 (5) | Call/put terminal payoff building block | Multi-leg strategy aggregation and lifecycle costs are not implemented. |
| 12 | Binomial valuation | 12.1–12.11 (11) | CRR European/American tree with early exercise | Recombining tree only; no calibration to an implied surface. |
| 13 | Stochastic process foundations | 13.1–13.7 (7) | Seeded Gaussian draws and GBM path simulation | No symbolic stochastic calculus or general Itô engine. |
| 14 | Continuous-time option valuation | 14.1–14.12 (12) | Black–Scholes–Merton price and limiting cases | Constant volatility, rates and dividend yield. |
| 15 | Employee equity claims | 15.1–15.5 (5) | General early-exercise tree primitive | Employee vesting, dilution, forfeiture, and tax are not modeled. |
| 16 | Index and currency-linked options | 16.1–16.6 (6) | Dividend-yield option inputs and quanto adjustment | No currency smile, FX market data, or cross-currency curve. |
| 17 | Options on futures | 17.1–17.10 (10) | Black-76 option on a forward/futures price | No contract expiry or delivery-option logic. |
| 18 | Option sensitivities | 18.1–18.14 (14) | Delta, gamma, vega, theta, and rho | Analytic Greeks for the implemented constant-volatility model. |
| 19 | Implied volatility behavior | 19.1–19.8 (8) | Implied volatility for one option quote | No volatility smile/surface fit or arbitrage projection. |
| 20 | Numerical pricing tools | 20.1–20.8 (8) | Bisection, CRR tree, and Monte Carlo methods | Monte Carlo examples are deliberately compact and seeded. |
| 21 | Loss measurement | 21.1–21.9 (9) | Historical VaR and expected shortfall | Small sample order-statistic convention is explicit in code. |
| 22 | Volatility and correlation estimates | 22.1–22.8 (8) | EWMA and one-step GARCH variance updates | No covariance matrix estimation or parameter fitting. |
| 23 | Counterparty and default risk | 23.1–23.10 (10) | Flat hazard survival/default probabilities | No rating migration or calibrated credit curve. |
| 24 | Credit-risk transfer | 24.1–24.11 (11) | Flat-hazard CDS approximation, CVA, tranche loss | No scheduled premium dates, auction, or collateral engine. |
| 25 | Non-vanilla option payoffs | 25.1–25.16 (16) | Digital, Asian, barrier, and exchange options | Barrier monitoring is discrete; no lookback engine or bridge correction. |
| 26 | Expanded models and methods | 26.1–26.8 (8) | Vasicek bond price and numerical methods above | No model calibration, convertible-bond engine, or lattice calibration. |
| 27 | Pricing-measure concepts | 27.1–27.8 (8) | Risk-neutral GBM simulation convention | No measure-theory library or formal martingale verification. |
| 28 | Standard rate-option models | 28.1–28.5 (5) | Black-76 forward option primitive | No cap/floor/swaption volatility calibration. |
| 29 | Pricing adjustments | 29.1–29.3 (3) | Quanto expectation adjustment | Convexity and timing adjustments are not included as full pricing models. |
| 30 | Short-rate models | 30.1–30.9 (9) | One-factor Vasicek zero-coupon bond price | No multi-factor, time-dependent, or calibrated short-rate model. |
| 31 | Forward-rate models | 31.1–31.3 (3) | One-factor HJM drift identity | No forward-rate simulation or LMM implementation. |
| 32 | Further swap structures | 32.1–32.7 (7) | Swap rate and NPV functions | No basis, collateral, or cross-currency swap engine. |
| 33 | Commodity and weather contracts | 33.1–33.8 (8) | Commodity forward and heating-degree-day payoff | No storage optimization, inventory, or weather-data feed. |
| 34 | Investment-timing options | 34.1–34.5 (5) | American binomial tree as an investment-timing analogy | Project cash flows and strategic interactions are not modeled. |
| 35 | Risk-control lessons | 35.1–35.3 (3) | User-specified stress P&L and capital-budget check | No historical mishap narrative or incident database. |
| 36 | Market-convention localization | 36.1–36.3 (3) | Generic, parameterized day-count/interest example | No country-specific legal, regulatory, or exchange claims. |
| **Total** | **1.1–36.3** | **36 chapters; 293 section identifiers** | **Inventory and scoped lab map, not full-book reproduction.** |

## Exclusions and review status

- No full-text review of either referenced book is claimed.
- The PDF supplied by link is not included in the repository.
- No textbook prose, exercise statements, worked examples, diagrams, or answer
  keys are copied.
- The implementation is a learning tool. Users should validate models and
  conventions independently before using them for real contracts or decisions.
