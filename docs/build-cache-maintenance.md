# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時に `target` が40 GiBを超えていれば、削除してから実行します。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。

## 並行実行時の扱い

同じ `target` を使う検査は直列で実行します。guard は Cargo の起動前に容量を調べるため、先行するビルドの生成物も削除対象になります。直接起動した Cargo は guard のロックでは保護できないため、40 GiB を超えた場合の削除仕様を維持します。

一時workspaceで、先行の `cargo build` の `build.rs` が `OUT_DIR/required` を作成した後、テスト用の閾値を1 byteにしたguardから `cargo build --release` を開始しました。後続のrelease buildは成功し、先行のdebug buildは `required output disappeared` で終了コード101を返しました。[Issue #75](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75#issuecomment-7469937848)
