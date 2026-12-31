/* C99 tests of the _propagate exports. Scenario names follow the acceptance criteria.
 * Run: propagate [path of uncertain_reference.tsv] [path of the plain header]. Exit 0 when all pass. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_fluid_twophase_uncertain.h"

typedef int32_t (*plain_fn)(const double *, double *);
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *,
                                int32_t *, double *, rm_fluidtwophase_error_detail *);
typedef int32_t (*propagate_f32_fn)(const float *, const float *, const float *, float *, float *,
                                    int32_t *, float *, rm_fluidtwophase_error_detail *);
#include "propagate_table.h"

#define TABLE_LEN (sizeof TABLE / sizeof TABLE[0])
#define MAXN 13
#define CHECK(cond, what) check((cond) != 0, what, __LINE__)

static int failures = 0;

static void check(int ok, const char *what, int line) {
    if (!ok) {
        printf("FAIL line %d: %s\n", line, what);
        failures++;
    }
}

static const struct entry *lookup(const char *name) {
    for (size_t i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return &TABLE[i];
        }
    }
    return NULL;
}

static const struct entry *find(const char *name) {
    const struct entry *e = lookup(name);
    if (e == NULL) {
        printf("FAIL no function %s in the table\n", name);
        exit(2);
    }
    return e;
}

static int near(double a, double b, double rel) { return fabs(a - b) <= rel * fabs(b) + 1e-30; }

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

/* Compare a gradient with the reference derivative. */
static int grad_ok(double g, double r) { return near(g, r, 1e-8) || fabs(g - r) < 1e-30; }

/* Scenario: Reference propagation. One row: field holds n inputs, the value, n derivatives. */
static void replay_row(const struct entry *e, const double *field) {
    int n = e->n;
    double v[MAXN] = {0};
    double u[MAXN] = {0};
    double zero[MAXN] = {0};
    double grad[MAXN] = {0};
    double value = 0.0;
    double sd = 0.0;
    double plain = 0.0;
    double var = 0.0;
    int32_t note = -1;
    if (n < 1 || n > MAXN) {
        return;
    }
    for (int i = 0; i < n; i++) {
        v[i] = field[i];
        u[i] = 1e-6 * fmax(fabs(v[i]), 1e-3);
    }
    CHECK(e->plain(v, &plain) == 0, "plain call succeeds");
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, grad, NULL) == 0, "propagate succeeds");
    CHECK(same_bits(value, plain), "nominal value has the bits of the plain result");
    CHECK(near(value, field[n], 1e-9), "value agrees with the reference");
    for (int i = 0; i < n; i++) {
        CHECK(grad_ok(grad[i], field[n + 1 + i]), "gradient agrees with the reference");
        var += grad[i] * grad[i] * u[i] * u[i];
    }
    if (note == 0) {
        CHECK(near(sd, sqrt(var), 1e-9), "std_dev is the root of the gradient sum");
    }
    CHECK(e->prop(v, zero, NULL, &value, &sd, &note, grad, NULL) == 0, "exact call succeeds");
    CHECK(sd == 0.0, "all-exact std_dev is zero");
    CHECK(note == 0, "all-exact note is zero");
    for (int i = 0; i < n; i++) {
        CHECK(grad_ok(grad[i], field[n + 1 + i]), "exact-input derivative agrees with the reference");
    }
}

static int read_row(char *line, const struct entry **entry, double *field) {
    const char *name = strtok(line, "\t\n");
    int count = 0;
    if (name == NULL || name[0] == '#') {
        return 0;
    }
    *entry = lookup(name);
    if (*entry == NULL) {
        return 0;
    }
    (void)strtok(NULL, "\t\n");
    for (const char *tok = strtok(NULL, "\t\n"); tok != NULL && count < 2 * MAXN + 4; tok = strtok(NULL, "\t\n")) {
        field[count++] = strtod(tok, NULL);
    }
    CHECK(count == 2 * (*entry)->n + 1, "row has inputs, value and derivatives");
    return count == 2 * (*entry)->n + 1;
}

