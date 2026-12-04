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
#define UNPACK_INNER(...) __VA_ARGS__
#define UNPACK(tuple) UNPACK_INNER tuple
#define REPLAY_HELPER(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    typedef XLOPER12 *(*replay_##name)(UNPACK(params)); \
    static const XLOPER12 *invoke_##name(FARPROC symbol, double *v, unsigned length, \
            int32_t (*core)(UNPACK(core_params), double *, rm_fluidtwophase_error_detail *), int32_t status, uint64_t expected) { \
        if (length != (count) || symbol == NULL) { return NULL; } \
        static _Thread_local XLOPER12 cells[13][4]; static _Thread_local XLOPER12 ranges[13]; rm_fluidtwophase_phases phases[13]; \
        for (unsigned i = 0; i < 13; ++i) { \
            for (unsigned j = 0; j < 4; ++j) { cells[i][j] = (XLOPER12){.val.num = v[i+j], .xltype = xltypeNum}; } \
            ranges[i] = (XLOPER12){.val.array = {cells[i], 1, 4}, .xltype = xltypeMulti}; \
            phases[i] = (rm_fluidtwophase_phases){v[i], v[i+1], v[i+2], v[i+3]}; } \
        (void)ranges; (void)phases; double value = 0.0; int32_t native_status = core(UNPACK(native_args), &value, NULL); \
        if (native_status != status || (status == 0 && bits(value) != expected)) { return NULL; } \
        replay_##name call; memcpy((void *)&call, (const void *)&symbol, sizeof call); return call replay_args; }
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
    unsigned successful[47] = {0}; unsigned long end = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        size_t length = strcspn(line, "\r\n");
        if (length >= sizeof line - 1) { ++differences; break; } line[length] = '\0';
        if (ended != 0) { ++differences; break; }
        if (strncmp(line, "END ", 4) == 0) { ended = parse_unsigned(line + 4, &end); continue; }
        ++total; differences += replay_line(library, line, &replayed, &skipped, successful, differences);
    }
    if (ferror(file) != 0 || ended == 0 || end != total || replayed == 0) { ++differences; }
    (void)fclose(file);
    for (unsigned i = 0; i < 47; ++i) {
        if (successful[i] == 0) { fprintf(stderr, "No valid replay sample for rm_fluidtwophase_%s\n", replay_names[i]); ++differences; }
    }
    printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", replayed, skipped, differences);
    return differences;
}
