/* Copyright (c) 2026 Kevin J. Rice */
#include "common.h"

double rm_r_number(SEXP value, const char *name) {
  if ((!isReal(value) && !isInteger(value)) || XLENGTH(value) != 1) {
    error("%s must be one number", name);
  }
  return asReal(value);
}

static const double *four(SEXP value) {
  if (!isReal(value) || XLENGTH(value) != 4) {
    error("phases must be the value of phases() or phases_f32()");
  }
  return REAL(value);
}

rm_fluidtwophase_phases rm_r_phases(SEXP value) {
  const double *v = four(value);
  rm_fluidtwophase_phases p = {v[0], v[1], v[2], v[3]};
  return p;
}

rm_fluidtwophase_phases_f32 rm_r_phases_f32(SEXP value) {
  const double *v = four(value);
  rm_fluidtwophase_phases_f32 p = {(float)v[0], (float)v[1], (float)v[2], (float)v[3]};
  return p;
}

SEXP rm_r_result(int32_t status, double out, const rm_fluidtwophase_error_detail *detail) {
  if (status == 0) {
    return ScalarReal(out);
  }
  const char *names[] = {"status", "kind", "field", "reason", ""};
  SEXP list = PROTECT(mkNamed(VECSXP, names));
  SET_VECTOR_ELT(list, 0, ScalarInteger(status));
  SET_VECTOR_ELT(list, 1, mkString(rm_fluidtwophase_error_kind_name(status)));
  SET_VECTOR_ELT(list, 2, mkString(detail->field));
  SET_VECTOR_ELT(list, 3, mkString(detail->reason));
  UNPROTECT(1);
  return list;
}

static SEXP four_values(double a, double b, double c, double d) {
  const char *names[] = {"rho_liquid", "rho_gas", "mu_liquid", "mu_gas", ""};
  SEXP value = PROTECT(mkNamed(REALSXP, names));
  REAL(value)[0] = a;
  REAL(value)[1] = b;
  REAL(value)[2] = c;
  REAL(value)[3] = d;
  UNPROTECT(1);
  return value;
}

SEXP r_phases_new(SEXP rl, SEXP rg, SEXP ml, SEXP mg);
SEXP r_phases_new(SEXP rl, SEXP rg, SEXP ml, SEXP mg) {
  rm_fluidtwophase_phases p;
  rm_fluidtwophase_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_fluidtwophase_phases_new(rm_r_number(rl, "rho_liquid"), rm_r_number(rg, "rho_gas"),
                                               rm_r_number(ml, "mu_liquid"), rm_r_number(mg, "mu_gas"),
                                               &p, &detail);
  if (status != 0) {
    return rm_r_result(status, 0, &detail);
  }
  return four_values(p.rho_liquid, p.rho_gas, p.mu_liquid, p.mu_gas);
}

SEXP r_phases_new_f32(SEXP rl, SEXP rg, SEXP ml, SEXP mg);
SEXP r_phases_new_f32(SEXP rl, SEXP rg, SEXP ml, SEXP mg) {
  rm_fluidtwophase_phases_f32 p;
  rm_fluidtwophase_error_detail detail;
  memset(&detail, 0, sizeof detail);
  int32_t status = rm_fluidtwophase_phases_new_f32(
      (float)rm_r_number(rl, "rho_liquid"), (float)rm_r_number(rg, "rho_gas"),
      (float)rm_r_number(ml, "mu_liquid"), (float)rm_r_number(mg, "mu_gas"), &p, &detail);
  if (status != 0) {
    return rm_r_result(status, 0, &detail);
  }
  return four_values(p.rho_liquid, p.rho_gas, p.mu_liquid, p.mu_gas);
}

SEXP r_error_kind(SEXP code);
SEXP r_error_kind(SEXP code) {
  return ScalarInteger(rm_fluidtwophase_error_kind((int32_t)rm_r_number(code, "code")));
}

SEXP r_error_kind_name(SEXP code);
SEXP r_error_kind_name(SEXP code) {
  return mkString(rm_fluidtwophase_error_kind_name((int32_t)rm_r_number(code, "code")));
}

SEXP r_version(void);
SEXP r_version(void) { return mkString(rm_fluidtwophase_version()); }
