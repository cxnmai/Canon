# X21 judge protocol

Each packet `docs/experiments/x21/judge/R###.md` has:
- an argument's excerpt;
- one premise as a translator wrote it;
- an alternative reading of that premise.

For each packet, answer:
- `yes`: a careful reader could reasonably take the source text (the excerpt's own sentence behind that premise) to mean the alternative reading, or the text leaves the difference between the two open;
- `no`: the alternative is not a reasonable reading of the text, because it contradicts it, reverses its point, or adds a claim the text clearly does not make.

Judge each packet on its own. Read every packet in full: use `cat` or the read tool's `:raw` selector, so that long lines are not cut. Write `docs/experiments/x21/judge.tsv` with header `id	answer	note` (note: one short reason). Read only this protocol and the packets. Do not search the web.
