/* Copyright (c) 2026 Kevin J. Rice */
/* SVERIF D5.2, D5.4, D5.5, D5.10, D5.13 in C: fixture stream bits, fresh points within k, one call
 * per error code with the *out rule. Usage: sverif_replay <fixture_results.tsv> <fresh_points.tsv> */
#include "ricemath_fluidtwophase.h"

#include <float.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef rm_fluidtwophase_error_detail Detail;
typedef int32_t (*Wrapper)(const double *a, double *out, Detail *detail);

/* The order is the function list of the reference stream (its column 3). */
#define FUNCTION_LIST \
  X(homogeneous_void_fraction, D(0), P(1)) X(homogeneous_density, D(0), P(1)) \
  X(mcadams_viscosity, D(0), P(1)) X(lockhart_martinelli_xtt, D(0), P(1)) \
  X(slip_void_fraction, D(0), P(1), D(5)) X(zivi_void_fraction, D(0), P(1)) \
  X(chisholm_void_fraction, D(0), P(1)) X(smith_void_fraction, D(0), P(1)) \
  X(armand_void_fraction, D(0), P(1)) X(lockhart_martinelli_void_fraction, D(0), P(1)) \
  X(martinelli_parameter, D(0), D(1)) X(chisholm_liquid_multiplier, D(0), D(1)) \
  X(chisholm_gas_multiplier, D(0), D(1)) X(lockhart_martinelli_gradient, D(0), D(1), D(2)) \
  X(equilibrium_quality, D(0), D(1), D(2)) X(two_phase_froude_number, D(0), D(1), D(2), D(3)) \
  X(two_phase_weber_number, D(0), D(1), D(2), D(3)) X(friction_gradient, D(0), D(1), D(2), D(3)) \
  X(muller_steinhagen_heck_gradient, D(0), D(1), D(2)) \
  X(superficial_gas_velocity, D(0), P(1), D(5)) X(superficial_liquid_velocity, D(0), P(1), D(5)) \
  X(slip_quality, D(0), P(1), D(5)) X(slip_ratio, D(0), D(1), P(2)) \
  X(friedel_multiplier, D(0), P(1), D(5), D(6), D(7), D(8), D(9), D(10)) \
  X(void_weighted_density, D(0), P(1)) X(momentum_density, D(0), D(1), P(2)) \
  X(hydrostatic_gradient, D(0), P(1), D(5), D(6)) X(gas_velocity, D(0), D(1), P(2), D(6)) \
  X(liquid_velocity, D(0), D(1), P(2), D(6)) \
  X(drift_flux_void_fraction, D(0), P(1), D(5), D(6), D(7)) \
  X(rouhani_axelsson_void_fraction, D(0), P(1), D(5), D(6), D(7)) \
  X(chisholm_b_coefficient, D(0), D(1)) X(chisholm_b_multiplier, D(0), D(1), D(2), D(3)) \
  X(chisholm_b_gradient, D(0), D(1), D(2), D(3)) \
  X(drift_flux_quality, D(0), P(1), D(5), D(6), D(7)) \
  X(total_superficial_velocity, D(0), P(1), D(5)) X(fauske_void_fraction, D(0), P(1)) \
  X(huq_loth_void_fraction, D(0), P(1)) X(baroczy_void_fraction, D(0), P(1)) \
  X(gronnerud_multiplier, D(0), P(1), D(5), D(6), D(7)) \
  X(gronnerud_gradient, D(0), P(1), D(5), D(6), D(7), D(8)) \
  X(gregory_scott_void_fraction, D(0), P(1)) \
  X(nicklin_wilkes_davidson_void_fraction, D(0), P(1), D(5), D(6), D(7)) \
  X(dix_void_fraction, D(0), P(1), D(5), D(6), D(7)) \
  X(rouhani_axelsson_2_void_fraction, D(0), P(1), D(5), D(6), D(7), D(8)) \
  X(acceleration_pressure_change, D(0), D(1), D(2), P(3), D(7), D(8), P(9)) \
  X(homogeneous_acceleration_pressure_change, D(0), D(1), P(2), D(6), P(7)) \
  X(thom_void_fraction, D(0), D(1)) \
  X(thom_boiling_superheat, D(0), D(1)) \
  X(cooper_pool_boiling_htc, D(0), D(1), D(2), D(3)) \
  X(chen_enhancement_factor, D(0)) \
  X(chen_suppression_factor, D(0)) \
  X(nusselt_vertical_condensation_htc, D(0), D(1), D(2), D(3), D(4), D(5), D(6), D(7)) \
  X(shah_condensation_htc, D(0), D(1), D(2)) \
  X(critical_pressure_ratio_leung, D(0)) \
  X(critical_mass_flux_leung, D(0), D(1), D(2)) \
  X(critical_slip_ratio_fauske, D(0), D(1)) \
  X(critical_slip_ratio_moody, D(0), D(1)) \
  X(fitting_multiplier_homogeneous, D(0), D(1), D(2)) \
  X(fitting_multiplier_chisholm, D(0), D(1), D(2), D(3))

