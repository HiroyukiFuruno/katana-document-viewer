## ADDED Requirements

### Requirement: Workspace implementation boundaries
The workspace SHALL enforce at most 200 lines per implementation file including tests and verification scripts and SHALL apply KAL 0.7.0 file-length, nesting-depth and silent-fallback checks to Rust sources including tests alongside the KDV boundary checks.

#### Scenario: Reject a violation outside the current diff
- **WHEN** an implementation or test file in the workspace exceeds 200 lines
- **THEN** the shared local and CI quality gate fails and identifies the file

#### Scenario: Reject hidden failure and excessive nesting
- **WHEN** an input contains a discarded error or nesting deeper than three levels
- **THEN** the KAL diagnostics include the offending location and the gate fails

### Requirement: Stable verification interfaces
KDV SHALL preserve rendering and cache identity contracts, workflow entry points, regression coverage, and provenance through internal module changes and dependency upgrades.

#### Scenario: Distinguish original evidence from retries
- **WHEN** a successful screenshot retry follows an untraced failure
- **THEN** its file operations cannot establish the cause of the original failure

#### Scenario: Preserve existing validation
- **WHEN** a validation command invokes reorganized modules
- **THEN** its input selection, assertion thresholds, exit status and required output paths are preserved

### Requirement: Local verification output ownership
Local development checks SHALL share compatible Cargo outputs for one verification and reclaim only owned artifacts once all borrowers finish. Explicit output settings, CI, coverage, release artifacts and persistent evidence SHALL retain their own lifetimes.

#### Scenario: Reuse and final cleanup
- **WHEN** a test and a helper run in one managed batch
- **THEN** both use the same target and build directory and eligible outputs are removed after the final consumer exits

#### Scenario: Interrupted or borrowed output
- **WHEN** a borrower is active, output identity has changed or usage cannot be determined
- **THEN** no cleanup removes that output and a subsequent safe recovery preserves evidence

#### Scenario: Compare costs
- **WHEN** the same two entry points run twice with separate and shared output
- **THEN** measured storage, matching bytes, elapsed times and remaining output are compared only for matching inputs and successful commands
