# Canon language reference

This page lists everything a `.cn` file can contain. Each block marked `cn` is a complete file, and CI checks it with `canon check` (`scripts/check-spec.sh`), so the examples cannot drift from the implementation. For a guided introduction, read the [tutorial](../TUTORIAL.md) first.

## Commands

| Command | What it does |
|---|---|
| `canon check FILE` | Checks every goal in order and prints a report for each. |
| `canon check --full FILE` | Same, with the whole argument tree for `assess`/`defend` goals. |
| `canon questions FILE` | Deductive reports as usual; each defeasible goal is replaced by a checklist of its open critical questions and same-meaning questions. |

**Exit status:**
- 0: every expectation held.
- 1: some `claim`, `refute` or `defend` did not come out as marked.
- 2: the file does not parse, or a statement is invalid.

`question` and `assess` goals never fail.

## Lines
- **Statements:** one statement per line, starting with a keyword.
- **Continuation:** a line that starts with whitespace continues the previous statement.
- **Comments:** `--` starts a comment that runs to the end of the line.
- **Order matters:** a goal sees only what is declared above it. Statements after the last goal draw a warning.
- **Labels** (`Rule`, `P1`, `Abode`) are single words, unique in the file.

## Vocabulary

| Statement | Declares | Gloss (how Canon says it in English) |
|---|---|---|
| `kind person` | a sort of thing; afterwards `person` is also a type in core notation | – |
| `individual dana of person: Dana` | one thing of that kind | a name |
| `property citizen of person: becomes a citizen` | something true or false of each thing | a verb phrase in the present tense, third person singular (`is …`, `has …`, `deserves …`) |
| `relation shaves of person: shaves` | a relation between two things | a verb (`x shaves y`) |
| `sentence cold: it is cold in Washington today` | a whole statement | a sentence |
| `var x y : 'a -> bool` | symbols in core notation, any type | none (add one with `gloss`) |
| `gloss x: is an x` | a gloss for a `var` or `def` symbol | – |
| `def name := term` | a kernel definition (conservative, never a premise) | – |

A property gloss of the form `is a N` or `is an N` also introduces the noun `N` for English sentences (`Every N …`).

```cn
kind person
individual dana of person: Dana
property citizen of person: is a citizen
property voter of person: votes
relation knows of person: knows
sentence cold: it is cold today
premise Rule: "Every citizen votes."
premise Dana: "Dana is a citizen."
claim DanaVotes: "Dana votes."
```

## Premises and deductive goals

| Statement | Meaning |
|---|---|
| `premise L: φ` | a stated reason |
| `background L: φ` | a fact the author grants; marked `(background)` in reports, and not attackable in defeasible goals |
| `premise L [R]: φ` | a premise that belongs only to reading `R`; an untagged premise belongs to every reading |
| `claim L: φ` | expected to follow; fails the file if it does not |
| `refute L: φ` | expected **not** to follow; Canon must find a certified countermodel |
| `question L: φ` | report the verdict, expect nothing |
| `claim L from A, B: φ` | use only premises `A` and `B` |
| `claim L [R]: φ` | check under reading `R` only; untagged goals are checked under every reading, and differing verdicts are reported as INTERPRETATION-SENSITIVE |

A body `φ` is either core notation or a quoted English sentence.

```cn
kind person
individual dana of person: Dana
property abode of person: has the right of abode
property citizen of person: becomes a citizen
premise Rule [Strict]: ! x : person. abode x ==> citizen x
premise Rule [Loose]: ? x : person. abode x /\ citizen x
premise Abode: abode dana
question Citizen: citizen dana
refute Loosely [Loose]: citizen dana
```

## Core notation

| Form | Meaning | Binding (tighter first) |
|---|---|---|
| `p x`, `r x y` | application | tightest |
| `x = y` | equality (on bool: "exactly when") | 40 |
| `~ p` | not | 30 |
| `p /\ q` | and | 20, right |
| `p \/ q` | or | 15, right |
| `p ==> q` | if … then | 5, right |
| `! x : ty. p` | for every x | binder |
| `? x : ty. p` | there is an x | binder |
| `\x : ty. t` | function | binder |
| `T`, `F` | true, false | – |

**Types:**
- `bool`;
- type variables such as `'a` or `'person`;
- `a -> b` for functions;
- after `kind person`, the bare name `person`, which means `'person`.

Binder types may be left out when they can be inferred.

## Controlled English (ADR 0014)
English bodies are quoted. Canon prints the formula it read under every English line, and prints English under every formula.

