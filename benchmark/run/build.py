"""Build distinct Cargo packages once and stream progress while Cargo is busy."""
import os
import selectors
import signal
import subprocess
import time

from constants import BUILD_HEARTBEAT_SECONDS, WORKSPACE


class Build:
    @staticmethod
    def run(output, implementations=None):
        command = ["cargo", "build", "--release"]
        if implementations is None:
            print("[build] full benchmark workspace", flush=True)
        else:
            packages = dict.fromkeys(package for item in implementations for package in item.packages)
            for package in packages:
                command.extend(["-p", package])
            print(f"[build] {len(packages)} selected host and plugin packages", flush=True)
        print(f"[build] log: {output / 'build.log'}", flush=True)
        start = last_notice = time.monotonic()
        # Resolve all selected hosts and providers in one Cargo invocation.
        with (output / "build.log").open("wb") as log:
            # Sampling locates every executable and library under benchmark/target.
            env = {**os.environ, "CARGO_TARGET_DIR": str(WORKSPACE / "target")}
            process = subprocess.Popen(command, cwd=WORKSPACE, env=env, stdout=subprocess.PIPE,
                                       stderr=subprocess.STDOUT, start_new_session=True)
            try:
                with selectors.DefaultSelector() as selector:
                    selector.register(process.stdout, selectors.EVENT_READ)
                    while selector.get_map():
                        for key, _ in selector.select(timeout=1):
                            chunk = os.read(key.fileobj.fileno(), 65536)
                            if not chunk:
                                selector.unregister(key.fileobj)
                                continue
                            log.write(chunk)
                            log.flush()
                            print(chunk.decode(errors="replace"), end="", flush=True)
                        now = time.monotonic()
                        if now - last_notice >= BUILD_HEARTBEAT_SECONDS:
                            print(f"[build] still running, {now - start:.0f}s elapsed", flush=True)
                            last_notice = now
                code = process.wait()
                if code:
                    raise subprocess.CalledProcessError(code, command)
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGTERM)
                    process.wait()
                process.stdout.close()
        print(f"[build] complete in {time.monotonic() - start:.1f}s", flush=True)
        return command
