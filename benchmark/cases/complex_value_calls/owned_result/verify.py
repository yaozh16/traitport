#!/usr/bin/env python3
"""Compare every owned-result implementation with an independent arithmetic oracle."""
from itertools import product
from pathlib import Path
import subprocess

CASE = Path(__file__).resolve().parent
TARGET = CASE.parents[2] / 'target'
MASK = (1 << 64) - 1


TEXT_LENGTHS = (8, 16, 32, 128)
SIZES = [
    (TEXT_LENGTHS[a], [TEXT_LENGTHS[(a + b + c + t) % 4] for t in range((1, 2, 4, 8)[b])],
     (4, 16, 32, 128)[c])
    for c, b, a in product(range(4), repeat=3)
]


def rotate(value, amount):
    return ((value << amount) | (value >> (64 - amount))) & MASK


def expected(count):
    checksum = 0
    for i in range(count):
        request = (i + 17) & MASK
        title_len, tag_lengths, value_count = SIZES[i % 64]
        title = [97 + ((request + k) & MASK) % 26 for k in range(title_len)]
        tag_seeds = [rotate(request, 17) ^ (((t + 1) * 0x9e3779b97f4a7c15) & MASK)
                     for t in range(len(tag_lengths))]
        tags = [[97 + ((seed + k) & MASK) % 26 for k in range(length)]
                for seed, length in zip(tag_seeds, tag_lengths)]
        values = [(request * 7919 + j * 17 + 31) & MASK for j in range(value_count)]
        fields = [request, len(title), *title, len(tags)]
        for tag in tags:
            fields.extend([len(tag), *tag])
        fields.extend([len(values), *values])
        digest = 0
        for field in fields:
            digest = (rotate(digest, 5) + field) & MASK
        checksum = rotate(checksum, 7) ^ digest
    return checksum


def main():
    implementations = sorted(path.name for path in (CASE / 'crates').iterdir())
    checks = 0
    for implementation in implementations:
        executable = TARGET / 'release' / f'complex_value_calls_owned_result_{implementation}_host'
        plugins = TARGET / 'wasm32-unknown-unknown' / 'release' if implementation == 'wasmtime' else TARGET / 'release'
        # Each executable also checks retained independent results and their complete fields before timing.
        for count in (1, 2, 9, 63, 64, 65, 257):
            output = subprocess.check_output([str(executable), str(plugins), str(count)], text=True)
            columns = [int(value) for value in output.strip().split(',')]
            assert len(columns) == 8, (implementation, output)
            assert columns[-1] == expected(count), (implementation, count, columns[-1], expected(count))
            checks += 1
    print(f'{checks} owned-result samples match the independent oracle across {len(implementations)} implementations')


if __name__ == '__main__':
    main()
