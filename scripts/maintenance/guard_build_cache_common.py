"""Check Cargo output capacity without deleting potentially active builds."""

MAX_BYTES = 40 * 1024**3
BUILD_COMMANDS = {"bench", "build", "check", "clippy", "doc", "install", "llvm-cov", "package", "publish", "run", "semver-checks", "test"}
VALUE_OPTIONS = {"--config", "--manifest-path", "--target-dir", "--color", "-C", "-Z"}
FLAG_OPTIONS = {"--locked", "--offline", "--frozen"}
SOURCE_TEMPLATES = ("{workspace-root}", "{workspace-path-hash}")
