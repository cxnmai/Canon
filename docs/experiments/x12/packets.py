#!/usr/bin/env python3
"""X12 harness: run `canon check` on x12/formal/R*.cn and build judge packets.

Usage: python3 docs/experiments/x12/packets.py target/release/canon

Writes x12/packets/R##.md (excerpt, critic's diagnosis, Canon's output; no
category) and x12/runs.tsv (id, verdict, bridges, flips, seconds, category).
The category column is for scoring only and never goes into a packet.
"""
import pathlib
import re
import subprocess
import sys
import time

HERE = pathlib.Path(__file__).resolve().parent
canon = sys.argv[1]

entries = {}
src = (HERE / "arguments.md").read_text()
parts = re.split(r"(?m)^## (R\d\d)\. .*$", src)
for i in range(1, len(parts), 2):
    rid, body = parts[i], parts[i + 1]

    def field(name, body=body):
        m = re.search(r"\*\*" + name + r":\*\*\s*\n?((?:  > .*\n?)+|.*)", body)
        if not m:
            return ""
        text = m.group(1)
        return " ".join(l.strip().lstrip(">").strip() for l in text.strip().splitlines())

    entries[rid] = {
        "excerpt": field("Excerpt"),
        "diagnosis": field("Diagnosis"),
        "reading": field("Reading"),
        "category": field("Category").strip(),
    }

(HERE / "packets").mkdir(exist_ok=True)
rows = ["id\tverdict\tbridges\tflips\tseconds\tcategory"]
for f in sorted((HERE / "formal").glob("R*.cn")):
    rid = f.stem
    t0 = time.time()
    run = subprocess.run([canon, "check", str(f)], capture_output=True, text=True)
    secs = time.time() - t0
    out = run.stdout + run.stderr
    goals = re.split(r"(?m)^== ", out)[1:]
    claim = next((g for g in goals if g.startswith("claim Conclusion")), goals[-1] if goals else "")
    if re.search(r"(?m)^Proved\.", claim):
        verdict = "follows"
    elif "Does not follow" in claim:
        verdict = "does not follow"
    elif "Undecided" in claim:
        verdict = "undecided"
    else:
        verdict = "error"
    bridges = claim.count("\n  + ")
    flips = claim.count("\n  ~ ")
    e = entries[rid]
    rows.append(f"{rid}\t{verdict}\t{bridges}\t{flips}\t{secs:.2f}\t{e['category']}")
    glosses = re.findall(r"(?m)^gloss (\S+): (.*)$", f.read_text())
    packet = [
        f"# {rid}",
        "",
        "## The argument (excerpt)",
        "",
        e["excerpt"],
        "",
        "## The published critic's diagnosis",
        "",
        e["diagnosis"],
        "",
        f"Paraphrase: {e['reading']}",
        "",
        "## Canon's output on a blind formalization of the excerpt",
        "",
        "Symbols (gloss): " + "; ".join(f"`{s}` = {g}" for s, g in glosses),
        "",
        "```",
        claim.strip() if claim else out.strip(),
        "```",
        "",
    ]
    (HERE / "packets" / f"{rid}.md").write_text("\n".join(packet))
(HERE / "runs.tsv").write_text("\n".join(rows) + "\n")
print("\n".join(rows))
