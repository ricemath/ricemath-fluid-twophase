"""Gate check of GitHub Actions pins (standard library only): python3 -I tools/check_action_pins.py.

Every `uses: owner/repo@ref` line in .github/workflows/*.yml and .github/actions/*/action.yml
must pin a sha that is 40 lowercase hex characters when the ref looks like a sha (all hex,
at least 7 characters). The known-bad pin pypa/gh-action-pypi-publish@aef6c9b6... does not
exist upstream and is refused. The check never calls the network.

--self-test runs three cases: the bad pin, a short sha, and a correct file.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BAD_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)@([^\s#]+)")
HEX = re.compile(r"^[0-9a-f]+$")
SHA = re.compile(r"^[0-9a-f]{40}$")


def problems(name: str, text: str) -> list[str]:
    """Return a list of 'name:line: message' strings for one file's text."""
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        action, ref = match.group(1), match.group(2)
        if action + "@" + ref == BAD_PIN:
            found.append(f"{name}:{number}: {BAD_PIN} does not exist upstream; "
                         "pin pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086")
        elif HEX.match(ref) and len(ref) >= 7 and not SHA.match(ref):
            found.append(f"{name}:{number}: sha {ref} is not 40 lowercase hex characters")
    return found


def workflow_files(root: pathlib.Path) -> list[pathlib.Path]:
    """Return the workflow and composite action files of the repository."""
    files = sorted((root / ".github" / "workflows").glob("*.yml"))
    files += sorted((root / ".github").glob("actions/*/action.yml"))
    return files


def self_test() -> int:
    """Run the three self-test cases and return the exit status."""
    bad = "jobs:\n  p:\n    steps:\n      - uses: " + BAD_PIN + " # v1.14.3\n"
    short = "jobs:\n  p:\n    steps:\n      - uses: actions/checkout@deadbee\n"
    good = ("jobs:\n  p:\n    steps:\n"
            "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
            " # v1.14.3\n"
            "      - uses: actions/checkout@v4\n")
    checks = [
        ("bad pin", problems("bad.yml", bad), True),
        ("short sha", problems("short.yml", short), True),
        ("correct file", problems("good.yml", good), False),
    ]
    failed = [label for label, found, want in checks if bool(found) != want]
    if failed:
        print("check_action_pins: self-test failed: " + ", ".join(failed), file=sys.stderr)
        return 1
    print("check_action_pins: self-test ok")
    return 0


def main() -> int:
    """Check every workflow file and return the exit status."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    found = []
    for path in workflow_files(ROOT):
        found += problems(path.relative_to(ROOT).as_posix(), path.read_text(encoding="utf-8"))
    for line in found:
        print("check_action_pins: " + line, file=sys.stderr)
    if found:
        return 1
    print("check_action_pins: all action pins are full shas")
    return 0


if __name__ == "__main__":
    sys.exit(main())
