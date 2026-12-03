#!/usr/bin/env python3
"""Score X16 per the registered predictions."""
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
flawed = [i for i in ids if cat[i] != "sound"]


def pct(xs):
    return f"{sum(xs)}/{len(xs)} = {100 * sum(xs) / len(xs):.0f}%"


def down(i):
    return runs[i]["status"] in ("rejected", "undecided")


print("P1 sound accepted (>=6/8; refuted <5/8):", pct([runs[i]["status"] == "accepted" for i in sound]))
non = flawed
d_non = sum(down(i) for i in non) / len(non)
d_snd = sum(down(i) for i in sound) / len(sound)
print(f"P4 discrimination: non-sound {100*d_non:.0f}% vs sound {100*d_snd:.0f}% (need +40 points)")
print("median objections:", statistics.median(int(runs[i]["objections"]) for i in ids))
for name in ("judge.tsv", "scores-main.tsv"):
    s = tsv(name)
    print(f"--- {name}")
    hp = [s[i]["match"] in ("yes", "partly") for i in flawed]
    print("P2 flawed yes/partly (>=50%; refuted <30%):", pct(hp))
    print("P2 flawed yes (>=30%):", pct([s[i]["match"] == "yes" for i in flawed]))
    r = sum(hp) / len(hp)
    print("P4 recall test:", "X15 not mainly recall" if r >= 0.45 else "recall carried X15" if r < 0.35 else "inconclusive")
j, m = tsv("judge.tsv"), tsv("scores-main.tsv")
agree = [j[i]["match"] == m[i]["match"] for i in ids]
print("exact agreement judge vs main:", pct(agree), [i for i, a in zip(ids, agree) if not a])
