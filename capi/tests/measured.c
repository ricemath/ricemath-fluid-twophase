/* C99 tests of the rm_fluid_twophase_<name>_u and _f32_u exports. Scenario names follow the
 * acceptance criteria. Run: measured [path of uncertain_reference.tsv]. Exit 0 when all pass. */
#include <math.h>
#include <pthread.h>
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
typedef int32_t (*meas_fn)(const rm_measured *, rm_measured_out *, rm_fluidtwophase_error_detail *);
typedef int32_t (*meas32_fn)(const rm_measured_f32 *, rm_measured_out_f32 *,
                             rm_fluidtwophase_error_detail *);
#include "propagate_table.h"
#include "measured_table.h"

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

static int bits64(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int bits32(float a, float b) {
    uint32_t x = 0;
    uint32_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static int same_out(const rm_measured_out *a, const rm_measured_out *b) {
    return bits64(a->value, b->value) && bits64(a->std_dev, b->std_dev) && a->note == b->note;
}

static int index_of(const char *name) {
    for (size_t i = 0; i < TABLE_LEN; i++) {
        if (strcmp(TABLE[i].name, name) == 0) {
            return (int)i;
        }
    }
    return -1;
}

/* One row: the measured calls give the same bits as the propagate calls. Returns 1 on success. */
static int compare_row(int idx, const double *v, int use_std) {
    const struct entry *e = &TABLE[idx];
    const struct mentry *m = &MTABLE[idx];
    int n = e->n;
    double u[MAXN] = {0};
    double grad[MAXN] = {0};
    double plain = 0.0;
    double value = 0.0;
    double sd = 0.0;
    int32_t note = -1;
    float vf[MAXN] = {0};
    float uf[MAXN] = {0};
    float gradf[MAXN] = {0};
    float valuef = 0.0f;
    float sdf = 0.0f;
    int32_t notef = -1;
    rm_measured in[MAXN];
    rm_measured_f32 inf[MAXN];
    rm_measured_out out = {0.0, 0.0, -1};
    rm_measured_out_f32 outf = {0.0f, 0.0f, -1};
    int ok = 1;
    for (int i = 0; i < n; i++) {
        u[i] = use_std ? 1e-6 * fmax(fabs(v[i]), 1e-3) : 0.0;
        vf[i] = (float)v[i];
        uf[i] = (float)u[i];
        in[i].value = v[i];
        in[i].std_dev = u[i];
        inf[i].value = vf[i];
        inf[i].std_dev = uf[i];
    }
    ok &= e->plain(v, &plain) == 0;
    ok &= e->prop(v, u, NULL, &value, &sd, &note, grad, NULL) == 0;
    ok &= m->meas(in, &out, NULL) == 0;
    ok &= bits64(out.value, value) && bits64(out.std_dev, sd) && out.note == note;
    ok &= bits64(out.value, plain);
    if (!use_std) {
        ok &= out.std_dev == 0.0 && out.note == 0;
    }
    ok &= e->prop32(vf, uf, NULL, &valuef, &sdf, &notef, gradf, NULL) == 0;
    ok &= m->meas32(inf, &outf, NULL) == 0;
    ok &= bits32(outf.value, valuef) && bits32(outf.std_dev, sdf) && outf.note == notef;
    return ok;
}

/* Rows of the reference file, kept for the replay and for the thread scenario. */
static int row_idx[400];
static double row_v[400][MAXN];
static double row_ref[400];
static int rows = 0;

static void load_rows(const char *path) {
    FILE *f = fopen(path, "r");
    char line[4096];
    CHECK(f != NULL, "reference file opens");
    if (f == NULL) {
        return;
    }
    while (rows < 400 && fgets(line, sizeof line, f) != NULL) {
        const char *name = strtok(line, "\t\n");
        int idx = -1;
        int count = 0;
        double field[2 * MAXN + 4] = {0};
        if (name == NULL || name[0] == '#') {
            continue;
        }
        idx = index_of(name);
        if (idx < 0) {
            continue;
        }
        (void)strtok(NULL, "\t\n");
        for (const char *t = strtok(NULL, "\t\n"); t != NULL && count < 2 * MAXN + 4;
             t = strtok(NULL, "\t\n")) {
            field[count++] = strtod(t, NULL);
        }
        if (count != 2 * TABLE[idx].n + 1) {
            continue;
        }
        row_idx[rows] = idx;
        memcpy(row_v[rows], field, sizeof(double) * (size_t)TABLE[idx].n);
        row_ref[rows] = field[TABLE[idx].n];
        rows++;
    }
    (void)fclose(f);
}

static void scenario_shared_abi(void) {
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, value) == 0 &&
              offsetof(rm_measured, std_dev) == 8,
          "rm_measured layout");
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4,
          "rm_measured_f32 layout");
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, std_dev) == 8 &&
              offsetof(rm_measured_out, note) == 16,
          "rm_measured_out layout");
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8,
          "rm_measured_out_f32 layout");
}

static void scenario_reference_replay(void) {
    int ok_rows = 0;
    for (int r = 0; r < rows; r++) {
        const struct entry *e = &TABLE[row_idx[r]];
        double plain = 0.0;
        double v[MAXN];
        rm_measured in[MAXN];
        rm_measured_out out;
        memcpy(v, row_v[r], sizeof v);
        CHECK(compare_row(row_idx[r], v, 1), "measured matches propagate and plain bits");
        CHECK(compare_row(row_idx[r], v, 0), "all-exact measured inputs give zero deviation");
        for (int i = 0; i < e->n; i++) {
            in[i].value = v[i];
            in[i].std_dev = 0.0;
        }
        CHECK(MTABLE[row_idx[r]].meas(in, &out, NULL) == 0, "measured call succeeds");
        CHECK(e->plain(v, &plain) == 0, "plain call succeeds");
        CHECK(fabs(out.value - row_ref[r]) <= 1e-9 * fabs(row_ref[r]) + 1e-30,
              "value agrees with the reference");
        ok_rows++;
    }
    CHECK(ok_rows >= 50, "at least 50 reference rows replayed");
    printf("measured reference rows replayed: %d\n", ok_rows);
}

