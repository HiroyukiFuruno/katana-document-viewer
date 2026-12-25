# Issue #78 follow-up

最新指示: 2026-12-05。対象をKDV Issue #78に限定する。

## 完了条件

- [x] merge commitとsquash mergeを統合済みと判定し、異なるtreeの未統合branchを保持する。
- [x] 通常merge / squash merge / 未統合treeの実Git fixtureを追加する。
- [x] `just check` とrelease governance検査を通す。
- [x] Draft PR #79でP2を修正し、唯一のレビューthreadへ返信してresolve。Ready化後、3 OS CIとpreflightが成功し、2026-12-05にmasterへマージ。Issue #78はClose済み。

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
- [PR #79](https://github.com/yukiyukiyukihiro/katana-document-viewer/pull/79) のマージコミットは `b2a5d7a8e27f528444efbad1ff9dacec866d4b25`。
- [Codexレビュー指摘への返信](https://github.com/yukiyukiyukihiro/katana-document-viewer/pull/79#discussion_r4807332796)。レビューthreadは1件中1件解決済み。
- [Issue #78](https://github.com/yukiyukiyukihiro/katana-document-viewer/issues/78) はClose済み。リモートの `release/v0.5.14` は保持。
