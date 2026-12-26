---
description: 指定バージョンの OpenSpec 実装、品質確認、リリース準備、PR 作成、自動リリース確認までを進めるワークフロー。
---

# /impl-release vX.Y.Z

指定バージョンの実装から、`release/vX.Y.Z` 取り込み依頼（Pull Request）、`master` 取り込み後の自動リリース確認までを進める。

## 前提

- 作業対象 repository は `katana-document-viewer`
- default branch は `master`
- release branch は `release/vX.Y.Z`
- release は `master` へ merge された `release/vX.Y.Z` Pull Request を起点に GitHub Actions が実行する
- 公開に必要な秘匿値（secret）は `CARGO_REGISTRY_TOKEN`
- 秘匿値は本人が取得・登録する。値を表示しない。
- 手動の `cargo publish` や tag 作成で自動リリースを迂回しない

## Phase 0: 状態確認

```bash
git status --short --branch
git fetch origin --prune --tags
just VERSION=vX.Y.Z release-target-check
```

既存差分がある場合は、release 作業へ混ぜる前に関心事を分ける。
版番号が公開済み release line から見て不自然な場合は、ユーザーへ確認して止める。

## Phase 1: 実装

```bash
git switch master
git pull --ff-only origin master
git switch -c release/vX.Y.Z
```

対象 OpenSpec change がある場合は、`proposal.md`、`design.md`、`tasks.md`、`specs/**/spec.md` を読んでから実装する。見つからない場合は差分と `docs/release.md` を確認する。
完了した task だけ `tasks.md` の checkbox を更新する。

## Phase 2: 品質確認

```bash
just check
just VERSION=vX.Y.Z release-check
git diff --check
```

失敗した場合は、allow や除外設定で逃げず、設計またはテストを直して同じ入口を再実行する。

PDF・PNG・JPG・HTML などの出力を変更、最適化、圧縮した場合や出力経路を追加した場合は、同じ fixture から実ファイルを生成し、絶対パスを `tasks.md` と報告に残す。表示劣化があれば commit・PR・公開前に修正するか採用を見送り、可能な範囲で `just check` に回帰検査を追加する。本人にしか確認できない事項は担当者と時期を明記して別途追跡する。

## Phase 3: PR 作成

通常の commit と push で lefthook を通す。失敗を迂回しない。

```bash
git status --short --branch
git add <release に必要な files>
git commit -m "release: vX.Y.Z リリース準備"
git push -u origin release/vX.Y.Z
rtk proxy gh pr create --draft --base master --head release/vX.Y.Z --title "Prepare vX.Y.Z release" --body-file "$body_file"
```

Pull Request 本文には、少なくとも `just VERSION=vX.Y.Z release-check` の結果を書く。

## Phase 4: PR gate

Draft のまま `@codex review` と自己レビューを実行する。初回と最終の最低2回、修正 push 後には必ず再レビューを依頼する。コメント、レビュー、全スレッドを取得し、修正・検証・push 後に各スレッドへ返信して解決する。最新 HEAD の未対応指摘と P0/P1 がゼロになったことを再確認してから Ready にする。

lint、AST lint、テスト、coverage、release-preflight の結果を確認する。Ready 後は同じ HEAD で次の必須検査の成功を確認する。

- `Test and Build (macos-latest)`
- `Test and Build (ubuntu-latest)`
- `Test and Build (windows-latest)`
- `preflight`

```bash
gh pr checks <PR番号またはURL> --watch
```

`--admin` での強制 merge は使わない。

## Phase 5: merge と自動リリース

merge はユーザー承認後だけ実行する。

```bash
rtk proxy gh pr merge --merge <PR番号またはURL>
git switch master
git pull --ff-only origin master
gh run list --repo yukiyukiyukihiro/katana-document-viewer --workflow Release --limit 5
```

Release workflow が成功したら、GitHub Release と crates.io 公開状態を確認する。
