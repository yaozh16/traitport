"""Discover category/variant cases and their Cargo artifact names."""
from dataclasses import dataclass, field
from pathlib import Path
import tomllib

from constants import IMPLEMENTATIONS, WORKSPACE


@dataclass(frozen=True)
class Case:
    path: Path
    title: str
    iterations: int
    workload: str
    order: int
    variant: str | None = None
    operation: str = ""
    fixed_iterations: bool = False
    unavailable_implementations: list[str] = field(default_factory=list)
    parameters: dict = field(default_factory=dict)

    def resolve(self, overrides=None):
        values = {name: specification["default"] for name, specification in self.parameters.items()}
        for name, value in (overrides or {}).items():
            if name not in self.parameters:
                raise ValueError(f"unknown parameter: {self.name}:{name}")
            values[name] = int(value)
        for name, value in values.items():
            minimum = self.parameters[name].get("minimum")
            if minimum is not None and value < minimum:
                raise ValueError(f"{self.name}:{name} must be at least {minimum}")
        return values

    @classmethod
    def configure(cls, cases, assignments):
        overrides = {name: {} for name in cases}
        for assignment in assignments:
            try:
                destination, value = assignment.split("=", 1)
                case, parameter = destination.rsplit(":", 1)
            except ValueError:
                raise ValueError("case parameters use CASE:NAME=VALUE") from None
            if case not in cases:
                raise ValueError(f"parameter targets an unselected case: {case}")
            overrides[case][parameter] = value
        return {name: case.resolve(overrides[name]) for name, case in cases.items()}

    def sample_count(self, scale):
        return self.iterations if self.fixed_iterations else max(1, int(self.iterations * scale))

    def arguments(self, values):
        names = sorted(self.parameters, key=lambda name: self.parameters[name]["position"])
        return [str(values[name]) for name in names]

    def snapshot(self, parameters=None):
        return dict(title=self.title, iterations=self.iterations, workload=self.workload,
                    order=self.order, variant=self.variant, operation=self.operation,
                    fixed_iterations=self.fixed_iterations,
                    unavailable_implementations=self.unavailable_implementations,
                    parameters=self.resolve() if parameters is None else parameters)

    @property
    def name(self):
        return self.path.relative_to(WORKSPACE / "cases").as_posix()

    def implementation(self, name):
        return Implementation(self, name)

    @classmethod
    def discover(cls):
        cases = (cls(path.parent, **tomllib.loads(path.read_text()))
                 for path in sorted((WORKSPACE / "cases").glob("*/*/case.toml")))
        return {case.name: case for case in sorted(cases, key=lambda case: case.order)}


@dataclass(frozen=True)
class Implementation:
    case: Case
    name: str

    @property
    def path(self):
        return self.case.path / "crates" / self.name

    @property
    def available(self):
        return (self.name not in self.case.unavailable_implementations
                and (self.path / "host" / "Cargo.toml").is_file())

    @property
    def plugin_target(self):
        return "wasm32-unknown-unknown" if self.name == "wasmtime" else None

    @property
    def plugin_directory(self):
        directory = WORKSPACE / "target"
        return (directory / self.plugin_target if self.plugin_target else directory) / "release"

    @property
    def plugin_manifests(self):
        return sorted(self.path.glob("plugins/*/Cargo.toml"))

    @property
    def packages(self):
        # Cargo builds the interface as a dependency of the host and plugins.
        manifests = [self.path / "host" / "Cargo.toml", *self.plugin_manifests]
        return [tomllib.loads(path.read_text())["package"]["name"] for path in manifests]

    @property
    def plugin_names(self):
        return [tomllib.loads(path.read_text())["lib"]["name"] for path in self.plugin_manifests]

    @property
    def host(self):
        manifest = tomllib.loads((self.path / "host" / "Cargo.toml").read_text())
        return WORKSPACE / "target" / "release" / manifest["bin"][0]["name"]

    @property
    def plugins(self):
        return [self.plugin_directory / (f"{name}.wasm" if self.plugin_target else f"lib{name}.so")
                for name in self.plugin_names]

    @property
    def is_static(self):
        return self.name.startswith("static_")

    @property
    def label(self):
        return IMPLEMENTATIONS[self.name]
