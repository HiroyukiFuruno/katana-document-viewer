# #73 Linux 大型サイドバーの初回試行

## 残っている記録

[初回の実行](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/46257009862) は c4d561ba の 2048×1496 の撮影で 2026-11-29 11:34:26 UTC に ENOENT を返した。エラー行に対象パスやシステムコール名は出力されていない。
[当時の workflow](https://github.com/yukiyukiyukihiro/katana-document-viewer/blob/c4d561ba04d7fec4d621ff72ff295d7e22561511/.github/workflows/release-preflight.yml) と [保存ファイル](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/46257009862/artifacts/15308632473) を照合した。strace は再試行時に初めて有効になる。

| trace の記録位置 | 観測したこと |
| --- | --- |
| 1372–1373 行 | 再試行の撮影プロセスが始まる前の PID 16520 が file-hover を確認した。file-click の存在は確認できない。 |
| 87780 行以降 | 再試行の PID 16523 が file-hover を作成した。 |
| 88369、88399、88418、102215 行 | sample_basic.md のメタデータ取得と読み込みが成功した。 |
| 103611 行 | file-click の openat(O_CREAT) が成功した。再試行では全 5 枚を確認した。 |

最初の画像から次の画像までには、選択された Markdown のメタデータ取得、パスの解決、読み込み、画像の保存がある。いずれのファイル操作でも、参照時にパスが存在しなければ同じ OS エラーが返り得る。両端で同じファイル名が存在しても、途中で同じ実体が存在した証明にはならない。

## 他の実行との照合

2026-12-26 に診断アーティファクト一覧から 2026-11-28 以降の 19 個の実行 ID について最新の対応ジョブを調べた。元の実行の再実行分を初回とは分けた。元の実行より後の 9 件はすべて大型撮影の成功行を含む。[直近の失敗](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/51852059239/job/160306988492) は脚注の撮影であり、ログに出る file-click の ENOENT は回帰試験で意図的に起こしたもの。[前日の失敗](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/46187099492/job/141109338610) は二度ともリンク段階で止まっている。

[0.5.19 の Linux 検証](https://github.com/yukiyukiyukihiro/katana-document-viewer/actions/runs/51912245638/job/160499986424) では、入力の欠落で statx、保存先の欠落で openat が ENOENT を返した。どちらも復旧後は同じ保存先に 5 枚の PNG が揃った。

## 結論と追加の診断

当時の失敗操作と一時的な欠落の理由は未確定。Xvfb との因果関係も立証できない。当時の手順では初回に trace を採取しておらず、追加ログも残っていないため、既存の記録からは入力の参照と出力の作成を区別できない。#73 の原因特定は未達とする。

今後の試行では初回の trace と同じ試行の JSON を突き合わせる。失敗時も更新されなかった画像を記録し、要求された保存先と解決後のパス、親ディレクトリの device と inode を保存する。診断で元の終了値を置き換えない。成功時には開始時に指定した出力が終了時の記録から欠けていても不合格とする。
