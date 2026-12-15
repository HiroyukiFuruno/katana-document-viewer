#!/bin/sh
# 自作・path・Git 依存を共有せず、registry のライブラリだけを再利用する。
if [ -z "${WORKSPACE_REGISTRY_SRC-}" ] || [ -z "${WORKSPACE_SCCACHE-}" ] || [ -z "${SCCACHE_DIR-}" ]; then
    exec "$@"
fi
case "${CARGO_MANIFEST_DIR-}" in
    "$WORKSPACE_REGISTRY_SRC"/*/*) ;;
    *) exec "$@" ;;
esac
if [ -n "${CARGO_PRIMARY_PACKAGE-}" ]; then
    exec "$@"
fi
case "${CARGO_PKG_NAME-}" in
    katana-*|kdv-*) exec "$@" ;;
esac
previous=
library=no
for arg do
    case "$arg" in
        incremental=*|-Cincremental=*|*instrument-coverage*) exec "$@" ;;
        --crate-type=lib|--crate-type=rlib) library=yes ;;
    esac
    case "$previous:$arg" in
        --crate-type:lib|--crate-type:rlib) library=yes ;;
    esac
    previous=$arg
done
if [ "$library" = yes ]; then
    unset CARGO_LLVM_COV_TARGET_DIR CARGO_LLVM_COV_BUILD_DIR
    export TMPDIR="${SCCACHE_DIR%/*}"
    exec "$WORKSPACE_SCCACHE" "$@"
fi
exec "$@"
