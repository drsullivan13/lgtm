#!/usr/bin/env python3
"""Times launches in one simulator, for an app built with `--features timing` and installed.

  ios/time-launch.py <simulator id> <bundle id> [runs]

Prints the milliseconds from the start of the process to each step, for each run, then the median and the range.
"""
import os, pathlib, statistics, subprocess, sys, time

sim, app, runs = sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 7
simctl = ["xcrun", "simctl"]
home = subprocess.run([*simctl, "get_app_container", sim, app, "data"], check=True, capture_output=True, text=True).stdout.strip()
out = pathlib.Path(home, "tmp", "timing.txt")
rows = []
for n in range(runs):
    subprocess.run([*simctl, "terminate", sim, app], stderr=subprocess.DEVNULL)
    time.sleep(3)
    out.unlink(missing_ok=True)
    asked = time.time()
    subprocess.run([*simctl, "launch", sim, app], check=True, stdout=subprocess.DEVNULL)
    text = ""
    while "ready=" not in text or not text.endswith("\n"):
        if time.time() - asked > 60:
            sys.exit("the app didn't report its first frame. Was it built with FEATURES=timing?")
        time.sleep(0.1)
        text = out.read_text() if out.exists() else ""
    row = {k: float(v) for k, v in (part.split("=") for part in text.split("timing ", 1)[1].split())}
    row["asked to started"] = row.pop("started") - asked * 1000
    rows.append(row)
    print(f"run {n + 1}: ready={row['ready']:.0f} ms, load {os.getloadavg()[0]:.1f}", flush=True)
for name in sorted(rows[0], key=lambda k: statistics.median(r.get(k, 0) for r in rows)):
    got = [r[name] for r in rows if name in r]
    print(f"{statistics.median(got):9.1f}  ({min(got):.0f} to {max(got):.0f})  {name}")
