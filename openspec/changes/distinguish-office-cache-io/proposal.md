## Why

[#120](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/120) では、ワーカー不在と変換キャッシュの消失がともに `Io(NotFound)` になり、ホストが安全に再変換できるか判断できない。

## What Changes

- 失敗した処理を公開 API で識別できるようにし、診断にパスや文書名を含めない。
- 実ワーカーで PPTX の初回変換を取り消し、同じ保存先での再表示と再利用を検証する。

## Capabilities

### New Capabilities

- `persistent-cache-io` は永続キャッシュの I/O エラーに処理の種類を付ける。

### Modified Capabilities

なし。

## Impact

永続キャッシュと Office セッションのエラー伝播を変更する。保存形式とホスト側の再試行方針は維持する。追加依頼により、ワークスペースと独立した検証ツールの依存も最新安定版へ更新する。KDV の公開は KRR 更新待ちとする。
