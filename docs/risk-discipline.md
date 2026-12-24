# Risk discipline for the lab

The lab accepts explicit assumptions and scenario inputs instead of fetching
live prices. A run should state its rates, volatility, horizon, path count,
seed, day-count basis, and model limitations.

The risk helpers support small, configurable checks:

1. Set a non-negative capital-at-risk budget before running a stress case.
2. Report both the modeled loss and the limit; do not treat a passing limit as
   proof that a position is safe.
3. Run adverse spot and volatility changes as scenarios, and label the
   delta-gamma approximation as local rather than a full revaluation.
4. Keep hedge positions separate from speculative positions in any caller or
   notebook built on this library.
5. Treat VaR and expected shortfall as sample-dependent summaries. Preserve
   the loss sample, confidence level, tail convention, and observation window.

These are original, broad risk-control ideas inspired by value-investing
principles such as loss awareness and avoiding overconfidence. They do not
quote, summarize, or replace *The Intelligent Investor*. This document is not
investment, legal, tax, or accounting advice.
