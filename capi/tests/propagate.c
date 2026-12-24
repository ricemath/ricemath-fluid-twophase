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
static int failures = 0;
#define CHECK(cond, what)                                                       \
    do {                                                                        \
        if (!(cond)) {                                                          \
            printf("FAIL %s:%d %s\n", __FILE__, __LINE__, what);                \
            failures++;                                                         \
        }                                                                       \
    } while (0)

static const struct entry *lookup(const char *name) {
    size_t i;
    for (i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) return &TABLE[i];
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

static int near(double a, double b, double rel) {
    return fabs(a - b) <= rel * fabs(b) + 1e-30;
}

static int same_bits(double a, double b) { return memcmp(&a, &b, sizeof a) == 0; }

/* Scenario: Reference propagation. */
static void reference_propagation(const char *path) {
    FILE *f = fopen(path, "r");
    char line[4096];
    int rows = 0;
    CHECK(f != NULL, "reference file opens");
    if (f == NULL) return;
    while (fgets(line, sizeof line, f) != NULL) {
        double field[2 * MAXN + 4] = {0};
        const struct entry *e;
        char *tok;
        int count = 0, n, i;
        double v[MAXN], u[MAXN], zero[MAXN], grad[MAXN], value, sd, plain, var = 0.0;
        int32_t note = -1;
        if (line[0] == '#') continue;
        tok = strtok(line, "\t\n");
        if (tok == NULL) continue;
        e = lookup(tok);
        if (e == NULL) continue;
        strtok(NULL, "\t\n");
        while ((tok = strtok(NULL, "\t\n")) != NULL && count < 2 * MAXN + 4) field[count++] = strtod(tok, NULL);
        n = e->n;
        CHECK(count == 2 * n + 1, "row has inputs, value and derivatives");
        if (count != 2 * n + 1) continue;
        for (i = 0; i < n; i++) {
            v[i] = field[i];
            u[i] = 1e-6 * fmax(fabs(v[i]), 1e-3);
            zero[i] = 0.0;
        }
        CHECK(e->plain(v, &plain) == 0, "plain call succeeds");
        CHECK(e->prop(v, u, NULL, &value, &sd, &note, grad, NULL) == 0, "propagate succeeds");
        CHECK(same_bits(value, plain), "nominal value has the bits of the plain result");
        CHECK(near(value, field[n], 1e-9), "value agrees with the reference");
        for (i = 0; i < n; i++) {
            CHECK(near(grad[i], field[n + 1 + i], 1e-8) || fabs(grad[i] - field[n + 1 + i]) < 1e-30,
                  "gradient agrees with the reference");
            var += grad[i] * grad[i] * u[i] * u[i];
        }
        if (note == 0) CHECK(near(sd, sqrt(var), 1e-9), "std_dev is the root of the gradient sum");
        /* All inputs exact: no uncertainty, derivatives still given. */
        CHECK(e->prop(v, zero, NULL, &value, &sd, &note, grad, NULL) == 0, "exact call succeeds");
        CHECK(sd == 0.0 && note == 0, "all-exact std_dev is zero and no note");
        for (i = 0; i < n; i++) {
            CHECK(near(grad[i], field[n + 1 + i], 1e-8) || fabs(grad[i] - field[n + 1 + i]) < 1e-30,
                  "exact-input derivative agrees with the reference");
        }
        rows++;
    }
    fclose(f);
    CHECK(rows >= 50, "at least 50 reference rows replayed");
    printf("reference rows replayed: %d\n", rows);
}

/* Scenario: Linked and exact inputs. */
static void linked_and_exact(void) {
    const struct entry *e = find("shah_condensation_htc");
    double v[3] = {500.0, 0.3, 0.1}, u[3] = {5.0, 0.01, 0.005};
    double corr[9] = {1, 0.5, -0.25, 0.5, 1, 0.3, -0.25, 0.3, 1};
    double g[3], value, sd, sd_ind, sd_nogr, expected = 0.0;
    int32_t note;
    int i, j;
    CHECK(e != NULL, "function present");
    CHECK(e->prop(v, u, corr, &value, &sd, &note, g, NULL) == 0, "correlated call");
    for (i = 0; i < 3; i++)
        for (j = 0; j < 3; j++) expected += g[i] * g[j] * u[i] * u[j] * corr[i * 3 + j];
    CHECK(near(sd * sd, expected, 1e-9), "variance equals the full correlated gradient sum");
    CHECK(e->prop(v, u, corr, &value, &sd_nogr, &note, NULL, NULL) == 0, "call without out_grad");
    CHECK(same_bits(sd, sd_nogr), "out_grad does not change the result");
    CHECK(e->prop(v, u, NULL, &value, &sd_ind, &note, g, NULL) == 0, "independent call");
    CHECK(sd_ind != sd, "correlation changes the deviation");
    {
        double eye[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1}, sd_eye;
        CHECK(e->prop(v, u, eye, &value, &sd_eye, &note, NULL, NULL) == 0, "identity corr");
        CHECK(near(sd_eye, sd_ind, 1e-12), "identity correlation equals NULL correlation");
    }
    /* Row-major output by input: the gradient of an exact-except-one call is the single slope. */
    {
        double only_h[3] = {5.0, 0.0, 0.0}, gh[3], s1;
        CHECK(e->prop(v, only_h, NULL, &value, &s1, &note, gh, NULL) == 0, "one uncertain input");
        CHECK(near(s1, fabs(gh[0]) * 5.0, 1e-12), "gradient index 0 is the first input");
    }
    {
        double zero[3] = {0, 0, 0}, s0 = 1.0;
        CHECK(e->prop(v, zero, corr, &value, &s0, &note, g, NULL) == 0 && s0 == 0.0, "all-exact");
    }
}

/* Scenario: Input limit warning. */
static void input_limit_warning(void) {
    const struct entry *e = find("thom_void_fraction");
    double v[2] = {0.999, 20.0}, u[2] = {0.01, 0.0}, value, sd;
    int32_t note = 0;
    const char *text;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0, "status zero");
    CHECK(note == 1 + 256 * 1, "note is near_limit of input 1");
    CHECK(isfinite(value) && sd > 0.0, "full result stays valid");
    text = rm_fluidtwophase_note_text(note);
    CHECK(strstr(text, "near_limit") != NULL && strstr(text, "input 1 ") != NULL, "static text names input");
    CHECK(rm_fluid_twophase_note_text(note) == text, "alias returns the same static text");
    v[0] = 0.5;
    u[0] = 0.01;
    u[1] = 15.0; /* gamma 20 - 30 < 0 */
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0 && note == 1 + 256 * 2, "second input");
    u[1] = 0.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, NULL, NULL) == 0 && note == 0, "no note in range");
    CHECK(strcmp(rm_fluidtwophase_note_text(0), "nothing to report") == 0, "text of note 0");
}

