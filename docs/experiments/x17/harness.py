#!/usr/bin/env python3
"""X17 harness.

  python3 docs/experiments/x17/harness.py snapshot translated   # after the translator
  python3 docs/experiments/x17/harness.py snapshot objected     # after the objector
  python3 docs/experiments/x17/harness.py run target/release/canon  # after the defender

Each stage may only insert lines: `run` checks translated ⊆ objected ⊆ final
(as ordered subsequences). It writes x17/runs.tsv, x17/objections.tsv (one row
per objector objection: answered or conceded), and judge packets
x17/packets/C##.md with the two replies as A/B in the registered random order.
x17/hidden/ab.json records which letter is the delta reply (never shown).
"""
import json
import pathlib
import random
import re
import shutil
import subprocess
import sys

H = pathlib.Path(__file__).resolve().parent


def subseq(small, big):
    it = iter(big)
    return all(any(a == b for a in it) for b in small)


if sys.argv[1] == "snapshot":
    dst = H / sys.argv[2]
    dst.mkdir(exist_ok=True)
    for f in sorted((H / "formal").glob("C*.cn")):
        shutil.copy(f, dst / f.name)
    print("snapshot", sys.argv[2], len(list(dst.glob("C*.cn"))))
    sys.exit(0)

canon = sys.argv[2]
posts = dict(re.findall(r"(?ms)^## (C\d\d)\s*\n(.*?)(?=^## |\Z)", (H / "posts.md").read_text()))
replies = json.loads((H / "hidden" / "replies.json").read_text())
(H / "packets").mkdir(exist_ok=True)
rows = ["id\tstatus\tobjections\tanswered\tconceded"]
orows = ["id\tlabel\tstate\ttext"]
ab = {}
for idx, f in enumerate(sorted((H / "formal").glob("C*.cn")), 1):
    cid = f.stem
    final = f.read_text().splitlines()
    tr = (H / "translated" / f.name).read_text().splitlines()
    ob = (H / "objected" / f.name).read_text().splitlines()
    assert subseq(tr, ob) and subseq(ob, final), f"{cid}: a stage edited earlier lines"
    run = subprocess.run([canon, "check", str(f)], capture_output=True, text=True)
    out = run.stdout + run.stderr
    m = re.search(r"(?ms)^== assess .*?(?=^== |\Z)", out)
    block = m.group(0).strip() if m else out.strip()
    status = re.search(r"(?m)^(Accepted|Rejected|Undecided)", block)
    status = status.group(1).lower() if status else "error"
    gl = dict(re.findall(r"(?m)^gloss (\S+): (.*)$", f.read_text()))
    obj_lines = [x for x in ob if x.startswith("objection ") and x not in tr]
    def_lines = [x for x in final if x.startswith("objection ") and x not in ob]
    denied = {re.sub(r"\s+", " ", x.split(":", 1)[1].strip().lstrip("~").strip()) for x in def_lines}
    objs = []
    for x in obj_lines:
        head, body = x[len("objection "):].split(":", 1)
        label = head.split(" against ")[0].strip()
        stmt = re.sub(r"\s+", " ", body.strip())
        neg = stmt.startswith("~")
        atom = stmt.lstrip("~ ").strip()
        text = gl.get(atom, stmt)
        if neg and atom in gl:
            text = "it is not the case that " + text
        state = "answered" if stmt in denied or f"( {stmt} )" in denied or f"({stmt})" in denied else "conceded"
        objs.append((label, state, text))
        orows.append(f"{cid}\t{label}\t{state}\t{text}")
    rows.append(f"{cid}\t{status}\t{len(objs)}\t{sum(s == 'answered' for _, s, _ in objs)}\t{sum(s == 'conceded' for _, s, _ in objs)}")
    r = replies[cid]
    first_delta = random.Random(1700 + idx).random() < 0.5
    a, b = (r["delta"], r["other"]) if first_delta else (r["other"], r["delta"])
    ab[cid] = "A" if first_delta else "B"
    packet = [
        f"# {cid}", "", "## The post", "", posts[cid].strip(), "",
        "## Reply A", "", a, "", "## Reply B", "", b, "",
        "## Canon's assessment of a formalization of the post, after an objector and the author's defender", "",
        "```", block, "```", "",
        "## Objections (in English), with whether the defender answered or conceded each", "",
        *([f"- {lab} ({st}): {t}" for lab, st, t in objs] or ["- none"]), "",
    ]
    (H / "packets" / f"{cid}.md").write_text("\n".join(packet))
(H / "runs.tsv").write_text("\n".join(rows) + "\n")
(H / "objections.tsv").write_text("\n".join(orows) + "\n")
(H / "hidden" / "ab.json").write_text(json.dumps(ab, indent=1))
print("\n".join(rows))
