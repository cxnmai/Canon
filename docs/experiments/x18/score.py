#!/usr/bin/env python3
"""Score X18 per the registered predictions."""
import csv
import pathlib
import statistics

H = pathlib.Path(__file__).resolve().parent


def tsv(name):
    return {r["id"]: r for r in csv.DictReader(open(H / name), delimiter="\t")}


runs = tsv("runs.tsv")
ids = sorted(runs)
cat = {i: runs[i]["category"] for i in ids}
sound = [i for i in ids if cat[i] == "sound"]
fp = [i for i in ids if cat[i] == "false-premise"]
gap = [i for i in ids if cat[i] not in ("sound", "false-premise")]


def pct(xs):
    return f"{sum(xs)}/{len(xs)} = {100 * sum(xs) / len(xs):.0f}%"


def down(i):
    return runs[i]["status"] in ("rejected", "undecided")


print("P1 sound accepted (>=4/5; refuted <3/5):", pct([runs[i]["status"] == "accepted" for i in sound]))
non = fp + gap
d_non = sum(down(i) for i in non) / len(non)
d_snd = sum(down(i) for i in sound) / len(sound)
print(f"P4 discrimination: non-sound {100*d_non:.0f}% vs sound {100*d_snd:.0f}% (need +40 points)")
print("median objections:", statistics.median(int(runs[i]["objections"]) for i in ids))
for name in ("judge.tsv", "scores-main.tsv"):
    s = tsv(name)
    print(f"--- {name}")
    print("P2 gap yes/partly (>=50%; refuted <30%):", pct([s[i]["match"] in ("yes", "partly") for i in gap]))
    print("P2 gap yes (>=33%):", pct([s[i]["match"] == "yes" for i in gap]))
    print("P3 statistical R14,R16,R17,R18 yes (>=2/4):", sum(s[i]["match"] == "yes" for i in ("R14", "R16", "R17", "R18")), "/4")
j, m = tsv("judge.tsv"), tsv("scores-main.tsv")
agree = [j[i]["match"] == m[i]["match"] for i in ids]
objs = list(csv.DictReader(open(H / "objections.tsv"), delimiter="\t"))
for state in ("answered", "conceded"):
    rel = [o for o in objs if o["state"] == state]
    hit = [o for o in rel if o["label"] in j[o["id"]]["objection"].replace(",", " ").split()]
    print(f"P5 {state}: {len(hit)}/{len(rel)} objections are the one the judge says states the critic's point")
print("exact agreement judge vs main:", pct(agree), [i for i, a in zip(ids, agree) if not a])
