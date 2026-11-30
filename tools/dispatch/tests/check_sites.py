"""Build an independent consumer and check native heap dispatch with stock rustc."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tempfile


def inspect_sites(work):
    env = {**os.environ, "CARGO_TARGET_DIR": str(work / "target"),
           "RUSTC_WRAPPER": "", "RUSTC_WORKSPACE_WRAPPER": ""}
    env.pop("TRAITPORT_HEAP_METHOD_ALIGNMENT", None)
    records = subprocess.check_output(["cargo", "build", "--release", "--message-format=json-render-diagnostics"],
                                      cwd=work, env=env, text=True)
    artifacts = [r for r in map(json.loads, records.splitlines()) if r["reason"] == "compiler-artifact"]
    host = next(r["executable"] for r in artifacts if r["executable"])
    plugins = {r["target"]["name"]: f for r in artifacts if "cdylib" in r["target"]["kind"]
               for f in r["filenames"] if f.endswith(".so")}
    subprocess.run([host, plugins["provider"], plugins["relay"]], check=True)
    if platform.system() != "Linux" or platform.machine() != "aarch64":
        return

    # Inspect the actual host for the tail jump and rustc's IR for a read-only load.
    assembly = subprocess.check_output(["objdump", "-dC", host], text=True)
    forward = re.search(r"^([0-9a-f]+) <dispatch_sites::forward>:\n(.*?)(?:\n\n|\Z)",
                        assembly, flags=re.M | re.S)
    assert forward and int(forward[1], 16) % 16 == 0 and re.search(r"\tbr\s+x\d+", forward[2])
    ir = work / "sites.ll"
    subprocess.run(["cargo", "rustc", "-p", "dispatch-sites", "--release", "--lib",
                    "--", f"--emit=llvm-ir={ir}"], cwd=work, env=env, check=True)
    loads = [line for line in ir.read_text().splitlines() if '"ldr ' in line and ".p2align 4" in line]
    assert loads and all("sideeffect" not in line for line in loads)


here = Path(__file__).resolve().parent
root = here.parents[2]
with tempfile.TemporaryDirectory() as scratch:
    environment = Path(scratch)
    # Select the compiler for the environment. The consumer has no Cargo or rustup configuration.
    toolchain_file = environment / "rust-toolchain.toml"
    work = environment / "consumer"
    work.mkdir()
    api = work / "api"
    api.mkdir()
    shutil.copyfile(root / "rust-toolchain.toml", toolchain_file)
    shutil.copyfile(here / "interface.rs", api / "lib.rs")
    shutil.copyfile(here / "sites.rs", work / "lib.rs")
    shutil.copyfile(here / "host.rs", work / "main.rs")
    traitport = json.dumps(str(root / "crates/traitport"))
    (api / "Cargo.toml").write_text(f"""
[package]
name = "dispatch-api"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
[dependencies]
traitport = {{ path = {traitport} }}
""")
    for name, source in (("provider", "plugin.rs"), ("relay", "relay.rs")):
        plugin = work / name
        plugin.mkdir()
        shutil.copyfile(here / source, plugin / "lib.rs")
        (plugin / "Cargo.toml").write_text(f"""
[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
crate-type = ["cdylib"]
[dependencies]
traitport = {{ path = {traitport} }}
dispatch-api = {{ path = "../api" }}
""")
    (work / "Cargo.toml").write_text("""
[package]
name = "dispatch-sites"
version = "0.1.0"
edition = "2021"
[workspace]
members = ["provider", "relay"]
default-members = [".", "provider", "relay"]
[lib]
path = "lib.rs"
[[bin]]
name = "dispatch-host"
path = "main.rs"
[dependencies]
dispatch-api = { path = "api" }
""")
    inspect_sites(work)
