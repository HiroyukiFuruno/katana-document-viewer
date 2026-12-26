# Verify VERSION follows the published release line
release-target-check:
    bash scripts/release/verify-version.sh "{{VERSION}}"
    python3 scripts/release/verify-release-target.py --target-version "{{TAG}}" --repo "{{RELEASE_REPO}}"
    python3 scripts/release/verify-openspec-release-target.py --target-version "{{TAG}}"

# Verify package metadata and dry-run the crates.io publish target.
release-dod-check:
    python3 scripts/release/acceptance_provenance_contract.py verify --receipt "{{STORYBOOK_PROVENANCE_RECEIPT}}"
    python3 scripts/release/assert-viewer-recovery-dod.py --self-test
    python3 -m unittest discover -s scripts/release -p test_acceptance_visual_metric.py
    python3 scripts/release/assert-viewer-recovery-dod.py

# ビルド前に公開契約と回帰の対応漏れを検出し、CIだけで発覚する手戻りを防ぐ。
release-contract-source-check:
    python3 -m unittest discover -s scripts/release -p test_release_acceptance_evidence.py
    python3 -m unittest discover -s scripts/release -p test_focused_workflow.py
    python3 -m unittest discover -s scripts/release -p test_dod_cli_runner.py
    python3 -m unittest discover -s scripts/release -p test_dod_source_graph.py
    python3 scripts/release/dod_source_graph.py > /dev/null
    python3 -m unittest discover -s scripts/release -p test_release_contract_source_graph.py
    python3 -m unittest discover -s scripts/release -p test_release_contract_boundary_sources.py
    python3 scripts/release/release_contract_source_graph.py > /dev/null
    python3 scripts/release/verify-release-contract.py --self-test
    python3 scripts/release/verify-release-contract.py --target-version "{{TAG}}"

# Verify the active OpenSpec release contract before packaging or publishing.
release-contract-check: release-contract-source-check
    python3 scripts/release/verify-registry-consumer-link.py --self-test
    python3 scripts/feasibility/verify-multi-format-scorecard.py --require-approved
    {{CARGO}} test -p katana-document-viewer --test browser_session_adapter_contract --locked -- --test-threads=1
    {{RTK_CMD}}bash scripts/storybook-kuc-smoke.sh

# Reject accidental breaking public-API changes against the latest registry release.
semver-check:
    CARGO_BUILD_JOBS=1 {{CARGO}} semver-checks check-release -p katana-document-viewer

# Verify package metadata and dry-run the crates.io publish target.
# `check`と`coverage`は各々V8 link済みworkspaceをbuildするため、release runnerで
# 両targetを同時にlinkしないよう、実行時点を分離する。
release-verify: release-contract-check semver-check
    # 直前の契約検査と同じ出力を使い、後続の profile 単位の回収に委ねる。
    KDV_RELEASE_VERIFICATION=1 just check
    {{CARGO}} clean --profile dev
    {{CARGO}} clean --profile release
    {{RTK_CMD}}just coverage
    {{VERIFICATION_STATE}} admit --require check --require coverage
    {{CARGO}} clean --target-dir target/llvm-cov-target
    bash scripts/release/verify-version.sh "{{VERSION}}"
    {{CARGO}} package -p katana-document-viewer --locked --allow-dirty
    {{CARGO}} publish -p katana-document-viewer --dry-run --locked --allow-dirty

# Verify release branch readiness before merging
release-check: release-target-check release-dod-check release-verify
    bash scripts/release/assert-crates-not-published.sh "{{VERSION}}"

# Publish the verified release to crates.io.
release-publish: release-check
    bash scripts/release/publish-crates.sh "{{VERSION}}"

# Install an Issue-linked pre-push dispatcher while preserving an executable existing hook.
install-governance-hook:
    bash scripts/release/install-governance-hook.sh

# Validate the Issue and post-release cleanup governance tools without mutating Git state.
release-governance-check:
    python3 -B scripts/release/test-git-fixture-environment.py
    python3 -m unittest discover -s scripts/release -p test_acceptance_provenance.py
    python3 -m unittest discover -s scripts/release -p test_acceptance_provenance_contract.py
    python3 -m unittest discover -s scripts/release -p test_stage_acceptance_binaries.py
    python3 scripts/release/verify-issue-governance.py --self-test
    python3 scripts/release/post-release-cleanup.py --self-test

# Sweep old build artifacts locally
sweep:
    @{{RTK_CMD}}{{CARGO}} sweep --time 7

# Remove build artifacts
clean:
    rm -rf target

# Update dependency crates safely
update-safe:
    {{RTK_CMD}}cargo update

# Upgrade all dependency crates and refresh the lockfile
update:
    {{RTK_CMD}}cargo upgrade -i --recursive false
    {{RTK_CMD}}cargo update

# List outdated dependency crates
outdated:
    @cp Cargo.toml Cargo.toml.bak
    @sed -e '/^\[patch\.crates-io\]/,$d' Cargo.toml.bak > Cargo.toml
    @{{RTK_CMD}}cargo outdated --workspace || (mv Cargo.toml.bak Cargo.toml && exit 1)
    @mv Cargo.toml.bak Cargo.toml

[private]
ensure-kal:
    @if [[ "{{KAL}}" == */* ]]; then \
        test -x "{{KAL}}" && [[ "$("{{KAL}}" version)" == "kal {{KAL_VERSION}}" ]] && exit 0; \
      elif command -v "{{KAL}}" >/dev/null 2>&1 && [[ "$("{{KAL}}" version)" == "kal {{KAL_VERSION}}" ]]; then \
        exit 0; \
      fi; \
      {{CARGO}} install katana-ast-lint --version "={{KAL_VERSION}}" --locked --force --root "{{KAL_ROOT}}"