static void reference_propagation(const char *path) {
    FILE *f = fopen(path, "r");
    char line[4096];
    int rows = 0;
    CHECK(f != NULL, "reference file opens");
    if (f == NULL) {
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        double field[2 * MAXN + 4] = {0};
        const struct entry *e = NULL;
        if (read_row(line, &e, field) != 0) {
            replay_row(e, field);
            rows++;
        }
    }
    (void)fclose(f);
    CHECK(rows >= 50, "at least 50 reference rows replayed");
    printf("reference rows replayed: %d\n", rows);
}

/* Scenario: Linked and exact inputs. */
static void linked_and_exact(void) {
    const struct entry *e = find("shah_condensation_htc");
    const double v[3] = {500.0, 0.3, 0.1};
    const double u[3] = {5.0, 0.01, 0.005};
    const double corr[9] = {1, 0.5, -0.25, 0.5, 1, 0.3, -0.25, 0.3, 1};
    const double eye[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1};
    double g[3] = {0};
    double value = 0.0;
    double sd = 0.0;
    double sd_ind = 0.0;
    double sd_nogr = 0.0;
    double sd_eye = 0.0;
    double expected = 0.0;
    int32_t note = 0;
    CHECK(e->prop(v, u, corr, &value, &sd, &note, g, NULL) == 0, "correlated call");
    for (int i = 0; i < 3; i++) {
        for (int j = 0; j < 3; j++) {
            expected += g[i] * g[j] * u[i] * u[j] * corr[i * 3 + j];
        }
    }
    CHECK(near(sd * sd, expected, 1e-9), "variance equals the full correlated gradient sum");
    CHECK(e->prop(v, u, corr, &value, &sd_nogr, &note, NULL, NULL) == 0, "call without out_grad");
    CHECK(same_bits(sd, sd_nogr), "out_grad does not change the result");
    CHECK(e->prop(v, u, NULL, &value, &sd_ind, &note, g, NULL) == 0, "independent call");
    CHECK(sd_ind != sd, "correlation changes the deviation");
    CHECK(e->prop(v, u, eye, &value, &sd_eye, &note, NULL, NULL) == 0, "identity corr");
    CHECK(near(sd_eye, sd_ind, 1e-12), "identity correlation equals NULL correlation");
}

/* Scenario: Linked and exact inputs, second part: exact inputs and gradient order. */
static void exact_inputs(void) {
    const struct entry *e = find("shah_condensation_htc");
    const double v[3] = {500.0, 0.3, 0.1};
    const double only_first[3] = {5.0, 0.0, 0.0};
    const double zero[3] = {0.0, 0.0, 0.0};
    double g[3] = {0};
    double value = 0.0;
    double sd = 1.0;
    int32_t note = 0;
    CHECK(e->prop(v, only_first, NULL, &value, &sd, &note, g, NULL) == 0, "one uncertain input");
    CHECK(near(sd, fabs(g[0]) * 5.0, 1e-12), "gradient index 0 is the first input");
    CHECK(e->prop(v, zero, NULL, &value, &sd, &note, g, NULL) == 0, "all-exact call");
    CHECK(sd == 0.0, "all-exact uncertainty is zero");
}

/* Scenario: Input limit warning. */
static void input_limit_warning(void) {
    const struct entry *e = find("thom_void_fraction");
    double v[2] = {0.999, 20.0};
    double u[2] = {0.01, 0.0};
    double value = 0.0;
    double sd = 0.0;
    int32_t note = 0;
    const char *text = NULL;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0, "status zero");
    CHECK(note == 1 + 256 * 1, "note is near_limit of input 1");
    CHECK(isfinite(value), "the value stays valid");
    CHECK(sd > 0.0, "the deviation stays valid");
    text = rm_fluidtwophase_note_text(note);
    CHECK(strstr(text, "near_limit") != NULL, "static text names the kind");
    CHECK(strstr(text, "input 1 ") != NULL, "static text names the input");
    CHECK(rm_fluid_twophase_note_text(note) == text, "alias returns the same static text");
    v[0] = 0.5;
    u[1] = 15.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0, "second input call");
    CHECK(note == 1 + 256 * 2, "second input is named");
    u[1] = 0.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0, "in range call");
    CHECK(note == 0, "no note in range");
    CHECK(strcmp(rm_fluidtwophase_note_text(0), "nothing to report") == 0, "text of note 0");
}

