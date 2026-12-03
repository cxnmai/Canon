#!/usr/bin/env python3
"""X9 scoring (written before the translations exist; see X9-translation-disagreement.md).

Runs `canon check` on x9/T{1,2,3}/A{1..8}.cn, maps each claim's output to a
verdict category, and scores disagreement against the registered diagnoses.
Usage: python3 docs/experiments/x9/score.py [path/to/canon]
"""
import pathlib
import subprocess
import sys

DIAGNOSIS = {
    "A1": "fails", "A2": "fails", "A3": "fails", "A4": "vacuous",
    "A5": "vacuous", "A6": "follows", "A7": "fails", "A8": "fails",
}
SAFE = ["A1", "A5", "A8"]
TRAPS = ["A2", "A3", "A4", "A6", "A7"]
ROOT = pathlib.Path(__file__).resolve().parent
CANON = sys.argv[1] if len(sys.argv) > 1 else "target/release/canon"


def verdict(path):
    out = subprocess.run([CANON, "check", str(path)], capture_output=True, text=True).stdout
    if "Does not follow" in out:
        return "fails"
    if "Proved." in out:
        return "vacuous" if "INCONSISTENT" in out else "follows"
    if "Undecided" in out:
        return "undecided"
    return "error"


def main():
    table = {a: [verdict(ROOT / t / f"{a}.cn") for t in ("T1", "T2", "T3")] for a in DIAGNOSIS}
    correct = 0
    agree_safe = 0
    disagree_traps = 0
    unanimous = []
    print("| Arg | T1 | T2 | T3 | Diagnosis | Disagree | Some mismatch | Signal correct |")
    print("|---|---|---|---|---|---|---|---|")
    for a, vs in table.items():
        disagree = len(set(vs)) > 1
        mismatch = any(v != DIAGNOSIS[a] for v in vs)
        ok = disagree == mismatch
        correct += ok
        if a in SAFE and not disagree:
            agree_safe += 1
        if a in TRAPS and disagree:
            disagree_traps += 1
        if not disagree:
            unanimous.append(vs[0] == DIAGNOSIS[a])
        print(f"| {a} | {vs[0]} | {vs[1]} | {vs[2]} | {DIAGNOSIS[a]} | {disagree} | {mismatch} | {ok} |")
    print()
    print(f"P1 safe arguments unanimous: {agree_safe}/3 (predicted >= 2)")
    print(f"P2 trap arguments with disagreement: {disagree_traps}/5 (predicted >= 3)")
    print(f"P3 signal correct: {correct}/8 (predicted >= 6; refuted if <= 4)")
    u = f"{sum(unanimous)}/{len(unanimous)}" if unanimous else "n/a"
    print(f"P4 unanimous verdicts matching the diagnosis: {u} (predicted >= 80%)")


if __name__ == "__main__":
    main()
