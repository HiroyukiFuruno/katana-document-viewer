<!-- subagent-spark-harness-strict-start -->

## 1. 現状と構成

- [ ] 1.1 worker の各モード、依存、公開 API、生成・配布先と OS 固有制約を追跡する。 delegation-exception: `直列のクリティカルパス`
- [x] 1.2 現行 worker と fixture、依存 lock、binary hash を固定し、cold/warm の対照を確保する。`tmp/v0515-release/issue65-independent-baseline/result.json`、`tmp/v0515-release/issue65-independent-baseline-provenance.json`。 delegation-exception: `直列のクリティカルパス`
- [x] 1.3 共有実装を複製せず V8 を除ける境界を実証し、仕様と設計を実装に合わせて確定する。 delegation-exception: `直列のクリティカルパス`

## 2. 実装と回帰

- [ ] 2.1 共通 worker 処理を分離し、従来の worker 起動・各モード・公開 API を維持する。 delegation-exception: `直列のクリティカルパス`
- [ ] 2.2 DOCX/PPTX/XLSX/PDF raster の実 worker、応答、出力、取消と resource limit を検証する。 delegation-exception: `直列のクリティカルパス`
- [ ] 2.3 Linux sandbox/seccomp と Windows AppContainer の既存の fail-closed 検査を維持する。 delegation-exception: `直列のクリティカルパス`
- [ ] 2.4 worker に V8 が含まれないこと、同一入力の出力と cold/warm 性能を比較し証跡を保存する。 delegation-exception: `直列のクリティカルパス`

## 3. 統合

- [ ] 3.1 既存の書式、lint、AST lint、テスト、coverage と仕様整合を確認する。 delegation-exception: `直列のクリティカルパス`
- [ ] 3.2 差分を自己レビューし、Draft PR・レビュー・CI を経て独立して統合する。 delegation-exception: `直列のクリティカルパス`
- [ ] 3.3 リリースブランチに統合し、公開 registry consumer と対象 Issue の完了条件を確認する。 delegation-exception: `直列のクリティカルパス`

検証メモ: 既存 spreadsheet worker の release build は sandbox 内で Skia 0.156.0 配布物の DNS 取得と registry 内 Git 設定が拒否され失敗。`tmp/v0515-release/issue65-existing-spreadsheet-build.log`。必要権限での同じ build は成功。

既存 spreadsheet worker は同一 package の source 共有方式で release build 7 MiB、V8 シンボルなし。`tmp/v0515-release/issue65-spreadsheet-boundary.json`。PDF worker の bounded read と親側 error の結合を分離し、関連25試験が成功。`tmp/v0515-release/issue65-bounded-reader-tests.log`。

macOS 候補: 共有ソースから全モードを組み立て、worker 単体144件および Office・XLSX・PDF raster・取消の実 worker 契約検査が成功。`tmp/v0515-release/issue65-isolated-worker-unit.log`、`tmp/v0515-release/issue65-isolated-contract-tests.log`。release worker 94 MiB、V8 シンボルなし。固定入力で新旧各6回の PDF SHA256 一致、fresh-copy と repeated の交互計測 `tmp/v0515-release/issue65-isolated-comparison/result.json`。OS cache は制御していない。他 OS と正式品質ゲートは未確認。
