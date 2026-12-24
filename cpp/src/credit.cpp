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

void require_finite(const std::vector<double>& values, const char* label) {
    for (double value : values) {
        if (!std::isfinite(value)) {
            throw std::invalid_argument(std::string(label) + " must contain finite values");
        }
    }
}
}

double survival_probability(double hazard_rate, double maturity) {
    require_finite({hazard_rate, maturity}, "credit inputs");
    if (hazard_rate < 0.0 || maturity < 0.0) {
        throw std::invalid_argument("hazard and maturity must be non-negative");
    }
    return std::exp(-hazard_rate * maturity);
}

double default_probability(double hazard_rate, double maturity) {
    return 1.0 - survival_probability(hazard_rate, maturity);
}

double flat_cds_spread(double hazard_rate, double recovery_rate) {
    require_finite({hazard_rate, recovery_rate}, "CDS inputs");
    if (hazard_rate < 0.0 || recovery_rate < 0.0 || recovery_rate > 1.0) {
        throw std::invalid_argument("hazard non-negative and recovery in [0, 1] required");
    }
    // Flat-hazard, continuous-premium approximation; not a full market CDS pricer.
    return hazard_rate * (1.0 - recovery_rate);
}

double tranche_loss(double loss_fraction, double attachment, double detachment, double notional) {
    require_finite({loss_fraction, attachment, detachment, notional}, "tranche inputs");
    if (loss_fraction < 0.0 || loss_fraction > 1.0 || attachment < 0.0 ||
        attachment > 1.0 || detachment < 0.0 || detachment > 1.0 ||
        attachment >= detachment || notional < 0.0) {
        throw std::invalid_argument("invalid tranche inputs");
    }
    const double tranche_width = detachment - attachment;
    return notional * std::min(std::max(loss_fraction - attachment, 0.0) / tranche_width, 1.0);
}

double cva_from_expected_exposure(
    const std::vector<double>& epe,
    const std::vector<double>& dfs,
    double hazard_rate,
    double recovery_rate,
    const std::vector<double>& times) {
    if (epe.empty() || epe.size() != dfs.size() || epe.size() != times.size()) {
        throw std::invalid_argument("exposure, discount, and time arrays must have equal non-zero length");
    }
    require_finite(epe, "exposures");
    require_finite(dfs, "discount factors");
    require_finite(times, "times");
    if (hazard_rate < 0.0 || recovery_rate < 0.0 || recovery_rate > 1.0) {
        throw std::invalid_argument("invalid hazard or recovery rate");
    }
    const double lgd = 1.0 - recovery_rate;
    double previous_survival = 1.0;
    double cva = 0.0;
    for (std::size_t n = 0; n < epe.size(); ++n) {
        const double survival = survival_probability(hazard_rate, times[n]);
        const double default_in_period = std::max(previous_survival - survival, 0.0);
        cva += lgd * std::max(epe[n], 0.0) * dfs[n] * default_in_period;
        previous_survival = survival;
    }
    return cva;
}

}  // namespace derivatives_lab
