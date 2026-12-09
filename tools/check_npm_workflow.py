"""Gate check of the npm release workflow (standard library only).

Usage:
  python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
  python3 -I tools/check_npm_workflow.py --self-test

The check reads one workflow file and fails, with the file and line, when:
  - a step runs `npm publish` without `--dry-run` in a job that can run on workflow_dispatch
    (the job must be guarded by `github.ref_type == 'tag'`);
  - the job that publishes has no `environment: npm`;
  - the tag pattern under `on: push: tags:` is not `npm-v*`;
  - workflow_dispatch is not a trigger, or no manual dry run `npm publish --dry-run` exists;
  - the tag/version check (npm-v + the package.json version) is missing;
  - an action is not pinned by a 40-character commit sha.

The check never calls the network. --self-test runs one case per failure and one good file.
"""

from __future__ import annotations

import pathlib
import re
import sys

GOOD = """\
name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag matches the package version
        if: github.ref_type == 'tag'
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          if [ "${GITHUB_REF_NAME}" != "npm-v${v}" ]; then exit 1; fi
      - name: Dry run
        if: github.ref_type != 'tag'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag matches the package version
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          if [ "${GITHUB_REF_NAME}" != "npm-v${v}" ]; then exit 1; fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)@([^\s#]+)")
SHA = re.compile(r"^[0-9a-f]{40}$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_LIST = re.compile(r"^\s*tags:\s*\[\s*'npm-v\*'\s*\]\s*$")
TAG_LINE = re.compile(r"^\s*tags:\s*\[")
JOB_KEY = re.compile(r"^  [A-Za-z][\w-]*:\s*$")
DISPATCH = re.compile(r"^  workflow_dispatch:\s*$")
ENV_NPM = re.compile(r"^    environment:\s*npm\s*$")
# A job-level guard that only lets a tag run through (no `||`, no manual-run branch).
TAG_GUARD = re.compile(
    r"^    if:\s*github\.ref_type == 'tag'"
    r"( && startsWith\(github\.ref_name, 'npm-v'\))?\s*$"
)

TAG_RULE = "tag pattern is not npm-v* (tags must be ['npm-v*'])"
TAG_MISSING_RULE = "tag pattern is not npm-v* (no tags list under on: push:)"
DISPATCH_RULE = "workflow_dispatch trigger is missing"
DRY_RUN_RULE = "no manual dry run: npm publish --dry-run is missing"
VERSION_RULE = "tag/version check is missing (the tag must be npm-v plus the package.json version)"
ENV_RULE = "the publish has no environment: npm (job {job})"
DRY_RULE = (
    "npm publish without --dry-run can run on workflow_dispatch "
    "(job {job} needs if: github.ref_type == 'tag')"
)
PIN_RULE = "action {name} is not pinned by a 40-character commit sha"


def job_blocks(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return {job name: (first line index, last line index exclusive)} under jobs:."""
    if "jobs:" not in lines:
        return {}
    first = lines.index("jobs:") + 1
    starts = [i for i in range(first, len(lines)) if JOB_KEY.match(lines[i])]
    ends = [*starts[1:], len(lines)]
    return {lines[s].strip().rstrip(":"): (s, e) for s, e in zip(starts, ends, strict=True)}


def tag_findings(lines: list[str]) -> list[tuple[int, str]]:
    """Check the tag pattern under on: push: tags:."""
    for number, line in enumerate(lines, 1):
        if TAG_LINE.match(line):
            return [] if TAG_LIST.match(line) else [(number, TAG_RULE)]
    return [(1, TAG_MISSING_RULE)]


def dispatch_findings(lines: list[str]) -> list[tuple[int, str]]:
    """Check that workflow_dispatch is a trigger."""
    if any(DISPATCH.match(line) for line in lines):
        return []
    return [(1, DISPATCH_RULE)]


