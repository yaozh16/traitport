#!/usr/bin/env python3
"""Render the README comparison tables from a completed benchmark run."""
import argparse
from dataclasses import dataclass
from html import escape
from itertools import accumulate, groupby
import json
from pathlib import Path
import sys
from textwrap import fill

sys.dont_write_bytecode = True

from catalog import Case
from constants import IMPLEMENTATIONS, RESULTS, ROOT
from report import Report


@dataclass(frozen=True)
class ComparisonMetric:
    filename: str
    description: str
    heading: str
    column: str
    legend: str
    fields: tuple[str, ...]
    precision: int

    def measure(self, values):
        return sum(values[field] for field in self.fields)

    def format(self, value):
        return f"{value:,.{self.precision}f}"


CPU_TIME = ComparisonMetric(
    filename="cpu_core.svg",
    description="Median CPU time per operation",
    heading="Median CPU (ns/op)",
    column="Time (ns/op)",
    legend="CPU time",
    fields=("cpu_ns",),
    precision=3,
)
COMPARISON_METRICS = (
    CPU_TIME,
    ComparisonMetric(
        filename="cpu_wall.svg",
        description="Median wall-clock time per operation",
        heading="Median wall time (ns/op)",
        column="Time (ns/op)",
        legend="Wall time",
        fields=("wall_ns",),
        precision=3,
    ),
    ComparisonMetric(
        filename="mem_rss.svg",
        description="Median peak resident memory per sample process",
        heading="Median peak RSS (KiB)",
        column="Peak RSS (KiB)",
        legend="Peak RSS",
        fields=("peak_kib",),
        precision=0,
    ),
    ComparisonMetric(
        filename="storage_binary_size_total.svg",
        description="Total size of the host binary and required plugin libraries",
        heading="Total binary size (bytes)",
        column="Size (bytes)",
        legend="Total binary size",
        fields=("host_bytes", "plugin_bytes"),
        precision=0,
    ),
)


class SvgTable:
    HEADER_COLOR = "#e7eef6"
    ROW_LABEL_COLOR = "#f4f7fa"
    COLOR_SCALE_HEIGHT = 86
    CELL_FONT_SIZE = 15
    LINE_HEIGHT = 18

    def __init__(self, column_widths, row_heights, description):
        self.columns = list(accumulate(column_widths, initial=0))
        self.rows = list(accumulate(row_heights, initial=0))
        width, height = self.columns[-1], self.rows[-1] + self.COLOR_SCALE_HEIGHT
        self.lines = [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{width + 1}" height="{height + 1}" '
            f'viewBox="-0.5 -0.5 {width + 1} {height + 1}" role="img" aria-labelledby="title desc">',
            '  <title id="title">TraitPort benchmark comparison</title>',
            f'  <desc id="desc">{escape(description)} across static and dynamic implementations. '
            'The color scale shows the percentage difference from the C ABI baseline.</desc>',
            '  <g font-family="Arial, Liberation Sans, Nimbus Sans, sans-serif" fill="#161b22">',
        ]

    def cell(self, column, row, label, *, colspan=1, rowspan=1, background="#ffffff", anchor="middle", bold=False,
             flag=False):
        # Spanning cells use the same column and row boundaries as the data cells.
        left, right = self.columns[column], self.columns[column + colspan]
        top, bottom = self.rows[row], self.rows[row + rowspan]
        width, height = right - left, bottom - top
        x = {"start": left + 9, "middle": left + width / 2, "end": right - 8}[anchor]
        label_lines = label.splitlines()
        first_baseline = top + (height - (len(label_lines) - 1) * self.LINE_HEIGHT) / 2 + 5
        weight = "bold" if bold else "normal"
        attrs = f'text-anchor="{anchor}" font-size="{self.CELL_FONT_SIZE}" font-weight="{weight}"'
        if anchor == "end":
            attrs += ' font-family="Consolas, DejaVu Sans Mono, monospace" fill="#000000"'
            # Keep unusually large values inside the cell without rounding away digits.
            label_length = len(label) + (2 if flag else 0)  # Count the flag and its trailing space.
            if label_length * self.CELL_FONT_SIZE * 0.61 > width - 16:
                attrs += f' textLength="{width - 16}" lengthAdjust="spacingAndGlyphs"'
        self.lines.append(
            f'    <rect x="{left}" y="{top}" width="{width}" height="{height}" fill="{background}" stroke="#acb8c4"/>'
        )
        for index, line in enumerate(label_lines):
            y = first_baseline + index * self.LINE_HEIGHT
            contents = escape(line)
            if flag and index == 0:
                contents = f'<tspan fill="#d32f2f">⚑</tspan> {contents}'
            self.lines.append(f'    <text x="{x:g}" y="{y:g}" {attrs}>{contents}</text>')

    def outline_columns(self, column, *, colspan, first_row):
        # Inset the stroke so it stays within the selected columns and rows.
        stroke_width = 4
        left, right = self.columns[column], self.columns[column + colspan]
        top, bottom = self.rows[first_row], self.rows[-1]
        self.lines.append(
            f'    <rect x="{left + stroke_width / 2:g}" y="{top + stroke_width / 2:g}" '
            f'width="{right - left - stroke_width}" height="{bottom - top - stroke_width}" '
            f'fill="none" stroke="#0066cc" stroke-width="{stroke_width}"/>'
        )

    def draw_color_scale(self, stops, labels, metric):
        # Center the scale below the table and align each label with its tick.
        width, top = self.columns[-1], self.rows[-1]
        scale_width = 600
        left = (width - scale_width) / 2
        self.lines += [
            '    <g id="color-scale" text-anchor="middle" font-size="16">',
            '      <defs>',
            '        <linearGradient id="comparison-gradient">',
            *(f'          <stop offset="{offset:.12g}" stop-color="{color}"/>' for offset, color in stops),
            '        </linearGradient>',
            '      </defs>',
            f'      <rect x="0" y="{top}" width="{width}" height="{self.COLOR_SCALE_HEIGHT}" '
            f'fill="{self.ROW_LABEL_COLOR}" stroke="#acb8c4"/>',
            f'      <text x="{width / 2:g}" y="{top + 24}" font-weight="bold">'
            f'{escape(metric)} difference vs. C ABI baseline</text>',
            f'      <rect x="{left:g}" y="{top + 34}" width="{scale_width}" height="15" '
            'fill="url(#comparison-gradient)" stroke="#57606a"/>',
        ]
        for index, label in enumerate(labels):
            x = left + scale_width * index / (len(labels) - 1)
            self.lines += [
                f'      <line x1="{x:g}" x2="{x:g}" y1="{top + 49}" y2="{top + 55}" stroke="#57606a"/>',
                f'      <text x="{x:g}" y="{top + 74}">{label}</text>',
            ]
        self.lines.append("    </g>")

    def render(self):
        return "\n".join([*self.lines, "  </g>", "</svg>", ""])


