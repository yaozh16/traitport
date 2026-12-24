#!/usr/bin/env python3
"""Build and measure the independent benchmark cases, then publish local/bench/log.md."""
import argparse
from datetime import datetime, timezone
import json
import os
import platform
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True

from build import Build
from catalog import Case
from constants import IMPLEMENTATIONS, RESULTS, ROOT, ROUNDS, SCALE, SEED
from readme import PerformanceTable
from report import Report
from sampling import Sampling


class Runner:
    def __init__(self):
        self.catalog = Case.discover()
        self.cases = self.catalog
        parser = argparse.ArgumentParser(
            description=__doc__,
            epilog="Builds use the nightly pinned in the repository's rust-toolchain.toml.",
            formatter_class=argparse.ArgumentDefaultsHelpFormatter,
        )
        parser.add_argument("--cases", nargs="+", choices=self.cases, metavar="CASE",
                            help="measure only these category/variant paths; omitted means all cases")
        parser.add_argument("--implementations", nargs="+", choices=IMPLEMENTATIONS, metavar="IMPLEMENTATION",
                            help="measure only these implementations; omitted means all, including C ABI and static controls")
        parser.add_argument("--rounds", type=int, default=ROUNDS,
                            help="independent sample processes per case and implementation")
        parser.add_argument("--scale", type=float, default=SCALE,
                            help="multiply iteration counts unless the case declares fixed iterations")
        parser.add_argument("--case-param", action="append", default=[], metavar="CASE:NAME=VALUE",
                            help="override an integer parameter declared in a selected case's case.toml (repeatable)")
        parser.add_argument("--seed", type=int, default=SEED,
                            help="random seed for the execution order within each round; does not change workload input")
        parser.add_argument("--cpu", type=int, default=min(os.sched_getaffinity(0)),
                            help="logical CPU for sample processes; default is the first CPU allowed by this process's affinity")
        parser.add_argument("--list", action="store_true",
                            help="print case names, default iteration counts and implementation names, then exit without building")
        parser.add_argument("--update-readme", action=argparse.BooleanOptionalAction, default=True,
                            help="refresh comparison SVGs with new measurements and retained results")
        PerformanceTable.add_color_argument(parser)
        self.options = parser.parse_args()
        if self.options.list:
            case_width = max(map(len, self.cases))
            for case in self.cases.values():
                print(f"{case.name:{case_width}} {case.iterations:>12,}  {case.title}")
                for name, specification in case.parameters.items():
                    print(f"  {name}={specification['default']}: {specification.get('help', '')}")
            print("\nImplementations:")
            implementation_width = max(map(len, IMPLEMENTATIONS))
            for name, title in IMPLEMENTATIONS.items():
                print(f"{name:{implementation_width}} {title}")
            self.implementations = []
            return
        if self.options.rounds < 1 or not (0 < self.options.scale < float("inf")):
            parser.error("rounds and scale must be positive; scale must be finite")
        if self.options.cpu not in os.sched_getaffinity(0):
            parser.error("the selected CPU is outside this process's allowed affinity")
        selected = self.options.cases or self.cases
        self.cases = {name: self.cases[name] for name in dict.fromkeys(selected)}
        try:
            self.case_parameters = Case.configure(self.cases, self.options.case_param)
        except ValueError as error:
            parser.error(str(error))
        names = dict.fromkeys(self.options.implementations or IMPLEMENTATIONS)
        self.incremental = bool(self.options.cases or self.options.implementations)
        self.implementations = [item for case in self.cases.values() for name in names
                                if (item := case.implementation(name)).available]
        if not self.implementations:
            parser.error("the selected cases and implementations have no applicable hosts")

    @staticmethod
    def command_output(command):
        return subprocess.check_output(command, cwd=ROOT, text=True).strip()

    def environment(self, output):
        result = vars(self.options).copy()
        result.update({
            "run": output.name,
            "status": "running",
            "revision": self.command_output(["git", "rev-parse", "HEAD"]),
            "git_status": self.command_output(["git", "status", "--short"]),
            "rustc": self.command_output(["rustc", "-Vv"]),
            "cargo": self.command_output(["cargo", "-V"]),
            "platform": platform.platform(),
            "cpu_info": Path("/proc/cpuinfo").read_text(),
            "cases": {case.name: case.snapshot(self.case_parameters[case.name])
                      for case in self.cases.values()},
            "implementations": list(dict.fromkeys(item.name for item in self.implementations)),
            "build_environment": {key: value for key, value in os.environ.items()
                                  if key in ("RUSTFLAGS", "RUSTDOCFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTUP_TOOLCHAIN")
                                  or key.startswith("CARGO_PROFILE_")},
            "started_utc": datetime.now(timezone.utc).isoformat(),
        })
        return result

    def run(self):
        if self.options.list:
            return
        print(f"[start] {len(self.cases)} cases, {len(self.implementations)} case/implementation pairs, "
              f"{self.options.rounds} rounds, scale={self.options.scale:g}, CPU={self.options.cpu}, "
              f"order seed={self.options.seed}", flush=True)
        output = RESULTS / datetime.now().strftime("%Y%m%d-%H%M%S-%f")
        output.mkdir(parents=True)
        print(f"[output] {output}", flush=True)
        environment = self.environment(output)
        save = lambda: Report.write_atomic(output / "environment.json", json.dumps(environment, indent=2) + "\n")
        save()
        try:
            environment["build_command"] = Build.run(output, self.implementations if self.incremental else None)
            save()
            rows = Sampling(self.options, self.implementations, self.case_parameters).collect(output)
            print("[report] calculating medians and paired uncertainty", flush=True)
            _, rendered = Report(rows).publish(output, environment, self.catalog if self.incremental else None)
            environment["status"] = "completed"
            environment["finished_utc"] = datetime.now(timezone.utc).isoformat()
            save()
            # The latest log changes only after every requested sample has succeeded.
            Report.write_atomic(RESULTS / "log.md", rendered)
            print(f"[done] report: {output / 'report.md'}\n[done] latest log: {RESULTS / 'log.md'}", flush=True)
        except BaseException as error:
            environment["status"] = "interrupted" if isinstance(error, KeyboardInterrupt) else "failed"
            environment["error"] = str(error)
            save()
            print(f"[{environment['status']}] partial samples remain in {output}; previous log is unchanged", file=sys.stderr, flush=True)
            raise
        if self.options.update_readme:
            table = PerformanceTable(output, self.options.color_threshold)
            if not table.complete:
                print("[report] some pairs have no measurements yet, keeping existing SVGs", flush=True)
                return
            table.update()
            print(f"[done] updated comparison tables in {PerformanceTable.OUTPUT_DIRECTORY} from {output}", flush=True)


if __name__ == "__main__":
    Runner().run()