def publish_line_findings(job: str, start: int, body: list[str]) -> list[tuple[int, str]]:
    """Check one npm publish line inside a job."""
    guarded = any(TAG_GUARD.match(line) for line in body)
    has_environment = any(ENV_NPM.match(line) for line in body)
    found: list[tuple[int, str]] = []
    for offset, line in enumerate(body):
        if not PUBLISH.search(line) or "--dry-run" in line:
            continue
        number = start + offset + 1
        if not guarded:
            found.append((number, DRY_RULE.format(job=job)))
        if not has_environment:
            found.append((number, ENV_RULE.format(job=job)))
    return found


def publish_findings(lines: list[str]) -> list[tuple[int, str]]:
    """Check every npm publish line and the manual dry run."""
    found: list[tuple[int, str]] = []
    for job, (start, end) in job_blocks(lines).items():
        found.extend(publish_line_findings(job, start, lines[start:end]))
    if not any(PUBLISH.search(line) and "--dry-run" in line for line in lines):
        found.append((1, DRY_RUN_RULE))
    return found


def version_findings(lines: list[str]) -> list[tuple[int, str]]:
    """Check the tag/version check against wasm/js/package.json."""
    has_tag = any("npm-v${v}" in line for line in lines)
    has_package = any("wasm/js/package.json" in line for line in lines)
    if has_tag and has_package:
        return []
    return [(1, VERSION_RULE)]


def pin_rule(line: str) -> str | None:
    """Return the rule text when one uses: line is not pinned by a full sha."""
    match = USES.match(line)
    if match is None or SHA.match(match.group(2)):
        return None
    return PIN_RULE.format(name=match.group(1))


def pin_findings(lines: list[str]) -> list[tuple[int, str]]:
    """Check that every action is pinned by a 40-character commit sha."""
    return [(n, rule) for n, line in enumerate(lines, 1) if (rule := pin_rule(line))]


def problems(name: str, text: str) -> list[str]:
    """Return a list of 'name:line: rule' strings for one workflow text."""
    lines = text.splitlines()
    found = (
        tag_findings(lines)
        + dispatch_findings(lines)
        + publish_findings(lines)
        + version_findings(lines)
        + pin_findings(lines)
    )
    return [f"{name}:{number}: {rule}" for number, rule in found]


def replaced(text: str, old: str, new: str) -> str:
    """Return text with old replaced by new, and fail if old is not present."""
    if old not in text:
        msg = f"self-test text not found: {old!r}"
        raise ValueError(msg)
    return text.replace(old, new)


def self_test() -> int:
    """Run one bad case per rule and one good file. Return 0 on success."""
    cases = {
        "dispatch publish": (
            replaced(
                GOOD,
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                "    if: github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'\n",
            ),
            "npm publish without --dry-run can run on workflow_dispatch",
        ),
        "no environment": (
            replaced(GOOD, "    environment: npm\n", ""),
            "no environment: npm",
        ),
        "tag pattern": (
            replaced(GOOD, "tags: ['npm-v*']", "tags: ['v*']"),
            "tag pattern is not npm-v*",
        ),
        "no tag check": (
            replaced(replaced(GOOD, "npm-v${v}", "x"), "wasm/js/package.json", "p"),
            "tag/version check is missing",
        ),
        "unpinned action": (
            replaced(GOOD, "11bd71901bbe5b1630ceea73d27597364c9af683", "v4"),
            "not pinned by a 40-character commit sha",
        ),
    }
    status = 0
    for label, (text, rule) in cases.items():
        found = problems("self-test", text)
        if not any(rule in item for item in found):
            print(f"self-test: case '{label}' was not refused (found: {found})", file=sys.stderr)
            status = 1
    good = problems("self-test-good", GOOD)
    if good:
        print("self-test: the good file was refused: " + "; ".join(good), file=sys.stderr)
        status = 1
    if status == 0:
        print("self-test ok")
    return status


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named in argv."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[0])
    found = problems(str(path), path.read_text(encoding="utf-8"))
    for item in found:
        print(item, file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
