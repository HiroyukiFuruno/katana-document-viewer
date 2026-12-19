#!/usr/bin/env python3
"""Conservative documentation-only validation for CI and Git hooks."""
import os
import re
import subprocess
import sys

if __package__:
    from .docs_gate_markdown import check_markdown, history_docs, inspect
else:
    sys.path.insert(0, os.path.dirname(__file__))
    from docs_gate_markdown import check_markdown, history_docs, inspect


ZERO = re.compile(r"^0+$")
JOBS = re.compile(r"^[1-9][0-9]*$")


def git(*args):
    return subprocess.check_output(["git", *args], stderr=subprocess.DEVNULL)


def hook_full(command):
    # Git hook の作業先を一時リポジトリへ持ち込まない。解除後も同じ checkout で検査する。
    local = set(git("rev-parse", "--local-env-vars").decode().splitlines())
    environment = {name: value for name, value in os.environ.items() if name not in local}
    expected = git("rev-parse", "--absolute-git-dir").strip()
    actual = subprocess.check_output(["git", "rev-parse", "--absolute-git-dir"], env=environment).strip()
    if expected != actual:
        raise ValueError("Hook and validation checkouts differ")
    if command[-1] == "check" and os.name == "posix" and "CI" not in os.environ:
        owner = os.path.join(os.path.dirname(__file__), "maintenance", "rust-verify.py")
        command = [sys.executable, owner, "--jobs", command[1].split("=", 1)[1], "check"]
    return subprocess.call(command, env=environment)


def validation_jobs():
    value = os.environ.get("JOBS", "2")
    if not JOBS.fullmatch(value):
        raise ValueError("JOBS must be a positive decimal integer")
    return value


def full_push(updates):
    try:
        head = git("rev-parse", "HEAD").decode().strip()
        if git("status", "--porcelain"):
            raise ValueError("Full validation requires a clean checkout")
        for update in updates:
            fields = update.split()
            if len(fields) != 4 or ZERO.fullmatch(fields[1]):
                raise ValueError("Full validation requires a buildable incoming tip")
            tip = git("rev-parse", "--verify", f"{fields[1]}^{{commit}}").decode().strip()
            if tip != head:
                raise ValueError("Full validation requires pushing only the checked-out HEAD")
    except (ValueError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        return 1
    try:
        jobs = validation_jobs()
    except ValueError as error:
        print(error, file=sys.stderr)
        return 1
    result = hook_full(["just", f"JOBS={jobs}", "check"])
    if result:
        return result
    if git("rev-parse", "HEAD").decode().strip() != head or git("status", "--porcelain"):
        print("Full validation changed the checkout", file=sys.stderr)
        return 1
    return 0


def branch_is_release(ref):
    return not ref.startswith("refs/heads/") or ref.startswith("refs/heads/release/")


def run_commit():
    try:
        ref = git("symbolic-ref", "HEAD").decode().strip()
        tip = git("write-tree").decode().strip()
        base = git("rev-parse", "HEAD").decode().strip()
        paths = None if branch_is_release(ref) else inspect(base, tip)
    except (ValueError, subprocess.CalledProcessError):
        paths = None
    if paths is None:
        return hook_full(["just", "fmt"])
    for path in paths:
        check_markdown(path, tip)
    print("Documentation staged content validated.")
    return 0


def push_docs(remote, updates):
    if not updates:
        return None
    validated = []
    for update in updates:
        fields = update.split()
        if len(fields) != 4:
            return None
        local, tip, target, base = fields
        if branch_is_release(local) or branch_is_release(target) or ZERO.fullmatch(tip):
            return None
        if ZERO.fullmatch(base):
            try:
                default = git("ls-remote", "--symref", remote, "HEAD").decode().splitlines()
                if len(default) != 2 or not default[0].startswith("ref: refs/heads/"):
                    return None
                base = default[1].split()[0]
                git("merge-base", "--is-ancestor", base, tip)
            except (IndexError, ValueError, subprocess.CalledProcessError):
                return None
        try:
            git("merge-base", "--is-ancestor", base, tip)
        except subprocess.CalledProcessError:
            return None
        paths = history_docs(base, tip)
        if paths is None:
            return None
        validated.extend((path, tip) for path in paths)
    return validated


def main():
    mode = sys.argv[1]
    if mode == "commit":
        return run_commit()
    if mode == "push":
        updates = sys.stdin.read().splitlines()
        validated = push_docs(sys.argv[2], updates)
        if validated is None:
            return full_push(updates)
        for path, tip in validated:
            check_markdown(path, tip)
        print("Documentation pushed refs validated.")
        return 0
    if mode == "ci":
        base, tip, ref = sys.argv[2:5]
        paths = None if branch_is_release(ref) else history_docs(base, tip)
        if paths is None:
            print("Full validation required.")
            return 0
        for path in paths:
            check_markdown(path, tip)
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            output.write("docs_only=true\n")
        print("Documentation change scope and content verified.")
        return 0
    raise ValueError(f"unknown mode: {mode}")


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, UnicodeError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
