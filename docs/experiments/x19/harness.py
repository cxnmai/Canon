#!/usr/bin/env python3
"""X19 harness (adapted from X18).

  python3 docs/experiments/x19/harness.py snapshot                  # after the translator
  python3 docs/experiments/x19/harness.py objectors target/release/canon  # arm copies + packets
  python3 docs/experiments/x19/harness.py judge target/release/canon      # after both objectors
  python3 docs/experiments/x19/harness.py score                     # after the judge

Objectors may only insert lines: `judge` checks translated ⊆ arm (as ordered
subsequences). Arm B's packets are arm A's with every same-meaning section
removed. Judge packets hide the arm and the category (shuffled, seed 19).
"""
import csv
import json
import pathlib
import random
import re
import shutil
import statistics
import subprocess
import sys

H = pathlib.Path(__file__).resolve().parent
ARMS = ("A", "B")


def entries():
    parts = re.split(r"(?m)^## (Q\d\d)\. .*$", (H / "arguments.md").read_text())
    out = {}
    for i in range(1, len(parts), 2):
        qid, body = parts[i], parts[i + 1]

        def field(name, body=body):
            m = re.search(r"\*\*" + name + r":\*\*\s*\n?((?:  > .*\n?)+|.*)", body)
            if not m:
                return ""
            return " ".join(x.strip().lstrip(">").strip() for x in m.group(1).strip().splitlines())

        out[qid] = {k: field(k.capitalize()) for k in ("excerpt", "diagnosis", "reading", "term", "category")}
    return out


def subseq(small, big):
    it = iter(big)
    return all(any(a == b for a in it) for b in small)