class PerformanceTable:
    OUTPUT_DIRECTORY = ROOT / "docs" / "performance" / "comparison"
    WORKLOAD_COLUMN_WIDTHS = (160, 150)
    ZERO_COLOR = (255, 255, 0)
    POSITIVE_COLOR = (255, 0, 0)
    NEGATIVE_COLOR = (0, 255, 0)
    NEUTRAL_PERCENT = 0.01
    DEFAULT_COLOR_THRESHOLD = 50

    def __init__(self, source, color_threshold=DEFAULT_COLOR_THRESHOLD):
        self.color_threshold = color_threshold
        self.environment = json.loads((source / "environment.json").read_text())
        self.summary = json.loads((source / "summary.json").read_text())
        # A saved run can be exported independently of today's case catalog.
        if self.environment["status"] != "completed":
            raise ValueError(f"run is not completed: {source}")

    @classmethod
    def add_color_argument(cls, parser):
        def threshold_percent(value):
            percent = float(value)
            if not cls.NEUTRAL_PERCENT < percent < float("inf"):
                raise argparse.ArgumentTypeError(f"expected a finite percentage greater than {cls.NEUTRAL_PERCENT}")
            return percent

        parser.add_argument("--color-threshold", type=threshold_percent, metavar="PERCENT",
                            default=cls.DEFAULT_COLOR_THRESHOLD,
                            help="relative difference in percent at which README colors reach full red or green")

    @property
    def complete(self):
        # Incremental runs can cover the full comparison through retained results.
        return all(name in self.summary.get(case.name, {})
                   for case in Case.discover().values() for name in IMPLEMENTATIONS
                   if case.implementation(name).available)

    @staticmethod
    def latest():
        for path, _ in Report.completed_runs(RESULTS):
            return path
        raise FileNotFoundError("no completed run from benchmark/run/main.py exists")

    @classmethod
    def comparison_color(cls, relative_percent, full_scale=DEFAULT_COLOR_THRESHOLD):
        end_color = cls.POSITIVE_COLOR if relative_percent >= 0 else cls.NEGATIVE_COLOR
        magnitude = min(abs(relative_percent), full_scale)
        distance = max(0.0, magnitude - cls.NEUTRAL_PERCENT)
        fraction = distance / (full_scale - cls.NEUTRAL_PERCENT)
        intensity = fraction * (2 - fraction)
        rgb = tuple(round(start + (end - start) * intensity) for start, end in zip(cls.ZERO_COLOR, end_color))
        return "#" + "".join(f"{channel:02x}" for channel in rgb)

    def draw_color_scale(self, table, metric):
        threshold = self.color_threshold
        # Sample both sides of the same curved color scale used in the cells.
        neutral = self.NEUTRAL_PERCENT
        magnitudes = [neutral + (threshold - neutral) * (step / 20) for step in range(20)]
        ticks = (-threshold, -threshold / 2, 0, threshold / 2, threshold)
        deltas = set(ticks)
        deltas.update(magnitudes)
        deltas.update(-value for value in magnitudes)
        stops = [((delta / threshold + 1) / 2, self.comparison_color(delta, threshold)) for delta in sorted(deltas)]
        labels = [f"{delta:+g}%".replace("-", "−") if delta else "0%" for delta in ticks]
        table.draw_color_scale(stops, labels, metric.legend)

    def draw_headings(self, table, metric, static, shared_frameworks, wasm_frameworks):
        header = table.HEADER_COLOR
        first_static = len(self.WORKLOAD_COLUMN_WIDTHS)
        first_dynamic = first_static + len(static)
        shared_columns = 1 + 2 * len(shared_frameworks)  # Includes the C ABI baseline.
        table.cell(0, 0, f"Workload\n{metric.heading}", colspan=first_static, rowspan=3, background=header, bold=True)
        table.cell(first_static, 0, "Static linking\n(same binary)", colspan=len(static), background=header, bold=True)
        table.cell(first_dynamic, 0, "Host binary + (multiple)\nplugin binary (.so)", colspan=shared_columns,
                   background=header, bold=True)
        table.cell(first_dynamic + shared_columns, 0, "Host binary + (multiple)\nplugin binary (.wasm)",
                   colspan=2 * len(wasm_frameworks),
                   background=header, bold=True)
        for column, name in enumerate(static, start=first_static):
            label = fill(IMPLEMENTATIONS[name], width=11, break_long_words=False)
            table.cell(column, 1, label, rowspan=2, background=header, bold=True)
        table.cell(first_dynamic, 1, "C ABI shared library\n(baseline)", rowspan=2,
                   background=self.comparison_color(0, self.color_threshold), bold=True)
        for index, name in enumerate((*shared_frameworks, *wasm_frameworks)):
            column = first_dynamic + 1 + 2 * index
            table.cell(column, 1, IMPLEMENTATIONS[name], colspan=2, background=header, bold=True)
            table.cell(column, 2, metric.column, background=header, bold=True)
            table.cell(column + 1, 2, "Δ (%)", background=header, bold=True)

    @staticmethod
    def workload_labels(specs):
        # Preserve explicit line breaks and wrap each part of the variant independently.
        for spec in specs.values():
            workload = spec["workload"].format(**spec["parameters"])
            variant = spec["variant"]
            if variant is not None:
                lines = variant.format(**spec["parameters"]).splitlines()
                variant = "\n".join(fill(line, width=16, break_on_hyphens=False) for line in lines)
            yield workload, variant

    def draw_workloads(self, table, first_row, labels):
        # Span only consecutive rows whose recorded, resolved workload labels match.
        row = first_row
        for workload, grouped in groupby(labels, key=lambda label: label[0]):
            variants = [variant for _, variant in grouped]
            standalone = all(variant is None for variant in variants)
            label = fill(workload, width=38 if standalone else 22, break_long_words=False, break_on_hyphens=False)
            table.cell(0, row, label, colspan=2 if standalone else 1, rowspan=len(variants),
                       background=table.ROW_LABEL_COLOR, anchor="start", bold=True)
            if not standalone:
                for variant_row, variant in enumerate(variants, start=row):
                    table.cell(1, variant_row, variant or "", background=table.ROW_LABEL_COLOR, anchor="start")
            row += len(variants)

    def render(self, metric=CPU_TIME):
        specs = Report.case_specs(self.environment)
        static = [name for name in IMPLEMENTATIONS if name.startswith("static_")]
        wasm_frameworks = ("wasmtime",)
        # Show TraitPort first, followed by native peers in crates.io download order.
        native_order = dict.fromkeys(("traitport", "stabby", "abi_stable", "fidius", "dyn_loader", *IMPLEMENTATIONS))
        shared_frameworks = [name for name in native_order
                             if name not in static and name not in wasm_frameworks and name != "c_abi_shared_library"]
        frameworks = [*shared_frameworks, *wasm_frameworks]
        dynamic = ["c_abi_shared_library", *frameworks]
        first_static = len(self.WORKLOAD_COLUMN_WIDTHS)
        first_dynamic = first_static + len(static)
        heading_heights = [44, 42, 34]
        labels = list(self.workload_labels(specs))
        # A 44 px row fits two lines. Expand the whole row before placing any cells.
        row_heights = [44 + max(0, len((variant or "").splitlines()) - 2) * SvgTable.LINE_HEIGHT
                       for _, variant in labels]
        table = SvgTable([*self.WORKLOAD_COLUMN_WIDTHS, *([82] * len(static)), 166, *([122, 130] * len(frameworks))],
                         [*heading_heights, *row_heights], metric.description)
        self.draw_headings(table, metric, static, shared_frameworks, wasm_frameworks)
        first_workload_row = len(heading_heights)
        self.draw_workloads(table, first_workload_row, labels)
        for row, (case, spec) in enumerate(specs.items(), start=first_workload_row):
            values = self.summary[case]
            # Keep precision for ranking and deltas. Round only the displayed cells.
            measurements = {name: metric.measure(value) for name, value in values.items()
                            if name not in spec["unavailable_implementations"]}
            reference = measurements.get("c_abi_shared_library")
            best_static = min((measurements[name] for name in static if name in measurements), default=None)
            best_dynamic = min((measurements[name] for name in dynamic if name in measurements), default=None)
            for column, name in enumerate(static, start=first_static):
                measured = measurements.get(name)
                table.cell(column, row, metric.format(measured) if measured is not None else "-",
                           anchor="end", bold=measured is not None and measured == best_static)
            column = first_dynamic
            for name in dynamic:
                baseline = name == "c_abi_shared_library"
                if name not in measurements:
                    table.cell(column, row, "-", anchor="end")
                    column += 1
                    if not baseline:
                        table.cell(column, row, "-", anchor="end")
                        column += 1
                    continue
                measured = measurements[name]
                best = measured == best_dynamic
                change = 100 * (measured / reference - 1) if reference else None
                color = self.comparison_color(change, self.color_threshold) if change is not None else "#ffffff"
                absolute = metric.format(measured)
                if baseline and metric is CPU_TIME:
                    absolute = Report.cpu_cell(values[name])
                table.cell(column, row, absolute, background=color, anchor="end", bold=best, flag=best)
                column += 1
                if baseline:
                    continue
                relative = f"{change:+.2f}" if change is not None else "-"
                margin = values[name].get("paired_95_margin") if metric is CPU_TIME else None
                if margin is not None and change is not None:
                    relative += f" ± {margin:.2f}"
                table.cell(column, row, relative, background=color, anchor="end", bold=best)
                column += 1
        traitport_column = first_dynamic + 1 + 2 * frameworks.index("traitport")
        table.outline_columns(traitport_column, colspan=2, first_row=1)
        self.draw_color_scale(table, metric)
        return table.render()

    def require_publishable(self, directory):
        # Only replacing the repository's official charts requires current full coverage.
        if directory.resolve() == self.OUTPUT_DIRECTORY.resolve() and not self.complete:
            raise ValueError("README requires results for every applicable case and implementation")

    def write_cpu(self, path):
        self.require_publishable(path.parent)
        contents = self.render()
        path.parent.mkdir(parents=True, exist_ok=True)
        Report.write_atomic(path, contents)

    def update(self, directory=OUTPUT_DIRECTORY):
        self.require_publishable(directory)
        tables = [(directory / metric.filename, self.render(metric)) for metric in COMPARISON_METRICS]
        directory.mkdir(parents=True, exist_ok=True)
        for path, contents in tables:
            Report.write_atomic(path, contents)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.ArgumentDefaultsHelpFormatter)
    parser.add_argument("--run", type=Path, help="completed run directory; omitted means the latest completed run")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--output-dir", type=Path, default=PerformanceTable.OUTPUT_DIRECTORY,
                        help="destination directory for the comparison SVGs")
    output.add_argument("--output", type=Path, help="destination SVG file for the CPU time table alone")
    PerformanceTable.add_color_argument(parser)
    options = parser.parse_args()
    source = options.run or PerformanceTable.latest()
    table = PerformanceTable(source, options.color_threshold)
    if options.output is not None:
        table.write_cpu(options.output)
        print(f"Updated {options.output} from {source}")
    else:
        table.update(options.output_dir)
        print(f"Updated comparison tables in {options.output_dir} from {source}")


if __name__ == "__main__":
    main()
