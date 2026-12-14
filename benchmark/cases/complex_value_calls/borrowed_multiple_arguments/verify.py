#!/usr/bin/env python3
"""Check compiled hosts against an independent record digest and loop reference."""
import argparse
from itertools import product
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[4]
TARGET = ROOT / "benchmark" / "target" / "release"
IMPLEMENTATIONS = (
    "static_direct_method_calls", "static_function_pointer_calls", "static_trait_object_calls",
    "c_abi_shared_library", "traitport", "dyn_loader", "stabby", "abi_stable", "fidius", "wasmtime",
)
MASK = (1 << 64) - 1


TEXT_LENGTHS = (8, 16, 32, 128)
SIZES = [
    (TEXT_LENGTHS[a], [TEXT_LENGTHS[(a + b + c + t) % 4] for t in range((1, 2, 4, 8)[b])],
     (4, 16, 32, 128)[c])
    for c, b, a in product(range(4), repeat=3)
]


def rotate(value, bits):
    return ((value << bits) | (value >> (64 - bits))) & MASK


def record_digest(index):
    title_len, tag_lengths, value_count = SIZES[index]
    title = bytes(97 + (index + k) % 26 for k in range(title_len))
    tags = [bytes(97 + (index + 3 * t + k) % 26 for k in range(length))
            for t, length in enumerate(tag_lengths)]
    values = [index * 7919 + j * 17 + 31 for j in range(value_count)]
    fields = [index + 17, len(title), *title, len(tags)]
    for tag in tags:
        fields.extend([len(tag), *tag])
    fields.extend([len(values), *values])
    digest = 0
    for value in fields:
        digest = (rotate(digest, 5) + value) & MASK
    return digest


def expected(count):
    checksum = 0
    for iteration in range(count):
        checksum = rotate(checksum, 7) ^ record_digest(iteration % 64)
    return checksum


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--implementations", choices=IMPLEMENTATIONS, nargs="+", default=IMPLEMENTATIONS)
    options = parser.parse_args()
    for name in options.implementations:
        host = TARGET / f"complex_value_calls_borrowed_multiple_arguments_{name}_host"
        directory = TARGET if name != "wasmtime" else TARGET.parent / "wasm32-unknown-unknown" / "release"
        for count in (0, 1, 63, 64, 65, 129):
            result = subprocess.run([str(host), str(directory), str(count)], check=True, text=True, capture_output=True)
            fields = tuple(map(int, result.stdout.strip().split(",")))
            assert len(fields) == 8, (name, fields)
            assert fields[-1] == expected(count), (name, count, fields[-1], expected(count))
        print(f"{name}: full-field checks and six loop counts passed", flush=True)


if __name__ == "__main__":
    main()
