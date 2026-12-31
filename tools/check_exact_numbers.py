# Exact numbers use integer fractions; binary-exact decimal values pass.
# cited: SOURCE and cited-begin/end mark measurements; exact-ok: REASON marks
# limits; exact-ok-begin/end marks constant tables with a formula or generator.
"""Check decimal Rust literals without changing existing arithmetic."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
QUOTED = re.compile(
    r'r(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|"(?:\\[\s\S]|[^"\\])*"'
    r"|'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|[^\n])|[^'\\\n])'"
)
DIGITS = r"[0-9][0-9_]*"
TOKENS = re.compile(
    r"(?P<based>0(?:x[0-9a-fA-F_]+|o[0-7_]+|b[01_]+)(?:[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<word>[a-zA-Z_]\w*)"
    rf"|(?P<number>{DIGITS}(?:\.[0-9][0-9_]*|\.(?![.\w]))?"
    rf"(?:[eE][+-]?{DIGITS})?(?:f32|f64|[iu](?:8|16|32|64|128|size))?)"
    r"|(?P<range>\.\.=?)+|(?P<punct>\S)"
)
MARK = re.compile(r"(cited|exact-ok)(-begin)?:\s*(.*)")


def blank(text: str) -> str:
    """Hide characters while retaining source lines and token boundaries."""
    return re.sub(r"[^\n]", " ", text)


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", text[start + 2:]):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return start + 2 + match.end()
    return len(text)


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and quoted literals, retaining real line comments for marks."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    offset = 0
    line = 1
    while offset < len(text):
        end = offset + 1
        if text.startswith("//", offset):
            end = text.find("\n", offset)
            if end == -1:
                end = len(text)
            comments[line] = text[offset + 2:end].strip()
        elif text.startswith("/*", offset):
            end = block_end(text, offset)
        elif match := QUOTED.match(text, offset):
            end = match.end()
        else:
            pieces.append(text[offset])
            line += text[offset] == "\n"
            offset = end
            continue
        segment = text[offset:end]
        pieces.append(blank(segment))
        line += segment.count("\n")
        offset = end
    return "".join(pieces), comments


def decimal_literals(code: str) -> list[str]:
    """Extract decimal literals, excluding integer syntax and tuple field indexes."""
    literals: list[str] = []
    previous = ""
    for match in TOKENS.finditer(code):
        token = match[0]
        if (
            match.lastgroup == "number"
            and previous != "."
            and not re.search(r"[iu](?:8|16|32|64|128|size)$", token)
            and re.search(r"[.eE]|f(?:32|64)$", token)
        ):
            literals.append(token)
        previous = token
    return literals


def is_exact(literal: str) -> bool:
    """Test the decimal value as a rational, without first rounding to a float."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def line_mark(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Update region marks and return exemption and missing-text flags."""
    for kind in ("cited", "exact-ok"):
        if comment == f"{kind}-end":
            active.discard(kind)
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), False
    kind, begin, reason = match.groups()
    if not reason.strip():
        return False, True
    if begin:
        active.add(kind)
    return True, False


def check_text(text: str, filename: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimal literals and empty marks."""
    code, comments = mask_noncode(text)
    errors: list[str] = []
    active: set[str] = set()
    for line, code_line in enumerate(code.splitlines(), 1):
        if code_line.strip() == "#[cfg(test)]":
            break
        exempt, empty = line_mark(comments.get(line, ""), active)
        if empty:
            errors.append(f"{filename}:{line}: mark requires text after the colon")
        if not exempt:
            errors.extend(
                f"{filename}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in decimal_literals(code_line) if not is_exact(literal)
            )
    return errors


def passing_cases() -> tuple[str, ...]:
    """Return all required passing forms and lexer boundary regressions."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        'b"0.1"; br##"0.3"##; "escaped \\"0.2"; ' + "'x'; '\\n'; '\\x30'; '\\u{31}'",
        "1..=2; 1.; 1.f64_method(); 0xff_u32; 12usize; 12_i64",
        "/* // cited: fake */ 0.125",
        '"#[cfg(test)]"; 0.125',
    )


def failing_cases() -> tuple[str, ...]:
    """Return all required failing forms and false-exemption regressions."""
    return (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:", "0.1; // exact-ok:",
        "// cited-begin:", "// cited-begin: Smith 1990\n// cited-end\n0.1",
        "0.1; // note: cited: x", "// exact-ok-begin:",
        "// exact-ok-begin: table generator\n// exact-ok-end\n0.1",
        '"// cited: fake"; 0.1', "/* #[cfg(test)] */\n0.1",
        "/* // cited-begin: fake */ 0.1", "pair.0 + 0.1",
        "0.1; /* ignored */ // cited:   ",
    )


def self_test() -> None:
    """Exercise required forms in memory, independently of the scope file."""
    for text in passing_cases():
        assert not check_text(text, "sample.rs"), text
    for text in failing_cases():
        assert check_text(text, "sample.rs"), text
    for literal in failing_cases()[:8]:
        expected = f"sample.rs:1: literal {literal} is not exact; use a fraction or mark"
        assert check_text(literal, "sample.rs") == [expected]
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "sample.rs") == [expected]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every listed file and report missing paths as failures."""
    errors: list[str] = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="test Rust forms in memory")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
