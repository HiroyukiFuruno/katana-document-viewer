## Why

KDV の変更ファイル検査、独自 AST 検査と KAL の実行範囲が異なる。現在の実装 1,671 ファイル中 99 件が 200 行を超え、テストや検証処理の責務が混在している。初回の失敗記録と再実行を区別できる構成も維持する必要がある。

## What Changes

- 検証ごとのビルド出力を同じ検査の最後まで共用し、容量、重複、時間と回収状況を比較する。毎回の証跡検査でも同じ入力の繰り返し処理を省く。
- KAL 0.7.0 の新しい厳格な規則と KDV の境界検査を併用し、全言語の行数検査をローカルと CI で一致させる。
- 文書の変換、表示、操作、撮影とテストの責務を整理し、共通機能を同じ実装に集約する。
- 検証スクリプトを入力の識別、実行、結果判定、保存に分ける。既存の起動方法と検証条件を維持する。
- Cargo と Actions の公開安定版を調べ、固定する。Linux の大型サイドバーで初回の障害を判別するために残る証拠を調査する。

## Capabilities

### New Capabilities

- `workspace-quality` で全域検査の入力と失敗時の扱い、責務と検証方法を定める。

### Modified Capabilities

既存の表示、入力、出力、公開 API の契約変更はない。

## Impact

対象は KDV の crates、tools、examples、scripts、Justfile、CI と依存定義。[#126](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/126) の容量と検証時間を優先し、[#73](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/73) の調査と改善、依存更新とともに同じ公開候補で扱う。別のリポジトリは変更しない。
