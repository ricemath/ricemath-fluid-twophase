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
    {"xll_version", "Q$", "FLUIDTWOPHASE.VERSION", "", "Return the C library version.", 0},
#define UDF(name, id, shape, help) {"xll_" #name, shape(TYPES, name), "FLUIDTWOPHASE." #id, shape(LABELS, name), help, 0},
#define UDFU(name, id, count, help) {"xll_" #name "_u", "QQQQ$", "FLUIDTWOPHASE." #id "_U", "values,std_devs,corr", help, 0},
#include "udf_list.h"
#undef UDF
#undef UDFU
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
#include "docs.h" /* One translation unit: the fixed gate compiles the harness alone. */
#include <stdlib.h>
#include <errno.h>
/* Independent native-stream ID order; missing UDF rows must name the C export. */
static const char *const replay_names[] = {
    "homogeneous_void_fraction", "homogeneous_density", "mcadams_viscosity",
    "lockhart_martinelli_xtt", "slip_void_fraction", "zivi_void_fraction",
    "chisholm_void_fraction", "smith_void_fraction", "armand_void_fraction",
    "lockhart_martinelli_void_fraction", "martinelli_parameter", "chisholm_liquid_multiplier",
    "chisholm_gas_multiplier", "lockhart_martinelli_gradient", "equilibrium_quality",
    "two_phase_froude_number", "two_phase_weber_number", "friction_gradient",
    "muller_steinhagen_heck_gradient", "superficial_gas_velocity", "superficial_liquid_velocity",
    "slip_quality", "slip_ratio", "friedel_multiplier",
    "void_weighted_density", "momentum_density", "hydrostatic_gradient",
    "gas_velocity", "liquid_velocity", "drift_flux_void_fraction",
    "rouhani_axelsson_void_fraction", "chisholm_b_coefficient", "chisholm_b_multiplier",
    "chisholm_b_gradient", "drift_flux_quality", "total_superficial_velocity",
    "fauske_void_fraction", "huq_loth_void_fraction", "baroczy_void_fraction",
    "gronnerud_multiplier", "gronnerud_gradient", "gregory_scott_void_fraction",
    "nicklin_wilkes_davidson_void_fraction", "dix_void_fraction", "rouhani_axelsson_2_void_fraction",
    "acceleration_pressure_change", "homogeneous_acceleration_pressure_change",
    "thom_void_fraction",
    "thom_boiling_superheat",
    "cooper_pool_boiling_htc",
    "chen_enhancement_factor",
    "chen_suppression_factor",
    "nusselt_vertical_condensation_htc",
    "shah_condensation_htc",
    "critical_pressure_ratio_leung",
    "critical_mass_flux_leung",
    "critical_slip_ratio_fauske",
    "critical_slip_ratio_moody",
    "fitting_multiplier_homogeneous",
    "fitting_multiplier_chisholm",

};
static unsigned replay_coverage(HMODULE library) {
    unsigned missing = 0;
    for (unsigned i = 0; i < sizeof replay_names / sizeof replay_names[0]; ++i) {
        char symbol[128]; (void)snprintf(symbol, sizeof symbol, "xll_%s", replay_names[i]);
        unsigned rows = 0;
        for (unsigned j = 0; j < sizeof registrations_expected / sizeof registrations_expected[0]; ++j) {
            rows += (unsigned)(strcmp(symbol, registrations_expected[j].procedure) == 0);
        }
        if (rows != 1 || GetProcAddress(library, symbol) == NULL) {
            fprintf(stderr, "Missing UDF for rm_fluidtwophase_%s\n", replay_names[i]); ++missing;
        }
    }
    return missing;
}
/* Given an R row, calling its registered UDF preserves native bits or mapped errors. */
#define REPLAY_HELPER(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    typedef XLOPER12 *(*replay_##name)(params); \
    static const XLOPER12 *invoke_##name(FARPROC symbol, double *v, unsigned length, \
            int32_t (*core)(core_params, double *, rm_fluidtwophase_error_detail *), int32_t status, uint64_t expected) { \
        if (length != (count) || symbol == NULL) { return NULL; } \
        static _Thread_local XLOPER12 cells[13][4]; static _Thread_local XLOPER12 ranges[13]; rm_fluidtwophase_phases phases[13]; \
        for (unsigned i = 0; i < 13; ++i) { \
            for (unsigned j = 0; j < 4; ++j) { cells[i][j] = (XLOPER12){.val.num = v[i+j], .xltype = xltypeNum}; } \
            ranges[i] = (XLOPER12){.val.array = {cells[i], 1, 4}, .xltype = xltypeMulti}; \
            phases[i] = (rm_fluidtwophase_phases){v[i], v[i+1], v[i+2], v[i+3]}; } \
        (void)ranges; (void)phases; double value = 0.0; int32_t native_status = core(native_args, &value, NULL); \
        if (native_status != status || (status == 0 && bits(value) != expected)) { return NULL; } \
        replay_##name call; memcpy((void *)&call, (const void *)&symbol, sizeof call); return call(replay_args); }
#define SHAPE(shape) shape(REPLAY_HELPER, shape)
#include "udf_list.h"
#undef SHAPE
#define UDF(name, id, shape, help) \
    static const XLOPER12 *replay_##name(HMODULE library, double *v, unsigned length, int32_t status, uint64_t expected) { \
        return invoke_##shape(GetProcAddress(library, "xll_" #name), v, length, rm_fluidtwophase_##name, status, expected); }
#include "udf_list.h"
#undef UDF
static const struct { const char *name; const XLOPER12 *(*call)(HMODULE, double *, unsigned, int32_t, uint64_t); } replay_udfs[] = {
#define UDF(name, id, shape, help) {#name, replay_##name},
#include "udf_list.h"
#undef UDF
};
static const XLOPER12 *replay_call(HMODULE library, const char *function, double *v, unsigned length,
                                  int32_t status, uint64_t expected, unsigned *registered) {
    for (unsigned i = 0; i < sizeof replay_udfs / sizeof replay_udfs[0]; ++i) {
        if (strcmp(function, replay_udfs[i].name) == 0) { *registered = 1; return replay_udfs[i].call(library, v, length, status, expected); }
    }
    return NULL;
}
static int parse_bits(const char *text, uint64_t *raw) {
    if (strlen(text) != 16 || strspn(text, "0123456789abcdef") != 16) { return 0; }
    char *end = NULL; *raw = strtoull(text, &end, 16); return *end == '\0';
}
static int parse_unsigned(const char *text, unsigned long *value) {
    if (*text == '\0' || strspn(text, "0123456789") != strlen(text)) { return 0; }
    char *end = NULL; errno = 0; *value = strtoul(text, &end, 10); return errno == 0 && *end == '\0';
}
static int split_row(char *line, char **fields) {
    for (unsigned i = 0; i < 8; ++i) {
        fields[i] = line; char *next = strchr(line, '\t');
        if (i == 7) { return next == NULL; }
        if (next == NULL) { return 0; } *next = '\0'; line = next + 1;
    }
    return 0;
}
static int parse_values(const char *text, double *values, unsigned *count) {
    *count = 0;
    for (;;) {
        char token[17] = {0}; uint64_t raw = 0;
        if (*count == 13 || strcspn(text, " ") != 16) { return 0; }
        memcpy(token, text, 16); if (!parse_bits(token, &raw)) { return 0; }
        memcpy(&values[*count], &raw, sizeof raw); ++*count; text += 16;
        if (*text == '\0') { return 1; } ++text;
    }
}
static int replay_row(HMODULE library, char **fields, unsigned *skipped, unsigned *successful) {
    unsigned long id = 0; unsigned long status = 0; uint64_t expected = 0;
    if (!parse_unsigned(fields[2], &id) || id >= sizeof replay_names / sizeof replay_names[0] ||
        !parse_unsigned(fields[6], &status) || status > INT32_MAX) { return 0; }
    if ((status == 0 && !parse_bits(fields[5], &expected)) || (status != 0 && strcmp(fields[5], "-") != 0)) { return 0; }
    double values[16] = {0}; unsigned length = 0; unsigned registered = 0;
    if (!parse_values(fields[4], values, &length)) { return 0; }
    const XLOPER12 *got = replay_call(library, replay_names[id], values, length, (int32_t)status, expected, &registered);
    if (registered == 0) { ++*skipped; return 1; }
    if (got == NULL) { return 0; }
    if (status == 0) {
        ++successful[id]; return got->xltype == xltypeNum && bits(got->val.num) == expected;
    }
    int32_t kind = rm_fluidtwophase_error_kind((int32_t)status);
    return got->xltype == xltypeErr && got->val.err ==
        (kind == RM_FLUIDTWOPHASE_INVALID_INPUT || kind == RM_FLUIDTWOPHASE_NO_VALUE ? xlerrNum : xlerrValue);
}
static unsigned replay_line(HMODULE library, char *line, unsigned *replayed, unsigned *skipped, unsigned *successful, unsigned differences) {
    char *fields[8];
    if (!split_row(line, fields) || strcmp(fields[0], "R") != 0) { return 1; }
    if (strcmp(fields[1], "f32") == 0) { return 0; }
    ++*replayed;
    if (strcmp(fields[1], "f64") == 0 && replay_row(library, fields, skipped, successful)) { return 0; }
    if (differences < 10) { fprintf(stderr, "XLL replay difference %s function %s expected %s/%s\n", fields[3], fields[2], fields[6], fields[5]); }
    return 1;
}
static unsigned replay_fixtures(HMODULE library, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { fprintf(stderr, "Missing results file: %s\n", path); return 1; }
    char line[2048]; unsigned total = 0; unsigned replayed = 0; unsigned skipped = 0; unsigned differences = 0;
    unsigned successful[sizeof replay_names / sizeof replay_names[0]] = {0}; unsigned long end = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        size_t length = strcspn(line, "\r\n");
        if (length >= sizeof line - 1) { ++differences; break; } line[length] = '\0';
        if (ended != 0) { ++differences; break; }
        if (strncmp(line, "END ", 4) == 0) { ended = parse_unsigned(line + 4, &end); continue; }
        ++total; differences += replay_line(library, line, &replayed, &skipped, successful, differences);
    }
    if (ferror(file) != 0 || ended == 0 || end != total || replayed == 0) { ++differences; }
    (void)fclose(file);
    for (unsigned i = 0; i < sizeof replay_names / sizeof replay_names[0]; ++i) {
        if (successful[i] == 0) { fprintf(stderr, "No valid replay sample for rm_fluidtwophase_%s\n", replay_names[i]); ++differences; }
    }
    printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", replayed, skipped, differences);
    return differences;
}

