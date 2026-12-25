"""Scenarios of tests/features/ada_uncertain_coverage.feature (standard library only:
pytest-bdd is not installed in this project)."""
import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_spec = importlib.util.spec_from_file_location("check_ada_uncertain", ROOT / "tools" / "check_ada_uncertain.py")
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)

HEADER = (
    "int32_t rm_fluidtwophase_foo_bar_propagate(const double *v);\n"
    "int32_t rm_fluidtwophase_foo_bar_propagate_f32(const float *v);\n"
    "int32_t rm_fluid_twophase_foo_bar_u(rm_measured x);\n"
    "int32_t rm_fluid_twophase_foo_bar_f32_u(rm_measured_f32 x);\n"
)
ADA_HAVE = "function Foo_Bar\n  (X : M.Measured) return M.Outcome;\n"
ADA_PLAIN = "function Foo_Bar (X : Real) return Result;\n"


def run(header_text, ada_text, exceptions=None):
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        (d / "h.h").write_text(header_text)
        (d / "ada").mkdir()
        (d / "ada" / "p.ads").write_text(ada_text)
        return tool.check(d / "h.h", d / "ada", exceptions if exceptions is not None else {})


class Coverage(unittest.TestCase):
    def test_a_missing_form_is_reported(self):
        missing, bad = run(HEADER, ADA_PLAIN)  # plain only: no Measured overload
        self.assertEqual(missing, ["foo_bar"])
        self.assertEqual(bad, [])
        self.assertEqual(run(HEADER, ADA_HAVE), ([], []))

    def test_main_exit_codes_and_output(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / "h.h").write_text(HEADER)
            (d / "ada").mkdir()
            (d / "ada" / "p.ads").write_text(ADA_PLAIN)
            self.assertEqual(tool.main(["x", str(d / "h.h"), str(d / "ada")]), 1)
            (d / "ada" / "p.ads").write_text(ADA_HAVE)
            self.assertEqual(tool.main(["x", str(d / "h.h"), str(d / "ada")]), 0)

    def test_the_f32_form_counts_with_its_f64_form(self):
        self.assertEqual(tool.header_names(HEADER), {"foo_bar"})

    def test_missing_names_in_byte_order(self):
        h = "int32_t rm_fluidtwophase_zz_propagate(a);\nint32_t rm_fluidtwophase_aa_propagate(a);\n"
        self.assertEqual(run(h, "")[0], ["aa", "zz"])

    def test_an_exception_needs_a_real_reason(self):
        for reason in ("", "  ", "Not written yet", "not written yet."):
            missing, bad = run(HEADER, ADA_HAVE, {"foo_bar": reason})
            self.assertEqual(bad, ["foo_bar"], reason)
        self.assertEqual(run(HEADER, ADA_PLAIN, {"foo_bar": "takes a slice"}), ([], []))

    def test_shipped_exception_list_is_valid(self):
        self.assertEqual(tool.bad_exceptions(tool.EXCEPTIONS), [])


if __name__ == "__main__":
    unittest.main()
