#!/usr/bin/env python3
"""Check native and Wasm executables against closed-form updated buffer values."""
from pathlib import Path
import subprocess
import tomllib


class Verification:
    def __init__(self):
        self.case = Path(__file__).resolve().parent
        self.target = self.case.parents[2] / "target"

    @staticmethod
    def expected(count):
        mask = (1 << 64) - 1
        checksum = 0
        for iteration in range(count):
            block = iteration % 8
            visits = iteration // 8 + 1
            for index in range(32):
                value = ((block * 32 + index) * 7919 + 31 + visits * 17) & mask
                checksum = ((checksum << 7) | (checksum >> 57)) & mask
                checksum ^= value
        return checksum

    def run(self):
        for implementation in sorted((self.case / "crates").iterdir()):
            manifest = tomllib.loads((implementation / "host" / "Cargo.toml").read_text())
            host = self.target / "release" / manifest["bin"][0]["name"]
            directory = self.target / "release"
            if implementation.name == "wasmtime":
                directory = self.target / "wasm32-unknown-unknown" / "release"
            for count in (1, 7, 8, 9, 65, 50001):
                output = subprocess.check_output([str(host), str(directory), str(count)], text=True)
                values = list(map(int, output.strip().split(",")))
                assert len(values) == 8, (implementation.name, output)
                assert values[-1] == self.expected(count), (implementation.name, count, values[-1])
            print(f"verified {implementation.name}: six counts, including capped warm-up")


if __name__ == "__main__":
    Verification().run()
