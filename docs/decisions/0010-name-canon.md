# 0010. The language is called Canon; source files use `.cn`

- Status: Accepted
- Date: 2026-12-01

## Context
The project needed a name for the language and its file extension. The working name `formalize-reason` and the crate prefix `fr-` were placeholders. Candidates checked on 2026-12-01:
- **Organon:** taken by an active project on proof languages and trusted kernels.
- **Ergo:** taken by ErgoAI, a logic knowledge-representation language.
- **Elenchus:** taken by a Rust SAT-solver crate.
- **Sapere**, **Quaestio**, **Canon:** remained available as candidates.

The user chose **Canon** with the extension **`.cn`**.

## Decision
- The language is **Canon**. In Kant, a canon is "the sum total of the a priori principles of the correct use" of a faculty of cognition (A796/B824). General logic is a canon of the understanding, not an organon: it judges whether reasoning is correct but does not by itself extend knowledge. That is the role of this tool. It checks whether a conclusion follows from stated premises and which premises it needs. Supplying the premises is the author's job.
- Source files use the extension **`.cn`**. The CLI is `canon` (e.g. `canon check ful.cn`).
- Crates are prefixed `canon-`: `canon-kernel` (trusted), `canon-lab` (untrusted prototype), and later `canon-syntax`, `canon-elab`, `canon-cli`.
- The repository keeps its name, `formalize-reason`.

## Consequences
- Known collisions: a small "canon-lang" VS Code extension, the camera brand, and the generic English word. None of them is a proof or logic language.
- `.cn` is also China's country-code top-level domain, so chat apps and some markdown renderers may auto-link file names like `ful.cn`. This is cosmetic and does not affect the toolchain. Write file names in code spans in documentation.
- Older entries in `docs/PROGRESS.md` keep the `fr-` crate names, as a historical record.
- The quotation at A796/B824 and the canon/organon contrast (A61/B85) are cited from memory and need checking against the Akademie text in track K0.
