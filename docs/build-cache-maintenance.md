# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時に `target` が40 GiBを超えていれば、削除してから実行します。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。

## 並行実行時の扱い

同じ `target` を使う検査は直列で実行します。guard は Cargo の起動前に容量を調べるため、先行するビルドの生成物も削除対象になります。直接起動した Cargo は guard のロックでは保護できないため、40 GiB を超えた場合の削除仕様を維持します。

一時workspaceで、先行の `cargo build` の `build.rs` が `OUT_DIR/required` を作成した後、テスト用の閾値を1 byteにしたguardから `cargo build --release` を開始しました。後続のrelease buildは成功し、先行のdebug buildは `required output disappeared` で終了コード101を返しました。[Issue #75](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75#issuecomment-7469937848)

## 単発検査の専用出力

`just scoped-check tmp/scoped-check-receipt.json` は、通常の共有 `target` を使わず専用の出力先で workspace check を実行します。検査終了後に専用出力を回収し、指定した新規 JSON ファイルに容量の測定結果を残します。出力が 40 GiB を超えると実行を中断します。結果の `peak_bytes` は 0.1 秒間隔のサンプリング値で、瞬間的な最大値とは限りません。繰り返す場合は毎回別の記録先を指定します。

割当ブロック数を取得できる環境ではそれを計測し、取得できない環境ではファイル長を使います。ファイルの識別情報を取得できない場合は、ハードリンクを重複して数えることがあります。

個別の build / check / test は `python3 scripts/maintenance/scoped-cargo.py --receipt tmp/scoped-receipt.json -- check --locked` のように実行できます。専用出力は検査後に削除されるため、実行ファイルなど保持する成果物の生成には使いません。異常終了時に残った専用出力も、次回の実行時に使用中でないことを確認してから回収します。

Cargo 本体の終了後も子プロセスが残る間は容量を監視し、上限を超えた場合はプロセス群を終了させます。終了を確認できない出力は削除しません。

Windows で Cargo 終了後も子プロセスが残る場合、30 秒後に専用ジョブを終了します。終了を確認できなければ出力を残して失敗を返し、記録に残存容量とプロセス数を記します。

macOS / Linux で Cargo 終了後も子プロセスの終了を確認できない場合、30 秒後に出力を残して失敗を返します。子プロセスが終了した後、次の実行時に安全を確認して回収します。
