#!/usr/bin/env python3
"""X13: build blind rater packets from the X12 formalizations.

Usage: python3 docs/experiments/x13/packets.py target/release/canon

X13b (packets-b/, steps.tsv): the same packet plus "the step the argument
takes" (all stated premises => conclusion), for arguments that do not follow.

Each packet has the excerpt (from x12/excerpts.md), the glosses, and Canon's
verdict with its numbered bridges. No critique, diagnosis, category or judge
output. Also writes x13/bridges.tsv (id, n, english, formula, premise_link),
where premise_link marks bridges of the form "if [stated premise], then
[conclusion]" for the syntactic baseline B0.
"""
import pathlib
import re
import subprocess
import sys

H = pathlib.Path(__file__).resolve().parent
X12 = H.parent / "x12"
canon = sys.argv[1]

excerpts = {}
src = (X12 / "excerpts.md").read_text()
parts = re.split(r"(?m)^## (R\d\d)\s*$", src)
for i in range(1, len(parts), 2):
    excerpts[parts[i]] = parts[i + 1].strip()

(H / "packets").mkdir(exist_ok=True)
(H / "packets-b").mkdir(exist_ok=True)
steps = ["id\tenglish\tformula"]
rows = ["id\tn\tenglish\tformula\tpremise_link"]
for f in sorted((X12 / "formal").glob("R*.cn")):
    rid = f.stem
    text = f.read_text()
    out = subprocess.run([canon, "check", str(f)], capture_output=True, text=True).stdout
    goals = re.split(r"(?m)^== ", out)[1:]
    claim = next((g for g in goals if g.startswith("claim Conclusion")), goals[-1] if goals else "")
    if re.search(r"(?m)^Proved\.", claim):
        verdict = "follows from the stated premises"
    elif "Does not follow" in claim:
        verdict = "does not follow from the stated premises (certified counterexample)"
    else:
        verdict = "undecided"
    concl = re.search(r"(?m)^In English: (.*)$", claim)
    concl = concl.group(1) if concl else ""
    premises = [m.group(1) for m in re.finditer(r'(?m)^premise \S+: "(.*)"$', text)]
    bridges = re.findall(r"(?m)^  \+ (.*)\n      (.*)$", claim)
    step = re.search(r"(?m)^  \* (.*)\n      (.*)$", claim)
    # X13 was rated before the CLI showed the step separately and dropped the
    # bridge equal to it. That bridge existed only when the step is a
    # propositional rule between atoms (the only such form in the candidate
    # space); restore it so the X13 packets stay exactly as rated.
    if step and re.fullmatch(r"(~ )?\w+ ==> (~ )?\w+", step.group(1)):
        bridges = [(step.group(1), step.group(2))] + bridges
    glosses = re.findall(r"(?m)^gloss (\S+): (.*)$", text)
    lines = [
        f"# {rid}",
        "",
        "## Argument (excerpt)",
        "",
        excerpts[rid],
        "",
        "## Formalization vocabulary",
        "",
        "; ".join(f"`{s}` = {g}" for s, g in glosses),
        "",
        f"## Canon's verdict on the formalized argument: {verdict}",
        "",
        f"Conclusion: {concl}",
        "",
    ]
    if bridges:
        lines += ["## Unstated assumptions Canon found (each would make the conclusion follow; certified)", ""]
    for n, (formula, english) in enumerate(bridges, 1):
        lines.append(f"{n}. {english}  (`{formula}`)")
        link = bool(re.fullmatch(r"If .*, then " + re.escape(concl[:1].lower() + concl[1:]), english))
        rows.append(f"{rid}\t{n}\t{english}\t{formula}\t{int(link)}")
    (H / "packets" / f"{rid}.md").write_text("\n".join(lines) + "\n")
    if step:
        steps.append(f"{rid}\t{step.group(2)}\t{step.group(1)}")
        b_lines = lines + [
            "",
            "## The step the argument takes (X13b: rate this one)",
            "",
            f"S. {step.group(2)}  (`{step.group(1)}`)",
        ]
        (H / "packets-b" / f"{rid}.md").write_text("\n".join(b_lines) + "\n")
(H / "bridges.tsv").write_text("\n".join(rows) + "\n")
(H / "steps.tsv").write_text("\n".join(steps) + "\n")
print(len(rows) - 1, "bridges,", len(steps) - 1, "steps")
