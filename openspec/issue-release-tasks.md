# Issue #65–#67 / 公開リリース台帳

最新確認: 2026-12-07。棚卸し開始時の `release/v0.5.15` の基点は `b2a5d7a8e27f528444efbad1ff9dacec866d4b25`。v0.5.14 は公開済みで、次版 v0.5.15 の実装・検証中。過去の未チェック項目は現行証拠と照合できたものだけを完了へ更新し、証拠がない条件は未完のまま残す。#65 の現行測定は `tmp/issue65-astra-20261207/report.md` に保持する。

## 対象と完了条件

- [ ] #65: cold/warm/独立プロセス再起動で取得・変換・decode・raster・初回frameを計測し、KDVが所有する遅延を改善する。匿名入力の再現入口は公開済み。v0.5.14公開後も公開fixtureのDOCX cold初回frameは2.427–2.506秒で暫定約2秒目安未達のため、性能改善完了とは扱わない。Issue: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/65>。
  - 現行候補で追加採取した3回のtrace（各2変換）は、変換全体の中央値1592.5 msに対し `office2pdf::convert_bytes` の中央値が1560.5 ms、rasterが25.5 msだった。DOCXには初回ページに限定する変換オプションはない。5回の初回frame計測には2851 msの外れ値が残るため、性能目標の達成とは判定しない。証跡: `tmp/v0515-release/office-trace-trial-{1,2,3}.log`、`tmp/v0515-release/measurements-current.jsonl`、`tmp/v0515-release/measurement-current-inputs.json`。
  - KUC 0.7.11 / KRR 0.4.26 更新後に同じ公開 DOCX を5回測定。キャッシュ無効の各試行1回目の初回frameは中央値1428.0 ms、範囲1401.8–3236.7 msだった。2秒を超える試行が残るため未完とする。証跡: `tmp/v0515-release/measurements-kuc0711.jsonl`、`tmp/v0515-release/measurement-kuc0711-inputs.json`、`tmp/v0515-release/measure-frame-kuc0711.py`。
  - 追加したDEBUG traceでライブラリの内訳を取得した別の3回（各2変換）では中央値が解析16 ms、コード生成875 ms、PDF出力76.5 ms、変換全体1920 msだった。各処理の計測区間は変換全体を網羅しないため、その差は未分類とする。証跡: `tmp/v0515-release/office-engine-trial-{1,2,3}.log`、`tmp/v0515-release/measurement-engine-inputs.json`。
  - 互換依存更新後（commit `3e0d70a7`、KUC 0.7.11 / KRR 0.4.26）に同じDOCXを各5試行。未キャッシュ初回frameは中央値1777.2 ms、範囲1685.8–5561.1 ms、5回中2回が2秒超。空cache初回中央値2109.5 ms、再起動cache hit初回中央値194.3 ms。OSファイルcacheと他プロセス負荷は制御しておらず、別時刻の旧計測との差を性能変化と断定しない。入力・binary・lockのSHA-256と生データを `tmp/v0515-release/measurement-unicode114-inputs.json`、`tmp/v0515-release/measurements-unicode114.jsonl` に保持。
  - 追加のDEBUG段階計測6試行（各2変換）では、親側conversionとworker_totalの差は12回で中央値15 ms、範囲14–28 ms。最大4783 msの試行ではworker内が4768 ms、エンジン全体4759 msだった。親rlibは旧計測と異なり、worker binaryは同一。DEBUG時の値であり通常性能の成功証明には使わない。証跡: `tmp/v0515-release/measurement-startup-inputs.json`、`tmp/v0515-release/office-startup-trial-{1,2,3,4,5,6}.log`。
  - macOS の実 worker を変換開始直後に短時間サンプリングしたところ、収集した497サンプルすべてがフォント検索コンテキストの構築中で、そのうち451サンプルがフォント探索に入っていた。これはその区間に限る観察であり、変換全体に占める比率ではない。office2pdf 0.11.1 の該当処理は既定・指定・統合検索パスをそれぞれ走査する。証跡: `tmp/v0515-release/office-worker-sample.txt`、`tmp/v0515-release/measurement-sample-inputs.json`。
