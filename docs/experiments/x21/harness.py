#!/usr/bin/env python3
"""X21 harness: precision of AUTO-READINGS on fresh deductive translations.

  python3 docs/experiments/x21/harness.py run target/release/canon   # flags, decoys, judge packets
  python3 docs/experiments/x21/harness.py score                     # after the judge

Judge items mix real flags and decoys (seed 21); `hidden/items.json` says which is which.
"""
import csv
import json
import pathlib
import random
import re
import statistics
import subprocess
import sys
import tempfile

H = pathlib.Path(__file__).resolve().parent
EXP = H.parent


def excerpts():
    out = {}
    for tag in ("x19", "x20"):
        parts = re.split(r"(?m)^## (Q\d\d)\. .*$", (EXP / tag / "excerpts.md").read_text())
        for i in range(1, len(parts), 2):
            m = re.search(r"(?m)^- \*\*Excerpt:\*\*\n((?:  > [^\n]*\n?)+)", parts[i + 1])
            text = " ".join(x.strip().lstrip(">").strip() for x in m.group(1).splitlines())
            out[f"{tag.upper()}-{parts[i]}"] = text
    return out


def canon(exe, f):
    r = subprocess.run([exe, "check", str(f)], capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


def kind_of(desc):
    if "'if and only if'" in desc:
        return "two-way"
    if "converse" in desc:
        return "converse"
    if "quantifier order" in desc:
        return "quantifier-order"
    if "modal" in desc:
        return "scope"
    return "other"


def premise_line(src, label):
    for n, line in enumerate(src.splitlines(), 1):
        m = re.match(r"premise\s+" + re.escape(label) + r"\s*:\s*(.*)$", line)
        if m:
            return n, m.group(1).split(" -- ")[0].strip()
    raise KeyError(label)


def premise_english_and_formula(src, out, label):
    n, body = premise_line(src, label)
    if body.startswith('"'):
        f = re.search(rf'(?m)^line {n}: ".*" is read as: (.*)$', out)
        return body.strip('"'), (f.group(1) if f else None)
    e = re.search(rf"(?m)^line {n}: (.*) reads as: (.*)$", out)
    return (e.group(2) if e else body), (e.group(1) if e else body)


def top_split(s, op="==>"):
    """Split `s` at its first top-level `op` (parenthesis depth 0)."""
    depth = 0
    i = 0
    while i < len(s):
        c = s[i]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
        elif depth == 0 and s.startswith(op, i):
            return s[:i].rstrip(), s[i + len(op):].lstrip()
        i += 1
    return None


def decoy_formulas(formula):
    m = re.match(r"^((?:[!?] \w+(?: : \S+)?\. )*)(.*)$", formula)
    prefix, body = m.group(1), m.group(2)
    out = []
    sp = top_split(body)
    if sp:
        out.append(f"{prefix}{sp[0]} ==> ~ ({sp[1]})")
    out.append(f"~ ({formula})")
    return out


def english_of(exe, src, formula):
    """Canon's English for `formula` in the vocabulary of `src`."""
    keep = [x for x in src.splitlines()
            if re.match(r"\s*(kind|individual|property|relation|sentence|var|gloss|def)\b", x)]
    # Plain printing drops binder types: try each declared kind (and the
    # type variables the file uses) until one parses.
    kinds = re.findall(r"(?m)^kind (\w+)", src) + re.findall(r"'\w+", src) + ["'a"]
    for ty in dict.fromkeys(kinds):
        typed = re.sub(r"([!?] \w+)\. ", rf"\1 : {ty}. ", formula)
        with tempfile.NamedTemporaryFile("w", suffix=".cn", delete=False) as t:
            t.write("\n".join(keep) + f"\nquestion Decoy: {typed}\n")
        _, out = canon(exe, t.name)
        m = re.search(r"(?m)^In English: (.*)$", out)
        if m:
            return m.group(1)
    return None


cmd = sys.argv[1]
if cmd == "run":
    exe = sys.argv[2]
    ex = excerpts()
    (H / "hidden").mkdir(exist_ok=True)
    (H / "judge").mkdir(exist_ok=True)
    items, files = [], []
    for f in sorted((H / "formal").glob("X*-Q*.cn")):
        src = f.read_text()
        code, out = canon(exe, f)
        assert code != 2, f"{f.name}: does not parse\n{out}"
        verdict = "proved" if re.search(r"(?m)^Proved\.", out) else (
            "refuted" if "Does not follow" in out else "undecided")
        flags = []
        block = re.search(r"(?ms)^AUTO-READINGS:.*?(?=^\S|\Z)", out)
        if block:
            for m in re.finditer(r"(?m)^  ~ (\S+): (.*)\n      (.*)(?:\n      (.*))?", block.group(0)):
                label, desc, formula, eng = m.group(1), m.group(2), m.group(3), m.group(4)
                flags.append((label, desc, formula, eng or formula))
        files.append({"file": f.stem, "verdict": verdict, "flags": len(flags)})
        decoyed = set()
        for label, desc, formula, eng in flags:
            orig_eng, orig_formula = premise_english_and_formula(src, out, label)
            items.append({"file": f.stem, "kind": kind_of(desc), "type": "flag", "premise": label,
                          "original": orig_eng, "alternative": eng, "formula": formula})
            if label in decoyed or orig_formula is None:
                continue
            decoyed.add(label)
            for d in decoy_formulas(orig_formula):
                de = english_of(exe, src, d)
                if de:
                    items.append({"file": f.stem, "kind": "decoy", "type": "decoy", "premise": label,
                                  "original": orig_eng, "alternative": de, "formula": d})
                    break
    random.Random(21).shuffle(items)
    for k, it in enumerate(items, 1):
        it["id"] = f"R{k:03d}"
        (H / "judge" / f"{it['id']}.md").write_text("\n".join([
            f"# {it['id']}", "", "## The argument (excerpt)", "", ex[it["file"]], "",
            "## A premise, as a translator wrote it", "", it["original"], "",
            "## An alternative reading of that premise", "", it["alternative"], "",
        ]))
    (H / "hidden" / "items.json").write_text(json.dumps(items, indent=1))
    lines = ["file\tverdict\tflags"] + [f"{x['file']}\t{x['verdict']}\t{x['flags']}" for x in files]
    (H / "runs.tsv").write_text("\n".join(lines) + "\n")
    nf = sum(x["type"] == "flag" for x in items)
    nd = sum(x["type"] == "decoy" for x in items)
    print(f"files {len(files)}, flagged files {sum(x['flags'] > 0 for x in files)}, flags {nf}, decoys {nd}")
    sys.exit(0)

if cmd == "score":
    items = json.loads((H / "hidden" / "items.json").read_text())
    runs = list(csv.DictReader(open(H / "runs.tsv"), delimiter="\t"))
    judge = {r["id"]: r["answer"].strip().lower() for r in csv.DictReader(open(H / "judge.tsv"), delimiter="\t")}
    flags = [x for x in items if x["type"] == "flag"]
    decoys = [x for x in items if x["type"] == "decoy"]
    yes = lambda xs: sum(judge[x["id"]] == "yes" for x in xs)
    pf = yes(flags) / len(flags) if flags else float("nan")
    pd = yes(decoys) / len(decoys) if decoys else float("nan")
    print(f"P1 precision: {yes(flags)}/{len(flags)} = {100 * pf:.0f}% (>=60%; refuted <40%; underpowered if <10 flags)")
    print(f"P2 decoy yes rate: {yes(decoys)}/{len(decoys)} = {100 * pd:.0f}% (<=20% for P1 to be interpretable)")
    flagged = [int(r["flags"]) for r in runs if int(r["flags"]) > 0]
    print(f"P3 burden: {len(flagged)}/{len(runs)} files flagged (<=20); median flags per flagged file "
          f"{statistics.median(flagged) if flagged else 0} (<=2)")
    for k in sorted({x["kind"] for x in flags}):
        xs = [x for x in flags if x["kind"] == k]
        print(f"P4 {k}: {yes(xs)}/{len(xs)}")
    by_verdict = {}
    for r in runs:
        by_verdict[r["verdict"]] = by_verdict.get(r["verdict"], 0) + 1
    print("verdicts:", by_verdict)
