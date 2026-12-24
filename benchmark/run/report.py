"""Summarize new samples and retain earlier measurements for unselected pairs."""
from collections import defaultdict
import json
from pathlib import Path
import random
from statistics import median
from tempfile import TemporaryDirectory

from constants import BOOTSTRAP_DRAWS, BOOTSTRAP_PERCENTILE_INDICES, BOOTSTRAP_SEED, IMPLEMENTATIONS


class Report:
    def __init__(self, rows):
        self.groups = defaultdict(lambda: defaultdict(dict))
        for row in rows:
            self.groups[row["case"]][row["implementation"]][row["round"]] = row

    @staticmethod
    def uncertainty(candidate, reference):
        # Resample whole rounds. Keep the former seed, 2,000 draws and percentile ranks.
        rounds = sorted(candidate)
        if len(rounds) < 3:
            return None
        center = 100 * (median(candidate.values()) / median(reference.values()) - 1)
        rng = random.Random(BOOTSTRAP_SEED)
        estimates = []
        for _ in range(BOOTSTRAP_DRAWS):
            draw = rng.choices(rounds, k=len(rounds))
            control = median(reference[i] for i in draw)
            if control <= 0:
                return None
            estimates.append(100 * (median(candidate[i] for i in draw) / control - 1))
        estimates.sort()
        return max(abs(estimates[index] - center) for index in BOOTSTRAP_PERCENTILE_INDICES)

    @staticmethod
    def median_uncertainty(samples):
        # Resample this implementation's rounds to estimate its own median's margin.
        rounds = sorted(samples, key=int)
        if len(rounds) < 3:
            return None
        center = median(samples.values())
        rng = random.Random(BOOTSTRAP_SEED)
        estimates = []
        for _ in range(BOOTSTRAP_DRAWS):
            draw = rng.choices(rounds, k=len(rounds))
            estimates.append(median(samples[i] for i in draw))
        estimates.sort()
        return max(abs(estimates[index] - center) for index in BOOTSTRAP_PERCENTILE_INDICES)

    @classmethod
    def cpu_cell(cls, value):
        # Both reports use the stored full-precision samples, including older runs.
        text = f"{value['cpu_ns']:,.3f}"
        margin = cls.median_uncertainty(value["cpu_samples"])
        if margin is not None:
            text += f" ± {margin:.3f}"
        return text

    def summarize(self):
        result = {}
        for case, implementations in self.groups.items():
            result[case] = {}
            reference = implementations.get("c_abi_shared_library")
            baseline = {i: row["cpu_ns"] / row["iterations"] for i, row in reference.items()} if reference else None
            for name, samples in implementations.items():
                cpu = {i: row["cpu_ns"] / row["iterations"] for i, row in samples.items()}
                value = {field: median(row[field] / row["iterations"] for row in samples.values())
                         for field in ("cpu_ns", "wall_ns")}
                value.update({field: median(row[field] for row in samples.values())
                              for field in ("load_cpu_ns", "load_wall_ns", "prepare_cpu_ns", "prepare_wall_ns",
                                            "peak_kib", "host_bytes", "plugin_bytes")})
                value["rounds"] = len(samples)
                value["cpu_samples"] = cpu
                if baseline and median(baseline.values()) > 0:
                    value["relative_percent"] = 100 * (median(cpu.values()) / median(baseline.values()) - 1)
                    value["paired_95_margin"] = self.uncertainty(cpu, baseline)
                result[case][name] = value
        return result

    @staticmethod
    def completed_runs(directory):
        paths = sorted(directory.glob("*/environment.json"),
                       key=lambda path: path.stat().st_mtime_ns, reverse=True)
        for path in paths:
            saved = json.loads(path.read_text())
            if saved.get("status") == "completed" and (path.parent / "summary.json").is_file():
                yield path.parent, saved

    @staticmethod
    def merge(summary, environment, directory, catalog):
        # Keep the newest result for each pair. A rerun replaces all its old rounds.
        missing = {(case.name, name) for case in catalog.values() for name in IMPLEMENTATIONS
                   if case.implementation(name).available and name not in summary.get(case.name, {})}
        requested = len(missing)
        for source, saved in Report.completed_runs(directory):
            if not missing:
                break
            previous = json.loads((source / "summary.json").read_text())
            for case, group in previous.items():
                for name, value in group.items():
                    if (case, name) not in missing:
                        continue
                    if case not in environment["cases"]:
                        spec = saved.get("cases", {}).get(case) or saved.get("inherited_cases", {}).get(case)
                        if spec is None:
                            continue
                        environment.setdefault("inherited_cases", {}).setdefault(case, spec)
                    value.setdefault("source_run", saved["run"])
                    summary.setdefault(case, {})[name] = value
                    missing.remove((case, name))

        # A fresh C ABI measurement changes the comparison for every retained peer.
        # Rounds from separate processes in different runs cannot be paired.
        for group in summary.values():
            reference = group.get("c_abi_shared_library")
            for value in group.values():
                if not reference or not reference["cpu_ns"]:
                    value.pop("relative_percent", None)
                    value.pop("paired_95_margin", None)
                elif value.get("source_run") != reference.get("source_run"):
                    value["relative_percent"] = 100 * (value["cpu_ns"] / reference["cpu_ns"] - 1)
                    value["paired_95_margin"] = None
        environment["reused_pairs"] = requested - len(missing)
        print(f"[report] reused {environment['reused_pairs']} earlier results", flush=True)

    @staticmethod
    def case_specs(environment):
        # Labels and operation parameters come from the measured run, never from
        # today's case catalog or unrelated runner options.
        if "cases" not in environment:
            raise ValueError("run has no saved case metadata; regenerate it with the current benchmark runner")
        display_fields = {"title", "workload", "variant", "order", "operation",
                          "parameters", "unavailable_implementations"}
        specs = {}
        for name, recorded in (environment.get("inherited_cases", {}) | environment["cases"]).items():
            missing = display_fields.difference(recorded)
            if missing:
                raise ValueError(f"saved metadata for {name} is missing {', '.join(sorted(missing))}; "
                                 "regenerate it with the current benchmark runner")
            specs[name] = recorded
        return dict(sorted(specs.items(), key=lambda item: (item[1]["order"], item[0])))

    @staticmethod
    def case_title(spec):
        parameters = spec["parameters"]
        suffix = ", ".join(f"{name}={value}" for name, value in sorted(parameters.items()))
        return spec["title"] + (f" ({suffix})" if suffix else "")

    def markdown(self, summary, environment):
        specs = self.case_specs(environment)
        lines = ["# Benchmark", "", f"Run: `{environment['run']}`; revision: `{environment['revision']}`.",
                 f"Rounds: {environment['rounds']}; scale: {environment['scale']:g}; "
                 f"order seed: {environment['seed']}; CPU: {environment['cpu']}.", "",
                 "CPU and wall time are medians in ns/op. Each case defines its measured operation and setup scope.",
                 "C ABI shared library is the comparison reference. Relative CPU uncertainty is the paired "
                 "95% bootstrap margin in percentage points (2,000 draws). A dash marks unavailable results.", ""]
        if environment.get("reused_pairs"):
            lines += [f"This report reuses {environment['reused_pairs']} earlier results. "
                      "Run settings above apply to new samples. See `source_run` in `summary.json` "
                      "for the origin of each retained result.", ""]
        for name, spec in specs.items():
            if name in summary and spec["operation"]:
                operation = spec["operation"].format(**spec["parameters"])
                lines += [f"{self.case_title(spec)}: {operation}", ""]
        names = [name for name in IMPLEMENTATIONS if any(name in values for values in summary.values())]
        for field, title, precision in (("cpu_ns", "CPU (ns/op)", 3), ("wall_ns", "Wall (ns/op)", 3),
                                        ("peak_kib", "Peak RSS (KiB)", 0), ("host_bytes", "Host bytes", 0),
                                        ("plugin_bytes", "Plugin bytes (all required images)", 0),
                                        ("load_cpu_ns", "Loading CPU (ns/sample)", 0),
                                        ("prepare_cpu_ns", "Preparation CPU (ns/sample)", 0)):
            lines += [f"## {title}", "", "| Case | " + " | ".join(IMPLEMENTATIONS[name] for name in names) + " |",
                      "| --- | " + " | ".join("---:" for _ in names) + " |"]
            for case, spec in specs.items():
                if case not in summary:
                    continue
                cells = []
                for name in names:
                    value = summary[case].get(name)
                    if value is None or name in spec["unavailable_implementations"]:
                        cells.append("-")
                    elif field == "cpu_ns" and name == "c_abi_shared_library":
                        cells.append(self.cpu_cell(value))
                    else:
                        cells.append(f"{value[field]:,.{precision}f}")
                lines.append("| " + self.case_title(spec) + " | " + " | ".join(cells) + " |")
            lines.append("")
        lines += ["## CPU relative to C ABI shared library", "", "| Case | Implementation | Change | Paired 95% margin |",
                  "| --- | --- | ---: | ---: |"]
        for case, spec in specs.items():
            unavailable = spec["unavailable_implementations"]
            if "c_abi_shared_library" in unavailable:
                continue
            for name, value in summary.get(case, {}).items():
                if name == "c_abi_shared_library" or "relative_percent" not in value or name in unavailable:
                    continue
                margin = value["paired_95_margin"]
                lines.append(f"| {self.case_title(spec)} | {IMPLEMENTATIONS[name]} | {value['relative_percent']:+.2f}% | "
                             + (f"±{margin:.2f} pp" if margin is not None else "—") + " |")
        return "\n".join(lines) + "\n"

    @staticmethod
    def write_atomic(path, contents):
        # Use a separate temporary path for each writer on the destination filesystem.
        with TemporaryDirectory(dir=path.parent) as directory:
            temporary = Path(directory) / path.name
            temporary.write_text(contents, encoding="utf-8")
            temporary.replace(path)

    def publish(self, output, environment, catalog=None):
        summary = self.summarize()
        if catalog is not None:
            self.merge(summary, environment, output.parent, catalog)
        self.write_atomic(output / "summary.json", json.dumps(summary, indent=2) + "\n")
        rendered = self.markdown(summary, environment)
        self.write_atomic(output / "report.md", rendered)
        return summary, rendered
