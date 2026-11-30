"""Run randomized paired rounds and save each finished sample immediately."""
import csv
import os
import random
import subprocess
import sys

from constants import COLUMNS


class Sampling:
    def __init__(self, options, implementations, case_parameters):
        self.options = options
        self.implementations = implementations
        self.case_parameters = case_parameters

    def collect(self, output):
        rng = random.Random(self.options.seed)
        rows = []
        sizes = {item.host: (item.host.stat().st_size, sum(path.stat().st_size for path in item.plugins))
                 for item in self.implementations}
        with (output / "samples.csv").open("w", newline="") as stream:
            writer = csv.DictWriter(stream, fieldnames=COLUMNS)
            writer.writeheader()
            for trial in range(1, self.options.rounds + 1):
                order = list(self.implementations)
                rng.shuffle(order)
                checksums = {}
                for position, item in enumerate(order, 1):
                    count = item.case.sample_count(self.options.scale)
                    print(f"[sample] round {trial}/{self.options.rounds}, {position}/{len(order)}: "
                          f"{item.case.name} / {item.label}; {count:,} iterations", flush=True)
                    command = [str(item.host), str(item.plugin_directory), str(count)]
                    command.extend(item.case.arguments(self.case_parameters[item.case.name]))
                    # Pin only the measured child; the parent remains blocked during its timer.
                    try:
                        result = subprocess.run(["taskset", "--cpu-list", str(self.options.cpu), *command],
                                                check=True, text=True, capture_output=True)
                    except subprocess.CalledProcessError as error:
                        print(error.stderr, file=sys.stderr, flush=True)
                        raise
                    values = tuple(map(int, result.stdout.strip().split(",")))
                    load_cpu, load_wall, prepare_cpu, prepare_wall, cpu, wall, rss, checksum = values
                    if checksums.setdefault(item.case.name, checksum) != checksum:
                        raise ValueError(f"checksum differs: round {trial}, {item.case.name}/{item.name}")
                    host_bytes, plugin_bytes = sizes[item.host]
                    row = dict(zip(COLUMNS, (trial, item.case.name, item.name, count, load_cpu, load_wall,
                                            prepare_cpu, prepare_wall, cpu, wall, rss, checksum,
                                            host_bytes, plugin_bytes), strict=True))
                    rows.append(row)
                    writer.writerow(row)
                    stream.flush()
                    print(f"[sample] done: CPU {cpu / count:.3f} ns/op, wall {wall / count:.3f} ns/op", flush=True)
                os.fsync(stream.fileno())
                print(f"[round] {trial}/{self.options.rounds} saved", flush=True)
        return rows