#define D(i) ((R)a[(i)])
#define P(i) (&(PH){(R)a[(i)], (R)a[(i) + 1], (R)a[(i) + 2], (R)a[(i) + 3]})
#define R double
#define PH rm_fluidtwophase_phases
#define X(name, ...)                                                      \
  static int32_t d_##name(const double *a, double *out, Detail *detail) { \
    return rm_fluidtwophase_##name(__VA_ARGS__, out, detail);             \
  }
FUNCTION_LIST
#undef X
#undef R
#undef PH
#define R float
#define PH rm_fluidtwophase_phases_f32
#define X(name, ...)                                                              \
  static int32_t f_##name(const double *a, double *out, Detail *detail) {         \
    float result = 0.0F;                                                          \
    int32_t status = rm_fluidtwophase_##name##_f32(__VA_ARGS__, &result, detail); \
    if (status == 0) {                                                            \
      *out = (double)result;                                                      \
    }                                                                             \
    return status;                                                                \
  }
FUNCTION_LIST
#undef X

typedef struct Function { const char *name; Wrapper f64; Wrapper f32; } Function;

#define X(name, ...) {#name, d_##name, f_##name},
static const Function FUNCTIONS[] = {FUNCTION_LIST};
#undef X
#define FUNCTION_COUNT (sizeof FUNCTIONS / sizeof FUNCTIONS[0])
/* tests/sverif/generated/fresh_points.tsv holds 20 points for each of the first 47 functions; the
 * boiling and critical flow functions are replayed through the fixture stream. */
#define FRESH_FUNCTIONS 47L
#define MAX_ARGS 16
#define MAX_COLUMNS 10
#define SENTINEL 12345.0

static int failures = 0;
static double ph_base[5];

static void fail(const char *what, const char *where) {
  if (failures++ < 20) {
    fprintf(stderr, "sverif_replay: %s: %s\n", what, where);
  }
}

static uint64_t bits_of(double value) {
  uint64_t bits = 0;
  memcpy(&bits, &value, sizeof bits);
  return bits;
}

static double from_hex(const char *text, char **end) {
  uint64_t bits = (uint64_t)strtoull(text, end, 16);
  double value = 0.0;
  memcpy(&value, &bits, sizeof value);
  return value;
}

/* Reads space-separated reals (hex bit patterns when `hex`); returns the count, 0 on bad text. */
static size_t parse_args(const char *text, int hex, double *args) {
  size_t count = 0;
  const char *cursor = text;
  while (*cursor != '\0' && count < MAX_ARGS) {
    char *end = NULL;
    args[count++] = hex != 0 ? from_hex(cursor, &end) : strtod(cursor, &end);
    if (end == cursor) {
      return 0;
    }
    cursor = end + strspn(end, " ");
  }
  return count;
}

/* One call: `want` is the status (or -1 for any error) and *out keeps SENTINEL unless it is 0. */
static double call(Wrapper wrapper, const double *args, int32_t want, const char *field,
                   const char *where) {
  double out = SENTINEL;
  Detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = wrapper(args, &out, &detail);
  if (status != want && rm_fluidtwophase_error_kind(status) != want) {
    fail("status differs", where);
  } else if ((status == 0) == (bits_of(out) == bits_of(SENTINEL))) {
    fail("*out rule broken", where);
  } else if (status != 0 && strcmp(detail.field, field) != 0) {
    fail("detail field differs", where);
  }
  return out;
}

