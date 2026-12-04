# Issue #78 follow-up

最新指示: 2026-12-05。対象をKDV Issue #78に限定する。

## 完了条件

- [x] merge commitとsquash mergeを統合済みと判定し、異なるtreeの未統合branchを保持する。
- [x] 通常merge / squash merge / 未統合treeの実Git fixtureを追加する。
- [x] `just check` とrelease governance検査を通す。
- [ ] Draft PR review、指摘対応、P0/P1ゼロ、Ready化、required checks、merge、Issue closeを完了する。

## 制約

- このIssueの対応を理由にremote release branchを削除しない。
- `master`を直接編集しない。stash・新worktreeを作らない。
- commit/pushはユーザーの明示指示なしに行わない。

## 証跡

- `scripts/release/post-release-cleanup.py`: 祖先判定に失敗した場合、`origin/<default>`とのtree一致を確認してsquash/rebase統合を認識する。
- self-testは通常merge、squash merge、treeが異なる未統合branchを一時Git fixtureで検査する。
- `/opt/homebrew/bin/just check`: 成功。
- `/opt/homebrew/bin/just release-governance-check`: 成功。最終helper変更後に直接self-test、`cargo fmt --all -- --check`、`git diff --check`も成功。
- v0.5.14 remote release branchは存在を確認し、この作業中に削除していない。
- 現在の差分はこのIssueのcleanup script一件のみ。PR・公開は未着手。
