"""Check each independently implemented host against the workload equations."""
from pathlib import Path
import subprocess

IMPLEMENTATIONS = ("traitport", "stabby", "static_trait_object_calls")
PREFIX = "interface_scaling_many_methods"
MASK = (1 << 64) - 1


def expected(iterations, methods):
    method = 0x13198A2E03707344
    text = 0xA4093822299F31D0
    value = 0x082EFA98EC4E6C89
    checksum = 0
    lengths = (0, 1, 7, 15, 16, 17, 31, 64, 129, 256)
    for _ in range(iterations):
        method ^= (method << 13) & MASK
        method ^= method >> 7
        method ^= (method << 17) & MASK
        text = (text * 2862933555777941757 + 3037000493) & MASK
        value = (value * 3202034522624059733 + 1) & MASK
        shift = ((method >> 32) % methods) % 63 + 1
        rotated = ((value << shift) | (value >> (64 - shift))) & MASK
        text_index = (text >> 32) % 256
        length = lengths[text_index % len(lengths)]
        result = ((rotated + 17) & MASK) ^ (length * 0x10001)
        if length:
            result ^= ord("a") + text_index % 26
        checksum = (((checksum << 9) | (checksum >> 55)) & MASK) ^ result
    return checksum


def verify(directory):
    count = 10003
    for methods in (1, 4, 16, 64):
        reference = expected(count, methods)
        for implementation in IMPLEMENTATIONS:
            host = directory / f"{PREFIX}_{implementation}_host"
            result = subprocess.run([str(host), str(directory), str(count), str(methods), "257"],
                                    text=True, capture_output=True, check=True)
            actual = int(result.stdout.strip().split(",")[-1])
            assert actual == reference, (implementation, methods, actual, reference)
            print(f"verified {implementation}, {methods} methods: {actual}")


if __name__ == "__main__":
    verify(Path(__file__).resolve().parents[3] / "target/release")
