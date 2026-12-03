#!/usr/bin/env python3
"""Score X17 per the registration (primary: 13 edit-free posts; secondary: all 20)."""
import csv
import json
import pathlib

H = pathlib.Path(__file__).resolve().parent
ab = json.loads((H / "hidden" / "ab.json").read_text())
objs = list(csv.DictReader(open(H / "objections.tsv"), delimiter="\t"))
judge = {(r["id"], r["label"]): r["match"].strip().lower() for r in csv.DictReader(open(H / "judge.tsv"), delimiter="\t")}
EDITED = {"C01", "C05", "C08", "C13", "C18", "C19", "C20"}


def side(cid, m):
    """'delta', 'other', 'both' or 'neither' for a judge answer."""
    if m == "both":
        return "both"
    if m in ("a", "b"):
        return "delta" if m.upper() == ab[cid] else "other"
    return "neither"


def report(name, ids):
    hits_d = hits_o = 0
    for cid in ids:
        sides = [side(cid, judge[(cid, o["label"])]) for o in objs if o["id"] == cid]
        hits_d += any(s in ("delta", "both") for s in sides)
        hits_o += any(s in ("other", "both") for s in sides)
    n = len(ids)
    print(f"--- {name} (n={n})")
    print(f"P1 coverage: an objection makes the delta point in {hits_d}/{n} = {100*hits_d/n:.0f}% (>=50%; refuted <30%)")
    print(f"P2 specificity: delta {100*hits_d/n:.0f}% vs non-delta {100*hits_o/n:.0f}% (difference {100*(hits_d-hits_o)/n:+.0f} points; need >= +15, refuted <= 0)")
    for state in ("conceded", "answered"):
        rel = [o for o in objs if o["id"] in ids and o["state"] == state]
        d = sum(side(o["id"], judge[(o["id"], o["label"])]) in ("delta", "both") for o in rel)
        print(f"P3 {state}: {d}/{len(rel)} objections make the delta point")


ids = sorted(ab)
report("primary: edit-free posts", [i for i in ids if i not in EDITED])
report("secondary: all posts", ids)
