# Issue #78 follow-up

最新指示: 2026-12-05。対象をKDV Issue #78に限定する。

## 完了条件

- [x] merge commitとsquash mergeを統合済みと判定し、異なるtreeの未統合branchを保持する。
- [x] 通常merge / squash merge / 未統合treeの実Git fixtureを追加する。
- [x] `just check` とrelease governance検査を通す。
- [/] Draft PR #79を作成。CodexレビューのP2を修正し、指摘返信・resolve、P0/P1ゼロ再確認、Ready化、required checks、merge、Issue closeが未完了。

## 制約

- このIssueの対応を理由にremote release branchを削除しない。
- `master`を直接編集しない。stash・新worktreeを作らない。
- PRはDraftのままレビューを実施し、P0/P1を解消してからReady化する。

## 証跡

- `scripts/release/post-release-cleanup.py`: 祖先判定に失敗した場合、`origin/<default>`とのtree一致を確認してsquash/rebase統合を認識する。
- local cleanupは祖先branchに`git branch -d`、tree一致だけのsquash branchにtreeを再確認した上で`git branch -D`を使う。
- self-testは通常merge、squash merge、treeが異なる未統合branchに加え、実bare remoteを使ったlocal cleanup全体を検査する。squash branchのlocal削除とremote branch保持を確認する。
- `/opt/homebrew/bin/just check`: 成功。
- `/opt/homebrew/bin/just release-governance-check`: 成功。最終helper変更後に直接self-test、`cargo fmt --all -- --check`、`git diff --check`も成功。
- v0.5.14 remote release branchは存在を確認し、この作業中に削除していない。
- PR: https://github.com/HiroyukiFuruno/katana-document-viewer/pull/79 (Draft)。
- CodexレビューP2: tree一致で統合済みと判定したlocal branchを`git branch -d`で削除できない指摘を修正。新しい統合テストで再現と修正を確認。レビューthreadへのreply/resolveは未実施。
- Issue #78はPR mergeまでOpenのまま。remote release branch `release/v0.5.14`は保持。