/* Scenario: Correlated corners. chisholm_b_coefficient has a corner at mass_flux = 500. */
static void correlated_corners(void) {
    const struct entry *e = find("chisholm_b_coefficient");
    double v[2] = {5.0, 500.0};
    double u[2] = {0.0, 1.0};
    double g[2] = {0};
    double value = 0.0;
    double sd = 0.0;
    int32_t note = 0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "status zero at the corner");
    CHECK((note & 255) == 1, "kind is near_limit");
    CHECK((note >> 8) == 2, "the note names mass_flux");
    CHECK(near(sd, fabs(g[1]) * u[1], 1e-9), "scaled gradient reproduces the reported deviation");
    v[1] = 800.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "call away from the seam");
    CHECK(note == 0, "no note far from the seam");
    u[1] = 0.0;
    v[1] = 500.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "exact corner");
    CHECK(sd == 0.0, "exact corner has zero deviation");
    CHECK(isfinite(g[0]) && isfinite(g[1]), "exact corner has a finite gradient");
}

/* Scenario: Partial jump. These functions have one output, so a jump leaves no output (status 6). */
static void partial_jump(void) {
    const struct entry *e = find("chisholm_b_coefficient");
    double v[2] = {9.5, 300.0};
    const double u[2] = {0.1, 3.0};
    double value = 7.0;
    double sd = 7.0;
    double g[2] = {7.0, 7.0};
    int32_t note = 77;
    rm_fluidtwophase_error_detail d;
    int32_t status = e->prop(v, u, NULL, &value, &sd, &note, g, &d);
    CHECK(status == RM_FLUIDTWOPHASE_UNAVAILABLE, "jump gives the unavailable status");
    CHECK(value == 7.0 && sd == 7.0 && note == 77, "scalar outputs unchanged");
    CHECK(g[0] == 7.0 && g[1] == 7.0, "gradient unchanged");
    v[0] = 5.0;
    v[1] = 800.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "away from the jump the result is valid");
}

struct sentinel {
    double value;
    double sd;
    double g[2];
    int32_t note;
};

static void reset(struct sentinel *s) {
    s->value = 7.0;
    s->sd = 7.0;
    s->g[0] = 7.0;
    s->g[1] = 7.0;
    s->note = 77;
}

static int untouched(const struct sentinel *s) {
    return s->value == 7.0 && s->sd == 7.0 && s->g[0] == 7.0 && s->g[1] == 7.0 && s->note == 77;
}

static int32_t call(const struct entry *e, const double *v, const double *u, const double *corr,
                    struct sentinel *s, rm_fluidtwophase_error_detail *d) {
    return e->prop(v, u, corr, &s->value, &s->sd, &s->note, s->g, d);
}

/* Scenario: Atomic propagation errors. */
static void bad_deviations(void) {
    const struct entry *e = find("thom_void_fraction");
    const double v[2] = {0.3, 20.0};
    const double bad[3] = {-1.0, INFINITY, NAN};
    struct sentinel s;
    rm_fluidtwophase_error_detail d;
    for (int i = 0; i < 3; i++) {
        const double u[2] = {0.01, bad[i]};
        reset(&s);
        CHECK(call(e, v, u, NULL, &s, &d) == 1 + 256 * 2, "bad std_dev is invalid input at std_devs");
        CHECK(strcmp(d.field, "std_dev") == 0, "detail names std_dev");
        CHECK(untouched(&s), "outputs unchanged after bad std_dev");
    }
}

static void bad_values_and_corr(void) {
    const struct entry *e = find("thom_void_fraction");
    const double v_bad[2] = {2.0, 20.0};
    const double v[2] = {0.3, 20.0};
    const double u[2] = {0.01, 0.1};
    const double bad_corr[4] = {1, 0.5, 0.2, 1};
    struct sentinel s;
    rm_fluidtwophase_error_detail d;
    reset(&s);
    CHECK(call(e, v_bad, u, NULL, &s, &d) == 1 + 256 * 1, "out-of-range value is invalid input at x");
    CHECK(strcmp(d.field, "x") == 0, "detail names x");
    CHECK(untouched(&s), "outputs unchanged after bad value");
    CHECK(call(e, v, u, bad_corr, &s, &d) == 1 + 256 * 3, "asymmetric corr is rejected");
    CHECK(strcmp(d.field, "corr") == 0, "detail names corr");
    CHECK(untouched(&s), "outputs unchanged after bad corr");
}

