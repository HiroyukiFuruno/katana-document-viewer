# 検査の担当と引き継ぎ

設計、KAL の適用範囲、依存解決、検査器の変更、ウィンドウと診断の統合、最終検査の判定を主担当が順に実施する。
各工程のチェックは主担当が統合結果を確認して記入する。分離可能な実装には以下の並行作業を使用した。

| 担当 | 範囲 |
| --- | --- |
| library_boundaries | KDV の描画、レイアウトおよびテスト |
| storybook_components | Storybook のフレーム、部品およびテスト |
| python_boundaries | 検証と実行管理の Python モジュール |
| historical_io | サイドバーの既存記録と当時の入出力 |
| capacity_contract | 検証プロセスの出力先と回収条件の調査 |
| capacity_measure | ファイルの専有量、重複の測定と負例 |
| harness_duration | 繰り返し実行される検査の処理経路調査 |

このセッションの委譲には collaboration.spawn_agent と gpt-5.6-luna を使用した。各担当の結果を主担当の共通ビルドと実行結果で検証する。

## 主担当による検査経路の統合

変更対象は既存規則と厳格な検査を接続する入口および検査器自身。検査器を変更した本人がその実行結果と負例を一緒に確認する。

- delegation-exception: `直列のクリティカルパス` / file: `Justfile`
- delegation-exception: `直列のクリティカルパス` / file: `just/quality.just`
- delegation-exception: `直列のクリティカルパス` / file: `.github/workflows/test-and-build.yml`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/check-subagent-spark-harness-coverage-tests.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/check-subagent-spark-harness-diff-tests.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/check-subagent-spark-harness-policy-tests.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/check-subagent-spark-harness-tests.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-evidence.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-lib.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-coverage-fixtures.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-external-policy.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-git-fixtures.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-mutation-fixtures.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-payload.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-policy-fixtures.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-contracts.sh`
- delegation-exception: `直列のクリティカルパス` / file: `scripts/subagent-spark-harness-diff.sh`