| Pattern | Example |
|---|---|
| `Name VP.` | `Dana is a citizen.` |
| `Every N VP.` / `No N VP.` / `Some N VP.` | `Every citizen votes.` |
| `Everything / Nothing / Something that VP VP.` | `Everything that has a record is excluded.` |
| `N that VP` (relative clause, one level) | `Every citizen that is not excluded votes.` |
| negated VP | `Dana does not vote.`, `Dana is not a citizen.` |
| relation with object | `Dana knows every citizen.`, `No citizen knows himself.` |
| `There is a N [that VP].` / `There is something that VP.` | `There is a citizen that votes.` |
| `If S, then S.` | `If it is cold today, then Dana votes.` |
| `S and S`, `both S and S`, `all of S, S, and S` | |
| `either S or S`, `at least one of S, S, or S` | |
| `S exactly when S` | `It is cold today exactly when Dana votes.` |
| `it is not the case that S` | |
| a `sentence` gloss as a whole clause | `It is cold today.` |

**Rules:**
- Singular, present tense, no modals.
- **Ambiguity is an error.** A sentence with more than one scope reading is rejected with every reading listed. "Every detainee is not a lawful combatant" is one such sentence: write "No detainee …" or "It is not the case that every detainee …".
- "It is not the case that A and B" is rejected for the same reason. Write "Either … or …", or put the negation last.

```cn
kind person
individual dana of person: Dana
property citizen of person: is a citizen
property excluded of person: is excluded
property voter of person: votes
relation knows of person: knows
sentence cold: it is cold today
premise A: "Every citizen that is not excluded votes."
premise B: "Dana is a citizen and Dana is not excluded."
premise C: "If it is cold today, then Dana knows every citizen."
premise D: "There is a citizen that votes."
premise E: "Either it is cold today or no citizen knows himself."
premise F: "It is cold today exactly when Dana votes."
premise G: "All of Dana is a citizen, Dana votes, and there is something that votes."
claim DanaVotes: "Dana votes."
```

## Defeasible layer (ADR 0015)
Defeasible goals (`assess`, `defend`) weigh everything stated: premises, rules, exceptions, objections and preferences. They use grounded semantics, and every argument is a kernel theorem. Deductive goals ignore rules and objections.

| Statement | Meaning |
|---|---|
| `rule L: φ` | a presumptive rule: holds unless an exception or objection defeats it |
| `unless L: E` | an exception to rule `L` (a critical question answered against it); it stays open, and counts in the argument's favour, until stated |
| `objection O: φ` | an attackable counter-statement (e.g. `~ P` against a premise, or an exception atom to raise it) |
| `objection O against L: E` | `E` defeats rule `L`, and the attack stands or falls with `O` |
| `equivocation O: w in A and B` | `w` means one thing in `A` and another in `B`. `w` in `B` becomes its own symbol, linked to `w` by the attackable rule `Same(w)`, which `O` defeats. Answer it with `objection D: ~ shift_w` |
| `prefer A over B` | `A` is strictly stronger than `B` (ABA+): an attack from `B` on `A` is reversed |
| `assess L: φ` | report accepted, rejected or undecided |
| `defend L: φ` | expect accepted |

```cn
sentence tutored: our school runs the tutoring programme
sentence rose: our school shows a rise in test scores
sentence works: our school benefits from tutoring
sentence other: something else explains the rise
sentence small: the trial was too small
premise Tutored: tutored
premise Rose: rose
rule Works: tutored /\ rose ==> works
unless Works: other
unless Works: small
objection Critic: small
objection Reply: ~ small
prefer Reply over Critic
defend Benefit: works
```

```cn
kind thing
individual gravity of thing: the law of gravitation
property law of thing: is a law
property good of thing: is good
property obeyed of thing: deserves obedience
rule Every: "Everything that is good and is a law deserves obedience."
premise GoodLaw: "The law of gravitation is good and the law of gravitation is a law."
equivocation O: law in Every and GoodLaw
assess Obey: "The law of gravitation deserves obedience."
```

## Reading the reports

| Line | Meaning |
|---|---|
| `Proved.` / `Rests on:` / `Not used:` | the claim follows; the premises the kernel proof used, and those it did not |
| `Declared premises consistent:` | a certified model of every declared premise (otherwise the premises prove anything) |
| `X: needed …` | removing premise X breaks the proof (certified countermodel) |
| `Does not follow.` + model | a kernel-certified countermodel: every premise holds, the claim fails |
| `The step the argument takes` | premises ⇒ claim, the single missing step |
| `Where it can fail:` | certified unstated assumptions that would complete the argument |
| `AUTO-READINGS:` | alternative readings of one premise (if/iff, scope, converse) under which the verdict changes |
| `Accepted` / `Rejected` / `Undecided` | the grounded verdict of a defeasible goal |
| `Lines of support:` / `Objections, each removed in turn:` | which line each objection takes out; which objections are decisive |
| `Bottom line:` | one-sentence summary |
| `Same meaning presumed` | words the proof needs to mean the same in several statements (Walton 2000, rule 5) |
| `TRANSLATION: rule R can never apply` | nothing stated makes the rule's condition true; the missing parts are listed |
| `TRANSLATION: the claim mentions …` | a claim word no premise mentions |
| `NOTE: no proof or argument … uses` | idle premises, rules or objections |
