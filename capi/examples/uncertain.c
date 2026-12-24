#include "ricemath_fluid_twophase_uncertain.h"
#include <inttypes.h>
#include <stdio.h>

/* Print what a note says. A note can be set when the status is 0. */
static void show_note(const char *label, int32_t note) {
    if (note == 0) {
        (void)printf("%s: note 0 (nothing to report)\n", label);
    } else {
        (void)printf("%s: note kind=%" PRId32 " input=%" PRId32 " text=%s\n", label, note % 256,
            note / 256 - 1, rm_fluidtwophase_note_text(note));
    }
}

int main(void) {
    rm_fluidtwophase_phases p;
    rm_fluid_twophase_phases_u m;
    rm_measured x;
    rm_measured_out out;
    double plain;
    const double values[5] = {0.1, 958.35, 0.5975, 2.82e-4, 1.227e-5};
    const double sds[5] = {0.01, 1.0, 0.001, 1.0e-6, 1.0e-7};
    double corr[25];
    double value;
    double sd;
    double grad[5];
    int32_t note = 0;
    int32_t code;
    int i;
    if (rm_fluidtwophase_phases_new(958.35, 0.5975, 2.82e-4, 1.227e-5, &p, NULL) != 0) { return 1; }
    m.rho_liquid.value = 958.35; m.rho_liquid.std_dev = 0.0;
    m.rho_gas.value = 0.5975; m.rho_gas.std_dev = 0.0;
    m.mu_liquid.value = 2.82e-4; m.mu_liquid.std_dev = 0.0;
    m.mu_gas.value = 1.227e-5; m.mu_gas.std_dev = 0.0;
    /* Plain call and measured call, side by side. */
    if (rm_fluidtwophase_zivi_void_fraction(0.1, &p, &plain, NULL) != 0) { return 1; }
    (void)printf("plain: %.15g\n", plain);
    x.value = 0.1; x.std_dev = 0.01;
    code = rm_fluid_twophase_zivi_void_fraction_u(x, &m, &out, NULL);
    if (code != 0) { return 1; }
    (void)printf("measured: %.15g +- %.6g\n", out.value, out.std_dev);
    show_note("measured", out.note);
    /* A value within two standard deviations of a limit: status 0, note near_limit. */
    x.value = 0.99; x.std_dev = 0.01;
    code = rm_fluid_twophase_zivi_void_fraction_u(x, &m, &out, NULL);
    (void)printf("near the limit: status=%" PRId32 "\n", code);
    if (code != 0) { return 1; }
    show_note("near the limit", out.note);
    /* A bad std_dev is an error: the output memory stays as it was. */
    x.value = 0.1; x.std_dev = -1.0;
    out.value = 7.0; out.std_dev = 7.0; out.note = 7;
    code = rm_fluid_twophase_zivi_void_fraction_u(x, &m, &out, NULL);
    (void)printf("bad std_dev: status=%" PRId32 " kept=%d\n", code,
        out.value == 7.0 && out.std_dev == 7.0 && out.note == 7);
    /* Lower level: the same function with inputs that are linked by corr. */
    for (i = 0; i < 25; i++) { corr[i] = (i % 6 == 0) ? 1.0 : 0.0; }
    corr[1] = 0.5; corr[5] = 0.5;
    code = rm_fluidtwophase_zivi_void_fraction_propagate(values, sds, corr, &value, &sd, &note, grad, NULL);
    if (code != 0) { return 1; }
    (void)printf("linked: %.15g +- %.6g d/dx=%.6g\n", value, sd, grad[0]);
    show_note("linked", note);
    return 0;
}
