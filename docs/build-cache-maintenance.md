# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時は Cargo が指定する出力先の合計を確認し、40 GiB を超えている場合は自動削除せずに停止します。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。

`cargo-guard install --git` で build-dir に `{workspace-root}` や `{workspace-path-hash}` を使うと、実行前に出力先を確定できないため停止します。Git install の通常設定と固定の build-dir は利用できます。必要な場合は、固定の build-dir を指定してください。

## 並行実行時の扱い

同じ出力先を使う検査の実行中に `just clean` を実行しないでください。直接起動した Cargo を含め、他の実行が出力を使用していないことを自動判定できないためです。上限到達時は実行中のビルドを停止してから対象を整理してください。安全な自動整理は Issue #100 で追跡します。

一時workspaceで、先行の `cargo build` の `build.rs` が `OUT_DIR/required` を作成した後、テスト用の閾値を1 byteにしたguardから `cargo build --release` を開始しました。後続のrelease buildは成功し、先行のdebug buildは `required output disappeared` で終了コード101を返しました。[Issue #75](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75#issuecomment-7469937848)
