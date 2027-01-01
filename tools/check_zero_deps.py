#!/usr/bin/env python3
"""The zero-dependency law, in a script that CI runs.

The law: the L1 core has **no runtime dependencies**. A crate may name
another crate only when

* it is a path dependency inside this workspace, and
* it is a normal or build dependency, or
* it is a dev-dependency and it is on the allow list.

The allow list holds the differential oracles: crates the fleet published,
which the tests compare this workspace's arithmetic against. An oracle is a
test instrument, never a runtime dependency.

Exit code 0 means the law holds. Exit code 1 means it does not, and the
script says which dependency broke it.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Crates that may appear as a dev-dependency, because a test compares this
# workspace against them.
ALLOWED_DEV_DEPENDENCIES = {
    "qthe": "the quorum oracle: the differential check against qthe 2.0.0",
}


def main() -> int:
    result = subprocess.run(
        ["cargo", "metadata", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        print("RESULT error=cargo_metadata_failed")
        print(result.stderr)
        return 1

    metadata = json.loads(result.stdout)
    by_id = {package["id"]: package for package in metadata["packages"]}
    workspace = list(metadata["workspace_members"])
    nodes = {node["id"]: node for node in metadata.get("resolve", {}).get("nodes", [])}
    problems: list[str] = []

    # The law, checked on the workspace's own manifests.
    for member_id in workspace:
        member = by_id[member_id]
        for dependency in member["dependencies"]:
            name = dependency["name"]
            kind = dependency["kind"]
            if kind == "dev":
                if name not in ALLOWED_DEV_DEPENDENCIES:
                    problems.append(
                        f"{member['name']} has the dev-dependency {name}, "
                        "which is not on the allow list"
                    )
                continue
            if dependency.get("source") is not None:
                problems.append(
                    f"{member['name']} has the {kind} dependency {name} from "
                    f"{dependency['source']}; runtime dependencies are not allowed"
                )
                continue
            path = dependency.get("path")
            if path is None:
                problems.append(
                    f"{member['name']} has the {kind} dependency {name} "
                    "with no path and no source"
                )
                continue
            resolved = (Path(member["manifest_path"]).parent / path).resolve()
            if not resolved.is_relative_to(ROOT):
                problems.append(
                    f"{member['name']} points at {resolved}, which is outside the workspace"
                )

    # Everything the workspace pulls in has to be inside the workspace or
    # on the allow list.
    seen: set[str] = set()
    stack = list(workspace)
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dependency in nodes.get(current, {}).get("dependencies", []):
            stack.append(dependency)
    for package_id in sorted(seen):
        package = by_id.get(package_id)
        if package is None:
            continue
        source = package.get("source")
        if source is None:
            continue
        if package["name"] in ALLOWED_DEV_DEPENDENCIES:
            continue
        problems.append(
            f"the workspace pulls in the external package {package['name']} "
            f"from {source}, which is not on the allow list"
        )

    if problems:
        for problem in problems:
            print(f"RESULT error=zero_dependency_violation detail={problem}")
        return 1

    print("RESULT ok=zero_dependencies")
    print(f"RESULT detail=workspace_members count={len(workspace)}")
    print(f"RESULT detail=dev_oracles allowed={sorted(ALLOWED_DEV_DEPENDENCIES)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
