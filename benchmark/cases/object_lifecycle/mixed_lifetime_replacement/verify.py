#!/usr/bin/env python3
"""Check all frameworks against the closed-form owned-field business calculation."""
from pathlib import Path
import subprocess
import tomllib


class Verification:
    COUNTS = (1, 8, 9)
    REPLACEMENTS = (1, 7, 32, 64)
    MASK = (1 << 64) - 1

    def __init__(self):
        self.case = Path(__file__).resolve().parent
        self.target = self.case.parents[2] / "target"

    @classmethod
    def expected(cls, count, replacements):
        checksum = 0
        # sum((seed + 17*j)*(j+1)) - sum(seed+j) + sum(b"customer")
        constant = 17 * sum(j * (j + 1) for j in range(8)) - 6 + sum(b"customer")
        for iteration in range(count):
            base = (iteration % 8) * replacements
            inputs = range(iteration * replacements, (iteration + 1) * replacements)
            seeds = (range(base, base + replacements),
                     range(16 * replacements + iteration * replacements,
                           16 * replacements + (iteration + 1) * replacements))
            for group in seeds:
                for seed, value in zip(group, inputs):
                    result = (value + 32 * seed + constant) & cls.MASK
                    checksum = (((checksum << 7) | (checksum >> 57)) & cls.MASK) ^ result
        return checksum

    def run(self):
        for implementation in sorted((self.case / "crates").iterdir()):
            manifest = tomllib.loads((implementation / "host" / "Cargo.toml").read_text())
            host = self.target / "release" / manifest["bin"][0]["name"]
            directory = self.target / "release"
            if implementation.name == "wasmtime":
                directory = self.target / "wasm32-unknown-unknown" / "release"
            for replacements in self.REPLACEMENTS:
                for count in self.COUNTS:
                    command = [str(host), str(directory), str(count), str(replacements)]
                    values = list(map(int, subprocess.check_output(command, text=True).strip().split(",")))
                    assert len(values) == 8, (implementation.name, values)
                    assert values[-1] == self.expected(count, replacements), (implementation.name, count, replacements)
            # Omitting N must execute exactly the same business as explicit N=32.
            values = list(map(int, subprocess.check_output([str(host), str(directory), "9"], text=True).strip().split(",")))
            assert values[-1] == self.expected(9, 32), implementation.name
            print(f"verified {implementation.name}: N=1,7,32,64 and default N=32")


if __name__ == "__main__":
    Verification().run()
