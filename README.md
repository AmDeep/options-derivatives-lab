# Options Derivatives Lab

An educational, local-first laboratory for pricing and risk experiments in
Rust and C++. The two implementations use the same deterministic scenarios so
you can compare their outputs and tests.

## What is included

- European options: Black–Scholes–Merton, Black-76, put-call parity, Greeks,
  implied volatility, and terminal payoff.
- Lattice and simulation methods: CRR European/American options, antithetic
  European Monte Carlo, arithmetic Asian calls, and discretely monitored
  down-and-out calls.
- Market and rates models: equity and commodity forwards, bond present value,
  duration/convexity, par and payer swaps, generic simple-interest day-count
  checks, margin settlement, and a one-factor Vasicek zero-coupon model.
- Risk and credit: historical VaR/expected shortfall, EWMA and GARCH variance
  updates, delta-gamma stress P&L, configurable loss-budget checks, survival
  probabilities, a flat-hazard CDS approximation, tranche loss, and a discrete
  CVA calculation.
- Additional examples: a digital option, a Margrabe exchange option, a
  one-factor HJM drift identity, a quanto expectation adjustment, and a
  synthetic heating-degree-day payoff.

These are compact teaching models, not a complete trading or risk platform.
Each model's assumptions and known boundaries are called out in code and in
the [coverage map](docs/coverage-hull-8e.md). In particular, the CDF uses the
Abramowitz–Stegun 7.1.26 approximation; market data calibration, production
curves, full volatility surfaces, stochastic volatility, full LMM calibration,
and complete exchange-traded contract conventions are out of scope.

## Run locally

Requirements: Rust toolchain, a C++17 compiler, Make, Python 3, and Bash. No
external Rust or Python packages are required.

```sh
./scripts/verify.sh
```

Run either executable on its own:

```sh
cargo run --manifest-path rust/Cargo.toml
make -C cpp run
```

The Rust library is in `rust/src/`; the C++17 library and CLI are in `cpp/`.
The shared executable scenario prints CSV to standard output. The tests check
formula identities, bounds, numerical convergence, Monte Carlo uncertainty,
and representative risk/credit calculations. The verification script also
compares the Rust and C++ CSV outputs.

## Published chapter/section coverage

The linked source is the eighth edition. The [coverage ledger](docs/coverage-hull-8e.md)
maps all 36 chapters and all 293 numbered subsection identifiers listed by the
publisher. That ledger is an inventory and scope map, not a claim that every
textbook explanation has been read or reproduced. Where a full market model
would require data, calibration, or material outside the repository, the
ledger says so instead of presenting a toy as a complete implementation.

The repository does not copy textbook prose, tables, diagrams, examples,
exercises, or solutions. It does not include the linked textbook PDF.

## Results and risk discipline

`results/reference-output.csv` is the output of the included deterministic
scenario, generated locally by the Rust executable. `results/validation.md`
records the commands and actual local check outcome. The scenario uses
synthetic inputs, not live or historical market data.

The [risk-discipline note](docs/risk-discipline.md) applies a few general,
configurable guardrails to simulations: state assumptions, set a capital-at-risk
budget, stress adverse scenarios, and distinguish hedges from speculative
positions. These are educational controls, not investment recommendations.

## Sources and license boundary

See [sources](docs/sources.md) and [NOTICE.md](NOTICE.md). The MIT license
applies only to original source code. It does not license the project
documentation, either referenced book, or any third-party material.
