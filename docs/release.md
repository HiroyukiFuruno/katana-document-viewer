# リリース手順

## 方針

`release/vX.Y.Z` ブランチから `master` へ取り込み依頼（Pull Request）を作る。
その取り込み依頼（Pull Request）では通常の品質ゲート（quality gate）とリリース前検査を必須にする。
取り込み（merge）後は自動実行基盤（GitHub Actions）がタグ（tag）、GitHub リリース（GitHub Release）、crates.io 公開を実行する。

## 必須検査

GitHub のブランチ保護（branch protection）では、少なくとも次を必須検査（required check）にする。

- `Test and Build (macos-latest)`
- `Test and Build (ubuntu-latest)`
- `Test and Build (windows-latest)`
- `preflight`

## リリース前検査

カバレッジの不足を調べるときは、まず変更箇所と対応するテストを特定し、局所計測で未到達の行・関数を確認する。修正後は同じ局所検査を通してから全体検査へ進む。局所計測の成功は全体の関数・行100%の代わりにはならない。検査前後にソースが変わった場合や前提工程が失敗した場合、その証跡は使わず、前提工程から再取得する。

`just coverage-focus <本番Rustファイル> <テスト名フィルタ>` は局所的にテストを実行して対象ファイルの未到達行・関数を表示する。統合テストなど対象を選ぶ場合は `python3 scripts/coverage/focus.py --help` を参照する。局所計測には独立したtargetを使い、全量検査は従来どおり専用targetを刷新する。

`just check` と `just coverage` は成功・失敗と入力ハッシュを `tmp/verification-state.json` に自動記録する。coverageの前提検査に失敗した場合は開始せず、リリース検査は同じソースに対する両方の成功を要求する。証跡ファイルの手編集によって工程を完了扱いにしない。

全量coverage失敗後は、ログから特定した未到達ファイルすべてについて、修正後の同一ソースで局所計測を成功させてから再実行する。コンパイル・テスト失敗など対象を特定できない場合は自動で再実行を許可しない。失敗した層の再現方法を確立し、その検査をハーネスへ追加してから再開する。

`preflight` は `release/v...` ブランチの取り込み依頼（Pull Request）で `just release-check` を実行する。
内容は次の通り。

- 整形確認（format）、静的検査（lint）、単体テスト（unit test）、`kal check` による抽象構文木検査（AST lint）
- カバレッジ（coverage）。現状の下限は行カバレッジ（line coverage）100%
- `Cargo.toml` の版番号（version）とブランチ版番号（branch version）の一致
- 作業領域（workspace）内部依存の版番号（version）一致
- 対象版番号（version）が crates.io に未公開であること
- `katana-document-viewer` の梱包（package）と公開の事前実行（publish dry-run）

crates.io 公開対象は `katana-document-viewer` だけにする。
`katana-document-preview`、`katana-document-preview-egui`、`katana-document-viewer-cli` は crates.io 公開対象にしない。

## 公開順序

取り込み（merge）後の `Release` ワークフロー（workflow）は次の順で動く。

1. `just release-verify`
2. リリースタグ（release tag）作成
3. GitHub リリース（GitHub Release）作成
4. `katana-document-viewer` を crates.io に公開

## crates.io の取り消し

誤って crates.io に公開した版は、GitHub Actions ではなくローカルの `cargo yank` で取り消す。
この操作は一度きりの管理作業であり、workflow 化しない。

```bash
cd /Users/hiroyuki_furuno/works/private/katana-document-viewer
cargo yank katana-document-preview --version 0.1.1 --registry crates-io
cargo yank katana-document-preview-egui --version 0.1.1 --registry crates-io
cargo yank katana-document-viewer --version 0.1.0 --registry crates-io
```

`katana-document-viewer-cli` は未公開なら取り消し対象にしない。
