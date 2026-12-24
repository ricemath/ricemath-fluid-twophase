/* Header coexistence: build as C99 and as C++ (-DORDER_OTHER_FIRST flips the include order). */
#include <stddef.h>
#include <stdint.h>
#ifdef ORDER_OTHER_FIRST
#include "other_measured.h"
#include "ricemath_fluid_twophase_uncertain.h"
#else
#include "ricemath_fluid_twophase_uncertain.h"
#include "other_measured.h"
#endif

int main(void) {
    rm_measured a = {1.0, 0.5};
    rm_measured_f32 b = {1.0f, 0.5f};
    rm_measured_out o = {a.value, a.std_dev, 0};
    rm_measured_out_f32 p = {b.value, b.std_dev, 0};
    int ok = sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8 &&
             sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4 &&
             sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16 &&
             sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8;
    return (ok && o.value == 1.0 && p.std_dev == 0.5f) ? 0 : 1;
}
