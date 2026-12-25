## ADDED Requirements

### Requirement: Identify persistent cache I/O operations

KDV SHALL distinguish worker verification, cache directory checks, artifact reads and writes through a typed public accessor without exposing paths or document names. It SHALL preserve the I/O error kind.

#### Scenario: Missing worker and missing cache root

- **WHEN** a host opens a PPTX with a missing worker or reopens it after moving a populated cache root
- **THEN** both errors report NotFound and identify the worker check and directory check respectively

#### Scenario: Artifact access fails after locking

- **WHEN** an artifact cannot be read or written in a validated cache
- **THEN** the reported operation distinguishes reads from writes

#### Scenario: Normal and rejected opens

- **WHEN** an entry is absent, a worker fails or the root is replaced
- **THEN** a miss triggers conversion, worker failures remain worker errors and a replaced root remains unsafe

### Requirement: Reopen after cancellation

KDV SHALL allow a fresh open on the same cache immediately after cancelling a PPTX conversion.

#### Scenario: Cancel a live worker

- **WHEN** the host cancels the initial conversion after observing the worker and reopens with a fresh token
- **THEN** the original request reports cancellation, the reopened session supplies a frame and the conversion can be reused

### Requirement: Verify the KDV rendering boundary

KDV SHALL verify its normal dependency on the locked registry runtime and exercise public math rendering without reading the runtime's implementation files.

#### Scenario: Runtime packaging changes

- **WHEN** the runtime changes its internal file layout while preserving its public interface
- **THEN** the local and registry consumer checks still validate KDV linkage and SVG output

#### Scenario: Runtime dependency missing

- **WHEN** the runtime is present only as a build or development dependency
- **THEN** the dependency check fails

#### Scenario: Inline math export

- **WHEN** the operator, a variable or the exponent changes in an inline expression
- **THEN** KDV preserves the original expression and its rasterized export reflects each change regardless of how the renderer structures child elements
