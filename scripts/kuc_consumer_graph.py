"""Check the dependency graph that Cargo resolved for both KDV consumers."""

import json
import sys

CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
CONSUMERS = ("katana-document-viewer", "kdv-storybook")


def consumer_tree(metadata, version):
    packages = {package["id"]: package for package in metadata["packages"]}
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    roots = [package for package in packages.values() if package["name"] == "katana-ui-core"]
    if len(roots) != 1 or roots[0]["source"] != CRATES_IO or roots[0]["version"] != version:
        raise ValueError(f"expected one registry katana-ui-core v{version}")
    root = roots[0]["id"]
    if "raster-host" not in nodes[root]["features"]:
        raise ValueError("katana-ui-core raster-host feature is missing")
    for consumer in CONSUMERS:
        members = [key for key in metadata["workspace_members"] if packages[key]["name"] == consumer]
        if len(members) != 1 or not any(
            dep["pkg"] == root and any(edge["kind"] is None for edge in dep["dep_kinds"])
            for dep in nodes[members[0]]["deps"]
        ):
            raise ValueError(f"{consumer} must use the registry katana-ui-core as a normal dependency")
    pending = [root]
    visited = set()
    while pending:
        current = pending.pop()
        if current not in visited:
            visited.add(current)
            package = packages[current]
            yield f'{package["name"]} v{package["version"]}'
            pending.extend(dep["pkg"] for dep in nodes[current]["deps"])


if __name__ == "__main__":
    try:
        for entry in consumer_tree(json.load(sys.stdin), sys.argv[1]):
            print(entry)
    except (KeyError, ValueError) as error:
        sys.exit(f"document-surface-boundary-check: {error}")
