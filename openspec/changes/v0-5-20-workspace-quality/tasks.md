<!-- subagent-spark-harness-strict-start -->

## 1. 設計と検査対象

- [x] 1.1 #73、最新の指示、KDV の境界、未コミット差分を照合し、初回の計測を保存する。 delegation-exception: `直列のクリティカルパス`
- [x] 1.2 全 99 件の行数超過と KAL の異常終了を調べ、実装前に責務を設計する。 delegation-exception: `直列のクリティカルパス`
- [x] 1.3 共通の識別値生成を整理し KAL の全域診断を回収する。 delegation-exception: `直列のクリティカルパス`

## 2. 実装とテスト

- [x] 2.1 crates のレイアウト、描画画像、ライブラリ試験と公開契約を責務別に分離し、呼び出し元と統合する。 証跡: `rtk proxy cargo test -p katana-document-viewer --lib --all-features --locked node_plan` delegation-exception: `直列のクリティカルパス`
- [x] 2.2 Storybook の状態、入力、画面更新、撮影、表示試験を分離し、操作と検証の導線を統合する。 証跡: `rtk proxy just document-surface-boundary-check` delegation-exception: `直列のクリティカルパス`
- [x] 2.3 scripts の CLI、検証、証跡と実行管理を分離し、CLI とテストの入口を統合する。 証跡: `rtk proxy just build-cache-script-test` delegation-exception: `直列のクリティカルパス`
- [x] 2.4 KAL 0.7.0 の厳格な規則と全域の 200 行制限を既存検査と CI に接続する。 証跡: `rtk proxy just ast-lint` delegation-exception: `直列のクリティカルパス`
- [x] 2.5 Cargo の両依存グラフ、Actions とツールの最新版を照合し更新する。 delegation-exception: `直列のクリティカルパス`
- [x] 2.6 #73 の旧ログと保存された他のジョブを照合し、再現可能な事実を記録する。 delegation-exception: `直列のクリティカルパス`

## 3. 検証

- [x] 3.1 行数、KAL と KDV 独自の AST、静的検査の負例、フォーマット、Clippy を確認する。 証跡: `rtk proxy just lint ast-lint fmt-check` [範囲と結果](verification.md) delegation-exception: `直列のクリティカルパス`
- [x] 3.2 変更したスクリプトと受入導線、Rust のライブラリ・契約・Storybook テスト、OpenSpec を検証し差分をレビューする。 証跡: `rtk proxy just test` delegation-exception: `直列のクリティカルパス`

## 4. ユーザー指摘

- [/] 全体設計の確認を先行し、局所修正や行数合わせを避ける。 delegation-exception: `直列のクリティカルパス`
- [/] KAL を先に取り込み、依存関係と Actions を最新化し、実装の 200 行制限に対応する。 delegation-exception: `直列のクリティカルパス`

## 5. #126 容量と繰り返し検証の改善

- [x] 5.1 test、Storybook、個別検査の所有者と実効出力を記録する。 証跡: `rtk proxy just build-cache-script-test` [実行経路](capacity.md) delegation-exception: `直列のクリティカルパス`
- [x] 5.2 同一検証内で出力を再利用し、最後の利用後に所有分を回収する。 証跡: `rtk proxy just build-cache-script-test` delegation-exception: `直列のクリティカルパス`
- [x] 5.3 正常、異常、中断、子プロセス、並行清掃、外部指定の回帰を確認する。 証跡: `rtk proxy just build-cache-script-test` delegation-exception: `直列のクリティカルパス`
- [x] 5.4 同じ入力を2周して変更前後のピーク、重複、再ビルド時間、残量を比較する。 証跡: `rtk proxy python3 -B scripts/maintenance/compare_verification.py tmp/issue126/separate-held2 tmp/issue126/shared` [測定結果](capacity-results.md) delegation-exception: `直列のクリティカルパス`
- [x] 5.5 容量問題と検証速度を優先し、他の対応と同じ v0.5.20 候補に同梱する。 証跡: `rtk proxy just VERSION=v0.5.20 release-target-check release-contract-source-check` delegation-exception: `直列のクリティカルパス`
- [x] 5.6 局所計測の再コンパイルをまとめ、ファイル別の判定、指定したテストの実行とソースの一致を検証する。 証跡: `rtk proxy python3 -m unittest discover -s scripts/coverage -p 'test_*.py'` delegation-exception: `直列のクリティカルパス`