/* An R line of the reference stream: the C call has its status, bits and field. */
static void replay_row(char **c, size_t n, long index) {
  double args[MAX_ARGS];
  char *end = NULL;
  unsigned long id = n == 8 ? strtoul(c[2], &end, 10) : FUNCTION_COUNT;
  (void)index;
  if (id >= FUNCTION_COUNT || strcmp(c[0], "R") != 0 || parse_args(c[4], 1, args) == 0) {
    fail("bad stream line", c[0]);
    return;
  }
  int32_t want = (int32_t)strtol(c[6], &end, 10);
  double out = call(strcmp(c[1], "f32") == 0 ? FUNCTIONS[id].f32 : FUNCTIONS[id].f64, args, want,
                    strcmp(c[7], "-") == 0 ? "" : c[7], c[3]);
  if (want == 0 && bits_of(out) != bits_of(from_hex(c[5], &end))) {
    fail("bits differ", c[3]);
  }
}

/* The absolute scale S of the bound k eps (|o| + S) of spec/gradient.yaml and spec/chisholm_b.yaml
 * for dp_gas_only < dp_liquid_only (finding F5); 0 (bound k eps |o|) for other rows and functions. */
static double cancel_scale(const char *name, const double *a) {
  int msh = strcmp(name, "muller_steinhagen_heck_gradient") == 0;
  int gradient = strcmp(name, "chisholm_b_gradient") == 0;
  double x = a[0];
  double dl = a[1];
  double dg = a[2];
  if ((!msh && !gradient && strcmp(name, "chisholm_b_multiplier") != 0) || dg >= dl) {
    return 0.0;
  }
  if (msh != 0) {
    return (dl + 2.0 * (dl - dg) * x) * cbrt(1.0 - x) + dg * x * x * x;
  }
  double gamma = sqrt(dg) / sqrt(dl);
  const double b_args[2] = {gamma, a[3]};
  double b = 0.0;
  Detail detail;
  memset(&detail, 0, sizeof detail);
  if (d_chisholm_b_coefficient(b_args, &b, &detail) != 0) {
    return 0.0;
  }
  double s = 1.0 + (1.0 - gamma * gamma) * (b * pow(x * (1.0 - x), 0.875) + pow(x, 1.75));
  return gradient != 0 ? s * dl : s;
}

/* A fresh line: at most 20 rows per function (the row count makes it exactly 20);
 * |y - o| <= k * eps * (|o| + S), S from cancel_scale. */
static void fresh_row(char **c, size_t n, long index) {
  static int seen[FUNCTION_COUNT] = {0};
  double args[MAX_ARGS] = {0.0};
  size_t id = 0;
  (void)index;
  while (id < FUNCTION_COUNT && strcmp(c[0], FUNCTIONS[id].name) != 0) {
    id++;
  }
  if (n < 6 || id >= FUNCTION_COUNT || seen[id]++ >= 20 || parse_args(c[1], 0, args) == 0) {
    fail("fresh points are not 20 per function", c[0]);
    return;
  }
  if (id == 0) {
    memcpy(ph_base, args, sizeof ph_base);
  }
  for (int precision = 0; precision < 2; precision++) {
    double o = strtod(c[2 + precision], NULL);
    double k = strtod(c[4 + precision], NULL) * (precision == 0 ? DBL_EPSILON : (double)FLT_EPSILON);
    double y = call(precision == 0 ? FUNCTIONS[id].f64 : FUNCTIONS[id].f32, args, 0, "", c[0]);
    if (!(fabs(y - o) <= k * (fabs(o) + cancel_scale(c[0], args)))) {
      fail("fresh point outside the tolerance", c[0]);
    }
  }
}

/* Cuts `line` at tabs and at the line end; returns the column count. */
static size_t split(char *line, char **c) {
  size_t n = 1;
  char *eol = strpbrk(line, "\r\n");
  if (eol != NULL) {
    *eol = '\0';
  }
  c[0] = line;
  for (char *tab = strchr(line, '\t'); tab != NULL && n < MAX_COLUMNS; tab = strchr(tab + 1, '\t')) {
    *tab = '\0';
    c[n++] = tab + 1;
  }
  return n;
}

