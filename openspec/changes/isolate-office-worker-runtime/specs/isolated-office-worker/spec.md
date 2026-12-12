## ADDED Requirements

### Requirement: worker の依存分離
文書 worker は図描画に不要な実行依存を含めずにビルドできなければならない（SHALL）。

#### Scenario: Office worker のビルド
- **WHEN** 文書変換用 worker をビルドする
- **THEN** その実行ファイルに図描画用 V8 がリンクされない

### Requirement: 文書 worker の既存契約
worker は既存の全形式、引数、応答、終了コード、隔離と資源制限を維持しなければならない（SHALL）。

#### Scenario: 対応形式の変換と描画
- **WHEN** 既存プロトコルで DOCX、PPTX、XLSX または PDF raster を処理する
- **THEN** 対応する実 worker が従来の契約に従って結果を返す

#### Scenario: 取消と制約違反
- **WHEN** 実行中の処理を取り消す、または資源・sandbox 制約に違反する
- **THEN** 安全に停止し、既存のエラー契約を返す

### Requirement: 初回起動の再現可能な比較
新旧 worker は入力、ビルド、OS と計測条件を記録し、初回と再起動後の性能および出力を比較しなければならない（SHALL）。

#### Scenario: 同じ DOCX の比較
- **WHEN** 同一 fixture と記録済み環境で新旧 worker を起動する
- **THEN** PDF の一致と初回・再起動の計測結果を各 worker の識別情報と共に保存する
