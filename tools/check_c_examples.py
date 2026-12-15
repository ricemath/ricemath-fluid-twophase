"""Extract each C example block of docs/c-api.md and the text block after it.

Run: python3 -I tools/check_c_examples.py <output dir>
Each function section has a "c" block and a "text" block. The script wraps the "c" block in a
main function that first makes `phases` with phases_new. It writes <n>.c and <n>.want for each
section into the output directory. The gate then builds each .c file with cc, runs it and
compares the output with the .want file.
"""

import pathlib
import re
import sys

PRE = """#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include "ricemath_fluidtwophase.h"
int main(void) {
    rm_fluidtwophase_phases phases;
    if (rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &phases, NULL) != 0) {
        return 2;
    }
    (void)phases;
"""


def unindent(block: str) -> str:
    """Remove the two spaces that indent a block in the page."""
    return re.sub(r"(?m)^  ", "", block)


def main() -> int:
    """Write the example files and return the exit status."""
    out = pathlib.Path(sys.argv[1])
    text = pathlib.Path("docs/c-api.md").read_text(encoding="utf-8")
    body = text.split("\n## Functions", 1)[1].split("\n## Errors", 1)[0]
    count = 0
    for sec in re.split(r"^### ", body, flags=re.MULTILINE)[1:]:
        name = sec.split("`")[1]
        ex = sec.split("**Example:**", 1)
        if len(ex) < 2:
            print(f"check_c_examples: {name}: no example")
            return 1
        m = re.search(r"```c\n(.*?)```\s*```text\n(.*?)```", ex[1], re.DOTALL)
        if not m:
            print(f"check_c_examples: {name}: no c block followed by a text block")
            return 1
        out.joinpath(f"{count}.c").write_text(
            PRE + unindent(m.group(1)) + "    return 0;\n}\n", encoding="utf-8"
        )
        out.joinpath(f"{count}.want").write_text(unindent(m.group(2)), encoding="utf-8")
        count += 1
    print(f"check_c_examples: extracted {count} examples")
    return 0


sys.exit(main())