- [x] #66: host所有の保存場所、clear、内容/版/config依存の無効化、安全制約、破損/欠損/原子書込、独立process hit/miss の公開契約と回帰。v0.5.13で公開済み、Issue CLOSED。<https://github.com/HiroyukiFuruno/katana-document-viewer/issues/66>。
- [x] #67: 合法PPTX ZIPのlocal-header/data-descriptor/central-directory経路を再現し、安全制約を維持する。未提供の歴史的原本を修正済みとは主張しない。Issue CLOSED。<https://github.com/HiroyukiFuruno/katana-document-viewer/issues/67>。
- [x] 直接・推移依存とlockfileを調査し、既存ゲートを維持する更新を採用。v0.5.14で KRR 0.4.24、KUC 0.7.8、office2pdf 0.11.1、派生crate 0.2.0、ZIP 9.9.0 等を registry graph へ反映。根拠: `tmp/kdv-0514-upstream-release-status.md`、`tmp/kdv-0514-major-upgrade.log`、`tmp/kdv-0514-cargo-update.log`、`tmp/kdv-0514-outdated-final.log`。 [公開版の依存定義](https://github.com/HiroyukiFuruno/katana-document-viewer/blob/v0.5.14/Cargo.toml)・[lockfile](https://github.com/HiroyukiFuruno/katana-document-viewer/blob/v0.5.14/Cargo.lock)。
- [x] release-check、required CI、公開を確認。v0.5.14 final3 は semver 196 pass/58 skip、関数3,854/3,854・行31,694/31,694、package verify/publish dry-run、required 3 OS CI が成功。PR #77 merge、GitHub Release、crates.io、fresh exact `=0.5.14` consumer を確認。根拠: `tmp/kdv-0514-release-check-final3.log`、`tmp/verification-state.json`、<https://github.com/HiroyukiFuruno/katana-document-viewer/pull/77>、<https://github.com/HiroyukiFuruno/katana-document-viewer/releases/tag/v0.5.14>。
- [/] #65 の性能未達を保持したまま、公開証跡と残作業を分離する。#65 は OPEN のまま追跡し、#66/#67 は CLOSED の現行状態を保持する。
- [x] v0.5.14 の squash merge 後 Release workflow 監査失敗は公開失敗と混同しない。Issue #78へ分離し、修正 PR #79 の HEAD で監査修正を取り込み済み。Issue #78 は CLOSED。<https://github.com/HiroyukiFuruno/katana-document-viewer/issues/78>。
- [x] 上流 office2pdf 修正 `5459b19ea1422826840e4b4cdb89b807996679ca` と KDV採用版 office2pdf 0.11.1 の封入コード（内部連番生成、`create_new`）を確認した。v0.5.14 の registry worker で DOCX/PPTX を検証し、[Issue #71 をClose](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/71#issuecomment-7469494577)。v0.5.14 の squash merge tree 一致は確認済み。ローカル branch は整理済みだが、remote `release/v0.5.14` は現行確認時点で保持されているため、remote削除済みとは扱わない。
- [ ] #65 の遅延改善、根拠付き Issue 整理、次回公開時の最新 graph 検査。現行測定では通常API DOCX新プロセス中央値3,724.4ms、永続API再起動後cache hit中央値258.3ms、office2pdf `convert_bytes` が診断総時間の約97%を占める。下流の実アプリ/配布/OS clipboard は KDV完了条件に追加しない。
  - 2026-12-09: `e530528b` の KRR 0.4.26 / resvg 0.51 graph、macOS、代表 DOCX SHA-256 `ce8ec76f77935e63824331f783bbb73f086333c6b331dda5a6d01c1e5f69d0dc` で既存手順の5試行×3モード・計30 frameを再測定。未キャッシュ初回の中央値 1657.2 ms、範囲 1591.1–2850.5 ms。cache 空の初回中央値 1808.7 ms、再起動 cache hit 初回中央値 191.1 ms。入力・worker・lock の SHA は `tmp/v0515-release/measurement-current-inputs.json`、生データは `measurements-current.jsonl`、実行コードは `measure-frame-current.py`。別時刻・異なる負荷の旧計測との性能差は断定しない。約2秒を超える回が残るため #65 は継続。

## 現行 Issue（OPEN 6件、今回のClose 2件）

2026-12-07 時点の状況を示す。

- [ ] #65 初回ロード遅延: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/65>
- [ ] #70 Office open中の文書単位キャンセル: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/70>
- [x] #71 埋込みfont出力名の専用ディレクトリ制限: KDV registry v0.5.14 locked実workerでUnicode DOCX/PPTXの格納・変換、上流同版の専用dir回帰CIを確認済み。Issue CLOSED。<https://github.com/HiroyukiFuruno/katana-document-viewer/issues/71>
- [ ] #72 Office初回open中の取消とworker終了追跡API: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/72>
- [ ] #73 Linux sidebar smoke の断続的ENOENT: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/73>
- [ ] #74 coverage中断時の子孫process回収: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/74>
- [x] #75 target自動削除と並行Cargo実行: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75>
- [ ] #76 KUC 0.7.8後のStorybook acceptance crop差分: <https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76>

#75 の target 自動削除と並行 Cargo 実行は、実 Cargo 競合を小さい閾値で再現し、`docs/build-cache-maintenance.md` の現行方針と照合済み。先行buildはexit 101、guard側はexit 0。仕様を維持する判断と共有targetの直列運用を記録し、[Issue #75 をClose](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75#issuecomment-7469937848)。

## 公開済みリリースの現行照合

GitHub Release の現行一覧で v0.5.0–v0.5.14 が公開済みであることを確認した。各版の過去検査ログは OpenSpec change の evidence と `tmp/` に保持し、古い検査結果を v0.5.14 の証拠へ流用しない。v0.5.14 の公開証拠は上記の exact release、crate、consumer、CI、final3 log に限定する。v0.5.14 の release workflow は `release-dod-check` ではなく squash merge 後の remote branch audit で失敗し、Issue #78/#79 の修正対象である。したがって「全既存品質ゲート成功」とは書かず、成功した release-check と required CI を個別に記録する。

### 版別の公開・検証記録

各版で最終PRの3 OSとpreflight、Releaseジョブのcrates.io公開ステップ、公開版を指定したregistry consumerの成功ログを照合した。

| 版 | マージ済みPR | 解決済みレビューthread | 公開・consumerログ |
|---|---|---:|---|
| v0.5.8 | [#57](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/57) | 2 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/36834399570) |
| v0.5.9 | [#61](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/61) | 0 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/37028672331) |
| v0.5.10 | [#62](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/62) | 1 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/37117537048) |
| v0.5.11 | [#63](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/63) | 4 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/37183538733) |
| v0.5.12 | [#64](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/64) | 0 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/37332907624) |
| v0.5.13 | [#68](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/68) | 41 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/46282275302) |
| v0.5.14 | [#77](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/77) | 0 | [Releaseジョブ](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/47393365187) |

v0.5.13 の検証値は関数3,848/3,848、行31,603/31,603。各版の詳細は tmp/kdv-v0513-publication-receipt.md と tmp/kdv-v0514-publication-receipt.md に保持する。

## v0.5.15 の作業

- [x] 互換範囲内の推移依存 `unicode-segmentation` を 1.13.3 から 1.14.0 へ更新。更新後の `cargo update --dry-run` は0件。KatanA画像スコア3件、同条件文字位置1件、Office実worker文字レイアウト7件、実画面の表位置・面積・罫線検査が成功。証跡: `tmp/v0515-release/unicode114-{score,text-metrics,office,table-check,table-geometry}.log`。

- [x] #65 の変換キャッシュを通常ビューアに接続し、640×480の同一DOCXで各5試行。新プロセス初回frame中央値は通常3,757.5 ms、空cache 3,931.0 ms、再起動後hit 215.5 ms。初見の性能未達を継続追跡する。[実workerのCPUサンプル](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/65#issuecomment-7470659421)で変換時のフォント探索とTTF解析を確認した。証跡: file: `tmp/v0515-release/measurement-report.md`。
- [x] #65 の変換時にCarlito 4書体をメモリから渡し、Noto Sans JPは従来の探索順を維持した。5書体をメモリ登録する案はLinuxでチェックマークの書体と位置が変わるため不採用。最終候補はLinuxの代表DOCX・PPTX・埋込フォントDOCXで従来とPDF・初頁PNGが一致し、macOSの代表DOCX変換単体は各4試行の中央値2,050 → 1,822 ms。独立PR候補のmacOS通常API（test profile、640×480、各5新規プロセス）では、ファイル読込から初回frameまでDOCX中央値1,625 ms（1,596–1,638）、PDF中央値6.84 ms。代表DOCXの5試行は約2秒以内、close後の資源は全てゼロ。公開版確認は継続する。[候補の比較と描画検証](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/65#issuecomment-7476279295)。
- [x] #70/#72 の文書単位キャンセル、子プロセス終了、別文書への非干渉をDOCX/PPTX/XLSXの実workerで確認。macOS・Linuxでの結果に加え、コミット `208c6d8a` で [Windowsの取消試験](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/47755212546/job/146416890808) と [別プロセスでの変換キャッシュ再利用](https://github.com/HiroyukiFuruno/katana-document-viewer/actions/runs/47755215925/job/146416902039) が各1件成功。公開・公開crateでの検証は下記リリース工程に残る。
- [ ] #73 は初回traceを採取できるように変更した。Linux共有Xvfbの通常・狭幅・大型を3巡し9回すべて成功。fixture取得・PNG出力で元のI/Oエラーと操作、パスを保持するよう修正した。2048×1496の実CLIで出力先にENOENTを注入して終了1、同一パスで復旧後に終了0と5枚のPNGを確認した。通常幅・狭幅で過去のPNGが撮影失敗を隠す経路も修正し、[終了コードの正負例](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/73#issuecomment-7475823802)を確認した。当時の失敗操作は未特定。[Linux障害注入と復旧結果](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/73#issuecomment-7475292058)。証跡: file: `tmp/issue73-sidebar-linux/shared-sequence.log`。 [Linux実測](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/73#issuecomment-7470602816)。
- [x] #74 はLinuxとmacOSで、直下の子の終了後もstdoutを保持する孫を回収した。公開版と3 OSの検証は公開工程で追跡する。証跡: file: `tmp/v0515-release/linux-coverage-scripts.log`、file: `tmp/v0515-release/macos-process-and-cache.log`。 [実プロセス試験結果](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/74#issuecomment-7471238815)。
- [x] #75 は異なるCargoプロファイルの同時起動で先行ビルドの失敗を再現し、運用手順を記録した。証跡: https://github.com/HiroyukiFuruno/katana-document-viewer/issues/75#issuecomment-7469937848。
- [ ] #76 は同じ固定cropで、表の描画に計画済みのxと幅を適用し、基本・配置・単行表がいずれも724 px（期待722–726）に改善。グリッドを作れない場合のテキスト幅を保持し、関連111試験が成功。罫線面積は4426/2366/928で未達。実フレームで罫線の濃度60が倍率2の提示時に隣接する2行の45へ分散することを確認。HTMLの切り出しを修正し、元の全基準で合格、左移動で不合格。リンクの字形と下線を一緒に測ると2幅とも下線42 px。リンク縦位置、表の罫線面積、タイトル・本文、hoverの受入差分は残る。hoverは高さ32 px（期待35–45）、面積23,168（期待30,000–32,000）。[同じMarkdownを旧版で再描画](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76#issuecomment-7477666704)すると高さ43 px・面積30,616で合格し、現行のタイトルと本文先頭はともに旧版より左12 px・上14 pxだった。[タイトルとhoverの測定](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76#issuecomment-7475972740)。倍率2で罫線が2行に分散するKUC単独再現を[KUC #210](https://github.com/HiroyukiFuruno/katana-ui-core/issues/210)へ引き渡した。[物理フレームとの比較](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76#issuecomment-7474878875)・[HTMLとリンクの正負例](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76#issuecomment-7475435244)。[実測と罫線の色分布](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76#issuecomment-7472400887)。
  - KUC 0.7.11 / KRR 0.4.26 の実ウィンドウで表の既存条件は合格。タイトルと本文の文字帯は `tmp/v0515-release/kuc0711-title-bands.json`、hover差分は `tmp/v0515-release/kuc0711-hover-values.log` に保存した。見出しの描画後ヒット高さ32 pxとhoverの描画高さ32 pxは一致し、旧検査の高さ35–45 px・面積30,000–32,000には未達。旧版は文書領域の余白と行高の構成が異なるため、KUCの不具合と断定せず、現行配置の根拠と既存受入条件の差を調査中。同一viewport・scaleの独立KatanA参照との文字高・本文2行目位置の既存比較は1件成功（`tmp/v0515-release/kuc0711-katana-text-metrics.log`）。参照にはhoverが含まれないため、hover基準の裏付けには使わない。
  - 見出しのヒット・hoverを計画高へ揃える候補は実画面の hover 条件に合格したが、既存の本文位置テストが y=73 から 74 へずれるため不採用。両条件を満たす修正を調査中。実ウィンドウのhover差分は `(28,739,36,78,30616)` で既存位置・幅・高さ・面積条件に合格し、表の条件も合格。KatanA画像score 3件、複数見出しとスクロール範囲の回帰は成功したが、全体試験で本文位置の回帰を検出。タイトル・本文の旧受入条件は未解消。証跡: `tmp/v0515-release/heading-direct-final-{hover-check.json,table-check.log,score.log,text.log,targeted.log,multiple.log}`。
- [x] KRR 0.4.25採用後、KRR #132で期限を定めた図crop・全文書PNGの暫定基準を95へ戻し、現行の描画を照合する。図crop合格、全文書PNGは88/95（1280×19246、参照1280×19282）。同じgraphでsequence SVGだけ過去HTMLに差し替えると91、全15図を差し替えると88。KRRでの寸法調査は [#145](https://github.com/HiroyukiFuruno/katana-render-runtime/issues/145)。各節の見出し座標を照合し、10.2から10.3で32 px、10.4から10.5でさらに4 px上へずれると特定。診断のみでこの2図の外寸・viewBoxに観測差を加えると、同じPNG出力が100/95。詳細は [KRRへの実測引き渡し](https://github.com/HiroyukiFuruno/katana-render-runtime/issues/145#issuecomment-7470549849)。再現ログ `tmp/v0515-release/score95.log`、`tmp/v0515-release/geometry-ab.log`、Cargo.lock SHA-256 `9a3a6eba537207dd407d304a6042dd1bad4ebb94e2d7608e79c3d66172995562`。証跡: https://github.com/HiroyukiFuruno/katana-render-runtime/issues/132。
  - 2026-12-09: 公開版 KRR 0.4.26 / assets 0.4.26 を crates.io から解決し検証。全文書 PNG は89/95（参照1280×19282、実測1280×19246）で未達、図cropは95/95、文書cropは99/95、Draw.io basic fixtures の KUC image surface 検査は合格。作業ブランチに0.4.26を取り込み、KUC対応後に既存基準で再検証する。全文書PNGの基準未達により公開判定は保留。候補 Cargo.lock SHA-256 `0d5f8c89f9902587ac35597a2ddcf1f8e2253d1451fe96ce81743bb7903d1be3`、差分 `tmp/v0515-release/krr0426-candidate.patch`、検査ログ `tmp/v0515-release/krr0426-{full-png,drawio,diagram-crop,preview-crop}.log`。KRR [#145](https://github.com/HiroyukiFuruno/katana-render-runtime/issues/145) は未解決。
  - 参照 PNG は KatanA commit `af55949c4ee7ddad414ed93fa360a67e9464acf4`・KRR 0.4.20・KUC 0.3.11 の受入成果物で、入力 `sample.md` の SHA-256 は現行と同じ `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`。証拠は `post-v0-5-5-document-fidelity-regressions/evidence/dependency-maintenance.md` の 2026-09-19 記録。旧 `reference/katana/html/sample.html` は PNG 更新前の別世代であり、現行 PNG の SVG として扱わない。KDV が KRR 0.4.26 から取得したシーケンス SVG 自体を Chromium で描いた領域と KDV 出力の当該領域はいずれも 510×327 px、参照 PNG は 552×356 px（`tmp/v0515-release/kdv0426-1.svg`、`browser-kdv0426-sequence.png`）。同一入力・既定テーマで KRR 0.4.20 の出力はシーケンス高さ405 px・状態図398.6 px、0.4.26 は373 px・394.6 px。現在の KDV でこの2図だけを実際の0.4.20 SVGへ診断的に差し替えると、全文書は1280×19282・100/95となる（`tmp/v0515-release/kdv-krr0420-actual-substitution.log`、両版の検査用 lockfile と SVG を同所に保存）。図の版差が全文書差に連動するが、現行図の修正根拠ではない。別途、百分率幅 SVG の CSS `max-width` 無視を KDV で再現・修正したが、全文書は89/95のまま。現行図と参照の契約を継続調査する。
  - 2026-12-09: ユーザーの指示により全文書参照 PNG を更新。KatanA source `3fe40f42956e18f6458d787671f4d05a6c09de24` の固定コピー、公開 KDV 0.5.14・KRR 0.4.26・KUC 0.7.8 を使用した独立 in-process runner の `export_png`。入力 SHA-256 `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`、出力 SHA-256 `c214dba2f02a4fdefda20b74f16db4eb85544722181bb0572c14fa6ae8779a13`、1280×19246。生成ログ `tmp/v0515-release/katana-reference-0426-retry.log`、root/runner の lockfile `tmp/v0515-release/katana-reference-0426-{root,runner}.lock`。現行 KDV / KRR 0.4.26 / KUC 0.7.10 で全文書 100/95、図crop 95/95、文書crop 99/95、3検査すべて合格（`tmp/v0515-release/kdv-new-katana-reference-detailed.log`、`kdv-new-katana-score-gates.log`）。KUC 後続対応後も再確認する。
- [x] 別 worktree に残っていた依存更新候補を現行 branch へ統合。resvg 0.51 と互換範囲の推移的依存を更新し、usvg の font resolver API に移行。更新後の SVG 52件、export surface 258件、参照スコア3件、Clippy、AST lint が成功。検査ログ `tmp/v0515-release/resvg051-final-{svg,export,scores,clippy,ast}.log`。
- [/] ユーザー指摘: 判断を依頼する場合は、判断事項と必要最小限の理由を先に伝える。数値などの詳細は求められた場合に示す。承認済みの範囲内で必要な作業は確認を挟まず進める。
- [ ] 現行依存graphでrelease-check、Draftレビュー、required CI、merge、公開、fresh consumer、条件成立IssueのCloseとlocal cleanupを実施する。

- [x] #76 の通常プレビューでMarkdown見出し・段落に配置計画の左位置を反映した。同一cropで本文先頭が x=16 から旧版と同じ x=28 に戻り、本文は2行、表の開始位置は y=4771。通常・余白ゼロ・exportの回帰と既存preview crop 2件が成功。[実測と残る縦位置差分](https://github.com/HiroyukiFuruno/katana-document-viewer/issues/76#issuecomment-7478410187)。

- [ ] KUC 0.7.9を公開registryから取り込み実ウィンドウで表を再撮影。既存checkerの同一cropでは幅724 px、罫線面積は基本8016（期待5300–5600）、配置4520（期待3300–3700）、単行2372（期待2200–2500）。単行のYは653（期待654–660）。表の受入基準は未達。ログと画像は tmp/v0515-release/kuc079-table.log および kuc079-table-crop.png。

- [ ] KUC 0.7.10の公開crateを取り込み、同じ実ウィンドウの表を再撮影。幅は全表724 px、罫線面積は基本5144、配置3084、単行1650で試作と一致し、既存基準の下限を下回る。単行表の開始Yは653（期待654–660）。公開版の記録は tmp/v0515-release/kuc0710-table.log と kuc0710-table-crop.png。

- [ ] KUC 0.7.10の表下端は3表ともRGB45の横線（crop内y=360/584/756）で、RGB60のみを対象とする面積検査から外れている。下端の直前・直後は背景RGB30。grid viewportと高さを1 px広げた実験では値が変わらなかった。仮に下端724 pxを全て加算しても面積は5868/3808/2374で前2表は上限超過。原因の切り分けと既存品質基準を満たす修正は未完了。実験ログ・画像 tmp/v0515-release/kuc0710-heightplus.log と kuc0710-heightplus.png。

- [ ] #76 の面積差は、Grid下端の物理1画素欠落と隣接列の二重縦罫線に分解できた。KUC 0.7.10の公開crateで実測した下端2×2画素は RGB60×2・背景RGB30×2、提示後RGB45。[KUC #214](https://github.com/HiroyukiFuruno/katana-ui-core/issues/214)。縦境界を1列にし下端を復元する試作を /tmp のKUCに適用して同じKDV実文書を撮影すると、面積は5360/3504/2374で既存基準内。縦共有・露出辺の実画素回帰は倍率1・2で修正前失敗、修正後成功、既存Grid関連18件も成功。[KUC #215](https://github.com/HiroyukiFuruno/katana-ui-core/issues/215)。clip拡張は親領域の外に描くリスクがある検証用試作であり、そのまま採用しない。証跡 tmp/v0515-release/kuc-grid-both-fixed-crop.png、kuc-grid-vertical-red.log、kuc-grid-vertical-regression.log、issue76-plan-bottom.log。
- [ ] #76 の単行表Yは653のまま。配置計画は基本表y=4771、単行表y=5323で差552、撮影画像も101→653で差552。checkerの範囲は654–660。KDV配置計画と描画のどちらかを1px動かす根拠はまだなく、独立した基準との照合と修正が必要。

- [x] #76 の単行表Y差は、表直前の見出しで自然高が計画高より2 px小さく、以後の表が2箇所分前倒しになることが原因。過去版 3b4ecb13 の同一文書・固定cropを再描画すると表の開始Yは100/430/656、面積5360/3504/2374。現在は101/429/653。表直前の見出しの自然高と計画高を比較し大きい方を確保、超過分をスクロール範囲へ反映した。短い見出しでは表間隔の回帰が修正前失敗・修正後成功、長い折返しでは表重なりとスクロール範囲不足を防止。heading関連15件、参照crop2件、clippy成功。公開KUC 0.7.10では単行表Y=657（既存654–660）。証跡 tmp/v0515-release/issue76-pre29-table-crop.png、issue76-actual-node-plan.log、issue76-heading-final-scoped.log、issue76-final-crop-suite.log。
- [ ] KUC #214 と #215 の修正版公開後に、公開crateを取り込んで正式検証する。KUC試作とKDVの位置修正を組み合わせた同一実文書では、表3種の x/y/幅/高さ/面積について既存checkerがエラー0件。試作は親clip外へ描画する懸念があり製品依存にはしない。証跡 tmp/v0515-release/issue76-final-combined-crop.png。
  - 公開版 KUC 0.7.11 を registry から採用し、KRR 0.4.26 を維持。表の構造テスト、実画素の罫線13本、既存の位置・幅・高さ・面積条件はすべて成功。本文 crop 99/95、図 crop 95/95、全文書画像テストを含む3試験と Linux の連続描画19試験も成功。正式な release-check と公開後検証は未完。証跡: `tmp/v0515-release/kuc0711-table-{minimal,smoke,geometry,area,acceptance}.log`、`tmp/v0515-release/kuc0711-table-provenance.json`、`tmp/v0515-release/kuc0711-linux-direct.log`、`tmp/v0515-release/kuc0711-crop-scores.log`。

## 制約

KDV-local DoD。関数/行 coverage 100% と既存品質・score・互換性基準を維持する。私有原本・画像は Git や公開 Issue に載せない。他 repo 編集、新 worktree、stash/autostash、master 直接編集、remote branch 削除、`--no-verify`/`--admin` は行わない。#65 の下流実機観測は証拠として保持するが、KDVの完了条件へ拡張しない。

今後の v0.6.0 PDF pagination は openspec/release-targets.json の延期対象で、v0.5.15 の公開対象外。

- [ ] hover・表の撮影レシピが、ビルド失敗を既存PNGで隠していたため修正。古いPNGを置いた再現で修正前は3件とも誤成功、修正後は失敗を伝播。回帰試験を追加。証跡 `tmp/v0515-release/screenshot-stale-failure-test.log`。誤成功の画像評価 `heading-separate-native-*` は無効。修正済みレシピで撮り直した hover と表は `heading-rechecked-native-check.json` と `table-rechecked-native-check.json`。

- [ ] 見出し hover と本文位置を両立する KUC 試作を `/tmp` で作り、KDV の本文位置、hover 実画面、表、画質 score 3 件、hover 中の後続位置、KUC 単体描画テストを確認して [KUC #223](https://github.com/HiroyukiFuruno/katana-ui-core/issues/223) に引き継いだ。未公開の path 依存は取り除き、KDV の固定高ラッパー候補も本文位置をずらすため除去。KUC 公開後に registry 版で再検証する。試作差分 `tmp/v0515-release/kuc-hover-fork-issue223.patch`、実測 `tmp/v0515-release/kuc-hover-fork-final-check.json`、本文回帰 `tmp/v0515-release/kuc-hover-fork-final-repro.log`。

- [ ] #76 のタイトル・本文について、同一 sample.md（SHA-256 `489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1`）・暗色・preview 幅 748 で KatanA master `3fe40f42` と KDV の実画面を比較。KatanA は 2px/point の crop を 1px/point へ box 縮小し、KDV は実画面の preview 領域を crop。ローカル座標の文字帯開始はタイトル KatanA (3,23) / KDV (13,23)、本文1行目 (0,75) / (12,78)、本文2行目 (1,96) / (13,99)。縮小・アンチエイリアスが異なるため画素面積の直接比較には使わない。旧固定 crop の要求位置はこの KatanA の文字位置とも異なり、KDV の右12px と本文の下3px も残る。KatanA は KRR 0.4.25 を使用しており、冒頭文字の比較に限定する。入力・画像の SHA は `tmp/v0515-release/katana-kdv-narrow-provenance.sha256`、領域と scale は `tmp/v0515-release/katana-narrow-dark-output/sample-typography-preview-geometry.json`、文字帯は `tmp/v0515-release/katana-kdv-narrow-bands.json`。基準は変更していない。

- [x] Markdown の横位置を補正した [PR #82](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/82) は `5ba8e037dce0007d8d28fe287986d0bab20283b0` で master へマージ。macOS・Linux・Windows の CI と preflight はすべて成功。図の実行失敗診断 [PR #89](https://github.com/HiroyukiFuruno/katana-document-viewer/pull/89) もマージ済み。

  - 同条件の本文2行目の面積は、KDV の1倍PNGで1583、KatanAの2倍PNGを box 縮小して1677、2倍の閾値処理後に面積を4で割ると1490.5。旧固定閾値の下限1750は、どの観測値より大きい。ただし異なるラスタ化・縮小処理を同等の合否証拠とはせず、位置・折返し・参照条件を継続調査する。証跡 `tmp/v0515-release/title-second-line-area-analysis.json`、`katana-narrow-native2x-bands.json`。

  - 過去版 `3b4ecb13` の同一文書・固定 crop を現行 checker にかけると、縦位置は基準内だが、タイトル幅325（基準380–480）、本文2行目幅364（基準560–740）・面積1425（基準1750–2400）、本文の高さ13（基準14–20）で不合格。旧版へ戻すだけでは全条件を満たせない。証跡 `tmp/v0515-release/issue76-old-native-title-check.json` と `tmp/v0515-release/issue76-pre29-evidence/title-body.png`。

- [ ] #73 の Windows CI でパス表示の assertion が失敗した件は、Unix の symlink を使い正規化前後の表記が異なる入力を再現。修正前は同じ assertion で失敗、修正後は成功。Windows の実結果は CI で確認する。元の一時 ENOENT の原因とは区別し、未特定のまま追跡。証跡 `tmp/v0515-release/pr81-canonical-symlink-before.log`、`pr81-canonical-symlink-after.log`、`pr81-windows-failure.log`。