static void null_pointers(void) {
    const struct entry *e = find("thom_void_fraction");
    const double v[2] = {0.3, 20.0};
    const double u[2] = {0.01, 0.1};
    struct sentinel s;
    reset(&s);
    CHECK(e->prop(NULL, u, NULL, &s.value, &s.sd, &s.note, s.g, NULL) == 3 + 256 * 1, "NULL values");
    CHECK(e->prop(v, NULL, NULL, &s.value, &s.sd, &s.note, s.g, NULL) == 3 + 256 * 2, "NULL std_devs");
    CHECK(e->prop(v, u, NULL, NULL, &s.sd, &s.note, s.g, NULL) == 3 + 256 * 4, "NULL out_value");
    CHECK(e->prop(v, u, NULL, &s.value, NULL, &s.note, s.g, NULL) == 3 + 256 * 5, "NULL out_std_dev");
    CHECK(e->prop(v, u, NULL, &s.value, &s.sd, NULL, s.g, NULL) == 3 + 256 * 6, "NULL out_note");
    CHECK(untouched(&s), "outputs unchanged after NULL pointers");
}

static void jump_and_f32(void) {
    const struct entry *j = find("chisholm_b_coefficient");
    const struct entry *e = find("thom_void_fraction");
    const double jv[2] = {9.5, 300.0};
    const double ju[2] = {0.1, 3.0};
    float fv[2] = {0.3F, 20.0F};
    float fu[2] = {0.01F, 0.1F};
    float fg[2] = {0};
    float fval = 7.0F;
    float fsd = 7.0F;
    int32_t fnote = 0;
    struct sentinel s;
    rm_fluidtwophase_error_detail d;
    reset(&s);
    CHECK(call(j, jv, ju, NULL, &s, &d) == RM_FLUIDTWOPHASE_UNAVAILABLE, "jump with no available output");
    CHECK(untouched(&s), "outputs unchanged after a jump");
    CHECK(e->prop32(fv, fu, NULL, &fval, &fsd, &fnote, fg, NULL) == 0, "f32 call");
    CHECK(fabs((double)fval - 0.8955223880597015) < 1e-6, "f32 value");
    CHECK(fsd > 0.0F, "f32 deviation");
    fu[0] = -1.0F;
    fval = 7.0F;
    CHECK(e->prop32(fv, fu, NULL, &fval, &fsd, &fnote, fg, &d) == 1 + 256 * 2, "f32 error status");
    CHECK(fval == 7.0F, "f32 output unchanged");
}

/* FNV-1a of the C header, including the additive integer and ratio forms. */
static uint64_t fnv(const unsigned char *p, size_t n) {
    uint64_t h = 0xcbf29ce484222325ULL;
    for (size_t i = 0; i < n; i++) {
        h = (h ^ p[i]) * 0x100000001b3ULL;
    }
    return h;
}

/* Scenario: Plain ABI preservation. */
static void header_unchanged(const char *header_path) {
    static unsigned char buf[1 << 20];
    FILE *f = fopen(header_path, "rb");
    size_t n = 0;
    if (f != NULL) {
        n = fread(buf, 1, sizeof buf, f);
        (void)fclose(f);
    }
    CHECK(n == 43564U, "C header has its expected size");
    CHECK(fnv(buf, n) == 0x0508a17df5595573ULL, "C header matches its ABI snapshot");
}