/* Scenario: Correlated corners. chisholm_b_coefficient has a corner at mass_flux = 500. */
static void correlated_corners(void) {
    const struct entry *e = find("chisholm_b_coefficient");
    double v[2] = {5.0, 500.0}, u[2] = {0.0, 1.0}, value, sd, g[2], sd_out, total = 0.0;
    double g_far[2], sd_far;
    int32_t note = 0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "status zero at the corner");
    CHECK((note & 255) == 1 && note >> 8 == 2, "near_limit naming mass_flux");
    sd_out = fabs(g[1]) * u[1];
    total = sd_out;
    CHECK(near(sd, total, 1e-9), "scaled gradient reproduces the reported deviation");
    v[1] = 800.0; /* away from the corner */
    CHECK(e->prop(v, u, NULL, &value, &sd_far, &note, g_far, NULL) == 0 && note == 0, "no note far from seam");
    /* An exact corner: no division by zero. */
    u[1] = 0.0;
    v[1] = 500.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "exact corner");
    CHECK(sd == 0.0 && isfinite(g[0]) && isfinite(g[1]), "finite gradient, zero deviation");
}

/* Scenario: Partial jump. These functions have one output, so a jump leaves no output (status 6);
 * an unaffected input range stays valid. */
static void partial_jump(void) {
    const struct entry *e = find("chisholm_b_coefficient");
    double v[2] = {9.5, 300.0}, u[2] = {0.1, 3.0}, value = 7.0, sd = 7.0, g[2] = {7.0, 7.0};
    int32_t note = 77;
    rm_fluidtwophase_error_detail d;
    int32_t status = e->prop(v, u, NULL, &value, &sd, &note, g, &d);
    CHECK(status == RM_FLUIDTWOPHASE_UNAVAILABLE, "jump gives the unavailable status");
    CHECK(value == 7.0 && sd == 7.0 && note == 77 && g[0] == 7.0 && g[1] == 7.0, "outputs unchanged");
    v[0] = 5.0;
    v[1] = 800.0;
    CHECK(e->prop(v, u, NULL, &value, &sd, &note, g, NULL) == 0, "away from the jump the result is valid");
}

