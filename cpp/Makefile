ifeq ($(origin CXX),default)
CXX := g++
endif
CXXFLAGS ?= -std=c++17 -O2 -Wall -Wextra -Wpedantic
CPPFLAGS ?= -Iinclude

BUILD_DIR := build
SOURCES := src/options.cpp src/market.cpp src/risk.cpp src/credit.cpp src/advanced.cpp src/monte_carlo.cpp

.PHONY: all run test clean

all: $(BUILD_DIR)/derivatives-lab

$(BUILD_DIR):
	mkdir -p $(BUILD_DIR)

$(BUILD_DIR)/derivatives-lab: $(SOURCES) src/main.cpp include/derivatives.hpp | $(BUILD_DIR)
	$(CXX) $(CPPFLAGS) $(CXXFLAGS) $(SOURCES) src/main.cpp -o $@

$(BUILD_DIR)/derivatives-tests: $(SOURCES) tests/test_main.cpp include/derivatives.hpp | $(BUILD_DIR)
	$(CXX) $(CPPFLAGS) $(CXXFLAGS) $(SOURCES) tests/test_main.cpp -o $@

run: all
	./$(BUILD_DIR)/derivatives-lab

test: $(BUILD_DIR)/derivatives-tests
	./$(BUILD_DIR)/derivatives-tests

clean:
	rm -rf $(BUILD_DIR)
