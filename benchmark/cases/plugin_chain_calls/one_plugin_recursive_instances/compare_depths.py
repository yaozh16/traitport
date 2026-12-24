#!/usr/bin/env python3
"""Compare all implementations at each requested instance depth."""
import argparse
import csv
from datetime import datetime
import os
from pathlib import Path
import random
from statistics import median
import subprocess
import sys

CASE = Path(__file__).resolve().parent
sys.dont_write_bytecode = True
sys.path.insert(0, str(CASE.parents[2] / "run"))
from build import Build
from catalog import Case
from constants import IMPLEMENTATIONS, RESULTS, ROUNDS, SEED, WORKSPACE


def expected_result(depth, seed, count):
    """Evaluate the layers iteratively from leaf to root."""
    mask = (1 << 64) - 1
    layers = []
    for _ in range(depth):
        seed = (seed + 0x9e3779b97f4a7c15) & mask
        bits = ((seed ^ (seed >> 30)) * 0xbf58476d1ce4e5b9) & mask
        bits = ((bits ^ (bits >> 27)) * 0x94d049bb133111eb) & mask
        bits ^= bits >> 31
        layers.append((1 + (bits & 15), (bits >> 4) & 7))
    layers.reverse()
    previous_result = 0x12345678
    for i in range(count):
        previous_result = 1000 + ((previous_result ^ i) & 0xffff)
        factor = 1 + (i & 15)
        for scale, attenuation in layers:
            previous_result += factor * scale - (previous_result // 256) * attenuation
    return previous_result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--depths", type=int, nargs="+", default=[1, 2, 4, 8, 16])
    parser.add_argument("--seed", type=int, default=17, help="root instance seed")
    parser.add_argument("--rounds", type=int, default=ROUNDS)
    case = Case.discover()[CASE.relative_to(WORKSPACE / "cases").as_posix()]
    parser.add_argument("--iterations", type=int, default=case.iterations)
    parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    parser.add_argument("--output", type=Path, help="new directory for build log and CSV files")
    args = parser.parse_args()
    if not all(1 <= d < 2**32 for d in args.depths) or not 0 <= args.seed < 2**64:
        parser.error("depth must be a positive u32 and seed must be a u64")
    if min(args.rounds, args.iterations) < 1 or args.cpu not in os.sched_getaffinity(0):
        parser.error("rounds and iterations must be positive and CPU must be available")
    depths = list(dict.fromkeys(args.depths))
    out = args.output or RESULTS.parent / "exp" / case.name / datetime.now().strftime("%Y%m%d-%H%M%S-%f")
    out.mkdir(parents=True, exist_ok=False)
    implementations = [case.implementation(name) for name in IMPLEMENTATIONS]
    Build.run(out, implementations)
    expected = {d: expected_result(d, args.seed, args.iterations) for d in depths}
    jobs = [(d, item) for d in depths for item in implementations]
    times = {(d, item.name): [] for d, item in jobs}
    rng = random.Random(SEED)
    with (out / "samples.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["round", "depth", "seed", "cpu", "implementation", "iterations", "cpu_ns", "wall_ns", "checksum"])
        for trial in range(1, args.rounds + 1):
            for depth, item in rng.sample(jobs, len(jobs)):
                command = ["taskset", "-c", str(args.cpu), str(item.host), str(item.plugin_directory),
                           str(args.iterations), str(depth), str(args.seed)]
                fields = subprocess.check_output(command, text=True).strip().split(",")
                cpu, wall, _, checksum = map(int, fields[4:])
                if checksum != expected[depth]:
                    raise ValueError(f"{item.name} returned {checksum} at depth {depth}, expected {expected[depth]}")
                writer.writerow([trial, depth, args.seed, args.cpu, item.name, args.iterations, cpu, wall, checksum])
                times[depth, item.name].append(cpu / args.iterations)
            stream.flush()
    with (out / "medians.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["depth", *IMPLEMENTATIONS])
        for depth in depths:
            values = [f"{median(times[depth, name]):.3f}" for name in IMPLEMENTATIONS]
            writer.writerow([depth, *values])
    print(f"Median CPU ns per root call\n{(out / 'medians.csv').read_text()}Raw samples in {out}")


if __name__ == "__main__":
    main()
