# ビルド生成物の容量管理

`just clean` は `target` を削除します。buildなどの開始時は Cargo が指定する出力先の合計を確認し、40 GiB を超えている場合は自動削除せずに停止します。

`just coverage-focus` は局所計測用です。全体のcoverage検査は別途実行します。

同じライブラリの複数ファイルを確認する場合は、`coverage-focus-group` にソースとテスト名の一部を指定します。対象を追加する場合も `--source` と `--test-filter` は各 1 回だけ書きます。

```sh
rtk proxy just coverage-focus-group --source \
  crates/katana-document-viewer/src/export_surface/export_surface_svg_numbers.rs \
  crates/katana-document-viewer/src/export_surface/markup.rs \
  --test-filter export_surface_svg:: export_surface::markup::
```

同じ計測バイナリで対象のテストを実行し、1 回分の LCOV から各ファイルの全行と全関数を検査します。テスト名は Rust のモジュール名で照合します。指定した名前のどれかが成功したテストに含まれない場合、計測がないファイルがある場合、または未到達が 1 件でもある場合は、その組の合格を記録しません。全体の `just coverage` では専用の出力を刷新します。

## 続けて行う開発検査

macOS と Linux では、まとめて実行する検査を一度に指定します。

```sh
rtk proxy just JOBS=2 verify-local "lint ast-lint test v8-runtime-check"
```

全体検査には `rtk proxy just check` を使います。どちらの入口でも最初に一つの一時出力先を確保し、最後の検査が終わるまで Cargo の target と build-dir を共有します。再利用は Cargo の判定に従います。異なる feature やコンパイル条件に必要な出力は別に生成されます。

単独の `just test` でも workspace、Storybook、単独実行が必要なマウスの検査が同じ出力先を使います。検査終了後に次の `just` を別途起動すると、その一時出力は再利用できません。検査を続けるときは `verify-local` にまとめます。並行する別の検査の一時出力は自動的に借りません。

- 実際に使った出力先、各検査と親プロセス、回収結果は `tmp/verification/outputs-*.json` に残ります。POSIX では `lsof` が必要です。利用状況が不明な出力を消しません。中断で残った一時出力は、次の検査で管理記録、ロック、プロセス、開いたファイルを確認してから回収します。
- 外側で target や build-dir を明示した場合、Cargo 設定で指定した場合、CI と Windows では、その出力先の所有者が管理します。外部指定時に記録を残すには、出力先の外にある新しいファイルを `KDV_RUST_VERIFY_TRACE` に指定します。使用中の一時ディレクトリのパスを別の検査へ手動で転用しません。
- coverage、公開用のビルド、受入用のバイナリや画像は専用の手順で管理します。公開検証は契約検査から `check` まで同じ出力を使い、coverage 前に既存の手順で回収します。

### 容量と時間の比較

空の出力先から同じ V8 リンク検査を 2 経路で 2 周します。専用の一時出力は自動回収し、ログと照合結果だけを残します。過去の測定に上書きしないよう、実行ごとに新しい記録先を指定します。

```sh
rtk proxy python3 -B scripts/maintenance/benchmark_verification.py separate tmp/measure/separate
rtk proxy python3 -B scripts/maintenance/benchmark_verification.py shared tmp/measure/shared
rtk proxy python3 -B scripts/maintenance/compare_verification.py tmp/measure/separate tmp/measure/shared
```

ピークは 10 秒ごとのディレクトリ使用量と各段階終了時のファイル専有量の最大観測値です。重複は両側で 64 KiB 以上を占める別 inode の同じ長さのファイルを SHA-256 で照合し、一対一で小さい側を加算します。ファイルシステムの共有ブロックまでは判別できません。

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
