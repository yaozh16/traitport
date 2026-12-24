"""Snapshot built hosts or compare them in randomized, CPU-pinned paired rounds."""
import argparse
import hashlib
import json
import os
import platform
from pathlib import Path
import random
import re
import shutil
import statistics
import subprocess

from verify import IMPLEMENTATIONS, PREFIX, expected


class Measurement:
    def __init__(self, options):
        self.options = options
        self.current = Path(__file__).resolve().parents[3] / "target/release"
        self.output = options.output.resolve()
        self.output.mkdir(parents=True, exist_ok=True)

    def snapshot(self):
        directory = self.output / "artifacts"
        directory.mkdir(exist_ok=True)
        for implementation in IMPLEMENTATIONS:
            sources = [self.current / f"{PREFIX}_{implementation}_host"]
            if implementation != "static_trait_object_calls":
                sources.append(self.current / f"lib{PREFIX}_{implementation}_plugin_a.so")
            for source in sources:
                shutil.copy2(source, directory / source.name)
        manifest = {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                    for path in directory.iterdir()}
        (self.output / "artifacts.json").write_text(json.dumps(manifest, indent=2) + "\n")
        return directory

    def run(self):
        current = self.snapshot()
        versions = {"current": current}
        if self.options.baseline:
            versions["before"] = self.options.baseline.resolve() / "artifacts"
        environment = dict(vars(self.options))
        environment = {key: str(value) if isinstance(value, Path) else value
                       for key, value in environment.items()}
        environment["rustc"] = subprocess.check_output(["rustc", "-Vv"], text=True)
        environment["revision"] = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
        environment["platform"] = platform.platform()
        environment["cpu_info"] = Path("/proc/cpuinfo").read_text()
        (self.output / "environment.json").write_text(json.dumps(environment, indent=2) + "\n")
        rng = random.Random(70119)
        references = {methods: expected(self.options.iterations, methods) for methods in self.options.methods}
        rows = []
        with (self.output / "samples.jsonl").open("w") as stream:
            for trial in range(self.options.rounds):
                order = [(version, implementation, methods, population)
                         for version in versions for implementation in IMPLEMENTATIONS
                         for methods in self.options.methods for population in self.options.populations]
                rng.shuffle(order)
                for version, implementation, methods, population in order:
                    directory = versions[version]
                    host = directory / f"{PREFIX}_{implementation}_host"
                    command = ["taskset", "-c", str(self.options.cpu), str(host), str(directory),
                               str(self.options.iterations), str(methods), str(population)]
                    result = subprocess.run(command, text=True, capture_output=True, check=True)
                    load, _, prepare, _, cpu, _, rss, checksum = map(int, result.stdout.strip().split(","))
                    assert checksum == references[methods], (command, checksum, references[methods])
                    size = re.search(r"object_bytes=(\d+), population_bytes=(\d+)", result.stderr)
                    row = dict(trial=trial, version=version, implementation=implementation, methods=methods,
                               population=population, load_ns=load, prepare_ns=prepare,
                               call_ns=cpu / self.options.iterations, rss_kib=rss,
                               object_bytes=int(size[1]), population_bytes=int(size[2]), checksum=checksum)
                    rows.append(row)
                    stream.write(json.dumps(row) + "\n")
                    stream.flush()
                print(f"round {trial + 1}/{self.options.rounds} saved", flush=True)
        summaries = []
        for version in versions:
            for implementation in IMPLEMENTATIONS:
                for methods in self.options.methods:
                    for population in self.options.populations:
                        selected = [r for r in rows if (r["version"], r["implementation"], r["methods"], r["population"])
                                    == (version, implementation, methods, population)]
                        summary = dict(version=version, implementation=implementation, methods=methods, population=population)
                        for key in ("load_ns", "prepare_ns", "call_ns", "rss_kib", "object_bytes", "population_bytes"):
                            summary[key] = statistics.median(r[key] for r in selected)
                        summaries.append(summary)
        (self.output / "summary.json").write_text(json.dumps(summaries, indent=2) + "\n")
        if "before" in versions:
            self.compare(rows, summaries)

    def compare(self, rows, summaries):
        rng = random.Random(1741)
        comparisons = []
        for current in (row for row in summaries if row["version"] == "current"):
            key = {name: current[name] for name in ("implementation", "methods", "population")}
            pair = {version: sorted((r for r in rows if r["version"] == version
                                     and all(r[k] == v for k, v in key.items())), key=lambda r: r["trial"])
                    for version in ("before", "current")}
            metrics = {}
            for metric in ("prepare_ns", "call_ns", "rss_kib"):
                before = [r[metric] for r in pair["before"]]
                after = [r[metric] for r in pair["current"]]
                draws = []
                for _ in range(2000):
                    indices = rng.choices(range(len(before)), k=len(before))
                    draws.append(100 * (1 - statistics.median(after[i] for i in indices)
                                        / statistics.median(before[i] for i in indices)))
                draws.sort()
                metrics[metric] = dict(before=statistics.median(before), after=statistics.median(after),
                                       reduction_percent=100 * (1 - statistics.median(after) / statistics.median(before)),
                                       reduction_ci95=[draws[49], draws[1949]])
            comparisons.append(dict(**key, metrics=metrics))
        (self.output / "comparison.json").write_text(json.dumps(comparisons, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--rounds", type=int, default=10)
    parser.add_argument("--iterations", type=int, default=1000000)
    parser.add_argument("--methods", type=int, nargs="+", default=[1, 4, 16, 64], choices=[1, 4, 16, 64])
    parser.add_argument("--populations", type=int, nargs="+", default=[32, 65536])
    parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)))
    Measurement(parser.parse_args()).run()
