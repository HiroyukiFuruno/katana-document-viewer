<!-- subagent-spark-harness-strict-start -->

## 1. 公開境界と依存

- [x] 1.1 office2pdf0.8.1のGitHub Release・registry実取得・PR1965の修正差分を照合する。証跡: file: `evidence/dependency-update-2026-10-04.md`、cargo info exit0/実crate SHAとregistry VCS一致。delegation-exception: `直列のクリティカルパス`。
- [x] 1.2 exact registry依存・lockfile・自然次版0.5.11を更新し、全依存の最新互換/major候補と契約を監査する。証跡: file: `evidence/dependency-update-2026-10-04.md`、全workspace dry-run更新候補なし/新graph静的contract exit0。採用候補の全gateは3.1で未完。delegation-exception: `直列のクリティカルパス`。

## 2. 回帰と元原本

- [x] 2.1 公開synthetic fixtureのautofitなし26pt/中央アンカー・明示autofit保持をKDV実worker/PDF合成変換でRED→GREENにする。証跡: file: `evidence/dependency-update-2026-10-04.md`、test: `office_wrapped_title_contract`の実PDF glyph/全文/複数行/anchor3件PASS。公開0.5.10実workerでは暗黙autofitの1件FAILを確認。通常profile/full gateは3.1で別検証。原本はGitHubへ出さない。delegation-exception: `直列のクリティカルパス`。
- [x] 2.2 新registry graphの元原本PPTX変換を同SHA/同制限/同fontで再受入し、全slideの文字/geometryと未評価の区別を記録する。証跡: file: `evidence/original-slide-verification-2026-10-04.md`、3PPTX全46pageのcollector/別verifier exit0。自然PDF診断であり、配布受入・geometry tolerance・95点は未評価。delegation-exception: `直列のクリティカルパス`。
- [x] 2.3 外部crop/full両PNGの実デコードを既存native scorerで必須化し、hash更新済みheader-only/IDAT CRC/zlib破損の回帰をRED→GREENにする。証跡: file: `evidence/current-crop-png-integrity-2026-10-04.md`、実native4test PASS/6破損入力拒否・入力bytes非変更。score/geometry/referenceは変更しない。delegation-exception: `直列のクリティカルパス`。
- [x] 2.4 push governanceの内部workspace誤拒否を実Git回帰で直し、外部source/Issue証拠の必須条件を維持する。証跡: file: `evidence/governance-workspace-2026-10-04.md`、旧10300の内部接続assertion RED→17438 GREEN、最終release-governance-check37231 exit0/内部4条件・外部9拒否・相対/wildcard exclude・commit/working-tree境界・caller保全PASS。通常再pushの終端は3.2で確認。delegation-exception: `直列のクリティカルパス`。

## 3. 品質と公開

- [ ] 3.0 Linux大型sidebarの実NotFoundを診断し、原因修正と同サイズ受入を完遂する。証跡: file: `evidence/linux-sidebar-diagnostics-2026-10-04.md`、通常FAILを保持した失敗時限定trace採取を準備、Linux原因は未確定。delegation-exception: `直列のクリティカルパス`。
- [x] 3.0.1 Windows wrapped-title ITのP1を実AppContainer起動で修正し、同じPDF3件と直接起動拒否のnative回帰を通す。証跡: file: `evidence/windows-worker-regression-2026-10-04.md`、GitHub Actions Windows job `111368318943` (run `37179266235`, v0.5.11) の `office_wrapped_title_contract.rs` で `wrapped_title_without_autofit_keeps_26pt_in_actual_worker_pdf` / `wrapped_title_with_explicit_autofit_still_shrinks_in_actual_worker_pdf` / `centered_overflow_moves_above_top_anchor_in_actual_worker_pdf` / `windows_worker::direct_worker_is_rejected_outside_appcontainer` が各 `... ok`、`test result: ok`; 後続 v0.5.12 Windows job `111798155436` (run `37320534792`) でも同4試験が `... ok`、AppContainer job step `windows_appcontainer_stages_an_external_worker_before_launch ... ok`。製品API/安全検査/制限は非変更。delegation-exception: `直列のクリティカルパス`。
- [x] 3.0.2 3 OSで環境builderの親変数保持・TEMP/TMP置換・必須値の試験が成功し、WindowsでAppContainer起動を確認。証跡: [Windows](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/37179266235/job/111368318943)・[Linux](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/37179266235/job/111368319033)・[macOS](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/37179266235/job/111368319036)。 台帳照合の delegation-exception: `単純な一手作業`。 file: `openspec/issue-release-tasks.md`。
- [x] 3.0.3 bf0のCreateProcessW失敗後、本番と同じ親環境保持・TEMP/TMP置換の契約でWindowsの実PDF 3件を含む9件が成功。障害を起こした個別の環境変数は未特定。証跡: [Windows検査](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/37179266235/job/111368318943)。 台帳照合の delegation-exception: `単純な一手作業`。 file: `openspec/issue-release-tasks.md`。

