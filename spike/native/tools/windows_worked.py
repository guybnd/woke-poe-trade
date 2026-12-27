"""Every tool window worked through as a player does, on Linux, off screen, in both games: each crate's example
that uses crates/window/examples/stage. `cargo test` doesn't run them.
python3 tools/windows_worked.py [names...]      (builds them, then about 4 minutes on 4 cores; needs a Vulkan driver)
The pictures and what each said go to <target>/worked. Fails when one of them does."""
import json
import os
import re
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(__file__).parent.parent
# These only time something, or want more on their line.
NOT = {"builds_speed", "key_to_answer", "search", "table"}
found = {f.stem: f.parent.parent.name for f in sorted(root.glob("crates/*/examples/*.rs")) if "stage/mod.rs" in f.read_text() and f.stem not in NOT}
names = sys.argv[1:] or list(found)
if unknown := [n for n in names if n not in found]:
    sys.exit(f"no such window: {', '.join(unknown)}. There are: {', '.join(found)}")
package = {n: re.search(r'^name = "(.+)"', (root / "crates" / found[n] / "Cargo.toml").read_text(), re.M)[1] for n in names}
built = subprocess.run(["cargo", "build", "--message-format=json", *(x for n in names for x in ("-p", package[n], "--example", n))], cwd=root, stdout=subprocess.PIPE, text=True)
if built.returncode:
    sys.exit("the build failed")
programs = {}
for line in built.stdout.splitlines():
    made = json.loads(line)
    if made.get("executable") and made["target"]["name"] in names:
        programs[made["target"]["name"]] = made["executable"]


def work(job):
    name, game = job
    out = Path(programs[name]).parents[2] / "worked" / f"{name}-{game}"
    out.mkdir(parents=True, exist_ok=True)
    began = time.time()
    try:
        ran = subprocess.run([programs[name], str(out), game], cwd=root, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", timeout=600)
        said, well = ran.stdout, ran.returncode == 0
    except subprocess.TimeoutExpired:
        said, well = "it took longer than 10 minutes", False
    (out / "said.txt").write_text(said)
    why = "" if well else " " + " | ".join(said[max(said.find("panicked"), 0) :].splitlines()[:4])[:400]
    print(f"{'ok  ' if well else 'FAIL'} {name} {game} {time.time() - began:.0f} s{why}", flush=True)
    return well


with ThreadPoolExecutor(max(2, (os.cpu_count() or 4) - 1)) as pool:
    done = list(pool.map(work, [(n, g) for n in names for g in ("poe1", "poe2")]))
print(f"{sum(done)} of {len(done)} pass")
sys.exit(0 if all(done) else 1)
