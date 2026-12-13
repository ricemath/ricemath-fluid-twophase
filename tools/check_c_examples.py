"""Run each C example block of docs/c-api.md and compare its output with the block after it.

Run: python3 -I tools/check_c_examples.py <header dir> <static library>
Each function section has a "c" block and a "text" block. The test wraps the "c" block in a
main function that first makes `phases` with phases_new, builds it with cc, runs it and
compares the output with the "text" block.
"""

import pathlib
import re
import subprocess
import sys
import tempfile

PRE = """#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include "ricemath_fluidtwophase.h"
int main(void) {
    rm_fluidtwophase_phases phases;
    if (rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &phases, NULL) != 0) { return 2; }
    (void)phases;
"""


def main() -> int:
    inc, lib = sys.argv[1], sys.argv[2]
    text = pathlib.Path("docs/c-api.md").read_text(encoding="utf-8")
    body = text.split("\n## Functions", 1)[1].split("\n## Errors", 1)[0]
    pairs = []
    for sec in re.split(r"^### ", body, flags=re.M)[1:]:
        name = sec.split("`")[1]
        ex = sec.split("**Example:**", 1)
        if len(ex) < 2:
            print(f"check_c_examples: {name}: no example")
            return 1
        m = re.search(r"```c\n(.*?)```\s*```text\n(.*?)```", ex[1], re.DOTALL)
        if not m:
            print(f"check_c_examples: {name}: no c block followed by a text block")
            return 1
        pairs.append((name, re.sub(r"(?m)^  ", "", m.group(1)), re.sub(r"(?m)^  ", "", m.group(2))))
    with tempfile.TemporaryDirectory() as tmp:
        for name, code, want in pairs:
            src = pathlib.Path(tmp, "e.c")
            src.write_text(PRE + code + "    return 0;\n}\n", encoding="utf-8")
            exe = pathlib.Path(tmp, "e")
            subprocess.run(["cc", "-std=c99", "-Wall", "-I", inc, str(src), lib,
                            "-ldl", "-lpthread", "-lm", "-o", str(exe)], check=True)
            got = subprocess.run([str(exe)], check=True, capture_output=True, text=True).stdout
            if got != want:
                print(f"check_c_examples: {name}: output differs\nwant: {want!r}\ngot: {got!r}")
                return 1
    print(f"check_c_examples: ok ({len(pairs)} examples)")
    return 0


sys.exit(main())
