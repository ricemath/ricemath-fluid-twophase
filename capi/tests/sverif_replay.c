/* Copyright (c) 2026 Kevin J. Rice */
/* SVERIF D5.2, D5.4, D5.5, D5.10, D5.13 in C: replay of the native reference stream of the
 * fixtures (bits), the fresh oracle points (fixture tolerance factors), and one call per error code
 * with the *out rule. Usage: sverif_replay <fixture_results.tsv> <fresh_points.tsv> */
#include "ricemath_fluidtwophase.h"

#include <float.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef rm_fluidtwophase_error_detail Detail;
typedef int32_t (*Wrapper)(const double *a, double *out, Detail *detail);

#define D(i) ((R)a[(i)])
#define P(i) (&(PH){(R)a[(i)], (R)a[(i) + 1], (R)a[(i) + 2], (R)a[(i) + 3]})
#define WRAP(name, ...)                                                             \
  static int32_t d_##name(const double *a, double *out, Detail *detail) {           \
    typedef double R;                                                               \
    typedef rm_fluidtwophase_phases PH;                                             \
    (void)sizeof(R);                                                                \
    (void)sizeof(PH);                                                               \
    return rm_fluidtwophase_##name(__VA_ARGS__, out, detail);                       \
  }                                                                                 \
  static int32_t f_##name(const double *a, double *out, Detail *detail) {           \
    typedef float R;                                                                \
    typedef rm_fluidtwophase_phases_f32 PH;                                         \
    float result = 0.0F;                                                            \
    int32_t status;                                                                 \
    (void)sizeof(R);                                                                \
    (void)sizeof(PH);                                                               \
    status = rm_fluidtwophase_##name##_f32(__VA_ARGS__, &result, detail);           \
    if (status == 0) {                                                              \
      *out = (double)result;                                                        \
    }                                                                               \
    return status;                                                                  \
  }

WRAP(homogeneous_void_fraction, D(0), P(1))
WRAP(homogeneous_density, D(0), P(1))
WRAP(mcadams_viscosity, D(0), P(1))
WRAP(lockhart_martinelli_xtt, D(0), P(1))
WRAP(slip_void_fraction, D(0), P(1), D(5))
WRAP(zivi_void_fraction, D(0), P(1))
WRAP(chisholm_void_fraction, D(0), P(1))
WRAP(smith_void_fraction, D(0), P(1))
WRAP(armand_void_fraction, D(0), P(1))
WRAP(lockhart_martinelli_void_fraction, D(0), P(1))
WRAP(martinelli_parameter, D(0), D(1))
WRAP(chisholm_liquid_multiplier, D(0), D(1))
WRAP(chisholm_gas_multiplier, D(0), D(1))
WRAP(lockhart_martinelli_gradient, D(0), D(1), D(2))
WRAP(equilibrium_quality, D(0), D(1), D(2))
WRAP(two_phase_froude_number, D(0), D(1), D(2), D(3))
WRAP(two_phase_weber_number, D(0), D(1), D(2), D(3))
WRAP(friction_gradient, D(0), D(1), D(2), D(3))
WRAP(muller_steinhagen_heck_gradient, D(0), D(1), D(2))
WRAP(superficial_gas_velocity, D(0), P(1), D(5))
WRAP(superficial_liquid_velocity, D(0), P(1), D(5))
WRAP(slip_quality, D(0), P(1), D(5))
WRAP(slip_ratio, D(0), D(1), P(2))
WRAP(friedel_multiplier, D(0), P(1), D(5), D(6), D(7), D(8), D(9), D(10))
WRAP(void_weighted_density, D(0), P(1))
WRAP(momentum_density, D(0), D(1), P(2))
WRAP(hydrostatic_gradient, D(0), P(1), D(5), D(6))
WRAP(gas_velocity, D(0), D(1), P(2), D(6))
WRAP(liquid_velocity, D(0), D(1), P(2), D(6))
WRAP(drift_flux_void_fraction, D(0), P(1), D(5), D(6), D(7))
WRAP(rouhani_axelsson_void_fraction, D(0), P(1), D(5), D(6), D(7))
WRAP(chisholm_b_coefficient, D(0), D(1))
WRAP(chisholm_b_multiplier, D(0), D(1), D(2), D(3))
WRAP(chisholm_b_gradient, D(0), D(1), D(2), D(3))
WRAP(drift_flux_quality, D(0), P(1), D(5), D(6), D(7))
WRAP(total_superficial_velocity, D(0), P(1), D(5))
WRAP(fauske_void_fraction, D(0), P(1))
WRAP(huq_loth_void_fraction, D(0), P(1))
WRAP(baroczy_void_fraction, D(0), P(1))
WRAP(gronnerud_multiplier, D(0), P(1), D(5), D(6), D(7))
WRAP(gronnerud_gradient, D(0), P(1), D(5), D(6), D(7), D(8))
WRAP(gregory_scott_void_fraction, D(0), P(1))
WRAP(nicklin_wilkes_davidson_void_fraction, D(0), P(1), D(5), D(6), D(7))
WRAP(dix_void_fraction, D(0), P(1), D(5), D(6), D(7))
WRAP(rouhani_axelsson_2_void_fraction, D(0), P(1), D(5), D(6), D(7), D(8))
WRAP(acceleration_pressure_change, D(0), D(1), D(2), P(3), D(7), D(8), P(9))
WRAP(homogeneous_acceleration_pressure_change, D(0), D(1), P(2), D(6), P(7))

