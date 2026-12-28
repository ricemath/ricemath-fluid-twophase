"""Check that the first vb example of the page is the example project file.

It also writes the output block of that example to a file.
"""
import pathlib
import re
import sys


def main(page: str, source: str, expected_out: str) -> int:
    """Return 0 when the page example is the source file, else 1; write the output block."""
    text = pathlib.Path(page).read_text(encoding="utf-8")
    code = re.search(r"```vb\n(.*?)```\s*\nOutput:\s*\n\s*```\n(.*?)```", text, re.DOTALL)
    if code is None:
        print("check_example: no vb example with an output block on the page")
        return 1
    if code.group(1).strip() != pathlib.Path(source).read_text(encoding="utf-8").strip():
        print("check_example: the example on the page is not the file " + source)
        return 1
    pathlib.Path(expected_out).write_text(code.group(2), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:4]))
