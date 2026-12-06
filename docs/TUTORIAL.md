# Canon tutorial: audit an argument in three steps

You need Rust (rustup installs the pinned toolchain). Build once:

```
cargo build --release -p canon-cli
alias canon=target/release/canon
```

The examples are in [`examples/tutorial/`](../examples/tutorial/); CI runs them, so the output below stays current. Canon has two commands:
- `canon check file.cn` reports on every goal in the file. Add `--full` to see the whole argument tree.
- `canon questions file.cn` lists the critical questions you still need to answer.

The [language reference](language/spec.md) lists every statement and English pattern.

## Vocabulary
Declare each word once, in plain terms. The phrase after the colon is how Canon reads and writes the word in English.

```
kind person                                        -- a sort of thing
individual dana of person: Dana                    -- one thing
property citizen of person: becomes a citizen      -- true or false of each person
relation shaves of person: shaves                  -- between two persons
sentence cold: it is cold in Washington today      -- a whole statement
```

Premises and conclusions are quoted English sentences. Canon prints the formula it understood for each one. If a sentence could mean two things, Canon refuses it and lists both readings. For example, "Every detainee is not a lawful combatant" is rejected, and Canon offers "No detainee is a lawful combatant" and "It is not the case that every detainee is a lawful combatant".

## Step 1: does the conclusion follow? ([`01-does-it-follow.cn`](../examples/tutorial/01-does-it-follow.cn))

```
premise Rule: "Everything that has the right of abode and is not excluded becomes a citizen."
premise Exclusion: "Everything that has a serious criminal record is excluded."
premise Abode: "Dana has the right of abode."
premise Clean: "Dana does not have a serious criminal record."
question Citizen: "Dana becomes a citizen."
```

`canon check` answers (abridged):

```
Does not follow. Kernel-certified countermodel with 1 individual(s): all premises hold, the claim fails:
  ... excluded := {dom1_0}   record := {}   citizen := {}
Where it can fail: unstated assumptions that would make it follow (each certified the same way):
  + Every person that is excluded has a serious criminal record.
  ...
AUTO-READINGS: under these alternative readings of one premise the claim follows ...:
  ~ Exclusion: read ... as 'if and only if'
```

How to read this:
- **The counterexample:** a world where every premise is true and the conclusion false. Here Dana is excluded for some other reason. The kernel checks this world.
- **The missing assumption:** "only a criminal record excludes". The argument silently relies on it.
- **The alternative reading:** Canon tried reading the exclusion rule as "if and only if", and under that reading the argument works.

Goals:
- `question` reports a verdict without expecting one.
- `claim` expects the conclusion to follow.
- `refute` expects it not to follow.

`canon check` exits 1 when a `claim` or `refute` expectation fails.

## Step 2: arguments that hold unless something defeats them ([`02-presumably.cn`](../examples/tutorial/02-presumably.cn))

Most real arguments are not proofs: "the tutoring worked, so tutoring works" is good *unless* something else explains the result. Write the inference as a `rule` and each way it could fail as an `unless`. These are critical questions; standard lists for common kinds of argument are in [`docs/experiments/x18/schemes.md`](experiments/x18/schemes.md).

```
rule Works: "If our school runs the tutoring programme and our school shows a rise in test scores, then our school benefits from tutoring."
unless Works: other_cause      -- something other than the tutoring explains the rise
unless Works: too_small        -- the trial was too small
premise Controls: "If the tutored classes were compared with similar untutored classes, then it is not the case that something other than the tutoring explains the rise in scores."
assess Conclusion: "Our school benefits from tutoring."
```

```
Accepted (grounded semantics; ...)
Exceptions answered: Works#1 by Compared, Controls.
  Works#1 (exception to rule Works): Something other than the tutoring explains the rise in scores.
  Works#2 (exception to rule Works): The trial was too small to support the conclusion.
Bottom line: accepted: 1 line of support stands. 1 critical question is still open and counts in its favour (`canon questions` lists it).
```