#include "uncertain.h"
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    /* LoadLibrary requires backslashes for a relative path with directories. */
    for (unsigned i = 0; path[i] != 0; ++i) { if (path[i] == L'/') { path[i] = L'\\'; } }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { fprintf(stderr, "LoadLibraryW failed: %lu\n", GetLastError()); return 1; }
    typedef XLOPER12 *(*version_fn)(void);
    version_fn version;
    FARPROC version_address = GetProcAddress(library, "xll_version");
    check(version_address != NULL);
    if (version_address == NULL) { FreeLibrary(library); return 1; }
    memcpy((void *)&version, (const void *)&version_address, sizeof version);
    check(text_equal(version(), rm_fluidtwophase_version()));
    check(text_equal(version(), rm_fluidtwophase_version()));
    auto_fn open; FARPROC open_address = GetProcAddress(library, "xlAutoOpen"); memcpy((void *)&open, (const void *)&open_address, sizeof open);
    auto_fn close; FARPROC close_address = GetProcAddress(library, "xlAutoClose"); memcpy((void *)&close, (const void *)&close_address, sizeof close);
    info_fn info; FARPROC info_address = GetProcAddress(library, "xlAddInManagerInfo12"); memcpy((void *)&info, (const void *)&info_address, sizeof info);
    check(open != NULL && close != NULL && info != NULL);
    if (open == NULL || close == NULL || info == NULL) { return 1; }
    check(open() == 1 && registrations == sizeof registrations_expected / sizeof registrations_expected[0] && frees == 1);
    failures += docs_check(library);
    failures += replay_coverage(library);
    failures += replay_fixtures(library, argv[2]);
    failures += uncertain_check(library);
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
