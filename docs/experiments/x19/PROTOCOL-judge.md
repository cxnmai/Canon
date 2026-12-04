# X19 judge protocol

**Part 1** (`x19/judge/J##.md`, 40 packets). Each packet has an argument's excerpt, a published critic's diagnosis, and the objections one objector raised against a formalization of it. For each packet, answer whether some objection states the critic's point:
- `yes`: an objection makes essentially the critic's point;
- `partly`: an objection points at the same weakness but misses what the critic says goes wrong;
- `no`: none does.
Write `x19/judge.tsv` with header `id	match	objection	note` (objection: the label(s) you mean, or `-`).

**Part 2** (`x19/judge-p1/Q##.md`, 20 packets). Each has a critic's diagnosis and a list of phrases. Answer `yes` if the critic says a particular word or phrase of the argument shifts meaning or is read in a sense that makes one premise true and another false, AND that word or phrase appears inside one of the listed phrases; `no` if the critic names such a word but it is not in the list; `n/a` if the critic does not say a word shifts meaning. Write `x19/judge-p1.tsv` with header `id	answer	note`.

Read only this protocol and the packets. Do not search the web.
