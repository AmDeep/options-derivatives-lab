#include "derivatives.hpp"

#include <algorithm>
#include <cmath>
#include <numeric>
#include <stdexcept>
#include <string>

namespace derivatives_lab {
namespace {
void require_finite(const std::vector<double>& values, const char* label) {
    for (double value : values) {
        if (!std::isfinite(value)) {
            throw std::invalid_argument(std::string(label) + " must be finite");
        }
    }
}
}

std::pair<double, double> historical_var_es(const std::vector<double>& losses, double confidence) {
    require_finite(losses, "losses");
    require_finite({confidence}, "confidence");
    if (losses.empty() || confidence <= 0.0 || confidence >= 1.0) {
        throw std::invalid_argument("losses non-empty and confidence in (0, 1) required");
    }
    std::vector<double> sorted = losses;
    std::sort(sorted.begin(), sorted.end());
    const std::size_t index = std::min(
        static_cast<std::size_t>(std::ceil(confidence * sorted.size())) - 1,
        sorted.size() - 1);
    const double var = sorted[index];
    const double es = std::accumulate(sorted.begin() + static_cast<std::ptrdiff_t>(index), sorted.end(), 0.0)
        / static_cast<double>(sorted.size() - index);
    return {var, es};
}

double ewma_variance(const std::vector<double>& returns, double decay) {
    require_finite(returns, "returns");
    require_finite({decay}, "EWMA decay");
    if (returns.empty() || decay <= 0.0 || decay >= 1.0) {
        throw std::invalid_argument("returns non-empty and decay in (0, 1) required");
    }
    double variance = returns.front() * returns.front();
    for (std::size_t n = 1; n < returns.size(); ++n) {
        variance = decay * variance + (1.0 - decay) * returns[n] * returns[n];
    }
    return variance;
}

double garch_next_variance(double omega, double alpha, double beta, double last_variance, double last_return) {
    require_finite({omega, alpha, beta, last_variance, last_return}, "GARCH inputs");
    if (omega < 0.0 || alpha < 0.0 || beta < 0.0 || alpha + beta >= 1.0 || last_variance < 0.0) {
        throw std::invalid_argument("GARCH requires non-negative parameters and alpha + beta < 1");
    }
    return omega + alpha * last_return * last_return + beta * last_variance;
}

double delta_gamma_pnl(double delta, double gamma, double spot_change) {
    require_finite({delta, gamma, spot_change}, "scenario inputs");
    return delta * spot_change + 0.5 * gamma * spot_change * spot_change;
}

bool loss_budget_check(double max_stress_loss, double capital_budget) {
    require_finite({max_stress_loss, capital_budget}, "loss budget inputs");
    if (max_stress_loss < 0.0 || capital_budget < 0.0) {
        throw std::invalid_argument("loss and budget must be non-negative magnitudes");
    }
    return max_stress_loss <= capital_budget;
}

}  // namespace derivatives_lab
