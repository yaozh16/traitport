"""Runner defaults and output columns; cases own their iteration counts."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKSPACE = ROOT / "benchmark"
RESULTS = ROOT / "local" / "bench"
ROUNDS = 21
SCALE = 1.0
SEED = 712
BUILD_HEARTBEAT_SECONDS = 10
BOOTSTRAP_SEED = 1741
BOOTSTRAP_DRAWS = 2000
BOOTSTRAP_PERCENTILE_INDICES = (49, 1949)
IMPLEMENTATIONS = {
    "static_direct_method_calls": "Direct method calls",
    "static_function_pointer_calls": "Rust function pointer calls",
    "static_trait_object_calls": "Rust trait object calls",
    "c_abi_shared_library": "C ABI shared library",
    "traitport": "TraitPort",
    "dyn_loader": "dyn-loader",
    "stabby": "Stabby",
    "abi_stable": "abi_stable",
    "fidius": "Fidius",
    "wasmtime": "Wasmtime",
}
COLUMNS = (
    "round", "case", "implementation", "iterations", "load_cpu_ns", "load_wall_ns",
    "prepare_cpu_ns", "prepare_wall_ns", "cpu_ns", "wall_ns", "peak_kib", "checksum",
    "host_bytes", "plugin_bytes",
)
