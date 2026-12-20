/* Copyright (c) 2026 Kevin J. Rice */
/* .Call wrappers over the C library of capi/. One entry point calls function number `id`;
 * the argument order is the flat layout of the fixture stream (a phases group is four reals). */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_fluidtwophase.h"

typedef rm_fluidtwophase_error_detail Detail;
typedef int32_t (*Wrapper)(const double *a, double *out, Detail *detail);

/* The order is the function list of the reference stream. */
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
#undef R
#undef PH

typedef struct Function { const char *name; Wrapper f64; Wrapper f32; } Function;
#define X(name, ...) {#name, d_##name, f_##name},
static const Function FUNCTIONS[] = {FUNCTION_LIST};
#undef X
#define FUNCTION_COUNT (sizeof FUNCTIONS / sizeof FUNCTIONS[0])
#define MAX_ARGS 16

/* Names of all functions, in id order. */
SEXP C_names(void) {
  SEXP names = PROTECT(allocVector(STRSXP, (R_xlen_t)FUNCTION_COUNT));
  for (size_t i = 0; i < FUNCTION_COUNT; ++i) {
    SET_STRING_ELT(names, (R_xlen_t)i, mkChar(FUNCTIONS[i].name));
  }
  UNPROTECT(1);
  return names;
}

SEXP C_version(void) {
  return mkString(rm_fluidtwophase_version());
}

/* C_call(id, args, single): returns list(status, value, field, reason). A library error does
 * not stop R here; the R side raises the condition. A bad id or argument vector is an R error. */
SEXP C_call(SEXP id, SEXP args, SEXP single) {
  if (TYPEOF(id) != INTSXP || XLENGTH(id) != 1 || TYPEOF(args) != REALSXP ||
      TYPEOF(single) != LGLSXP || XLENGTH(single) != 1) {
    error("bad argument types");
  }
  int k = INTEGER(id)[0];
  if (k < 0 || (size_t)k >= FUNCTION_COUNT) {
    error("unknown function number");
  }
  if (XLENGTH(args) > MAX_ARGS) {
    error("too many arguments");
  }
  double a[MAX_ARGS] = {0};
  memcpy(a, REAL(args), (size_t)XLENGTH(args) * sizeof(double));
  double out = 0.0;
  Detail detail;
  memset(&detail, 0, sizeof detail);
  Wrapper f = LOGICAL(single)[0] ? FUNCTIONS[k].f32 : FUNCTIONS[k].f64;
  int32_t status = f(a, &out, &detail);
  detail.field[sizeof detail.field - 1] = '\0';
  detail.reason[sizeof detail.reason - 1] = '\0';
  SEXP result = PROTECT(allocVector(VECSXP, 4));
  SET_VECTOR_ELT(result, 0, ScalarInteger((int)status));
  SET_VECTOR_ELT(result, 1, ScalarReal(status == 0 ? out : NA_REAL));
  SET_VECTOR_ELT(result, 2, mkString(detail.field));
  SET_VECTOR_ELT(result, 3, mkString(detail.reason));
  UNPROTECT(1);
  return result;
}

SEXP C_error_kind_name(SEXP status) {
  if (TYPEOF(status) != INTSXP || XLENGTH(status) != 1) {
    error("bad status");
  }
  return mkString(rm_fluidtwophase_error_kind_name(INTEGER(status)[0]));
}

static const R_CallMethodDef CALLS[] = {
    {"C_names", (DL_FUNC)&C_names, 0},
    {"C_version", (DL_FUNC)&C_version, 0},
    {"C_call", (DL_FUNC)&C_call, 3},
    {"C_error_kind_name", (DL_FUNC)&C_error_kind_name, 1},
    {NULL, NULL, 0}};

void R_init_fluidtwophase(DllInfo *info) {
  R_registerRoutines(info, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(info, FALSE);
}
