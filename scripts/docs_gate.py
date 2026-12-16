#!/usr/bin/env python3
"""Conservative documentation-only validation for CI and Git hooks."""
import os
import posixpath
import re
import subprocess
import tempfile
import shutil
import json
import sys
from urllib.parse import unquote, urlsplit

DOCS = frozenset({"README.md", "README.ja.md", "README.en.md", 'docs/current-preview-crop.md', 'docs/karui-postprocess-evaluation.md', 'docs/persistent-document-cache.md'})
ZERO = re.compile(r"^0+$")
OID = re.compile(r"^[0-9a-f]{40,64}$")
JOBS = re.compile(r"^[1-9][0-9]*$")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
HTML_LINK = re.compile(r"\b(?:href|src)\s*=\s*(['\"])(.*?)\1", re.IGNORECASE)
REFERENCE = re.compile(r"^ {0,3}\[[^\]]+\]:\s*(?:<([^>]+)>|(\S+))")


def git(*args):
    return subprocess.check_output(["git", *args], stderr=subprocess.DEVNULL)


def regular_docs(base, tip):
    """Return paths or None; malformed diff, deletion, rename or mode change is full."""
    if not base or not tip or ZERO.fullmatch(base) or ZERO.fullmatch(tip):
        return None
    if not OID.fullmatch(base) or not OID.fullmatch(tip):
        return None
    raw = git("diff", "--raw", "-z", "--no-renames", base, tip, "--")
    fields = raw.split(b"\0")
    if fields[-1] != b"" or len(fields) % 2 != 1 or not raw:
        return None
    paths = []
    for header, path in zip(fields[0:-1:2], fields[1:-1:2]):
        meta = header.decode("ascii").split()
        name = path.decode("utf-8")
        if len(meta) != 5 or name not in DOCS:
            return None
        old, new, _, _, action = meta
        if new != "100644" or (old, action) not in { (":100644", "M"), (":000000", "A") }:
            return None
        paths.append(name)
    return paths


def check_link(path, destination, tip):
    if destination.startswith("#"):
        return
    parts = urlsplit(destination)
    if parts.scheme in {"http", "https"}:
        if not parts.hostname or any(c.isspace() for c in destination):
            raise ValueError(f"{path}: invalid URL: {destination}")
        return
    if parts.scheme == "mailto" and parts.path:
        return
    if parts.scheme or parts.netloc or destination.startswith("/"):
        raise ValueError(f"{path}: unsupported link: {destination}")
    target = posixpath.normpath(posixpath.join(posixpath.dirname(path), unquote(parts.path)))
    if target == ".." or target.startswith("../"):
        raise ValueError(f"{path}: link escapes repository: {destination}")
    if target == ".":
        return
    try:
        git("cat-file", "-e", f"{tip}:{target}")
    except subprocess.CalledProcessError as error:
        raise ValueError(f"{path}: missing relative link target: {destination}") from error


def inline_destinations(line):
    """Extract balanced link destinations, including escaped and nested parentheses."""
    for marker in re.finditer(r"(?<!\\)\]\(", line):
        start = marker.end()
        depth = 1
        escaped = False
        angled = False
        for offset in range(start, len(line)):
            char = line[offset]
            if escaped:
                escaped = False
                continue
            if char == "\\":
                escaped = True
                continue
            if char == "<" and offset == start:
                angled = True
            if char == ">":
                angled = False
            if angled:
                continue
            if char == "(":
                depth += 1
            elif char == ")":
                depth -= 1
                if depth == 0:
                    break
        else:
            raise ValueError("incomplete Markdown link")
        value = line[start:offset].strip()
        if value.startswith("<"):
            if ">" not in value:
                raise ValueError("incomplete angle-bracket link")
            yield value[1:value.index(">")]
        elif value:
            yield re.sub(r"\\([()])", r"\1", value.split()[0])
        else:
            raise ValueError("empty Markdown link")


def markdown_lint(path, content):
    executable = shutil.which("markdownlint")
    if executable is None:
        raise ValueError("markdownlint is required (npm install -g markdownlint-cli@0.48.0)")
    # Syntax, link and reference rules only; avoid reformatting valid project prose.
    rules = {"default": False, "MD042": True, "MD047": True, "MD052": True, "MD053": True}
    with tempfile.TemporaryDirectory() as directory:
        config = os.path.join(directory, "markdownlint.json")
        with open(config, "w", encoding="utf-8") as stream:
            json.dump(rules, stream)
        result = subprocess.run([executable, "--config", config, "--stdin"], input=content.encode("utf-8"), capture_output=True)
        if result.returncode:
            raise ValueError(f"{path}: Markdown lint failed: {result.stderr.decode('utf-8', errors='replace')}")


def check_markdown(path, tip):
    content = git("show", f"{tip}:{path}").decode("utf-8")
    if not content.strip() or "\x00" in content or not content.endswith("\n"):
        raise ValueError(f"{path}: empty, binary or missing final newline")
    active = None
    for number, line in enumerate(content.splitlines(), 1):
        fence = FENCE.match(line)
        if fence:
            run, suffix = fence.groups()
            if active is None:
                active = run
            elif run[0] == active[0] and len(run) >= len(active) and not suffix.strip():
                active = None
            continue
        if active is not None:
            continue
        line = re.sub(r"`[^`]*`", "", line)
        try:
            for destination in inline_destinations(line):
                check_link(path, destination, tip)
        except ValueError as error:
            raise ValueError(f"{path}:{number}: {error}") from error
        for match in HTML_LINK.finditer(line):
            check_link(path, match.group(2), tip)
        match = REFERENCE.match(line)
        if match:
            check_link(path, match.group(1) or match.group(2), tip)
    if active is not None:
        raise ValueError(f"{path}: unclosed Markdown code fence")
    markdown_lint(path, content)


def inspect(base, tip):
    try:
        paths = regular_docs(base, tip)
    except (ValueError, UnicodeError, subprocess.CalledProcessError):
        return None
    return paths


def history_docs(base, tip):
    """Inspect every pushed commit, not just the endpoint; merges require full."""
    try:
        git("merge-base", "--is-ancestor", base, tip)
        rows = git("rev-list", "--parents", f"{base}..{tip}").decode().splitlines()
        if not rows:
            return None
        for row in rows:
            fields = row.split()
            if len(fields) != 2 or inspect(fields[1], fields[0]) is None:
                return None
        return inspect(base, tip)
    except (ValueError, UnicodeError, subprocess.CalledProcessError):
        return None


def hook_full(command):
    return subprocess.call(command)


def validation_jobs():
    value = os.environ.get("JOBS", "2")
    if not JOBS.fullmatch(value):
        raise ValueError("JOBS must be a positive decimal integer")
    return value


def full_push(updates):
    # The existing full hook tests the checkout, so do not let it authorize a
    # different incoming tip or dirty checkout. Deletions are not buildable.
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
            # A newly-created branch has no previous tip. Verify the current
            # remote default branch and require its exact SHA to be an ancestor.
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
