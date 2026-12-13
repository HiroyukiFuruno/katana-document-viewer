# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時に自動削除は行いません。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。

## 並行実行時の扱い

同じ `target` を使う検査の実行中に `just clean` を実行しないでください。直接起動した Cargo を含め、他の実行が出力を使用していないことを自動判定できないためです。実際の出力先の把握と安全な容量管理は Issue #100 で追跡します。

一時workspaceで、先行の `cargo build` の `build.rs` が `OUT_DIR/required` を作成した後、テスト用の閾値を1 byteにしたguardから `cargo build --release` を開始しました。後続のrelease buildは成功し、先行のdebug buildは `required output disappeared` で終了コード101を返しました。[Issue #75](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75#issuecomment-7469937848)
