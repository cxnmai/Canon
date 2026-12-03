#!/usr/bin/env python3
"""Score X13 per the registered rules (docs/experiments/X13-contested-bridges.md)."""
import csv
import pathlib
import re

H = pathlib.Path(__file__).resolve().parent
X12 = H.parent / "x12"


def tsv(p):
    return list(csv.DictReader(open(p), delimiter="\t"))


runs = {r["id"]: r for r in tsv(X12 / "runs.tsv")}
judge = {r["id"]: r for r in tsv(X12 / "judge.tsv")}
bridges = tsv(H / "bridges.tsv")
ids = sorted(runs)
by_id = {i: [b for b in bridges if b["id"] == i] for i in ids}
controls = [i for i in ids if runs[i]["category"] in ("sound", "false-premise")]
hits = [i for i in ids if judge[i]["match"] in ("yes", "partly")]


def labels_from(name):
    return {(r["id"], r["n"]): r["label"].strip() for r in tsv(H / name)}


def baseline():
    return {(b["id"], b["n"]): "granted" if b["premise_link"] == "1" else "contested" for b in bridges}


def evaluate(lab):
    def quiet(i):
        bs = by_id[i]
        if bs:
            return all(lab[(i, b["n"])] == "granted" for b in bs)
        return runs[i]["verdict"] == "follows"

    def retained(i):
        bs = by_id[i]
        if not bs:
            return True
        if quiet(i):
            return False
        rel = {int(x) for x in re.findall(r"\d+", judge[i]["relevant_items"])}
        if not rel:
            return True
        return any(lab[(i, str(n))] == "contested" for n in rel)

    q = [i for i in controls if quiet(i)]
    r = [i for i in hits if retained(i)]
    return q, r


for name, lab in [("rater A", labels_from("rater-a.tsv")), ("rater B", labels_from("rater-b.tsv")), ("baseline B0", baseline())]:
    q, r = evaluate(lab)
    lost = [i for i in hits if i not in r]
    print(f"{name}: controls quiet {len(q)}/{len(controls)} = {100*len(q)/len(controls):.0f}% {q}; "
          f"hits retained {len(r)}/{len(hits)} (lost {lost})")

a, b = labels_from("rater-a.tsv"), labels_from("rater-b.tsv")
keys = [(x["id"], x["n"]) for x in bridges]
agree = sum(a[k] == b[k] for k in keys)
print(f"agreement A vs B: {agree}/{len(keys)} = {100*agree/len(keys):.0f}%")
for k in keys:
    if a[k] != b[k]:
        print("  disagree", k, "A", a[k], "B", b[k])
print("contested share: A", sum(a[k] == "contested" for k in keys), "B", sum(b[k] == "contested" for k in keys), "of", len(keys))

# ---- X13b: rate the step itself (registered in X13-contested-bridges.md) ----
steps = {r["id"] for r in tsv(H / "steps.tsv")}
print("--- X13b")
step_labels = {}
for name in ("step-rater-a.tsv", "step-rater-b.tsv"):
    lab = {r["id"]: r["label"].strip() for r in tsv(H / name)}
    step_labels[name] = lab
    assert set(lab) == steps, (name, steps ^ set(lab))

    def quiet(i):
        return lab[i] == "granted" if i in steps else runs[i]["verdict"] == "follows"

    def retained(i):
        return i not in steps or lab[i] == "contested"

    q = [i for i in controls if quiet(i)]
    r = [i for i in hits if retained(i)]
    print(f"{name}: controls quiet {len(q)}/{len(controls)} = {100*len(q)/len(controls):.0f}% {q}; "
          f"hits retained {len(r)}/{len(hits)} (lost {[i for i in hits if i not in r]})")
la, lb = step_labels["step-rater-a.tsv"], step_labels["step-rater-b.tsv"]
agree = sum(la[i] == lb[i] for i in steps)
print(f"step agreement: {agree}/{len(steps)}; disagree {[i for i in sorted(steps) if la[i] != lb[i]]}")
print("granted by A:", sorted(i for i in steps if la[i] == "granted"))
