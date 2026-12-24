#!/usr/bin/env python3
"""Compare the Rust and C++ CSV outputs without third-party dependencies."""

import csv
import math
import sys


def load(path: str) -> dict[str, float]:
    with open(path, newline="", encoding="utf-8") as stream:
        rows = list(csv.reader(stream))
    if not rows or rows[0] != ["metric", "value"]:
        raise ValueError(f"{path}: missing metric,value header")
    values = {name: float(value) for name, value in rows[1:]}
    if len(values) != len(rows) - 1:
        raise ValueError(f"{path}: duplicate metric key")
    return values


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: check_parity.py RUST_CSV CPP_CSV", file=sys.stderr)
        return 2
    rust = load(sys.argv[1])
    cpp = load(sys.argv[2])
    if rust.keys() != cpp.keys():
        print(f"metric mismatch: Rust={sorted(rust)} C++={sorted(cpp)}", file=sys.stderr)
        return 1

    failures = []
    for name, left in rust.items():
        right = cpp[name]
        tolerance = 5e-4 if name.startswith("mc_") else 2e-8
        if not math.isclose(left, right, rel_tol=1e-9, abs_tol=tolerance):
            failures.append(f"{name}: Rust={left:.12g}, C++={right:.12g}, abs_tol={tolerance:g}")
    if failures:
        print("\n".join(failures), file=sys.stderr)
        return 1
    print(f"Rust/C++ parity passed for {len(rust)} metrics")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
