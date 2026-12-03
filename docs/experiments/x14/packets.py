#!/usr/bin/env python3
"""X14 harness: run `canon check` on x14/formal/R*.cn, build judge packets.

Usage: python3 docs/experiments/x14/packets.py target/release/canon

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
rows = ["id\tstatus\tstanding\tanswered\tdefeating\tcategory"]
for f in sorted((H / "formal").glob("R*.cn")):
    rid = f.stem
    run = subprocess.run([canon, "check", str(f)], capture_output=True, text=True)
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
    rows.append(f"{rid}\t{status}\t{standing}\t{answered}\t{','.join(defeating) or '-'}\t{e['category']}")
    glosses = re.findall(r"(?m)^gloss (\S+): (.*)$", f.read_text())
    packet = [
        f"# {rid}", "",
        "## The argument (excerpt)", "", e["excerpt"], "",
        "## The published critic's diagnosis", "", e["diagnosis"], "",
        f"Paraphrase: {e['reading']}", "",
        "## Canon's assessment of a blind defeasible formalization of the excerpt", "",
        "Symbols (gloss): " + "; ".join(f"`{s}` = {g}" for s, g in glosses), "",
        "```", block, "```", "",
    ]
    (H / "packets" / f"{rid}.md").write_text("\n".join(packet))
(H / "runs.tsv").write_text("\n".join(rows) + "\n")
print("\n".join(rows))