static void abi_numbers(void) {
    CHECK(RM_FLUIDTWOPHASE_OK == 0, "ok is 0");
    CHECK(RM_FLUIDTWOPHASE_INVALID_INPUT == 1, "invalid input is 1");
    CHECK(RM_FLUIDTWOPHASE_NO_VALUE == 2, "no value is 2");
    CHECK(RM_FLUIDTWOPHASE_NULL_POINTER == 3, "null pointer is 3");
    CHECK(RM_FLUIDTWOPHASE_PANIC == 4, "panic is 4");
    CHECK(RM_FLUIDTWOPHASE_UNKNOWN_ERROR == 5, "unknown error is 5");
    CHECK(RM_FLUIDTWOPHASE_UNAVAILABLE == 6, "unavailable is 6");
    CHECK(sizeof(rm_measured) == 16, "rm_measured size");
    CHECK(sizeof(rm_measured_out) == 24, "rm_measured_out size");
    CHECK(sizeof(rm_measured_f32) == 8, "rm_measured_f32 size");
    CHECK(sizeof(rm_measured_out_f32) == 12, "rm_measured_out_f32 size");
    CHECK(offsetof(rm_measured, std_dev) == 8, "rm_measured offset");
    CHECK(offsetof(rm_measured_out, note) == 16, "rm_measured_out offset");
    CHECK(offsetof(rm_measured_f32, std_dev) == 4, "rm_measured_f32 offset");
    CHECK(offsetof(rm_measured_out_f32, note) == 8, "rm_measured_out_f32 offset");
}

/* Variance from the gradient and the correlation matrix, for n inputs. */
static double gradient_variance(const double *g, const double *u, const double *corr, int n) {
    double sum = 0.0;
    for (int i = 0; i < n; i++) {
        for (int j = 0; j < n; j++) {
            sum += g[i] * g[j] * u[i] * u[j] * corr[i * n + j];
        }
    }
    return sum;
}

/* Scenario: The five basic functions: correlated inputs, exact inputs and the limit of x. */
static void basic_one(const struct entry *e, int k) {
    double v[6] = {0.3, 1000.0, 1.0, 1e-3, 1.8e-5, 2.0};
    double u[6] = {0.003, 10.0, 0.01, 1e-5, 1.8e-7, 0.02};
    double corr[36] = {0};
    double g[6] = {0};
    double value = 0.0;
    double sd = 0.0;
    double sd_ind = 0.0;
    int32_t note = 0;
    int n = e->n;
    CHECK(n == (k == 4 ? 6 : 5), "input count of a basic function");
    for (int i = 0; i < n; i++) {
        corr[i * n + i] = 1.0;
    }
    /* Every pair is correlated, so that each function has two inputs with a nonzero gradient. */
    for (int i = 0; i < n; i++) {
        for (int j = 0; j < n; j++) {
            if (i != j) {
                corr[i * n + j] = 0.4;
            }
        }
    }
    CHECK(e->prop(v, u, corr, &value, &sd, &note, g, NULL) == 0, "correlated basic call");
    CHECK(near(sd * sd, gradient_variance(g, u, corr, n), 1e-9),
          "basic variance equals the correlated gradient sum");
    CHECK(e->prop(v, u, NULL, &value, &sd_ind, &note, g, NULL) == 0, "independent basic call");
    CHECK(sd_ind != sd, "correlation changes the basic deviation");
    for (int i = 0; i < n; i++) {
        u[i] = 0.0;
    }
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "exact basic call");
    CHECK(sd == 0.0 && note == 0, "exact basic inputs give zero deviation");
    /* x = 0.999 with a deviation of 0.01 is within 2 deviations of the limit 1. */
    v[0] = 0.999;
    u[0] = 0.01;
    if (k != 3) {
        CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0, "basic call at a limit");
        CHECK(note == 1 + 256 * 1, "x near 1 gives near_limit for x");
    }
}

static void basic_five(void) {
    static const char *const names[5] = {"homogeneous_void_fraction", "homogeneous_density",
                                         "mcadams_viscosity", "lockhart_martinelli_xtt",
                                         "slip_void_fraction"};
    for (int k = 0; k < 5; k++) {
        basic_one(find(names[k]), k);
    }
}

int main(int argc, char **argv) {
    reference_propagation(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    linked_and_exact();
    exact_inputs();
    input_limit_warning();
    correlated_corners();
    partial_jump();
    basic_five();
    bad_deviations();
    bad_values_and_corr();
    null_pointers();
    jump_and_f32();
    header_unchanged(argc > 2 ? argv[2] : "capi/include/ricemath_fluidtwophase.h");
    abi_numbers();
    if (failures != 0) {
        printf("propagate: %d failures\n", failures);
        return 1;
    }
    printf("propagate: all passed\n");
    return 0;
}
