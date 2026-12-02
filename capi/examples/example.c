#include "ricemath_fluidtwophase.h"
#include <inttypes.h>
#include <stdio.h>

int main(void) {
    rm_fluidtwophase_phases p;
    rm_fluidtwophase_phases_f32 small;
    rm_fluidtwophase_error_detail detail;
    double out;
    double alpha;
    float narrow;
    int32_t code;
    if (rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &p, NULL) != 0) { return 1; }
    if (rm_fluidtwophase_homogeneous_void_fraction(0.1, &p, &out, NULL) != 0) { return 1; }
    (void)printf("homogeneous_void_fraction: %.15g\n", out);
    if (rm_fluidtwophase_zivi_void_fraction(0.1, &p, &alpha, NULL) != 0) { return 1; }
    (void)printf("zivi_void_fraction: %.15g\n", alpha);
    if (rm_fluidtwophase_lockhart_martinelli_xtt(0.1, &p, &out, NULL) != 0) { return 1; }
    (void)printf("lockhart_martinelli_xtt: %.15g\n", out);
    if (rm_fluidtwophase_friedel_multiplier(0.1, &p, 0.0589, 500, 0.05, 0.02, 0.025, 9.80665, &out, NULL) != 0) { return 1; }
    (void)printf("friedel_multiplier: %.15g\n", out);
    if (rm_fluidtwophase_hydrostatic_gradient(alpha, &p, 9.80665, 1, &out, NULL) != 0) { return 1; }
    (void)printf("hydrostatic_gradient: %.15g Pa/m\n", out);
    if (rm_fluidtwophase_phases_new_f32(958.35f, 0.5975f, 2.82e-4f, 1.227e-5f, &small, NULL) != 0) { return 1; }
    if (rm_fluidtwophase_zivi_void_fraction_f32(0.1f, &small, &narrow, NULL) != 0) { return 1; }
    (void)printf("zivi_void_fraction_f32: %.6g\n", (double)narrow);
    code = rm_fluidtwophase_zivi_void_fraction(1.5, &p, &out, &detail);
    (void)printf("invalid x: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32 " field=%s reason=%s\n",
        code, rm_fluidtwophase_error_kind(code), rm_fluidtwophase_error_kind_name(code),
        code / 256 - 1, detail.field, detail.reason);
    return 0;
}
