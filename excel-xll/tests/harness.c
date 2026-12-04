/* Given the XLL, opening it registers each UDF; calls preserve C bits and errors. */
#include "xll_abi.h"
#include "ricemath_fluidtwophase.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <winnt.h>
#include <winnls.h>
#include <stringapiset.h>
#include <errhandlingapi.h>
#include <libloaderapi.h>
#include <stdio.h>
#include <string.h>

static unsigned registrations;
static unsigned failures;
static unsigned frees;
static unsigned coerce_fail;
static unsigned register_fail;
static void check(int condition) { if (!condition) { ++failures; } }
static int text_equal(const XLOPER12 *value, const char *text) {
    if (strlen(text) > 255) { return 0; }
    unsigned length = (unsigned)strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (unsigned i = 0; i < length; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
#define TYPES(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) types
#define LABELS(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) labels
#include "udf_list.h"
static struct { const char *procedure; const char *types; const char *name; const char *labels; const char *help; unsigned seen; } registrations_expected[] = {
#define UDF(name, id, shape, help) {"xll_" #name, shape(TYPES, name), "FLUIDTWOPHASE." #id, shape(LABELS, name), help, 0},
#include "udf_list.h"
#undef UDF
};
static int record_registration(int count, XLOPER12 **args, XLOPER12 *result) {
    check(count == 10); if (count != 10) { return 1; }
    check(text_equal(args[0], "test.xl")); check(text_equal(args[6], "ricemath fluidtwophase"));
    check(args[5]->xltype == xltypeInt && args[5]->val.w == 1);
    unsigned matched = 0;
    for (unsigned i = 0; i < sizeof registrations_expected / sizeof registrations_expected[0]; ++i) {
        if (!text_equal(args[1], registrations_expected[i].procedure)) { continue; }
        check(registrations_expected[i].seen++ == 0 || register_fail != 0); ++matched;
        check(text_equal(args[2], registrations_expected[i].types)); check(text_equal(args[3], registrations_expected[i].name));
        check(text_equal(args[4], registrations_expected[i].labels)); check(text_equal(args[9], registrations_expected[i].help));
    }
    check(matched == 1); ++registrations;
    result->xltype = register_fail != 0 ? xltypeErr : xltypeNum;
    result->val.num = (double)registrations; return xlretSuccess;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR name[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = name; return xlretSuccess; }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlCoerce) {
        check(count == 2 && args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti);
        if (coerce_fail != 0) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (function == xlfRegister) { return record_registration(count, args, result); }
    check(0); return 1;
}
typedef XLOPER12 *(*basic_fn)(double, XLOPER12 *);
typedef XLOPER12 *(*slip_fn)(double, XLOPER12 *, double);
typedef int (*auto_fn)(void);
typedef XLOPER12 *(*info_fn)(XLOPER12 *);
static uint64_t bits(double value) { uint64_t raw = 0; memcpy(&raw, &value, sizeof raw); return raw; }
static void test_basic(FARPROC symbol, int32_t (*core)(double, const rm_fluidtwophase_phases *, double *, rm_fluidtwophase_error_detail *), XLOPER12 *input, const rm_fluidtwophase_phases *phases) {
    basic_fn call; memcpy((void *)&call, (const void *)&symbol, sizeof call);
    double expected = 0.0;
    check(call != NULL); if (call == NULL) { return; }
    check(core(0.4, phases, &expected, NULL) == 0);
    const XLOPER12 *value = call(0.4, input);
    check(value->xltype == xltypeNum && bits(expected) == bits(value->val.num));
    value = call(-1.0, input); check(value->xltype == xltypeErr && value->val.err == xlerrNum);
    coerce_fail = 1; value = call(0.4, input); check(value->xltype == xltypeErr && value->val.err == xlerrValue); coerce_fail = 0;
    unsigned released = frees; value = call(0.4, NULL);
    check(value->xltype == xltypeErr && value->val.err == xlerrValue && frees == released);
}
/* The fixed gate builds the tests as one translation unit. */
#define XLL_DOCS_TEST "docs.c"
#include XLL_DOCS_TEST
#undef XLL_DOCS_TEST
#include "replay.c" // NOLINT(bugprone-suspicious-include): The fixed gate compiles the harness as one translation unit.
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    /* LoadLibrary requires backslashes for a relative path with directories. */
    for (unsigned i = 0; path[i] != 0; ++i) { if (path[i] == L'/') { path[i] = L'\\'; } }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { fprintf(stderr, "LoadLibraryW failed: %lu\n", GetLastError()); return 1; }
    auto_fn open; FARPROC open_address = GetProcAddress(library, "xlAutoOpen"); memcpy((void *)&open, (const void *)&open_address, sizeof open);
    auto_fn close; FARPROC close_address = GetProcAddress(library, "xlAutoClose"); memcpy((void *)&close, (const void *)&close_address, sizeof close);
    info_fn info; FARPROC info_address = GetProcAddress(library, "xlAddInManagerInfo12"); memcpy((void *)&info, (const void *)&info_address, sizeof info);
    check(open != NULL && close != NULL && info != NULL);
    if (open == NULL || close == NULL || info == NULL) { return 1; }
    check(open() == 1 && registrations == 47 && frees == 1);
    failures += docs_check(library);
    failures += replay_coverage(library);
    failures += replay_fixtures(library, argv[2]);
    XLOPER12 flag = {.val.num = 1.0, .xltype = xltypeNum};
    check(text_equal(info(&flag), "ricemath fluidtwophase"));
    flag.val.num = 2.0; check(info(&flag)->xltype == xltypeErr);
    XLOPER12 cells[4] = {{.val.num = 900.0, .xltype = xltypeNum}, {.val.num = 5.0, .xltype = xltypeNum}, {.val.num = 0.001, .xltype = xltypeNum}, {.val.num = 0.00001, .xltype = xltypeNum}};
    XLOPER12 input = {.val.array = {cells, 1, 4}, .xltype = xltypeMulti};
    rm_fluidtwophase_phases phases = {900.0, 5.0, 0.001, 0.00001};
#define TEST_BASIC(name) test_basic(GetProcAddress(library, "xll_" #name), rm_fluidtwophase_##name, &input, &phases)
    TEST_BASIC(homogeneous_void_fraction); TEST_BASIC(homogeneous_density); TEST_BASIC(mcadams_viscosity);
#undef TEST_BASIC
    slip_fn slip; FARPROC slip_address = GetProcAddress(library, "xll_slip_void_fraction"); memcpy((void *)&slip, (const void *)&slip_address, sizeof slip);
    check(slip != NULL);
    if (slip != NULL) {
        double expected = 0.0; check(rm_fluidtwophase_slip_void_fraction(0.4, &phases, 2.0, &expected, NULL) == 0);
        const XLOPER12 *value = slip(0.4, &input, 2.0);
        check(value->xltype == xltypeNum && bits(expected) == bits(value->val.num));
        value = slip(0.4, &input, 0.0); check(value->xltype == xltypeErr && value->val.err == xlerrNum);
        input.val.array.columns = 3; value = slip(0.4, &input, 2.0); check(value->xltype == xltypeErr && value->val.err == xlerrValue);
        input.val.array.columns = 2; input.val.array.rows = 2; check(slip(0.4, &input, 2.0)->xltype == xltypeNum);
        cells[3].val.num = -1.0; value = slip(0.4, &input, 2.0); check(value->xltype == xltypeErr && value->val.err == xlerrNum);
        input.val.array.lparray[3].xltype = xltypeStr; value = slip(0.4, &input, 2.0); check(value->xltype == xltypeErr && value->val.err == xlerrValue);
    }
    register_fail = 1; check(open() == 0); check(close() == 1);
    check(FreeLibrary(library) != 0);
    printf("XLL harness: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
