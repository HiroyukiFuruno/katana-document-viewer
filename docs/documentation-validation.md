# Documentation-only validation

The CI jobs keep their existing required status names. Only regular Markdown files in the explicit allowlist in `scripts/docs_gate.py` can enter the lightweight lane. Operational documents, release records, configuration, scripts, dependency changes, unknown paths, file mode/type changes, deletions, renames, mixed changes and ambiguous histories require full validation. A release branch always requires full validation.

The new gate validates the exact staged Git tree at commit time and every incoming commit of each pushed ref. A new branch is eligible only when the current remote default commit can be resolved and is an ancestor. Full local checks require a clean checkout at the incoming tip. CI reads the classifier from the base commit; an absent baseline classifier requires full validation. Changes to the gate itself therefore require full validation.

Install the lightweight Markdown parser/linter locally before editing eligible documents:

```sh
npm install -g markdownlint-cli@0.48.0
```

The linter checks broken reference labels, duplicate references, empty links and final newlines, plus repository-local link targets and Markdown fence structure. External URLs are validated for syntax; network availability is not a deterministic CI requirement. These checks read staged or committed content, not an unstaged working copy.

Run the regression suite:

```sh
python3 -m unittest discover -s scripts -p test_docs_gate.py
```
