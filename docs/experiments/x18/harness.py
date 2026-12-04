#!/usr/bin/env python3
"""X18 harness (adapted from X17).

  python3 docs/experiments/x18/harness.py snapshot translated   # after the translator
  python3 docs/experiments/x18/harness.py snapshot objected     # after the objector
  python3 docs/experiments/x18/harness.py run target/release/canon  # after the defender

Each stage may only insert lines: `run` checks translated ⊆ objected ⊆ final
(as ordered subsequences). It writes x18/runs.tsv, x18/objections.tsv (one row
per objector objection: answered or conceded), and judge packets
x18/packets/R##.md with the excerpt, the critic's diagnosis, Canon's output and
the objections (no category).
"""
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
    for f in sorted((H / "formal").glob("R*.cn")):
        shutil.copy(f, dst / f.name)
    print("snapshot", sys.argv[2], len(list(dst.glob("R*.cn"))))
    sys.exit(0)

canon = sys.argv[2]
entries = {}
parts = re.split(r"(?m)^## (R\d\d)\. .*$", (H.parent / "x12" / "arguments.md").read_text())
for i in range(1, len(parts), 2):
    rid, body = parts[i], parts[i + 1]

    def field(name, body=body):
        m = re.search(r"\*\*" + name + r":\*\*\s*\n?((?:  > .*\n?)+|.*)", body)
        if not m:
            return ""
        return " ".join(x.strip().lstrip(">").strip() for x in m.group(1).strip().splitlines())

    entries[rid] = {k: field(k.capitalize()) for k in ("excerpt", "diagnosis", "reading", "category")}
(H / "packets").mkdir(exist_ok=True)
rows = ["id\tstatus\tobjections\tanswered\tconceded\tcategory"]
orows = ["id\tlabel\tstate\ttext"]
for idx, f in enumerate(sorted((H / "formal").glob("R*.cn")), 1):
    cid = f.stem
    e = entries[cid]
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
    rows.append(f"{cid}\t{status}\t{len(objs)}\t{sum(s == 'answered' for _, s, _ in objs)}\t{sum(s == 'conceded' for _, s, _ in objs)}\t{e['category']}")
    packet = [
        f"# {cid}", "", "## The argument (excerpt)", "", e["excerpt"], "",
        "## The published critic's diagnosis", "", e["diagnosis"], "", f"Paraphrase: {e['reading']}", "",
        "## Canon's assessment of a formalization of the excerpt, after an objector and the author's defender", "",
        "```", block, "```", "",
        "## Objections (in English), with whether the defender answered or conceded each", "",
        *([f"- {lab} ({st}): {t}" for lab, st, t in objs] or ["- none"]), "",
    ]
    (H / "packets" / f"{cid}.md").write_text("\n".join(packet))
(H / "runs.tsv").write_text("\n".join(rows) + "\n")
(H / "objections.tsv").write_text("\n".join(orows) + "\n")
print("\n".join(rows))
