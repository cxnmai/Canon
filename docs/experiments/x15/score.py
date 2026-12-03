#!/usr/bin/env python3
"""Score X15 per the registered predictions."""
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
print("P3 false-premise rejected/undecided via objection (>=3/7):",
      pct([down(i) and runs[i]["objections"] != "0" for i in fp]))
non = fp + gap
d_non = sum(down(i) for i in non) / len(non)
d_snd = sum(down(i) for i in sound) / len(sound)
print(f"P4 discrimination: non-sound {100*d_non:.0f}% vs sound {100*d_snd:.0f}% (need +40 points)")
print("P5 median objections (<=3):", statistics.median(int(runs[i]["objections"]) for i in ids))
for name in ("judge.tsv", "scores-main.tsv"):
    s = tsv(name)
    print(f"--- {name}")
    print("P2 gap yes/partly (>=50%; refuted <30%):", pct([s[i]["match"] in ("yes", "partly") for i in gap]))
    print("P2 gap yes (>=33%):", pct([s[i]["match"] == "yes" for i in gap]))
    print("false-premise yes:", pct([s[i]["match"] == "yes" for i in fp]))
j, m = tsv("judge.tsv"), tsv("scores-main.tsv")
agree = [j[i]["match"] == m[i]["match"] for i in ids]
print("exact agreement judge vs main:", pct(agree), [i for i, a in zip(ids, agree) if not a])