typedef struct Function {
  const char *name;
  Wrapper f64;
  Wrapper f32;
} Function;

#define ROW(name) {#name, d_##name, f_##name}
/* The order is the function list of the reference stream (its column 3). */
static const Function FUNCTIONS[] = {
    ROW(homogeneous_void_fraction), ROW(homogeneous_density), ROW(mcadams_viscosity),
    ROW(lockhart_martinelli_xtt), ROW(slip_void_fraction), ROW(zivi_void_fraction),
    ROW(chisholm_void_fraction), ROW(smith_void_fraction), ROW(armand_void_fraction),
    ROW(lockhart_martinelli_void_fraction), ROW(martinelli_parameter),
    ROW(chisholm_liquid_multiplier), ROW(chisholm_gas_multiplier),
    ROW(lockhart_martinelli_gradient), ROW(equilibrium_quality), ROW(two_phase_froude_number),
    ROW(two_phase_weber_number), ROW(friction_gradient), ROW(muller_steinhagen_heck_gradient),
    ROW(superficial_gas_velocity), ROW(superficial_liquid_velocity), ROW(slip_quality),
    ROW(slip_ratio), ROW(friedel_multiplier), ROW(void_weighted_density), ROW(momentum_density),
    ROW(hydrostatic_gradient), ROW(gas_velocity), ROW(liquid_velocity),
    ROW(drift_flux_void_fraction), ROW(rouhani_axelsson_void_fraction),
    ROW(chisholm_b_coefficient), ROW(chisholm_b_multiplier), ROW(chisholm_b_gradient),
    ROW(drift_flux_quality), ROW(total_superficial_velocity), ROW(fauske_void_fraction),
    ROW(huq_loth_void_fraction), ROW(baroczy_void_fraction), ROW(gronnerud_multiplier),
    ROW(gronnerud_gradient), ROW(gregory_scott_void_fraction),
    ROW(nicklin_wilkes_davidson_void_fraction), ROW(dix_void_fraction),
    ROW(rouhani_axelsson_2_void_fraction), ROW(acceleration_pressure_change),
    ROW(homogeneous_acceleration_pressure_change),
};
#define FUNCTION_COUNT (sizeof FUNCTIONS / sizeof FUNCTIONS[0])
#define MAX_ARGS 16
#define MAX_COLUMNS 10
#define LINE_SIZE 4096
#define FRESH_PER_FUNCTION 20
#define SENTINEL 12345.0

static int failures = 0;

