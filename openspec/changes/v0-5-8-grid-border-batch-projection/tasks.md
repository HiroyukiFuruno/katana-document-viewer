## 1. Public batch contract

<!-- subagent-spark-harness-strict-start -->

- [x] 1.1 Add a read-only `DocumentSurfaceFrame` batch accessor for coordinate/border entries without changing the existing single-cell lookup. delegation-exception: `直列のクリティカルパス`.
- [x] 1.2 Keep every stored coordinate and four-side border value in grid input order, including missing, `none`, and merged-cell states. delegation-exception: `直列のクリティカルパス`.

## 2. Regression coverage

- [x] 2.1 Add a mixed-style grid regression proving the batch accessor returns each entry once and agrees with single-cell lookup. delegation-exception: `直列のクリティカルパス`.
- [x] 2.2 Add a large-grid regression whose host-style projection consumes the batch collection once without repeated frame lookup. delegation-exception: `直列のクリティカルパス`.

## 3. Verification and release

- [x] 3.1 Run focused document-surface, public semver, format, strict Clippy, AST, and OpenSpec checks. delegation-exception: `直列のクリティカルパス`.
  - 証跡: `rtk proxy cargo test -p katana-document-viewer --lib document_surface::frame::tests --locked` (3 passed), `rtk proxy cargo test -p katana-document-viewer --lib large_sheet_requests_only_the_visible_window_and_maps_cells --locked`, `rtk proxy just lint`, `rtk proxy just ast-lint`, `rtk proxy just semver-check` (196/196), `rtk proxy scripts/openspec validate v0-5-8-grid-border-batch-projection --strict`.
- [x] 3.2 Evaluate KUC 0.4.0 and all other compatible published dependencies; record adoption or rejection evidence without lowering gates. delegation-exception: `直列のクリティカルパス`. 証跡: file: `openspec/changes/v0-5-8-grid-border-batch-projection/evidence/dependency-evaluation.md`; `rtk proxy cargo info katana-ui-core@0.4.0`; `rtk proxy just document-surface-boundary-check`; `rtk proxy just release-contract-check`; `rtk proxy just v8-runtime-check`.
- [x] 3.3 Complete the Draft PR review, required checks, merge, v0.5.8 registry publication, fresh registry consumer check, Issue #56 closure, and scoped cleanup. delegation-exception: `直列のクリティカルパス`. 証跡: `tmp/v0515-release/pr-reconciliation.json` (PR #57 merge/checks/release success), `tmp/v0515-release/historical-consumers.json` (v0.5.8 registry consumer), GitHub Issue #56 CLOSED. [PR #57](https://github.com/yukiyukiyukihiro/katana-document-viewer/pull/57)・[公開ジョブ](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/36834399570)。 file: `openspec/issue-release-tasks.md`。
