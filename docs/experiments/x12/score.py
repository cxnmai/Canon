#!/usr/bin/env python3
"""Score X12 per the registered predictions (judge primary, main agent second)."""
import csv, pathlib
H = pathlib.Path(__file__).resolve().parent
def load(name):
    return {r["id"]: r for r in csv.DictReader(open(H / name), delimiter="\t")}
runs, judge, main = load("runs.tsv"), load("judge.tsv"), load("scores-main.tsv")
ids = sorted(runs)
cat = {i: runs[i]["category"] for i in ids}
def hp(src, i): return src[i]["match"] in ("yes", "partly")
def frac(xs): return f"{sum(xs)}/{len(xs)} = {100*sum(xs)/max(len(xs),1):.0f}%"
def of(c): return [i for i in ids if cat[i] in c]
for name, src in (("judge", judge), ("main", main)):
    print(f"--- rater: {name}")
    print("P1 hidden-premise hit/partial (>=50%):", frac([hp(src, i) for i in of({"hidden-premise"})]))
    print("P2 ambiguity hit/partial (>=33%):", frac([hp(src, i) for i in of({"ambiguity"})]))
    print("P3 equivocation hit (<=20%):", frac([src[i]["match"] == "yes" for i in of({"equivocation"})]))
    print("P4 invalid-form 'does not follow' (>=2/3):", frac([runs[i]["verdict"] == "does not follow" for i in of({"invalid-form"})]))
    ctl = of({"sound", "false-premise"})
    print("P5 controls quiet (>=50%):", frac([runs[i]["verdict"] == "follows" and int(runs[i]["bridges"]) + int(runs[i]["flips"]) == 0 for i in ctl]))
    print("P7 gap categories hit/partial (>=40%; refuted <25%):", frac([hp(src, i) for i in of({"hidden-premise", "ambiguity", "invalid-form"})]))
ctl = of({"sound", "false-premise"})
def none(src, i): return src[i]["relevant_items"].strip() in ("none", "-", "")
fa = [int(runs[i]["bridges"]) + int(runs[i]["flips"]) > 0 and none(judge, i) and none(main, i) for i in ctl]
print("False alarms on controls (relevant to no rater; refuted if >50%):", frac(fa), [i for i, f in zip(ctl, fa) if f])
print("P6 claims that do not follow/undecided among controls (formalization failure lower bound):", frac([runs[i]["verdict"] != "follows" for i in ctl]))
agree = [ (judge[i]["match"] in ("yes","partly")) == (main[i]["match"] in ("yes","partly")) for i in ids]
print("Rater agreement on hit-or-partial vs not:", frac(agree), "disagree:", [i for i, a in zip(ids, agree) if not a])
print("Any output on all 30 (does not follow or undecided):", frac([runs[i]["verdict"] != "follows" for i in ids]))
print("Bridges that are a single stated premise => claim:", "see write-up")
