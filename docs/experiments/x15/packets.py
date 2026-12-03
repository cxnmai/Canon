#!/usr/bin/env python3
"""X15 harness: run `canon check` on x15/formal/R*.cn (X14 files plus appended
objections), check the objector only appended, build judge packets.

Usage: python3 docs/experiments/x15/packets.py target/release/canon

Writes x14/runs.tsv (id, status, standing, answered, defeating, category)
and x14/packets/R##.md (excerpt, critic's diagnosis, Canon's assessment;
no category). The category column is for scoring only.
"""
import pathlib
import re
import subprocess
import sys

H = pathlib.Path(__file__).resolve().parent
X12 = H.parent / "x12"
canon = sys.argv[1]

entries = {}
parts = re.split(r"(?m)^## (R\d\d)\. .*$", (X12 / "arguments.md").read_text())
for i in range(1, len(parts), 2):
    rid, body = parts[i], parts[i + 1]

    def field(name, body=body):
        m = re.search(r"\*\*" + name + r":\*\*\s*\n?((?:  > .*\n?)+|.*)", body)
        if not m:
            return ""
        return " ".join(x.strip().lstrip(">").strip() for x in m.group(1).strip().splitlines())

    entries[rid] = {k: field(k.capitalize()) for k in ("excerpt", "diagnosis", "reading", "category")}

(H / "packets").mkdir(exist_ok=True)
rows = ["id\tstatus\tstanding\tanswered\tdefeating\tobjections\tcategory"]
for f in sorted((H / "formal").glob("R*.cn")):
    rid = f.stem
    orig = (H.parent / "x14" / "formal" / f.name).read_text()
    assert f.read_text().startswith(orig.rstrip("\n")), f"{rid}: objector edited existing lines"
    # Deviation (disclosed in X15): the protocol had the objector append after
    # the `assess` goal, which `canon check` evaluates against earlier lines
    # only. Move the goal to the end; no line is added, removed or changed.
    lines = f.read_text().rstrip("\n").split("\n")
    goal = [x for x in lines if x.startswith("assess ")]
    ordered = H / "ordered" / f.name
    ordered.parent.mkdir(exist_ok=True)
    ordered.write_text("\n".join([x for x in lines if not x.startswith("assess ")] + goal) + "\n")
    run = subprocess.run([canon, "check", str(ordered)], capture_output=True, text=True)
    out = run.stdout + run.stderr
    m = re.search(r"(?ms)^== assess .*?(?=^== |\Z)", out)
    block = m.group(0).strip() if m else out.strip()
    status = re.search(r"(?m)^(Accepted|Rejected|Undecided)", block)
    status = status.group(1).lower() if status else "error"
    standing = re.search(r"(?m)^Standing exceptions[^:]*: (.*)$", block)
    standing = len(re.findall(r"#\d+", standing.group(1))) if standing else 0
    answered = re.search(r"(?m)^Exceptions answered: (.*)$", block)
    answered = len(re.findall(r"#\d+", answered.group(1))) if answered else 0
    defeating = sorted(set(re.findall(r"(?m)\[IN\].*exceptions: ([^;]*);", block)))
    e = entries[rid]
    glosses = re.findall(r"(?m)^gloss (\S+): (.*)$", f.read_text())
    gl = dict(glosses)
    objections = []
    for lab, body in re.findall(r"(?m)^objection (\S+): (.*)$", f.read_text()):
        neg = body.strip().startswith("~")
        atom = body.strip().lstrip("~ ").strip()
        text = gl.get(atom)
        objections.append(f"{lab}: {'it is not the case that ' if neg and text else ''}{text or body.strip()}")
    rows.append(f"{rid}\t{status}\t{standing}\t{answered}\t{','.join(defeating) or '-'}\t{len(objections)}\t{e['category']}")
    packet = [
        f"# {rid}", "",
        "## The argument (excerpt)", "", e["excerpt"], "",
        "## The published critic's diagnosis", "", e["diagnosis"], "",
        f"Paraphrase: {e['reading']}", "",
        "## Canon's assessment of a defeasible formalization of the excerpt, with an objector's objections", "",
        "Symbols (gloss): " + "; ".join(f"`{s}` = {g}" for s, g in glosses), "",
        "```", block, "```", "",
        "Objections raised (objector's statements, in English where glossed):", "",
        *([f"- {o}" for o in objections] or ["- none"]), "",
    ]
    (H / "packets" / f"{rid}.md").write_text("\n".join(packet))
(H / "runs.tsv").write_text("\n".join(rows) + "\n")
print("\n".join(rows))