static void scenario_notes_and_errors(void) {
    for (int r = 0; r < rows; r++) {
        int idx = row_idx[r];
        int n = TABLE[idx].n;
        rm_measured in[MAXN];
        rm_measured_out out;
        rm_measured_out sentinel = {1.25, 2.5, 77};
        rm_fluidtwophase_error_detail d;
        int32_t status;
        for (int i = 0; i < n; i++) {
            in[i].value = row_v[r][i];
            in[i].std_dev = 1e-6 * fmax(fabs(row_v[r][i]), 1e-3);
        }
        CHECK(MTABLE[idx].meas(in, &out, NULL) == 0, "ordinary call has status zero");
        CHECK(strlen(rm_fluid_twophase_note_text(out.note)) > 0, "note has static text");
        if (r % 7 == 0) {
            rm_measured saved = in[n - 1];
            in[n - 1].std_dev = -1.0;
            out = sentinel;
            memset(&d, 0, sizeof d);
            status = MTABLE[idx].meas(in, &out, &d);
            CHECK(status != 0 && (status & 255) == 1, "bad std_dev gives invalid_input");
            CHECK(strcmp(d.field, "std_dev") == 0, "the detail names std_dev");
            CHECK(same_out(&out, &sentinel), "output memory is unchanged");
            in[n - 1] = saved;
            in[0].std_dev = NAN;
            out = sentinel;
            CHECK(MTABLE[idx].meas(in, &out, NULL) != 0, "NaN std_dev fails");
            CHECK(same_out(&out, &sentinel), "output unchanged after NaN std_dev");
            in[0].std_dev = 0.0;
            in[0].value = NAN;
            out = sentinel;
            CHECK(MTABLE[idx].meas(in, &out, NULL) != 0, "NaN nominal fails");
            CHECK(same_out(&out, &sentinel), "output unchanged after bad input");
        }
    }
    {
        /* Required NULL pointers: out, and the phases pointer of zivi_void_fraction. */
        rm_measured x = {0.3, 0.0};
        rm_measured_out sentinel = {1.25, 2.5, 77};
        rm_measured_out out = sentinel;
        rm_fluid_twophase_phases_u ph = {{1000.0, 0.0}, {1.2, 0.0}, {1e-3, 0.0}, {1e-5, 0.0}};
        rm_fluidtwophase_error_detail d;
        int32_t s = rm_fluid_twophase_zivi_void_fraction_u(x, &ph, NULL, &d);
        CHECK((s & 255) == 3 && s >> 8 == 3, "NULL out is kind 3 at its argument position");
        s = rm_fluid_twophase_zivi_void_fraction_u(x, NULL, &out, &d);
        CHECK((s & 255) == 3 && s >> 8 == 2, "NULL phases is kind 3 at argument 2");
        CHECK(same_out(&out, &sentinel), "output unchanged after NULL phases");
        CHECK(rm_fluid_twophase_zivi_void_fraction_u(x, &ph, &out, NULL) == 0, "valid call, no detail");
    }
}

struct job {
    int first;
    unsigned ok;
};

static void *worker(void *arg) {
    struct job *j = (struct job *)arg;
    j->ok = 1;
    for (int rep = 0; rep < 20; rep++) {
        for (int r = j->first; r < rows; r += 4) {
            double v[MAXN];
            rm_measured in[MAXN];
            rm_measured_out bad;
            rm_fluidtwophase_error_detail d;
            int n = TABLE[row_idx[r]].n;
            memcpy(v, row_v[r], sizeof v);
            if (!compare_row(row_idx[r], v, 1)) {
                j->ok = 0;
            }
            for (int i = 0; i < n; i++) {
                in[i].value = v[i];
                in[i].std_dev = (i == 0) ? -1.0 : 0.0;
            }
            if (MTABLE[row_idx[r]].meas(in, &bad, &d) == 0 || strcmp(d.field, "std_dev") != 0) {
                j->ok = 0;
            }
            if (strlen(rm_fluid_twophase_note_text(256 + 1)) == 0) {
                j->ok = 0;
            }
        }
    }
    return NULL;
}

static void scenario_threads(void) {
    pthread_t t[4];
    struct job jobs[4];
    for (int i = 0; i < 4; i++) {
        jobs[i].first = i;
        jobs[i].ok = 0;
        CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0, "thread starts");
    }
    for (int i = 0; i < 4; i++) {
        (void)pthread_join(t[i], NULL);
        CHECK(jobs[i].ok == 1, "thread results match the single-thread results");
    }
}

int main(int argc, char **argv) {
    load_rows(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
    scenario_shared_abi();
    scenario_reference_replay();
    scenario_notes_and_errors();
    scenario_threads();
    CHECK(MTABLE[0].meas != NULL && TABLE_LEN == sizeof MTABLE / sizeof MTABLE[0],
          "every in-scope function has a measured form");
    printf("%s (%d failures)\n", failures == 0 ? "PASS" : "FAIL", failures);
    return failures == 0 ? 0 : 1;
}
