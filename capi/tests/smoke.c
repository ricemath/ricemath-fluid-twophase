#include "ricemath_fluidtwophase.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static unsigned checks = 0;
static int failed = 0;
static void check(int passed, const char *name) {
    ++checks;
    if (!passed) { (void)printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(condition) check((condition), #condition)
#define CALL(F, T, name, ...) (out = (T)-99, \
    CHECK(F(name)(__VA_ARGS__, &out, NULL) == 0), CHECK(isfinite(out)))
#define ENDPOINT(F, T, name, ...) (CALL(F, T, name, x, &p, __VA_ARGS__), \
    check(out == x, #name " endpoint"))
#define SIMPLE_END(F, T, name) (CALL(F, T, name, x, &p), check(out == x, #name " endpoint"))
#define SAME(a, b) ((a).rho_liquid == (b).rho_liquid && (a).rho_gas == (b).rho_gas && \
    (a).mu_liquid == (b).mu_liquid && (a).mu_gas == (b).mu_gas)
#define PRECISION(T, S, F, L) \
static void S(void) { \
    const L p = { (T)958.35, (T)0.5975, (T)2.82e-4, (T)1.227e-5 }; \
    const L q = { (T)1000, (T)1, (T)1e-3, (T)1e-5 }; \
    L made = p; T out = (T)-99; unsigned end; \
    CHECK(sizeof(L) == 4 * sizeof(T)); \
    CHECK(sizeof(p.rho_liquid) == sizeof(T)); CHECK(sizeof(p.rho_gas) == sizeof(T)); \
    CHECK(sizeof(p.mu_liquid) == sizeof(T)); CHECK(sizeof(p.mu_gas) == sizeof(T)); \
    CHECK(offsetof(L, rho_liquid) == 0); CHECK(offsetof(L, rho_gas) == sizeof(T)); \
    CHECK(offsetof(L, mu_liquid) == 2 * sizeof(T)); CHECK(offsetof(L, mu_gas) == 3 * sizeof(T)); \
    CHECK(F(phases_new)(p.rho_liquid, p.rho_gas, p.mu_liquid, p.mu_gas, &made, NULL) == 0); \
    CHECK(SAME(made, p)); CHECK(F(phases_new)((T)1, (T)2, (T)1e-3, (T)1e-5, &made, NULL) == 513); \
    CHECK(SAME(made, p)); \
    for (end = 0; end < 2; ++end) { \
        const T x = (T)end; \
        SIMPLE_END(F, T, homogeneous_void_fraction); SIMPLE_END(F, T, zivi_void_fraction); SIMPLE_END(F, T, chisholm_void_fraction); SIMPLE_END(F, T, smith_void_fraction); \
        /* Armand is 0.833 times homogeneous (src/void_slip.rs) */ \
        CALL(F, T, armand_void_fraction, x, &p); check(out == (end == 0 ? (T)0 : (T)0.833), "armand_void_fraction endpoint"); \
        SIMPLE_END(F, T, lockhart_martinelli_void_fraction); ENDPOINT(F, T, slip_void_fraction, (T)1.5); \
        ENDPOINT(F, T, drift_flux_void_fraction, (T)300, (T)1, (T)0); \
        ENDPOINT(F, T, rouhani_axelsson_void_fraction, (T)0.0589, (T)300, (T)9.80665); \
    } \
    CALL(F, T, drift_flux_void_fraction, (T)1, &q, (T)300, (T)2, (T)0); CHECK(out == (T)0.5); \
    CALL(F, T, homogeneous_density, (T)0.3, &p); CALL(F, T, mcadams_viscosity, (T)0.3, &p); \
    CALL(F, T, lockhart_martinelli_xtt, (T)0.3, &p); CALL(F, T, martinelli_parameter, (T)100, (T)400); \
    CALL(F, T, chisholm_liquid_multiplier, (T)0.5, (T)20); CALL(F, T, chisholm_gas_multiplier, (T)0.5, (T)20); \
    CALL(F, T, lockhart_martinelli_gradient, (T)100, (T)400, (T)20); \
    CALL(F, T, equilibrium_quality, (T)900, (T)100, (T)2000); \
    CALL(F, T, two_phase_froude_number, (T)500, p.rho_liquid, (T)0.05, (T)9.80665); \
    CALL(F, T, two_phase_weber_number, (T)500, p.rho_liquid, (T)0.05, (T)0.0589); \
    CALL(F, T, friction_gradient, (T)0.02, (T)500, (T)0.05, p.rho_liquid); \
    CALL(F, T, muller_steinhagen_heck_gradient, (T)0.3, (T)100, (T)400); \
    CALL(F, T, superficial_gas_velocity, (T)0.3, &p, (T)500); \
    CALL(F, T, superficial_liquid_velocity, (T)0.3, &p, (T)500); \
    CALL(F, T, chisholm_b_coefficient, (T)5, (T)500); CALL(F, T, chisholm_b_multiplier, (T)0.3, (T)100, (T)400, (T)500); \
    CALL(F, T, chisholm_b_gradient, (T)0.3, (T)100, (T)400, (T)500); \
    CALL(F, T, drift_flux_quality, (T)0.6, &p, (T)500, (T)1.2, (T)0.1); CALL(F, T, total_superficial_velocity, (T)0.3, &p, (T)500); \
    CALL(F, T, slip_quality, (T)0.6, &p, (T)1.5); CALL(F, T, slip_ratio, (T)0.3, (T)0.6, &p); \
    CALL(F, T, friedel_multiplier, (T)0.3, &p, (T)0.0589, (T)500, (T)0.05, (T)0.02, (T)0.025, (T)9.80665); \
    CALL(F, T, void_weighted_density, (T)0.6, &p); CALL(F, T, momentum_density, (T)0.3, (T)0.6, &p); \
    CALL(F, T, hydrostatic_gradient, (T)0.6, &p, (T)9.80665, (T)1); \
    CALL(F, T, gas_velocity, (T)0.3, (T)0.6, &p, (T)500); CALL(F, T, liquid_velocity, (T)0.3, (T)0.6, &p, (T)500); \
    CALL(F, T, gronnerud_multiplier, (T)0.3, &p, (T)500, (T)0.05, (T)9.80665); \
    CALL(F, T, gronnerud_gradient, (T)0.3, &p, (T)100, (T)500, (T)0.05, (T)9.80665); \
    CALL(F, T, acceleration_pressure_change, (T)500, (T)0.3, (T)0.6, &p, (T)0.6, (T)0.9, &q); \
    CALL(F, T, homogeneous_acceleration_pressure_change, (T)500, (T)0.3, &p, (T)0.6, &q); \
    CALL(F, T, gregory_scott_void_fraction, (T)0.3, &p); \
    CALL(F, T, nicklin_wilkes_davidson_void_fraction, (T)0.3, &p, (T)500, (T)0.05, (T)9.80665); \
    CALL(F, T, dix_void_fraction, (T)0.3, &p, (T)0.0589, (T)500, (T)9.80665); \
    CALL(F, T, rouhani_axelsson_2_void_fraction, (T)0.3, &p, (T)0.0589, (T)500, (T)0.05, (T)9.80665); \
    CALL(F, T, fauske_void_fraction, (T)0.3, &p); \
    CALL(F, T, huq_loth_void_fraction, (T)0.3, &p); \
    CALL(F, T, baroczy_void_fraction, (T)0.3, &p); \
    out = (T)-99; \
    CHECK(F(acceleration_pressure_change)((T)500, (T)0.3, (T)0.6, NULL, (T)0.6, (T)0.9, &q, &out, NULL) == 1027); \
    CHECK(out == (T)-99); \
    CHECK(F(acceleration_pressure_change)((T)500, (T)0.3, (T)0.6, &p, (T)0.6, (T)0.9, NULL, &out, NULL) == 1795); \
    CHECK(out == (T)-99); \
    CHECK(F(acceleration_pressure_change)((T)500, (T)0.3, (T)0.6, &p, (T)0.6, (T)0.9, &q, NULL, NULL) == 2051); \
    CHECK(F(homogeneous_acceleration_pressure_change)((T)500, (T)0.3, NULL, (T)0.6, &q, &out, NULL) == 771); \
    CHECK(F(homogeneous_acceleration_pressure_change)((T)500, (T)0.3, &p, (T)0.6, NULL, &out, NULL) == 1283); \
    CHECK(F(homogeneous_acceleration_pressure_change)((T)500, (T)0.3, &p, (T)0.6, &q, NULL, NULL) == 1539); \
    out = (T)-99; CHECK(F(zivi_void_fraction)((T)1.5, &p, &out, NULL) == 257); \
    CHECK(out == (T)-99); CHECK(F(lockhart_martinelli_xtt)((T)0, &p, &out, NULL) == 2); CHECK(out == (T)-99); \
    CHECK(F(zivi_void_fraction)((T)0.5, &p, NULL, NULL) == 771); \
}
#define WIDE(name) rm_fluidtwophase_##name
#define SMALL(name) rm_fluidtwophase_##name##_f32
PRECISION(double, wide, WIDE, rm_fluidtwophase_phases)
PRECISION(float, small, SMALL, rm_fluidtwophase_phases_f32)
static void error_details(void) {
    const rm_fluidtwophase_phases p = { 1000, 1, 1e-3, 1e-5 };
    rm_fluidtwophase_phases made;
    rm_fluidtwophase_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    double out = -99;
    size_t i;
    CHECK(sizeof(detail) == 208);
    CHECK(offsetof(rm_fluidtwophase_error_detail, code) == 0);
    CHECK(offsetof(rm_fluidtwophase_error_detail, set) == 4);
    CHECK(offsetof(rm_fluidtwophase_error_detail, expected) == 8);
    CHECK(offsetof(rm_fluidtwophase_error_detail, found) == 16);
    CHECK(offsetof(rm_fluidtwophase_error_detail, index) == 24);
    CHECK(offsetof(rm_fluidtwophase_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_fluidtwophase_error_detail, found_value) == 40);
    CHECK(offsetof(rm_fluidtwophase_error_detail, field) == 48);
    CHECK(offsetof(rm_fluidtwophase_error_detail, reason) == 80);
    CHECK(rm_fluidtwophase_zivi_void_fraction(1.5, &p, &out, &detail) == 257);
    CHECK(detail.code == 257); CHECK(detail.set == 0);
    CHECK(strcmp(detail.field, "x") == 0);
    CHECK(strcmp(detail.reason, "outside its interval") == 0);
    CHECK(out == -99);
    CHECK(rm_fluidtwophase_phases_new(1000, 1, 1e-5, 1e-3, &made, &detail) == 1025);
    CHECK(detail.code == 1025); CHECK(strcmp(detail.field, "mu_gas") == 0);
    CHECK(rm_fluidtwophase_zivi_void_fraction(0.1, &p, &out, &detail) == 0);
    for (i = 0; i < sizeof(detail); ++i) { CHECK(bytes[i] == 0); }
}
int main(void) {
    const char *const names[] = { "ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error" };
    int32_t kind; wide(); small();
    error_details();
    CHECK(rm_fluidtwophase_error_kind(771) == 3);
    for (kind = 0; kind < 6; ++kind) { CHECK(strcmp(rm_fluidtwophase_error_kind_name(kind), names[kind]) == 0); }
    CHECK(strcmp(rm_fluidtwophase_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_fluidtwophase_version()) > 0);
    CHECK(RM_FLUIDTWOPHASE_CHISHOLM_C_TT == 20.0); CHECK(RM_FLUIDTWOPHASE_CHISHOLM_C_VT == 12.0);
    CHECK(RM_FLUIDTWOPHASE_CHISHOLM_C_TV == 10.0); CHECK(RM_FLUIDTWOPHASE_CHISHOLM_C_VV == 5.0);
    CHECK(RM_FLUIDTWOPHASE_SMITH_K == 0.4); (void)printf("%u checks\n", checks);
    return failed;
}
