#!/usr/bin/env python3
"""X17 sampling, exactly as registered in docs/experiments/X17-changemyview.md.

Usage: python3 docs/experiments/x17/sample.py /path/to/pair_task/heldout_pair_data.jsonlist

Writes x17/posts.md (OP title and text only: input for the translator,
objector and defender) and x17/hidden/replies.json (the delta and non-delta
first replies: for the judge packets only).

Data: Tan, Niculae, Danescu-Niculescu-Mizil & Lee (2016), "Winning Arguments",
Cornell ChangeMyView data v1.0, https://chenhaot.com/papers/changemyview/.
"""
import json
import pathlib
import random
import sys

H = pathlib.Path(__file__).resolve().parent


def strip_footer(text):
    i = text.rfind("_____")
    return text[:i].rstrip() if i != -1 else text.strip()


def words(text):
    return len(text.split())


pairs, seen = [], set()
for line in open(sys.argv[1]):
    d = json.loads(line)
    if d["op_name"] in seen:
        continue
    op = strip_footer(d["op_text"])
    pos, neg = d["positive"]["comments"], d["negative"]["comments"]
    if not pos or not neg:
        continue
    delta, other = pos[0]["body"].strip(), neg[0]["body"].strip()
    if 120 <= words(op) <= 450 and 40 <= words(delta) <= 400 and 40 <= words(other) <= 400:
        seen.add(d["op_name"])
        pairs.append({"op_name": d["op_name"], "title": d["op_title"], "op": op, "delta": delta, "other": other})

random.Random(17).shuffle(pairs)
sample = pairs[:20]
(H / "hidden").mkdir(exist_ok=True)
posts = ["# X17 posts (r/changemyview, 2015; Tan et al. 2016 data)", ""]
replies = {}
for i, p in enumerate(sample, 1):
    cid = f"C{i:02d}"
    posts += [f"## {cid}", "", f"Title: {p['title']}", "", p["op"], ""]
    replies[cid] = {"op_name": p["op_name"], "delta": p["delta"], "other": p["other"]}
(H / "posts.md").write_text("\n".join(posts))
(H / "hidden" / "replies.json").write_text(json.dumps(replies, indent=1))
print(len(pairs), "eligible;", len(sample), "sampled")