The comparison answers the first question; nothing answers the second. **An open question counts in the argument's favour**, so the verdict holds only until someone answers it. `canon questions` turns the open questions into a checklist:

```
Verdict: accepted, but only while this question stays open (open questions count in the argument's favour).
For each, decide whether it holds, and paste one of the two lines before the goal:
[ ] Q1 (rule Works): The trial was too small to support the conclusion.
      yes, it holds  ->  objection Q1: too_small
      no, it fails   ->  premise A1: ~ too_small
```

This is the step where your judgement goes in. Canon will not decide whether the trial was too small. Once you state your answer, Canon works out exactly what follows from it.

## Step 3: objections, replies, and who wins ([`03-debate.cn`](../examples/tutorial/03-debate.cn))

```
objection Roadworks: roadworks           -- a critic: roadworks ending explains the faster commutes
objection Reply: ~ roadworks             -- the author: no, the roadworks were elsewhere
assess KeepIt: keep
```

```
Undecided (...)
Lines of support: via Keep: contested by Roadworks.
Objections, each removed in turn: Roadworks: decisive (without it, accepted); Reply: decisive (without it, rejected).
Bottom line: undecided: objections and replies stand off, and no preference settles them (`prefer A over B` would).
```

An objection and a reply that deny each other leave the question open. To settle it you say which you trust more, `prefer Reply over Roadworks`, and the verdict becomes accepted. The report shows which objection was decisive, so a reader can see exactly which judgement the outcome turned on.

Other forms:
- `objection O against Rule: statement` attacks a rule with your own reason.
- `background B: statement` is a fact nobody disputes; it cannot be attacked.
- `defend` is like `assess` but expects the conclusion to be accepted.

## Did I write down what I meant? Translation checks
Most wrong verdicts come from the translation, not the logic: a premise that says something slightly different from what the source says. Canon flags four kinds of slip:
- **English echo:** every formula written in core notation is read back in English (`line 7: p ==> q reads as: If …`). English sentences are echoed as the formula Canon understood.
- **A rule that can never apply:** nothing stated establishes its condition, so the rule supports nothing. Canon lists the missing parts in English and certifies that they are missing with a model of everything stated where they fail:
  ```
  TRANSLATION: rule Bound can never apply: nothing stated establishes its condition (...).
    Missing (state it, or argue for it with a rule):
    - noncausal
        Smoke is not a cause of lung cancer.
  ```
- **A claim about something no premise mentions:** the claim cannot follow, whatever else is true.
- **Idle premises:** `NOTE: no proof or argument in this file uses: …`. These either play no part in the goals or were translated so that they cannot connect.

- **Same meaning presumed:** for every proof and line of support, Canon lists the words the argument needs to mean the same in several places (Walton's Rule 5: a repeated term is presumed to mean the same). If one of them shifts meaning between those places, the argument equivocates. In "every good law should be obeyed; the law of gravitation is a good law", it lists `law` in both premises. `canon questions` asks, for each such word, whether one sense makes all those statements true. If not, object with the line it offers:
  ```
  equivocation O: law in Every and GoodLaw     -- "is a law" means one thing in Every and another in GoodLaw
  ```
  Canon then reads `law` in GoodLaw as a word of its own, linked to `law` by an attackable rule `Same(law)` that the objection defeats. The author can reply `objection D: ~ shift_law` ("it means the same in both"), and `prefer` settles the clash as usual. This applies to `assess` and `defend` goals.

One slip Canon cannot catch: stating a disputed claim as a plain `premise`. If the source *argues* for something, make it the conclusion of a `rule` so it can be attacked.

## What Canon does and does not do
- **It does:** check every deductive step and counterexample with a small trusted kernel; find missing assumptions and alternative readings; say which objections decide an outcome.
- **It does not:** judge whether a premise is true or an objection is right. Those are your statements, and Canon treats them as attackable claims. It does no arithmetic or probability: "1 in 73 million" is just text inside a sentence.

Experiments on what this catches in real arguments are in [`docs/experiments/README.md`](experiments/README.md).
