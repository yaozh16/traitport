"""Check business operations against an independent field and state model."""
import os
from pathlib import Path
import struct
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parent
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT.parents[1] / "target")).resolve()
RELEASE = TARGET / "release"
MASK = (1 << 64) - 1


def rotate(value, count):
    return ((value << count) & MASK) | (value >> (64 - count))


def fold(values, start, rotation):
    for value in values:
        start = rotate(start, rotation) ^ value
    return start


def operation(name, i):
    if name == "policy_map":
        fields = sorted((f"key-{j}", "v" * (1 + j % 32)) for j in range([1, 4, 16, 64][i % 4]))
        wire = b"".join(struct.pack("<I", len(t)) + t.encode() for pair in fields for t in pair)
        return fold(wire, 0, 5)
    if name == "event_move":
        size = [8, 32, 128, 512][i % 4]
        return i + sum((i + j) % 256 for j in range(size)) if i % 8 else MASK ^ i
    if name == "record_batch":
        digest = 0
        for row in range([1, 4, 16, 64][i % 4]):
            paths = "".join(f"path/{row}/{k}" for k in range(1 + row % 4))
            digest = fold(paths.encode(), digest ^ row, 3)
        return digest
    if name in ("scan_all", "scan_stop"):
        limit = 64 if name == "scan_all" else 7
        return fold(range(i, i + limit), 1, 7) ^ rotate(limit, 23) ^ limit
    if name == "stream_reset":
        discarded = fold(range(i, i + 4), 0, 5)
        return fold(range(i + 17, i + 25), 0, 5) ^ rotate(discarded, 17) ^ (i + 24)
    if name == "route_batch":
        routes = [fold((j * 7919 for j in range(o, o + 32)), 0, 3) for o in range(0, 32, 8)]
        return fold(routes, i, 11)
    if name == "hook_switch":
        return MASK ^ i if i % 8 == 0 else rotate(i ^ 71 if i % 8 == 1 else i, 3)
    if name == "vector_batch":
        digest = i
        width = [32, 256][i // 2 % 2]
        for j in range([1, 8][i % 2]):
            text = f"document-{j}".encode()
            words = (int.from_bytes(struct.pack("<f", sum(text) + k), "little") for k in range(width))
            digest = fold(words, digest ^ len(text), 5)
        return digest
    if name == "cache_ack":
        size = [1, 8, 64][i % 3]
        digest = fold((ord(f"{j:x}"[0]) for j in range(size)), i, 7)
        return 0 if i % 8 == 0 else (MASK ^ digest if i % 8 == 1 else digest ^ size)
    if name == "worker_reply":
        return rotate(i, 7)
    if name == "tool_registry":
        return [2, 1, 32, 32, 32, 32, 32, 32][i % 8]
    if name == "async_borrow":
        return fold(i.to_bytes(8, "little"), i + 19, 7)
    if name == "event_dispatch":
        return [129, 12, 11, 259][i % 4]
    if name == "try_send":
        return 27 ^ rotate(i, 8)
    if name == "effect_plan":
        slots = [(i + j) % 16 for j in range(8)]
        return int(11 in slots) | (2 << slots.index(2) if 2 in slots else 0)
    if name == "batch_progress":
        successful = min(4, (3 - i) % 8)
        return fold(range(1, successful + 1), 0, 4)
    if name == "poll_ready":
        return 7 * (i % 2)
    if name == "stream_deadline":
        if i % 13 >= [10, 4][i % 2]:
            return 1 + i % 2
        return 3 + i % 3
    raise ValueError(name)


def expected(name, count):
    if name.startswith("assemble_"):
        return fold([1] if name == "assemble_single" else [2, 1], 17, 5)
    # The same service receives both loops. Only the checksum starts over.
    state = 0
    offset = 0
    for length in (min(count, 50_000), count):
        checksum = 0
        for i in range(length):
            if name == "drain_gate":
                result = int((offset + i + 1) % 4 != 0)
            elif name == "atomic_batch":
                applied = [8, 8, 3, 0][i % 4]
                state = fold(range(1, applied + 1), state, 3)
                result = state
            elif name == "transaction_finish":
                if i % 4:
                    state = rotate(state, 7) ^ (i + 1)
                result = state
            else:
                result = operation(name, i)
            checksum = (rotate(checksum, 7) + result) & MASK
        offset += length
    return checksum


def verify():
    checks = 0
    for case in sorted(ROOT.glob("*/case.toml")):
        name = case.parent.name
        startup = name.startswith("assemble_")
        for count in ([1] if startup else [1, 2, 8, 65, 129]):
            reference = expected(name, count)
            for manifest in case.parent.glob("crates/*/host/Cargo.toml"):
                host = RELEASE / tomllib.loads(manifest.read_text())["bin"][0]["name"]
                # Wasmtime hosts run natively but load their cross-compiled guests.
                plugins = RELEASE
                if manifest.parent.parent.name == "wasmtime":
                    plugins = TARGET / "wasm32-unknown-unknown" / "release"
                command = [host, plugins, str(count)]
                sample = subprocess.check_output(command, timeout=15).split(b",")
                assert len(sample) == 8 and int(sample[-1]) == reference, (host, count, sample)
                checks += 1
                if startup:
                    for selection in ("1", "2", "1,2", "2,1"):
                        sample = subprocess.check_output([*command, selection], timeout=15)
                        result = fold(map(int, selection.split(",")), 17, 5)
                        assert int(sample.split(b",")[-1]) == result, (host, selection)
                        checks += 1
    print(f"{checks} samples matched the business operation reference")


if __name__ == "__main__":
    verify()