/* Scenario: Atomic propagation errors. */
static void atomic_errors(void) {
    const struct entry *e = find("thom_void_fraction");
    double v[2] = {0.3, 20.0}, u[2] = {0.01, 0.1}, value = 7.0, sd = 7.0, g[2] = {7.0, 7.0};
    int32_t note = 77, status;
    rm_fluidtwophase_error_detail d;
    double bad[3] = {-1.0, INFINITY, NAN};
    int i;
#define UNTOUCHED() (value == 7.0 && sd == 7.0 && note == 77 && g[0] == 7.0 && g[1] == 7.0)
    for (i = 0; i < 3; i++) {
        double ub[2] = {0.01, 0.1};
        ub[1] = bad[i];
        status = e->prop(v, ub, NULL, &value, &sd, &note, g, &d);
        CHECK(status == 1 + 256 * 2, "bad std_dev is invalid input at std_devs");
        CHECK(strcmp(d.field, "std_dev") == 0 && d.code == status, "detail names std_dev");
        CHECK(UNTOUCHED(), "outputs unchanged after bad std_dev");
    }
    v[0] = 2.0;
    status = e->prop(v, u, NULL, &value, &sd, &note, g, &d);
    CHECK(status == 1 + 256 * 1 && strcmp(d.field, "x") == 0, "out-of-range value names x");
    CHECK(UNTOUCHED(), "outputs unchanged after bad value");
    v[0] = 0.3;
    {
        double bad_corr[4] = {1, 0.5, 0.2, 1};
        status = e->prop(v, u, bad_corr, &value, &sd, &note, g, &d);
        CHECK(status == 1 + 256 * 3 && strcmp(d.field, "corr") == 0, "asymmetric corr is rejected");
        CHECK(UNTOUCHED(), "outputs unchanged after bad corr");
    }
    CHECK(e->prop(NULL, u, NULL, &value, &sd, &note, g, &d) == 3 + 256 * 1, "NULL values");
    CHECK(e->prop(v, NULL, NULL, &value, &sd, &note, g, &d) == 3 + 256 * 2, "NULL std_devs");
    CHECK(e->prop(v, u, NULL, NULL, &sd, &note, g, &d) == 3 + 256 * 4, "NULL out_value");
    CHECK(e->prop(v, u, NULL, &value, NULL, &note, g, &d) == 3 + 256 * 5, "NULL out_std_dev");
    CHECK(e->prop(v, u, NULL, &value, &sd, NULL, g, &d) == 3 + 256 * 6, "NULL out_note");
    CHECK(UNTOUCHED(), "outputs unchanged after NULL pointers");
    {
        const struct entry *j = find("chisholm_b_coefficient");
        double jv[2] = {9.5, 300.0}, ju[2] = {0.1, 3.0};
        CHECK(j->prop(jv, ju, NULL, &value, &sd, &note, g, &d) == RM_FLUIDTWOPHASE_UNAVAILABLE, "jump");
        CHECK(UNTOUCHED(), "outputs unchanged after a jump");
    }
    /* f32 form: same behaviour on a valid call and an error. */
    {
        float fv[2] = {0.3f, 20.0f}, fu[2] = {0.01f, 0.1f}, fval = 7.0f, fsd = 7.0f, fg[2];
        int32_t fnote = 0;
        CHECK(e->prop32(fv, fu, NULL, &fval, &fsd, &fnote, fg, NULL) == 0, "f32 call");
        CHECK(fabs((double)fval - 0.8955223880597015) < 1e-6 && fsd > 0.0f, "f32 value");
        fu[0] = -1.0f;
        fval = 7.0f;
        CHECK(e->prop32(fv, fu, NULL, &fval, &fsd, &fnote, fg, &d) == 1 + 256 * 2 && fval == 7.0f, "f32 error");
    }
#undef UNTOUCHED
}

/* FNV-1a of the plain header at the baseline of this row. */
static uint64_t fnv(const unsigned char *p, size_t n) {
    uint64_t h = 0xcbf29ce484222325ULL;
    size_t i;
    for (i = 0; i < n; i++) h = (h ^ p[i]) * 0x100000001b3ULL;
    return h;
}

/* Scenario: Plain ABI preservation, and the layout of the types. */
static void plain_abi(const char *header_path) {
    static unsigned char buf[1 << 20];
    FILE *f = fopen(header_path, "rb");
    size_t n = 0;
    if (f != NULL) {
        n = fread(buf, 1, sizeof buf, f);
        fclose(f);
    }
    CHECK(n == 22849u, "plain header has its baseline size");
    CHECK(fnv(buf, n) == 0x154ab9507f2f37cdULL, "plain header is byte for byte unchanged");
    CHECK(RM_FLUIDTWOPHASE_OK == 0 && RM_FLUIDTWOPHASE_INVALID_INPUT == 1 && RM_FLUIDTWOPHASE_NO_VALUE == 2 &&
              RM_FLUIDTWOPHASE_NULL_POINTER == 3 && RM_FLUIDTWOPHASE_PANIC == 4 &&
              RM_FLUIDTWOPHASE_UNKNOWN_ERROR == 5 && RM_FLUIDTWOPHASE_UNAVAILABLE == 6,
          "status numbers");
    CHECK(sizeof(rm_measured) == 16 && sizeof(rm_measured_out) == 24 && sizeof(rm_measured_f32) == 8 &&
              sizeof(rm_measured_out_f32) == 12,
          "type sizes");
    CHECK(offsetof(rm_measured, std_dev) == 8 && offsetof(rm_measured_out, std_dev) == 8 &&
              offsetof(rm_measured_out, note) == 16 && offsetof(rm_measured_f32, std_dev) == 4 &&
              offsetof(rm_measured_out_f32, note) == 8,
          "type offsets");
}

int main(int argc, char **argv) {
    reference_propagation(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    linked_and_exact();
    input_limit_warning();
    correlated_corners();
    partial_jump();
    atomic_errors();
    plain_abi(argc > 2 ? argv[2] : "capi/include/ricemath_fluidtwophase.h");
    if (failures != 0) {
        printf("propagate: %d failures\n", failures);
        return 1;
    }
    printf("propagate: all passed\n");
    return 0;
}