def canon(exe, cmd, f):
    r = subprocess.run([exe, cmd, str(f)], capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


def strip_same_meaning(text):
    """Arm B: Canon's output without any same-meaning section."""
    out, skip = [], False
    for line in text.splitlines():
        if line.startswith("Same meaning presumed") or line.startswith("Same meaning?"):
            skip = True
            continue
        if skip and (line.startswith("  = ") or line.startswith("[ ] M") or line.startswith("      if not:")):
            continue
        skip = False
        out.append(line)
    return "\n".join(out)


def pivots(text):
    """{name: phrase} of every pivot Canon listed."""
    found = {}
    for m in re.finditer(r"(?m)^  = `([^`]+)`(?: \((.*)\))?: in ", text):
        found.setdefault(m.group(1), m.group(2) or m.group(1))
    return found


GLOSS = re.compile(r"(?m)^(?:gloss|sentence|property|relation|individual) (\S+)(?: of \S+)?: (.*)$")


def english(src, body):
    gl = dict(GLOSS.findall(src))
    body = re.sub(r"\s+", " ", body.strip())
    if body.startswith('"') and body.endswith('"'):
        return body.strip('"')
    neg = body.startswith("~")
    atom = body.lstrip("~ ").strip()
    if atom in gl:
        return ("it is not the case that " if neg else "") + gl[atom]
    return body


cmd = sys.argv[1]
if cmd == "snapshot":
    dst = H / "translated"
    dst.mkdir(exist_ok=True)
    for f in sorted((H / "formal").glob("Q*.cn")):
        shutil.copy(f, dst / f.name)
    print("snapshot", len(list(dst.glob("Q*.cn"))))
    sys.exit(0)

E = entries()
if cmd == "objectors":
    exe = sys.argv[2]
    for arm in ARMS:
        (H / f"arm-{arm}").mkdir(exist_ok=True)
        (H / f"objector-{arm}").mkdir(exist_ok=True)
    for f in sorted((H / "translated").glob("Q*.cn")):
        qid = f.stem
        _, check = canon(exe, "check", f)
        _, questions = canon(exe, "questions", f)
        src = f.read_text()
        for arm in ARMS:
            shutil.copy(f, H / f"arm-{arm}" / f.name)
            rep = f"{check}\n$ canon questions\n{questions}"
            if arm == "B":
                rep = strip_same_meaning(rep)
            packet = [
                f"# {qid}", "", "## The argument (excerpt)", "", E[qid]["excerpt"], "",
                f"## The formalization (your working copy: docs/experiments/x19/arm-{arm}/{f.name})", "",
                "```", src.rstrip(), "```", "",
                "## Canon's report", "", "```", "$ canon check", rep.rstrip(), "```", "",
            ]
            (H / f"objector-{arm}" / f"{qid}.md").write_text("\n".join(packet))
    print("objector packets written")
    sys.exit(0)

if cmd == "judge":
    exe = sys.argv[2]
    (H / "judge").mkdir(exist_ok=True)
    (H / "judge-p1").mkdir(exist_ok=True)
    (H / "hidden").mkdir(exist_ok=True)
    rows, jobs, pv = [], [], {}
    for f in sorted((H / "translated").glob("Q*.cn")):
        qid = f.stem
        tr = f.read_text().splitlines()
        _, out = canon(exe, "check", f)
        pv[qid] = pivots(out)
        for arm in ARMS:
            g = H / f"arm-{arm}" / f.name
            final = g.read_text().splitlines()
            assert subseq(tr, final), f"{qid} arm {arm}: earlier lines were edited"
            code, res = canon(exe, "check", g)
            assert code != 2, f"{qid} arm {arm}: syntax error\n{res}"
            status = re.search(r"(?m)^(Accepted|Rejected|Undecided)", res)
            objs = []
            for x in final:
                if x.startswith("objection ") and x not in tr:
                    head, body = x[len("objection "):].split(":", 1)
                    objs.append((head.split(" against ")[0].strip(), english(g.read_text(), body)))
            rows.append((qid, arm, status.group(1).lower() if status else "error", len(objs)))
            jobs.append((qid, arm, objs))
    random.Random(19).shuffle(jobs)
    mapping = {}
    for k, (qid, arm, objs) in enumerate(jobs, 1):
        jid = f"J{k:02d}"
        mapping[jid] = [qid, arm]
        e = E[qid]
        (H / "judge" / f"{jid}.md").write_text("\n".join([
            f"# {jid}", "", "## The argument (excerpt)", "", e["excerpt"], "",
            "## The published critic's diagnosis", "", e["diagnosis"], "", f"Paraphrase: {e['reading']}", "",
            "## Objections raised against a formalization of the excerpt", "",
            *([f"- {lab}: {t}" for lab, t in objs] or ["- none"]), "",
        ]))
    for qid, found in pv.items():
        e = E[qid]
        (H / "judge-p1" / f"{qid}.md").write_text("\n".join([
            f"# {qid}", "", "## The published critic's diagnosis", "", e["diagnosis"], "",
            f"Paraphrase: {e['reading']}", "", "## Listed phrases", "",
            *([f"- {p}" for p in found.values()] or ["- (none)"]), "",
        ]))
    (H / "hidden" / "map.json").write_text(json.dumps(mapping, indent=1))
    (H / "pivots.json").write_text(json.dumps(pv, indent=1))
    lines = ["id\tarm\tstatus\tobjections\tpivots\tcategory"]
    lines += [f"{q}\t{a}\t{s}\t{n}\t{len(pv[q])}\t{E[q]['category']}" for q, a, s, n in rows]
    (H / "runs.tsv").write_text("\n".join(lines) + "\n")
    print("\n".join(lines))
    sys.exit(0)

if cmd == "score":
    pv = json.loads((H / "pivots.json").read_text())
    mapping = json.loads((H / "hidden" / "map.json").read_text())
    shift = sorted(q for q in E if E[q]["category"] == "term-shift")
    controls = sorted(q for q in E if q not in shift)

    def hit(q):
        term = E[q]["term"].lower().strip(' "\'“”')
        return any(term in p.lower() for p in pv[q].values())

    p1 = [q for q in shift if hit(q)]
    print(f"P1 mechanical recall (term inside a pivot phrase): {len(p1)}/{len(shift)} (>=7; refuted <=4) hits: {p1}")
    p1j = {r["id"]: r["answer"].strip().lower() for r in csv.DictReader(open(H / "judge-p1.tsv"), delimiter="\t")}
    print(f"P1 judge: {sum(p1j.get(q) == 'yes' for q in shift)}/{len(shift)}")
    counts = [len(pv[q]) for q in sorted(E)]
    print(f"P2 median pivots: {statistics.median(counts)} (<=4; refuted >7) counts: {counts}")
    judge = {r["id"]: r["match"].strip().lower() for r in csv.DictReader(open(H / "judge.tsv"), delimiter="\t")}
    by = {(q, a): judge[j] for j, (q, a) in mapping.items()}
    for arm in ARMS:
        yp = sum(by[(q, arm)] in ("yes", "partly") for q in shift)
        y = sum(by[(q, arm)] == "yes" for q in shift)
        cy = sum(by[(q, arm)] in ("yes", "partly") for q in controls)
        print(f"arm {arm}: term-shift yes/partly {yp}/{len(shift)}, yes {y}/{len(shift)}; controls yes/partly {cy}/{len(controls)}")
    print("P3: arm A term-shift yes/partly >=5/10 and yes >=3/10; refuted <=2/10")
    print("P4: arm A yes/partly - arm B yes/partly >=2; refuted if A <= B")
