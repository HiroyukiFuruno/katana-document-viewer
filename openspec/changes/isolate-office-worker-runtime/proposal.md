## Why

Office worker の初回起動に、変換開始前の大きな遅延がある。調査では図描画用 V8 を含まない試作が同じ DOCX の PDF を生成し、起動時間を短縮したが、全形式と安全制約の維持は未検証である。

## What Changes

- worker の実行に必要なコードと依存を分離し、図描画ランタイムをリンクしない構成を検討・実装する。
- DOCX、PPTX、XLSX、PDF raster、起動引数と応答、資源制限、sandbox、取消および既存公開 API を維持する。
- 同一入力・同一条件で生成結果、実 worker の動作、初回起動を比較し、既存品質ゲートを維持する。

## Capabilities

### New Capabilities

- `isolated-office-worker`: 文書 worker の依存分離と既存の安全・入出力契約を定義する。

### Modified Capabilities

なし。

## Impact

- worker の内部構成、ビルドおよび配布導線、依存と契約テストに影響する。
- 公開 API、worker の既存プロトコルおよび対応形式は維持する。
