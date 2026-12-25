# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時は Cargo が指定する出力先の合計を確認し、40 GiB を超えている場合は自動削除せずに停止します。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。

`cargo-guard install --git` で build-dir に `{workspace-root}` や `{workspace-path-hash}` を使うと、実行前に出力先を確定できないため停止します。Git install の通常設定と固定の build-dir は利用できます。必要な場合は、固定の build-dir を指定してください。

## 並行実行時の扱い

同じ出力先を使う検査の実行中に `just clean` を実行しないでください。直接起動した Cargo を含め、他の実行が出力を使用していないことを自動判定できないためです。上限到達時は実行中のビルドを停止してから対象を整理してください。安全な自動整理は Issue #100 で追跡します。

一時workspaceで、先行の `cargo build` の `build.rs` が `OUT_DIR/required` を作成した後、テスト用の閾値を1 byteにしたguardから `cargo build --release` を開始しました。後続のrelease buildは成功し、先行のdebug buildは `required output disappeared` で終了コード101を返しました。[Issue #75](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/75#issuecomment-7469937848)

## 単発検査の専用出力

`just scoped-check tmp/scoped-check-receipt.json` は、通常の共有 `target` を使わず専用の出力先で workspace check を実行します。検査終了後に専用出力を回収し、指定した新規 JSON ファイルに容量の測定結果を残します。出力が 40 GiB を超えると実行を中断します。結果の `peak_bytes` は 0.1 秒間隔のサンプリング値で、瞬間的な最大値とは限りません。繰り返す場合は毎回別の記録先を指定します。

割当ブロック数を取得できる環境ではそれを計測し、取得できない環境ではファイル長を使います。ファイルの識別情報を取得できない場合は、ハードリンクを重複して数えることがあります。

個別の build / check / test は `python3 scripts/maintenance/scoped-cargo.py --receipt tmp/scoped-receipt.json -- check --locked` のように実行できます。専用出力は検査後に削除されるため、実行ファイルなど保持する成果物の生成には使いません。異常終了時に残った専用出力も、次回の実行時に使用中でないことを確認してから回収します。

macOS / Linux で sccache がある場合、この単発検証はレジストリ由来のライブラリだけを OS・CPU 別の `~/.cache/katana/sccache-<OS>-<CPU>` に共有します。上限は macOS arm64 が 4 GiB、その他は 8 GiB で、自作コードや path / Git 依存は共有しません。`WORKSPACE_RUST_CACHE=0` で無効にできます。sccache がない場合は通常どおりビルドします。明示された wrapper・出力先・sccache 設定、CI、release ビルドは自動設定の対象外です。公開・性能・coverage の手順は従来どおり実行してください。

Storybook の参照スコアを正式受入の前に単独で確認するときは `just storybook-reference-score-artifact` を使います。正式受入も同じターゲットを呼び、`just` の `RUSTFLAGS` と成果物の出力先を揃えます。

Cargo 本体の終了後も子プロセスが残る間は容量を監視し、上限を超えた場合はプロセス群を終了させます。終了を確認できない出力は削除しません。

Windows で Cargo 終了後も子プロセスが残る場合、30 秒後に専用ジョブを終了します。終了を確認できなければ出力を残して失敗を返し、記録に残存容量とプロセス数を記します。

macOS / Linux で Cargo 終了後も子プロセスの終了を確認できない場合、30 秒後に出力を残して失敗を返します。子プロセスが終了した後、次の実行時に安全を確認して回収します。
