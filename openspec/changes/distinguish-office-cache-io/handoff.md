# Office 変換キャッシュの診断

対象は [KDV #120](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/120)。KDV 0.5.16 と同じ実装を持つ master 72128fbd から開始した。旧セッションの確認は subagent が担当。証跡: file: `openspec/issue-release-tasks.md`。公開 API の再現から修正・検証は同じ処理経路を追う。delegation-exception: `直列のクリティカルパス`

元の CI で消えたファイルは不明。未取得の iCloud ファイルとホストの再試行は本変更の対象外。

KRR 0.4.27 への更新時、`python3 scripts/release/verify-v8-runtime-singleton.py --metadata-only` が旧配置を参照して終了1となった。記録は `tmp/issue120/v8-before.log`。KDV の利用範囲は Cargo の依存解決と公開 API の描画で検証する。

KDV の直接依存は KRR 0.4.28、KUC 0.9.0、quick-xml 0.43 に更新した。独立ツールは hayro 0.10.0、office_oxide 0.1.17 に移行し、PPTX の内容抽出と PDF 全13ページの PNG 出力を確認した。

KRR が推移依存に v8 を持つだけで KDV が拒否する検査を再現した。KDV 直接依存の禁止と公開 API の実リンクを維持し、KRR 内部の依存構成に制約を設けない。再現と修正後の記録は `tmp/issue120/runtime-boundary-before.log` と `tmp/issue120/runtime-boundary-after.log`。

2026-12-25 に crates.io の KRR 0.4.28 を取得した。HTML と Draw.io は 0.4.27、SVG は 0.4.51 に更新された。配布物と lockfile の照合は `tmp/issue120/krr028-archive.log`、固定版を含む直接依存と両 lockfile の再調査は同ディレクトリの `krr028-direct.log`、`krr028-lock-final.log`、`krr028-tool-direct.log`、`krr028-tool-final.log`。crypto-common が完全指定する generic-array 0.14.7 は上書きしない。

初回の `release-contract-check` はブラウザ契約のビルドが別領域で重複したため中断した（終了130、`tmp/issue120/static.log`）。同じ契約を共通の一時出力で再実行し、ブラウザの公開 API 4件が成功。旧作業の差分はスキルと手順書の14件で、今回の変更対象外。

`just ast-lint` は `open_cancellable` 31行とタスク2.2の証跡書式で終了101（`tmp/issue120/focus.log`）。対象の SHA-256 は persistent_cache_office.rs が `002d7fbc4c0e1bbd9d90ca6807b4839477391179cc00adca5cfaf0a29c1cdba0`、Cargo.lock が `181418dc1ca1a7e6344d314a44b4edc6fbb99f35ffbb3be99d7054cc1472d5d1`。形式と実行ファイルの検査を分離し、根拠のテスト名を明記した。

再検査では AST、公開 API のブラウザ4件・取消と再表示1件・キャッシュ3件・数式描画1件が成功した。証跡は `tmp/issue120/check.log`。ワーカーの SHA-256 は `7831add5dc56bebcc5f2a7fa521e556b657716c26e2a3b560505f56c2b1f2826`、代表 PPTX は `bfd22adbd4909c3906bdd2bdbcd7dac613c819044afc3e4985752dcfd268b0b8`。実装と依存ファイルの一覧は `tmp/issue120/inputs.json`。変更前に両方で同じだった NotFound の種別を保ち、処理名から WorkerCheck と DirectoryCheck を区別できた。取消後の再表示では欠落を観測しなかった。

旧セッションの 0.5.16 は公開済み。旧課題は [#65](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/65) の DOCX 初回起動と [#73](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/73) の Linux 画面保存時の断続的な失敗。詳細は `openspec/issue-release-tasks.md` を参照。

## 依存更新に伴うテストの境界

数式 SVG のメタデータの位置を KDV が決めると仮定した検査は失敗した。元の式の保持と、演算子・変数・指数ごとの描画結果の変化を確認する形に修正。単独と全単体テストで成功した（`tmp/issue120/check-render.log`）。AST 違反の早期検出のため、19検査を維持して AST を整形検査直後に移した。同じ31行の違反の検出が139秒から32秒になった（`tmp/issue120/time-review.md`）。

XLSX の不正な XML を実ワーカーが拒否した際、下位のエラー文言が `attribute value not closed` から `syntax error` に変わり全体検査で1件失敗した。KDV のエラー型、失敗段階、インポート失敗の分類と理由の伝達を検査し、同じブックの変更前の成功と不正な結合セルの診断も確認する。フィクスチャ、入力異常、セル取得の各責務を分け、Windows CI が指定するテスト名を維持した。