/* Reads the data lines of `path` (not # or header lines); returns the count or the END count. */
static long read_lines(const char *path, int stream) {
  char line[4096];
  char *c[MAX_COLUMNS] = {NULL};
  long count = 0;
  long end = -1;
  FILE *file = fopen(path, "r");
  if (file == NULL) {
    fail("cannot open", path);
    return 0;
  }
  while (fgets(line, sizeof line, file) != NULL) {
    /* `d3_` lines are the route O edge rows of tests/sverif.rs (D3.13, D3.16), not fresh points. */
    if (line[0] == '#' || strncmp(line, "function\t", 9) == 0 || strncmp(line, "END ", 4) == 0 ||
        (stream == 0 && strncmp(line, "d3_", 3) == 0)) {
      end = line[0] == 'E' ? strtol(line + 4, NULL, 10) : end;
      continue;
    }
    (stream != 0 ? replay_row : fresh_row)(c, split(line, c), count++);
  }
  (void)fclose(file);
  if (count == 0 || count != (stream != 0 ? end : 20 * FRESH_FUNCTIONS)) {
    fail("row count differs", path);
  }
  return count;
}

/* Codes 0 to 3 by calls in f64 and f32; codes 4 and 5 (no input reaches them) by their names. */
static void error_calls(void) {
  double args[5];
  double out = SENTINEL;
  float out_f32 = 1.0F;
  rm_fluidtwophase_phases ph = {ph_base[1], ph_base[2], ph_base[3], ph_base[4]};
  int32_t code;
  memcpy(args, ph_base, sizeof args);
  args[0] = (double)NAN;
  (void)call(d_homogeneous_void_fraction, args, RM_FLUIDTWOPHASE_INVALID_INPUT, "x", "bad f64");
  (void)call(f_homogeneous_void_fraction, args, RM_FLUIDTWOPHASE_INVALID_INPUT, "x", "bad f32");
  args[0] = 0.0;
  (void)call(d_lockhart_martinelli_xtt, args, RM_FLUIDTWOPHASE_NO_VALUE, "", "NoValue f64");
  (void)call(f_lockhart_martinelli_xtt, args, RM_FLUIDTWOPHASE_NO_VALUE, "", "NoValue f32");
  code = rm_fluidtwophase_error_kind(rm_fluidtwophase_homogeneous_void_fraction(0.5, NULL, &out, NULL)) |
         rm_fluidtwophase_error_kind(rm_fluidtwophase_homogeneous_void_fraction(0.5, &ph, NULL, NULL)) |
         rm_fluidtwophase_error_kind(
             rm_fluidtwophase_homogeneous_void_fraction_f32(0.5F, NULL, &out_f32, NULL));
  if (code != RM_FLUIDTWOPHASE_NULL_POINTER || bits_of(out) != bits_of(SENTINEL) ||
      (double)out_f32 != 1.0) {
    fail("null pointer call", "code 3");
  }
  for (code = RM_FLUIDTWOPHASE_OK; code <= RM_FLUIDTWOPHASE_UNKNOWN_ERROR; code++) {
    const char *name = rm_fluidtwophase_error_kind_name(code);
    if (rm_fluidtwophase_error_kind(code) != code || name == NULL || name[0] == '\0') {
      fail("error kind name", "codes 0 to 5");
    }
  }
}

int main(int argc, char **argv) {
  if (argc != 3) {
    fprintf(stderr, "usage: sverif_replay <fixture_results.tsv> <fresh_points.tsv>\n");
    return 2;
  }
  long rows = read_lines(argv[1], 1);
  long points = read_lines(argv[2], 0);
  error_calls();
  if (failures != 0) {
    fprintf(stderr, "sverif_replay: %d failures\n", failures);
    return 1;
  }
  printf("C replay: %ld fixture rows with equal bits; %ld fresh points in f64 and f32 within k; "
         "error codes 0 to 5 with the *out rule\n", rows, points);
  return 0;
}
