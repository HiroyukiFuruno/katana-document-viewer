## Context

現行 worker は viewer 本体の入口を使い、Office 変換、PDF raster、spreadsheet の各モードを兼ねる。macOS の release バイナリには図描画用 V8 が含まれ、新規ファイルの初回起動では main 前の遅延を観測した。Office のみの小さい試作は PDF の一致と改善を示したが、安全制約や他形式を実装していない。

## Goals / Non-Goals

**Goals:** 全モードの契約を保ちつつ、worker に不要な図描画依存を除き、初回起動と変換を同条件で計測する。

**Non-Goals:** sandbox の省略、入力制限の緩和、公開 API や既存 worker protocol の破棄、参照画像や品質基準の変更。

## Decisions

1. 既存 spreadsheet worker と同じく、Office worker の独立 binary から既存の各モジュールを参照する。Office、PDF raster、spreadsheet の処理と安全制約は単一の実装元を共有し、viewer library 全体をリンクしない。PDF の描画型と直接描画を親プロセス専用処理から分離する。
2. 既存のバイナリ名・引数・応答・終了コード、同胞 worker の解決と fallback、取消とプロセス終了を維持する。viewer 本体の図描画機能や公開 API は維持する。
3. seccomp、AppContainer、macOS sandbox、資源上限の実装と失敗時の振る舞いを保持し、対象 OS の実 worker で検証する。未対応部分を残す試作品は製品にしない。
4. 新旧の worker と lockfile、fixture、実行環境を固定し、同一入力の PDF/応答、プロセス動作、cold/warm を比較する。サイズ削減だけを性能達成とみなさない。

## Risks / Trade-offs

- crate 分離による protocol・実装の重複は将来の不整合を招くため、共通コードを複製しない。
- ビルド元が異なる実アプリでの worker 同梱導線を確認し、下流固有の採用は別途引き渡す。
- OS キャッシュとシステム負荷で初回起動は変動する。計測条件を記録し、不確かな結果で既存目標を達成扱いにしない。