- [x] 3.1 fmt/AST/strict Clippy/全test/coverage100%/fidelity/score/semver/strict release-check/V8 singleton/consumer linkを新graphで通す。証跡: file: `evidence/quality-gate-2026-10-04.md`、標準release-check73836 exit0、functions3742/3742・lines30730/30730各100/未cover0、package/publish dry-run PASS、実native V8 link PASS。公開後fresh consumerは3.3で別検証。delegation-exception: `直列のクリティカルパス`。
- [x] 3.2 Draft PR作成/current-HEAD review/P0P1修正/個別reply resolve/fresh全thread/Ready/required finalHEAD全成功/通常merge/自動公開を完了する。証跡: `tmp/v0515-release/pr-reconciliation.json` (PR #63 merge、resolved threads、3OS/preflight/Release success)。 [PR #63](https://github.com/yukiyukiyukihiro/katana-document-viewer/pull/63)・[公開ジョブ](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/37183538733)。 台帳照合の delegation-exception: `単純な一手作業`。 file: `openspec/issue-release-tasks.md`。
- [x] 3.3 GitHub/crates.io/checksum/VCS/公開workerとfresh registry consumerを検証して、局所Issue証跡更新・merged local branch cleanupを完了する。証跡: file: `tmp/v0515-release/historical-consumers.json` (v0.5.11 consumer)、file: `tmp/kdv-v0513-publication-receipt.md` (公開後検証・cleanupの実証)。 [PR #63](https://github.com/yukiyukiyukihiro/katana-document-viewer/pull/63)・[公開ジョブ](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/37183538733)。 台帳照合の delegation-exception: `単純な一手作業`。

## 4. 元DoDの保持

- [x] 4.1 #58/#59のKDV内での実測と公開を確認し、下流固有の採用・配布・実機検証を担当Issueへ引き渡してCloseした。証跡: [Issue #58の完了記録](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/58#issuecomment-6002732053)、[Issue #59の完了記録](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/59#issuecomment-6003107248) 台帳照合の delegation-exception: `単純な一手作業`。

## User Review Phase

- [/] 「二重計上直すで良いです」: 既存0.5.10で公開済み、今回の修正理由へすり替えない。証跡: file: `openspec/changes/v0-5-10-office-monitor-stop-latency/handoff.md`、PR62/公開0.5.10は旧公開台帳を参照。delegation-exception: `直列のクリティカルパス`。
- [/] #58/#59の公開とKDV内の完了条件を確認してCloseした。下流の受入はKatanA #338/#339で追跡する。証跡: [Issue #58の完了記録](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/58#issuecomment-6002732053)、[Issue #59の完了記録](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/59#issuecomment-6003107248) 台帳照合の delegation-exception: `単純な一手作業`。

禁止: 新stash/autostash/worktree/clone/master tracked編集/sibling編集/remote削除/no-verify/admin/path/git override/原本公開/閾値・coverage・reference・geometry・deadline緩和。性能競合を避け、完了済み旧gateを新graph成功へ転用しない。
