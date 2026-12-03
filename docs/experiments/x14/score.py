#!/usr/bin/env python3
"""Score X14 per the registered predictions."""
import csv
import pathlib

H = pathlib.Path(__file__).resolve().parent


def tsv(name):
    return {r["id"]: r for r in csv.DictReader(open(H / name), delimiter="\t")}


runs = tsv("runs.tsv")
ids = sorted(runs)
ctl = [i for i in ids if runs[i]["category"] in ("sound", "false-premise")]
snd = [i for i in ids if runs[i]["category"] == "sound"]
gap = [i for i in ids if i not in ctl]


def pct(xs):
    return f"{sum(xs)}/{len(xs)} = {100 * sum(xs) / len(xs):.0f}%"


acc = lambda i: runs[i]["status"] == "accepted"  # noqa: E731
print("P1 controls accepted (>=60%):", pct([acc(i) for i in ctl]))
print("P2 sound accepted (>=4/5):", pct([acc(i) for i in snd]))
print("P4 controls rejected (<=3):", sum(runs[i]["status"] == "rejected" for i in ctl))
rg = sum(not acc(i) for i in gap) / len(gap)
rc = sum(not acc(i) for i in ctl) / len(ctl)
print(f"P5 rejected-or-undecided: gap {100*rg:.0f}% vs controls {100*rc:.0f}% (need +25 points)")
for name in ("judge.tsv", "scores-main.tsv"):
    s = tsv(name)
    print(f"--- {name}")
    print("P3 gap yes/partly (>=50%; refuted <30%):", pct([s[i]["match"] in ("yes", "partly") for i in gap]))
    print("P6 gap yes (>=25%):", pct([s[i]["match"] == "yes" for i in gap]))
j, m = tsv("judge.tsv"), tsv("scores-main.tsv")
agree = [(j[i]["match"] in ("yes", "partly")) == (m[i]["match"] in ("yes", "partly")) for i in ids]
print("agreement judge vs main on hit-or-not:", pct(agree), [i for i, a in zip(ids, agree) if not a])
