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
# A job-level guard that only lets a tag run through (no `||`, no manual-run branch).
TAG_GUARD = re.compile(r"^    if:\s*github\.ref_type == 'tag'( && startsWith\(github\.ref_name, 'npm-v'\))?\s*$")


def job_blocks(lines):
    """Return {job name: (first line index, last line index exclusive)} under jobs:."""
    blocks = {}
    try:
        start_of_jobs = lines.index("jobs:")
    except ValueError:
        return blocks
    starts = [i for i in range(start_of_jobs + 1, len(lines))
              if re.match(r"^  [A-Za-z][\w-]*:\s*$", lines[i])]
    for position, start in enumerate(starts):
        end = starts[position + 1] if position + 1 < len(starts) else len(lines)
        blocks[lines[start].strip().rstrip(":")] = (start, end)
    return blocks


def problems(name, text):
    """Return a list of 'name:line: rule' strings for one workflow text."""
    found = []
    lines = text.splitlines()

    def fail(number, rule):
        found.append(f"{name}:{number}: {rule}")

    # Tag pattern and manual trigger.
    tags_line = 0
    for number, line in enumerate(lines, 1):
        if re.match(r"^\s*tags:\s*\[", line):
            tags_line = number
            if not re.match(r"^\s*tags:\s*\[\s*'npm-v\*'\s*\]\s*$", line):
                fail(number, "tag pattern is not npm-v* (tags must be ['npm-v*'])")
            break
    if not tags_line:
        fail(1, "tag pattern is not npm-v* (no tags list under on: push:)")
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in lines):
        fail(1, "workflow_dispatch trigger is missing")

    # Every publish must be guarded by the tag; a publish without --dry-run must not run on a manual run.
    blocks = job_blocks(lines)
    dry_run_seen = False
    for job, (start, end) in blocks.items():
        body = lines[start:end]
        guarded = any(TAG_GUARD.match(line) for line in body)
        has_environment = any(re.match(r"^    environment:\s*npm\s*$", line) for line in body)
        for offset, line in enumerate(body):
            if not PUBLISH.search(line):
                continue
            number = start + offset + 1
            if "--dry-run" in line:
                dry_run_seen = True
                continue
            if not guarded:
                fail(number, "npm publish without --dry-run can run on workflow_dispatch "
                             "(job %s needs if: github.ref_type == 'tag')" % job)
            if not has_environment:
                fail(number, "the publish has no environment: npm (job %s)" % job)
    if not dry_run_seen:
        fail(1, "no manual dry run: npm publish --dry-run is missing")

    # Tag/version check: the tag must be npm-v + the package.json version.
    if not any("npm-v${v}" in line for line in lines) or not any("wasm/js/package.json" in line for line in lines):
        fail(1, "tag/version check is missing (the tag must be npm-v plus the package.json version)")

    # Actions pinned by a full commit sha.
    for number, line in enumerate(lines, 1):
        match = USES.match(line)
        if match and not SHA.match(match.group(2)):
            fail(number, f"action {match.group(1)} is not pinned by a 40-character commit sha")
    return found


def self_test():
    """Run one bad case per rule and one good file. Return 0 on success."""
    cases = {
        "dispatch publish": (GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                                          "    if: github.event_name == 'workflow_dispatch' || github.ref_type == 'tag'\n"),
                             "npm publish without --dry-run can run on workflow_dispatch"),
        "no environment": (GOOD.replace("    environment: npm\n", ""), "no environment: npm"),
        "tag pattern": (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern is not npm-v*"),
        "no tag check": (GOOD.replace("npm-v${v}", "x").replace("wasm/js/package.json", "p"),
                         "tag/version check is missing"),
        "unpinned action": (GOOD.replace("11bd71901bbe5b1630ceea73d27597364c9af683", "v4"),
                            "not pinned by a 40-character commit sha"),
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


def main(argv):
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
