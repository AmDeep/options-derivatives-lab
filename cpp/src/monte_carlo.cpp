#include "derivatives.hpp"

#include <algorithm>
#include <cmath>
#include <numeric>
#include <optional>
#include <stdexcept>

namespace derivatives_lab {
namespace {
class XorShift64 {
public:
    explicit XorShift64(std::uint64_t seed)
        : state_(seed == 0 ? 0x9e3779b97f4a7c15ULL : seed) {}

    std::uint64_t next() {
        std::uint64_t x = state_;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        state_ = x;
        return x;
    }

    double uniform_open() {
        return (static_cast<double>(next() >> 11) + 0.5) / static_cast<double>(1ULL << 53);
    }

    double normal() {
        if (spare_) {
            const double value = *spare_;
            spare_.reset();
            return value;
        }
        const double radius = std::sqrt(-2.0 * std::log(uniform_open()));
        const double angle = 2.0 * 3.141592653589793238462643383279502884 * uniform_open();
        spare_ = radius * std::sin(angle);
        return radius * std::cos(angle);
    }

private:
    std::uint64_t state_;
    std::optional<double> spare_;
};

Estimate summarize(const std::vector<double>& values) {
    if (values.empty()) {
        throw std::invalid_argument("cannot summarize zero paths");
    }
    const double n = static_cast<double>(values.size());
    const double mean = std::accumulate(values.begin(), values.end(), 0.0) / n;
    double variance = 0.0;
    if (values.size() > 1) {
        for (double value : values) {
            variance += (value - mean) * (value - mean);
        }
        variance /= n - 1.0;
    }
    return Estimate{mean, std::sqrt(variance / n)};
}

void validate_simulation(const OptionInputs& i, std::size_t paths, std::size_t steps) {
    if (paths == 0 || steps == 0 || i.spot <= 0.0 || i.strike <= 0.0 ||
        i.volatility < 0.0 || i.maturity < 0.0) {
        throw std::invalid_argument("invalid simulation inputs");
    }
}
}

Estimate european_call(const OptionInputs& i, std::size_t antithetic_pairs, std::uint64_t seed) {
    validate_simulation(i, antithetic_pairs, 1);
    XorShift64 rng(seed);
    const double drift = (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * i.maturity;
    const double diffusion = i.volatility * std::sqrt(i.maturity);
    const double discount = std::exp(-i.rate * i.maturity);
    std::vector<double> pair_means;
    pair_means.reserve(antithetic_pairs);
    for (std::size_t n = 0; n < antithetic_pairs; ++n) {
        const double z = rng.normal();
        const double up = i.spot * std::exp(drift + diffusion * z);
        const double down = i.spot * std::exp(drift - diffusion * z);
        pair_means.push_back(0.5 * (discount * std::max(up - i.strike, 0.0)
            + discount * std::max(down - i.strike, 0.0)));
    }
    return summarize(pair_means);
}

Estimate asian_arithmetic_call(
    const OptionInputs& i,
    std::size_t paths,
    std::size_t steps,
    std::uint64_t seed) {
    validate_simulation(i, paths, steps);
    XorShift64 rng(seed);
    const double dt = i.maturity / static_cast<double>(steps);
    const double drift = (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * dt;
    const double diffusion = i.volatility * std::sqrt(dt);
    const double discount = std::exp(-i.rate * i.maturity);
    std::vector<double> payoffs;
    payoffs.reserve(paths);
    for (std::size_t n = 0; n < paths; ++n) {
        double spot = i.spot;
        double sum = spot;
        for (std::size_t step = 0; step < steps; ++step) {
            spot *= std::exp(drift + diffusion * rng.normal());
            sum += spot;
        }
        const double average = sum / static_cast<double>(steps + 1);
        payoffs.push_back(discount * std::max(average - i.strike, 0.0));
    }
    return summarize(payoffs);
}

Estimate down_and_out_call(
    const OptionInputs& i,
    double barrier,
    std::size_t paths,
    std::size_t steps,
    std::uint64_t seed) {
    validate_simulation(i, paths, steps);
    if (barrier <= 0.0) {
        throw std::invalid_argument("barrier must be positive");
    }
    XorShift64 rng(seed);
    const double dt = i.maturity / static_cast<double>(steps);
    const double drift = (i.rate - i.dividend_yield - 0.5 * i.volatility * i.volatility) * dt;
    const double diffusion = i.volatility * std::sqrt(dt);
    const double discount = std::exp(-i.rate * i.maturity);
    std::vector<double> payoffs;
    payoffs.reserve(paths);
    for (std::size_t n = 0; n < paths; ++n) {
        double spot = i.spot;
        bool alive = spot > barrier;
        for (std::size_t step = 0; step < steps; ++step) {
            spot *= std::exp(drift + diffusion * rng.normal());
            alive = alive && spot > barrier;
        }
        payoffs.push_back(alive ? discount * std::max(spot - i.strike, 0.0) : 0.0);
    }
    return summarize(payoffs);
}

}  // namespace derivatives_lab
