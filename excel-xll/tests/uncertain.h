#include "ricemath_fluid_twophase_uncertain.h"
#include <math.h>
/* Given the _U worksheet functions, each one agrees with the reference file, the plain call and the C library. */
enum { UNC_MAX = 16, UNC_TOKENS = 64 };
typedef XLOPER12 *(*unc_fn)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
static const struct { const char *name; unsigned count; } unc_names[] = {
#define UDFU(name, id, count, help) {#name, count},
#include "udf_list.h"
#undef UDFU
};
typedef int32_t (*unc_core_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *,
                               rm_fluidtwophase_error_detail *);
static const unc_core_fn unc_cores[] = {
#define UDFU(name, id, count, help) rm_fluidtwophase_##name##_propagate,
#include "udf_list.h"
#undef UDFU
};
static int unc_close(double got, double want, double tolerance) {
    return fabs(got - want) <= tolerance * fabs(want) + 1e-300;
}
static void unc_cells(const double *numbers, unsigned count, XLOPER12 *cells, XLOPER12 *range, unsigned rows, unsigned columns) {
    for (unsigned i = 0; i < count; ++i) { cells[i] = (XLOPER12){.val.num = numbers[i], .xltype = xltypeNum}; }
    *range = (XLOPER12){.val.array = {cells, (int32_t)rows, (int32_t)columns}, .xltype = xltypeMulti};
}
/* One call: copies the three output numbers; returns 0 when the UDF gives an error. */
static int unc_call(unc_fn call, const double *v, const double *s, const double *c, unsigned n, double *out, int32_t *error) {
    XLOPER12 vc[UNC_MAX]; XLOPER12 sc[UNC_MAX]; XLOPER12 cc[UNC_MAX * UNC_MAX];
    XLOPER12 vr; XLOPER12 sr; XLOPER12 cr = {.xltype = xltypeMissing};
    unc_cells(v, n, vc, &vr, 1, n); unc_cells(s, n, sc, &sr, n, 1);
    if (c != NULL) { unc_cells(c, n * n, cc, &cr, n, n); }
    const XLOPER12 *got = call(&vr, &sr, &cr);
    if (got->xltype == xltypeErr) { *error = got->val.err; return 0; }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != 3) { *error = -1; return 0; }
    for (unsigned i = 0; i < 3; ++i) { out[i] = got->val.array.lparray[i].val.num; }
    return 1;
}
/* Given two inputs with a slope and rho 0.5 between them, the std_dev follows the full formula. */
static unsigned unc_correlated(unc_fn call, unsigned index, const double *v, const double *s, const double *grad, double variance) {
    unsigned n = unc_names[index].count; unsigned a = n; unsigned b = n; double out[3]; int32_t error = 0;
    for (unsigned i = 0; i < n; ++i) {
        if (grad[i] * s[i] == 0.0) { continue; }
        if (a == n) { a = i; } else if (b == n) { b = i; }
    }
    if (b == n) { return 2; } /* no pair: try the next row */
    double c[UNC_MAX * UNC_MAX] = {0};
    for (unsigned i = 0; i < n; ++i) { c[i * n + i] = 1.0; }
    c[a * n + b] = 0.5; c[b * n + a] = 0.5;
    double corr_variance = variance + (grad[a] * grad[b] * s[a] * s[b]);
    if (unc_call(call, v, s, c, n, out, &error) && unc_close(out[1], sqrt(corr_variance), 1e-8)) { return 0; }
    fprintf(stderr, "XLL _U %s: correlated std_dev differs\n", unc_names[index].name); return 1;
}
/* A note of kind 1 is the near_limit warning (a row near a limit); kind 0 is none. */
/* Given a reference row, the _U value and std_dev agree with it and the value has the bits of the plain call. */
static unsigned unc_row(HMODULE library, unsigned index, unc_fn call, const double *v, double value, const double *grad, int *did_correlated) {
    unsigned n = unc_names[index].count; double s[UNC_MAX] = {0}; double out[3]; int32_t error = 0; unsigned bad = 0;
    double variance = 0.0;
    for (unsigned i = 0; i < n; ++i) { s[i] = 0.01 * fabs(v[i]); variance += grad[i] * grad[i] * s[i] * s[i]; }
    if (!unc_call(call, v, s, NULL, n, out, &error)) { fprintf(stderr, "XLL _U %s: error %d\n", unc_names[index].name, (int)error); return 1; }
    if (!unc_close(out[0], value, 1e-9) || (variance > 0.0 && !unc_close(out[1], sqrt(variance), 1e-8)) || ((int32_t)out[2] & 0xFF) > 1) {
        fprintf(stderr, "XLL _U %s: value %.17g std_dev %.17g note %g differ from the reference\n", unc_names[index].name, out[0], out[1], out[2]); ++bad;
    }
    double inputs[UNC_MAX]; memcpy(inputs, v, sizeof inputs);
    unsigned registered = 0; /* the plain UDF gives the plain bits; the helper checks them against the C core */
    const XLOPER12 *plain = replay_call(library, unc_names[index].name, inputs, n, 0, bits(out[0]), &registered);
    if (plain == NULL || plain->xltype != xltypeNum || bits(plain->val.num) != bits(out[0])) {
        fprintf(stderr, "XLL _U %s: value bits differ from the plain call\n", unc_names[index].name); ++bad;
    }
    if (*did_correlated == 0 && n >= 2) {
        unsigned state = unc_correlated(call, index, v, s, grad, variance);
        if (state != 2) { *did_correlated = 1; bad += state; }
    }
    return bad;
}
static unsigned unc_reference(HMODULE library, unsigned index, unc_fn call, unsigned *rows) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    if (file == NULL) { fprintf(stderr, "Missing tests/data/uncertain_reference.tsv\n"); return 1; }
    static char line[8192]; unsigned bad = 0; int did_correlated = 0; unsigned n = unc_names[index].count;
    while (fgets(line, sizeof line, file) != NULL) {
        char *tokens[UNC_TOKENS] = {NULL}; unsigned count = 0; size_t length = strcspn(line, "\r\n");
        if (length >= sizeof line - 1) { ++bad; break; }
        line[length] = '\0';
        for (char *p = line; count < UNC_TOKENS; ++count) { tokens[count] = p; p = strchr(p, '\t'); if (p == NULL) { ++count; break; } *p++ = '\0'; }
        if (count != 2 * n + 3 || tokens[0] == NULL || strcmp(tokens[0], unc_names[index].name) != 0) { continue; }
        double v[UNC_MAX] = {0}; double grad[UNC_MAX] = {0};
        for (unsigned i = 0; i < n; ++i) { v[i] = strtod(tokens[2 + i], NULL); grad[i] = strtod(tokens[3 + n + i], NULL); }
        bad += unc_row(library, index, call, v, strtod(tokens[2 + n], NULL), grad, &did_correlated); ++*rows;
    }
    (void)fclose(file); return bad;
}
/* Given a nominal near its limit, the note says near_limit (kind 1) and names the input; given no slope at the edge, #N/A. */
static unsigned unc_limits(HMODULE library) {
    unsigned bad = 0; double out[3]; int32_t error = 0; unc_fn call;
    FARPROC address = GetProcAddress(library, "xll_equilibrium_quality_u"); memcpy((void *)&call, (const void *)&address, sizeof call);
    const double h[3] = {2.0e5, 1.0e5, 1.0e5 + 1.0}; const double hs[3] = {1.0, 1.0, 1.0};
    if (!unc_call(call, h, hs, NULL, 3, out, &error) || (int32_t)out[2] != 1 + 256 * 2 || !(out[1] > 0.0)) { fprintf(stderr, "XLL _U near-limit case failed\n"); ++bad; }
    address = GetProcAddress(library, "xll_slip_ratio_u"); memcpy((void *)&call, (const void *)&address, sizeof call);
    const double r[6] = {0.01, 0.5, 1000.0, 1.0, 0.001, 1.8e-5}; const double rs[6] = {0.01, 0.0, 0.0, 0.0, 0.0, 0.0};
    if (!unc_call(call, r, rs, NULL, 6, out, &error) || (int32_t)out[2] != 1 + 256 * 1 || !(fabs(out[1]) <= 1e300)) { fprintf(stderr, "XLL _U slip_ratio near-limit case failed\n"); ++bad; }
    address = GetProcAddress(library, "xll_friedel_multiplier_u"); memcpy((void *)&call, (const void *)&address, sizeof call);
    const double f[11] = {0.0, 1000.0, 1.0, 0.001, 1.8e-5, 0.07, 300.0, 0.05, 0.02, 0.02, 9.81};
    const double fs[11] = {0.01, 0.0}; /* x at the edge with a std_dev: no slope, unavailable */
    if (unc_call(call, f, fs, NULL, 11, out, &error) || error != xlerrNA) { fprintf(stderr, "XLL _U seam case failed\n"); ++bad; }
    const double bad_s[11] = {-1.0}; /* a negative std_dev is an error */
    if (unc_call(call, f, bad_s, NULL, 11, out, &error) || error == xlerrNA) { fprintf(stderr, "XLL _U bad std_dev case failed\n"); ++bad; }
    return bad;
}
static unsigned uncertain_check(HMODULE library) {
    unsigned bad = 0; unsigned total = 0;
    for (unsigned i = 0; i < sizeof unc_names / sizeof unc_names[0]; ++i) {
        char symbol[160]; unc_fn call; unsigned rows = 0;
        (void)snprintf(symbol, sizeof symbol, "xll_%s_u", unc_names[i].name);
        FARPROC address = GetProcAddress(library, symbol); memcpy((void *)&call, (const void *)&address, sizeof call);
        if (call == NULL) { fprintf(stderr, "Missing UDF %s\n", symbol); ++bad; continue; }
        bad += unc_reference(library, i, call, &rows); total += rows;
        if (rows == 0) { /* no reference row: the std_dev must equal the C library */
            double v[UNC_MAX]; double s[UNC_MAX]; double out[3]; int32_t error = 0; double want_v = 0.0; double want_s = 0.0; int32_t note = 0;
            for (unsigned j = 0; j < unc_names[i].count; ++j) { v[j] = 0.3 + 0.2 * (double)j; s[j] = 0.01; }
            if (unc_cores[i](v, s, NULL, &want_v, &want_s, &note, NULL, NULL) != 0 || !unc_call(call, v, s, NULL, unc_names[i].count, out, &error) ||
                bits(out[0]) != bits(want_v) || bits(out[1]) != bits(want_s)) { fprintf(stderr, "XLL _U %s: differs from the C library\n", unc_names[i].name); ++bad; }
        }
    }
    bad += unc_limits(library);
    printf("XLL uncertain: %u reference rows, %u differences\n", total, bad);
    return bad;
}