static void fail(const char *what, const char *where) {
  if (failures < 20) {
    fprintf(stderr, "sverif_replay: %s: %s\n", what, where);
  }
  failures++;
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

/* Cuts `line` at tabs (and the final newline); returns the column count. */
static size_t split(char *line, char **columns) {
  size_t count = 0;
  char *cursor = line;
  char *newline = strpbrk(line, "\r\n");
  if (newline != NULL) {
    *newline = '\0';
  }
  while (count < MAX_COLUMNS) {
    char *tab = strchr(cursor, '\t');
    columns[count++] = cursor;
    if (tab == NULL) {
      break;
    }
    *tab = '\0';
    cursor = tab + 1;
  }
  return count;
}

static size_t parse_args(const char *text, int hex, double *args) {
  size_t count = 0;
  const char *cursor = text;
  while (*cursor != '\0' && count < MAX_ARGS) {
    char *end = NULL;
    args[count++] = hex != 0 ? from_hex(cursor, &end) : strtod(cursor, &end);
    if (end == cursor) {
      return 0;
    }
    cursor = end;
    while (*cursor == ' ') {
      cursor++;
    }
  }
  return count;
}

/* One R line: the C result must have the bits, the status and the field of the stream. */
static void replay_row(char **columns, const char *where) {
  double args[MAX_ARGS];
  Detail detail;
  double out = SENTINEL;
  char *end = NULL;
  unsigned long id = strtoul(columns[2], &end, 10);
  int32_t status;
  long want_status = strtol(columns[6], &end, 10);
  const char *field = strcmp(columns[7], "-") == 0 ? "" : columns[7];
  memset(&detail, 0, sizeof detail);
  if (id >= FUNCTION_COUNT || parse_args(columns[4], 1, args) == 0) {
    fail("bad stream row", where);
    return;
  }
  status = strcmp(columns[1], "f32") == 0 ? FUNCTIONS[id].f32(args, &out, &detail)
                                          : FUNCTIONS[id].f64(args, &out, &detail);
  if ((long)status != want_status) {
    fail("status differs", where);
  } else if (status == 0) {
    if (bits_of(out) != bits_of(from_hex(columns[5], &end))) {
      fail("bits differ", where);
    }
  } else if (bits_of(out) != bits_of(SENTINEL) || strcmp(detail.field, field) != 0) {
    fail("*out changed or field differs", where);
  }
}

static long replay(const char *path) {
  char line[LINE_SIZE];
  char *columns[MAX_COLUMNS];
  long count = 0;
  long end = -1;
  FILE *file = fopen(path, "r");
  if (file == NULL) {
    fail("cannot open", path);
    return 0;
  }
  while (fgets(line, sizeof line, file) != NULL) {
    if (strncmp(line, "END ", 4) == 0) {
      end = strtol(line + 4, NULL, 10);
      continue;
    }
    if (split(line, columns) != 8 || strcmp(columns[0], "R") != 0) {
      fail("bad stream line", line);
      continue;
    }
    replay_row(columns, columns[3]);
    count++;
  }
  (void)fclose(file);
  if (count != end || count == 0) {
    fail("row count differs from END", path);
  }
  return count;
}

static int function_index(const char *name) {
  size_t i;
  for (i = 0; i < FUNCTION_COUNT; i++) {
    if (strcmp(FUNCTIONS[i].name, name) == 0) {
      return (int)i;
    }
  }
  return -1;
}

/* |y - o| <= k * eps * |o| (a zero oracle needs an exact zero). */
static void check_point(Wrapper wrapper, const double *args, const char *o_text,
                        const char *k_text, double eps, const char *where) {
  double out = SENTINEL;
  Detail detail;
  double o = strtod(o_text, NULL);
  double k = strtod(k_text, NULL);
  memset(&detail, 0, sizeof detail);
  if (wrapper(args, &out, &detail) != 0) {
    fail("fresh point gives an error", where);
  } else if (!(fabs(out - o) <= k * eps * fabs(o))) {
    fail("fresh point outside the tolerance", where);
  }
}

static double ph_base[5];

static int fresh(const char *path) {
  char line[LINE_SIZE];
  char *columns[MAX_COLUMNS];
  int seen[FUNCTION_COUNT];
  double args[MAX_ARGS];
  int count = 0;
  size_t i;
  FILE *file = fopen(path, "r");
  memset(seen, 0, sizeof seen);
  if (file == NULL) {
    fail("cannot open", path);
    return 0;
  }
  while (fgets(line, sizeof line, file) != NULL) {
    int id;
    if (line[0] == '#' || strncmp(line, "function\t", 9) == 0) {
      continue;
    }
    if (split(line, columns) < 6) {
      fail("bad fresh line", line);
      continue;
    }
    id = function_index(columns[0]);
    if (id < 0 || parse_args(columns[1], 0, args) == 0) {
      fail("bad fresh line", line);
      continue;
    }
    if (id == 0 && seen[0] == 0) {
      memcpy(ph_base, args, sizeof ph_base);
    }
    seen[id]++;
    check_point(FUNCTIONS[id].f64, args, columns[2], columns[4], DBL_EPSILON, columns[0]);
    check_point(FUNCTIONS[id].f32, args, columns[3], columns[5], (double)FLT_EPSILON, columns[0]);
    count++;
  }
  (void)fclose(file);
  for (i = 0; i < FUNCTION_COUNT; i++) {
    if (seen[i] != FRESH_PER_FUNCTION) {
      fail("function has not 20 fresh points", FUNCTIONS[i].name);
    }
  }
  return count;
}

/* One call: the status must be `want`; *out is written only for status 0. */
static void error_call(Wrapper wrapper, const double *args, int32_t want, const char *field,
                       const char *where) {
  double out = SENTINEL;
  Detail detail;
  int32_t status;
  memset(&detail, 0, sizeof detail);
  status = wrapper(args, &out, &detail);
  if (rm_fluidtwophase_error_kind(status) != want) {
    fail("error kind differs", where);
  }
  if ((want == 0) != (bits_of(out) != bits_of(SENTINEL))) {
    fail("*out rule broken", where);
  }
  if (want != 0 && strcmp(detail.field, field) != 0) {
    fail("detail field differs", where);
  }
}

/* Codes 0 to 3 by calls in f64 and f32; codes 4 and 5 (no input reaches them) by their names. */
static void error_calls(void) {
  double args[5];
  double out = SENTINEL;
  float out_f32 = 1.0F;
  Detail detail;
  rm_fluidtwophase_phases ph = {ph_base[1], ph_base[2], ph_base[3], ph_base[4]};
  rm_fluidtwophase_phases_f32 ph_f32 = {(float)ph_base[1], (float)ph_base[2], (float)ph_base[3],
                                        (float)ph_base[4]};
  int32_t code;
  memcpy(args, ph_base, sizeof args);
  error_call(d_homogeneous_void_fraction, args, RM_FLUIDTWOPHASE_OK, "", "ok f64");
  error_call(f_homogeneous_void_fraction, args, RM_FLUIDTWOPHASE_OK, "", "ok f32");
  args[0] = (double)NAN;
  error_call(d_homogeneous_void_fraction, args, RM_FLUIDTWOPHASE_INVALID_INPUT, "x", "bad f64");
  error_call(f_homogeneous_void_fraction, args, RM_FLUIDTWOPHASE_INVALID_INPUT, "x", "bad f32");
  args[0] = 0.0;
  error_call(d_lockhart_martinelli_xtt, args, RM_FLUIDTWOPHASE_NO_VALUE, "", "NoValue f64");
  error_call(f_lockhart_martinelli_xtt, args, RM_FLUIDTWOPHASE_NO_VALUE, "", "NoValue f32");
  memset(&detail, 0, sizeof detail);
  code = rm_fluidtwophase_homogeneous_void_fraction(0.5, NULL, &out, &detail);
  if (rm_fluidtwophase_error_kind(code) != RM_FLUIDTWOPHASE_NULL_POINTER ||
      bits_of(out) != bits_of(SENTINEL)) {
    fail("null phases", "f64");
  }
  code = rm_fluidtwophase_homogeneous_void_fraction(0.5, &ph, NULL, &detail);
  if (rm_fluidtwophase_error_kind(code) != RM_FLUIDTWOPHASE_NULL_POINTER) {
    fail("null out", "f64");
  }
  code = rm_fluidtwophase_homogeneous_void_fraction_f32(0.5F, NULL, &out_f32, NULL);
  if (rm_fluidtwophase_error_kind(code) != RM_FLUIDTWOPHASE_NULL_POINTER ||
      (double)out_f32 != 1.0) {
    fail("null phases", "f32");
  }
  code = rm_fluidtwophase_homogeneous_void_fraction_f32(0.5F, &ph_f32, NULL, NULL);
  if (rm_fluidtwophase_error_kind(code) != RM_FLUIDTWOPHASE_NULL_POINTER) {
    fail("null out", "f32");
  }
  for (code = RM_FLUIDTWOPHASE_OK; code <= RM_FLUIDTWOPHASE_UNKNOWN_ERROR; code++) {
    const char *name = rm_fluidtwophase_error_kind_name(code);
    if (rm_fluidtwophase_error_kind(code) != code || name == NULL || name[0] == '\0') {
      fail("error kind name", "codes 0 to 5");
    }
  }
}

int main(int argc, char **argv) {
  long rows;
  int points;
  if (argc != 3) {
    fprintf(stderr, "usage: sverif_replay <fixture_results.tsv> <fresh_points.tsv>\n");
    return 2;
  }
  rows = replay(argv[1]);
  points = fresh(argv[2]);
  error_calls();
  if (failures != 0) {
    fprintf(stderr, "sverif_replay: %d failures\n", failures);
    return 1;
  }
  printf("C replay: %ld fixture rows with equal bits; %d fresh points in f64 and f32 within k; "
         "error codes 0 to 5 with the *out rule\n",
         rows, points);
  return 0;
}
