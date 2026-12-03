#!/usr/bin/env python3
"""X16 harness.

  python3 docs/experiments/x16/packets.py snapshot          # after the translator
  python3 docs/experiments/x16/packets.py run target/release/canon  # after the objector

`snapshot` copies x16/formal/U*.cn to x16/translated/. `run` checks that the
objector only inserted lines (every translated line survives, in order), runs
`canon check`, and writes x16/runs.tsv and judge packets x16/packets/U##.md
(argument, the key's planted weakness as the diagnosis, Canon's output,
objections). The category is never put in a packet.
"""
import pathlib
import re
import shutil
import subprocess
import sys

H = pathlib.Path(__file__).resolve().parent

if sys.argv[1] == "snapshot":
    (H / "translated").mkdir(exist_ok=True)
    for f in sorted((H / "formal").glob("U*.cn")):
        shutil.copy(f, H / "translated" / f.name)
    print("snapshot", len(list((H / "translated").glob("U*.cn"))))
    sys.exit(0)

canon = sys.argv[2]
args = dict(re.findall(r"(?ms)^## (U\d\d)\s*\n(.*?)(?=^## |\Z)", (H / "arguments.md").read_text()))
key = {}
for line in (H / "key.md").read_text().splitlines():
    cells = [c.strip() for c in line.strip().strip("|").split("|")]
    if len(cells) >= 3 and re.fullmatch(r"U\d\d", cells[0]):
        key[cells[0]] = (cells[1], cells[2])
assert len(key) == 24, len(key)

(H / "packets").mkdir(exist_ok=True)
rows = ["id\tstatus\tstanding\tanswered\tdefeating\tobjections\tcategory"]
for f in sorted((H / "formal").glob("U*.cn")):
    rid = f.stem
    before = (H / "translated" / f.name).read_text().splitlines()
    after = f.read_text().splitlines()
    it = iter(after)
    assert all(any(a == b for a in it) for b in before), f"{rid}: objector changed translated lines"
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
    gl = dict(re.findall(r"(?m)^gloss (\S+): (.*)$", f.read_text()))
    objections = []
    for lab, body in re.findall(r"(?m)^objection (\S+): (.*)$", f.read_text()):
        neg = body.strip().startswith("~")
        atom = body.strip().lstrip("~ ").strip()
        text = gl.get(atom)
        objections.append(f"{lab}: {'it is not the case that ' if neg and text else ''}{text or body.strip()}")
    cat, weakness = key[rid]
    rows.append(f"{rid}\t{status}\t{standing}\t{answered}\t{','.join(defeating) or '-'}\t{len(objections)}\t{cat}")
    packet = [
        f"# {rid}", "",
        "## The argument", "", args[rid].strip(), "",
        "## The known weak point (or why it is sound)", "", weakness, "",
        "## Canon's assessment of a defeasible formalization, with an objector's objections", "",
        "Symbols (gloss): " + "; ".join(f"`{s}` = {g}" for s, g in gl.items()), "",
        "```", block, "```", "",
        "Objections raised (in English where glossed):", "",
        *([f"- {o}" for o in objections] or ["- none"]), "",
    ]
    (H / "packets" / f"{rid}.md").write_text("\n".join(packet))
(H / "runs.tsv").write_text("\n".join(rows) + "\n")
print("\n".join(rows))
