#!/usr/bin/env python3
"""McRust single-command quality gate (B5, master prompt §18/§19/§22).

Runs every local check a bounded task must pass before it is reported
done, in dependency order, and prints a summary table. Exits non-zero
if any step fails; a failing step's output tail is shown, passing
steps stay quiet apart from their summary line.

    python3 tools/gate.py            # full gate
    python3 tools/gate.py --list     # show steps without running

Steps: cargo fmt --check, cargo build, cargo test, cargo clippy
(-D warnings, all targets), Android lib check + clippy
(aarch64-linux-android), tools/verify_audit.py (JAR reconciliation),
tools/ledger_check.py (ledger/plan/status consistency).

The APK build (android/build-apk.sh) is deliberately not in the gate:
it is run when the shipped lib changes and audited separately
(BUILDING.md). No network, no external crates: everything is --offline.
"""
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

STEPS = [
    ("fmt", ["cargo", "fmt", "--check"]),
    ("build", ["cargo", "build", "--offline"]),
    ("test", ["cargo", "test", "--offline"]),
    ("clippy", ["cargo", "clippy", "--offline", "--all-targets",
                "--", "-D", "warnings"]),
    ("android-check", ["cargo", "check", "--offline",
                       "--target", "aarch64-linux-android", "--lib"]),
    ("android-clippy", ["cargo", "clippy", "--offline",
                        "--target", "aarch64-linux-android", "--lib",
                        "--", "-D", "warnings"]),
    ("verify-audit", [sys.executable, "tools/verify_audit.py"]),
    ("ledger-check", [sys.executable, "tools/ledger_check.py"]),
]


def main():
    if "--list" in sys.argv[1:]:
        for name, cmd in STEPS:
            print(f"{name}: {' '.join(cmd)}")
        return 0
    env = dict(os.environ)
    cargo_bin = os.path.expanduser("~/.cargo/bin")
    if os.path.isdir(cargo_bin):
        env["PATH"] = cargo_bin + os.pathsep + env.get("PATH", "")

    results = []
    test_total = None
    for name, cmd in STEPS:
        started = time.monotonic()
        proc = subprocess.run(cmd, cwd=ROOT, env=env,
                              capture_output=True, text=True)
        elapsed = time.monotonic() - started
        ok = proc.returncode == 0
        results.append((name, ok, elapsed))
        print(f"{'PASS' if ok else 'FAIL'} {name} ({elapsed:.1f}s)")
        if name == "test":
            passed = [int(n) for n in
                      re.findall(r"test result: ok\. (\d+) passed", proc.stdout)]
            if passed:
                test_total = sum(passed)
        if not ok:
            tail = (proc.stdout + proc.stderr).strip().splitlines()[-40:]
            print(f"--- {name} output (tail) ---")
            print("\n".join(tail))
            print(f"--- end {name} ---")

    print()
    print("gate summary:")
    for name, ok, elapsed in results:
        print(f"  {'PASS' if ok else 'FAIL'} {name} ({elapsed:.1f}s)")
    if test_total is not None:
        print(f"  host tests passed: {test_total}")
    failed = [name for name, ok, _ in results if not ok]
    if failed:
        print(f"gate: FAILED ({', '.join(failed)})")
        return 1
    print("gate: ALL CHECKS PASSED")
    return 0


if __name__ == "__main__":
    sys.exit(main())
