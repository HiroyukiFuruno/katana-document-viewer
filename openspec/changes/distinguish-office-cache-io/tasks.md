<!-- subagent-spark-harness-strict-start -->

## 1. 再現

- [x] 1.1 実ワーカーと PPTX を使い、保存先の移動とワーカー不在で同じエラーになることを確認する。 delegation-exception: `直列のクリティカルパス` 証跡: `tmp/issue120/baseline.log`。72128fbd、Cargo.lock SHA-256 `5a62ad870216e109ace6ad6a4bd39fc9686d705dca4d8b5ee8a595c5a28c9caa`。`cargo test -p katana-document-viewer --test persistent_cache_io_contract` で両方の NotFound 表示が一致し、区別のアサーションが失敗した（終了101）。

## 2. 実装と検証

- [x] 2.1 公開 API で失敗した処理を区別し、機密情報を含めずに従来の判定を保つ。 delegation-exception: `直列のクリティカルパス` 証跡: `tmp/issue120/focus.log`。`persistent_cache_io_contract` 3件、永続キャッシュ単体72件が成功。
- [x] 2.2 変換中に取消し、同一キャッシュで直後の再表示と再利用を検証する。 delegation-exception: `直列のクリティカルパス` 証跡: test: `cancelling_an_open_reaps_only_its_worker`。PPTX の子プロセスを観測して取り消し、同じ保存先で再表示、キャッシュヒット、子の終了を確認した。`tmp/issue120/focus.log`。
- [x] 2.3 回帰テスト、静的検査、仕様との照合を行い、再現範囲を記録する。 delegation-exception: `直列のクリティカルパス` 証跡: file: `tmp/issue120/check.log`。AST 再検査、実ワーカーの取消・再表示と欠落2条件、ブラウザと数式の公開 API が成功。`tmp/issue120/static-final.log` で行数・契約を確認。`scripts/openspec validate distinguish-office-cache-io --strict` 成功。元の単発 CI での競合は未確認。

## 3. 追加依頼

- [x] 3.1 直接依存の固定版とメジャー更新、推移依存、独立ツールの lockfile を照合し、更新した組み合わせを検証する。 delegation-exception: `直列のクリティカルパス` 証跡: file: `tmp/issue120/direct-final.log`、`lock-final.log`、`tool-cargo-upgrade-after.log`、`tool-lock-final.log` で直接38件と5件、互換更新残り0件を確認。`tmp/issue120/tool-smoke.log` に PPTX と PDF、`tmp/issue120/focus.log` に更新後の Office 回帰と Clippy の結果を記録。
- [x] 3.2 KRR の非公開ファイルに依存した検査を、KDV の依存関係と公開 API の描画・リンク検査へ変更する。 delegation-exception: `直列のクリティカルパス` 証跡: test: `public_consumer_renders_math_and_rejects_empty_input`。`tmp/issue120/check.log` で実リンク、SVG 出力、空入力の拒否と公開後の検査スクリプトの自己試験が成功。公開前のため新しい KDV の registry 取得は未実施。

- [x] 3.3 公開版 KRR 0.4.28 を採用し、両 lockfile の更新残とパッケージの取得元を再照合する。 delegation-exception: `直列のクリティカルパス` 証跡: file: `tmp/issue120/krr028-archive.log`。KRR と関連5件の配布物の SHA-256 が Cargo.lock と一致。直接依存38件と5件の再調査、両方の更新候補0件、以前失敗した依存解決の検査成功を `tmp/issue120/krr028-*.log` に記録。

- [x] 3.4 KRR の推移依存の構成により KDV 検査が失敗する条件を除く。 delegation-exception: `直列のクリティカルパス` 証跡: file: `tmp/issue120/runtime-boundary-before.log` は KRR の推移依存追加で失敗、`tmp/issue120/runtime-boundary-after.log` は同じ再現と KDV 直接依存の負例が成功。registry と公開 API の実リンク検査を維持する。

KRR の公開待ちは解消した。KDV の公開を進める。本人の指示により KRR への連絡は行わない。
