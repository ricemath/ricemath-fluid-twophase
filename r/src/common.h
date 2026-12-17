/* Copyright (c) 2026 Kevin J. Rice */
/* Helpers of the .Call wrappers. */
#ifndef RM_R_COMMON_H
#define RM_R_COMMON_H
#include <R.h>
#include <R_ext/Rdynload.h>
#include <Rinternals.h>
#include <string.h>

#include "ricemath_fluidtwophase.h"

double rm_r_number(SEXP value, const char *name);
rm_fluidtwophase_phases rm_r_phases(SEXP value);
rm_fluidtwophase_phases_f32 rm_r_phases_f32(SEXP value);
/* A number when status is 0, else list(status, kind, field, reason). */
SEXP rm_r_result(int32_t status, double out, const rm_fluidtwophase_error_detail *detail);
#endif
