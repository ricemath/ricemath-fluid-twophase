#include "xll_abi.h"
#include "ricemath_fluidtwophase.h"
#include "ricemath_fluid_twophase_uncertain.h"
#include <stddef.h>
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <string.h>

typedef int (WINAPI *callback_fn)(int, int, XLOPER12 **, XLOPER12 *);
static callback_fn callback;
static _Thread_local XLOPER12 result;
static int excel12v(int function, XLOPER12 *output, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(function, count, args, output);
}
static XLOPER12 *error_result(int error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static XLOPER12 *finish(int32_t status, double value) {
    if (status != 0) {
        int32_t kind = rm_fluidtwophase_error_kind(status);
        return error_result(kind == RM_FLUIDTWOPHASE_INVALID_INPUT || kind == RM_FLUIDTWOPHASE_NO_VALUE ? xlerrNum : xlerrValue);
    }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
static int phases_from_range(XLOPER12 *input, rm_fluidtwophase_phases *phases) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    double values[4] = {0}; int valid = 0;
    if ((coerced.xltype & 0x0FFFu) == xltypeMulti && coerced.val.array.lparray != NULL &&
        coerced.val.array.rows > 0 && coerced.val.array.rows <= 4 &&
        coerced.val.array.columns > 0 && coerced.val.array.columns <= 4 &&
        coerced.val.array.rows * coerced.val.array.columns == 4) {
        valid = 1;
        for (unsigned i = 0; i < 4; ++i) {
            const XLOPER12 *cell = &coerced.val.array.lparray[i];
            if (cell->xltype != xltypeNum) { valid = 0; break; }
            values[i] = cell->val.num;
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)excel12v(xlFree, NULL, 1, release);
    if (valid != 0) { *phases = (rm_fluidtwophase_phases){values[0], values[1], values[2], values[3]}; }
    return valid;
}
#define HELPER(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    typedef int32_t (*core_##name)(core_params, double *, rm_fluidtwophase_error_detail *); \
    static XLOPER12 *call_##name(core_##name core, params) { \
        prep; double value = 0.0; int32_t status = core(core_args, &value, NULL); return finish(status, value); }
#define SHAPE(shape) shape(HELPER, shape)
#include "udf_list.h"
#undef SHAPE
#define DEFINE_SBQ(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBQ(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBQB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBQB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBQ(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBQ(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBQBBBBBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBQBBBBBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBQBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBQBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBQB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBQB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBQBBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBQBBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBQBBBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBQBBBB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBBQBBQ(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBBQBBQ(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBQBQ(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBQBQ(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SB(rm_fluidtwophase_##name, udf_args); }
#define DEFINE_SBBBBBBBB(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) \
    __declspec(dllexport) XLOPER12 *xll_##name(params); \
    __declspec(dllexport) XLOPER12 *xll_##name(params) { return call_SBBBBBBBB(rm_fluidtwophase_##name, udf_args); }
#define UDF(name, id, shape, help) shape(DEFINE_##shape, name)
#include "udf_list.h"
#undef UDF
/* Uncertain forms (_U): values, std_devs and an optional corr matrix as ranges; the result is a 1 by 3 row
 * (value, std_dev, note). The value is the value of the _propagate call of the C library. */
enum { U_MAX_INPUTS = 16 };
typedef int32_t (*propagate_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *,
                                rm_fluidtwophase_error_detail *);
static _Thread_local XLOPER12 u_cells[3];
static int numbers_from_range(XLOPER12 *input, double *out, unsigned count) {
    if (input == NULL) { return 0; }
    if (input->xltype == xltypeNum && count == 1) { out[0] = input->val.num; return 1; }
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    int valid = 0;
    if ((coerced.xltype & 0x0FFFu) == xltypeMulti && coerced.val.array.lparray != NULL &&
        coerced.val.array.rows > 0 && coerced.val.array.columns > 0 &&
        (uint64_t)coerced.val.array.rows * (uint64_t)coerced.val.array.columns == count) {
        valid = 1;
        for (unsigned i = 0; i < count; ++i) {
            const XLOPER12 *cell = &coerced.val.array.lparray[i];
            if (cell->xltype != xltypeNum) { valid = 0; break; }
            out[i] = cell->val.num;
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)excel12v(xlFree, NULL, 1, release);
    return valid;
}
static XLOPER12 *call_u(propagate_fn core, unsigned count, XLOPER12 *values, XLOPER12 *std_devs, XLOPER12 *corr) {
    double v[U_MAX_INPUTS] = {0}; double s[U_MAX_INPUTS] = {0}; double c[U_MAX_INPUTS * U_MAX_INPUTS] = {0};
    if (count == 0 || count > U_MAX_INPUTS || !numbers_from_range(values, v, count) ||
        !numbers_from_range(std_devs, s, count)) { return error_result(xlerrValue); }
    int use_corr = corr != NULL && (corr->xltype & 0x0FFFu) != xltypeMissing;
    if (use_corr && !numbers_from_range(corr, c, count * count)) { return error_result(xlerrValue); }
    double value = 0.0; double std_dev = 0.0; int32_t note = 0;
    int32_t status = core(v, s, use_corr ? c : NULL, &value, &std_dev, &note, NULL, NULL);
    if (status == RM_FLUIDTWOPHASE_UNAVAILABLE) { return error_result(xlerrNA); }
    if (status != 0) { return finish(status, 0.0); }
    if ((note & 0xFF) == 2) { return error_result(xlerrNA); }
    u_cells[0] = (XLOPER12){.val.num = value, .xltype = xltypeNum};
    u_cells[1] = (XLOPER12){.val.num = std_dev, .xltype = xltypeNum};
    u_cells[2] = (XLOPER12){.val.num = (double)note, .xltype = xltypeNum};
    result.xltype = xltypeMulti; result.val.array.lparray = u_cells; result.val.array.rows = 1; result.val.array.columns = 3;
    return &result;
}
#define DEFINE_UDFU(name, id, count, help) \
    __declspec(dllexport) XLOPER12 *xll_##name##_u(XLOPER12 *values, XLOPER12 *std_devs, XLOPER12 *corr); \
    __declspec(dllexport) XLOPER12 *xll_##name##_u(XLOPER12 *values, XLOPER12 *std_devs, XLOPER12 *corr) { \
        return call_u(rm_fluidtwophase_##name##_propagate, count, values, std_devs, corr); }
#define UDFU(name, id, count, help) DEFINE_UDFU(name, id, count, help)
#include "udf_list.h"
#undef UDFU
static int string_operand(XLOPER12 *operand, XCHAR *buffer, const char *text) {
    if (strlen(text) > 255) { return 0; }
    unsigned length = (unsigned)strlen(text);
    for (unsigned i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)length; operand->xltype = xltypeStr; operand->val.str = buffer; return 1;
}
__declspec(dllexport) XLOPER12 *xll_version(void);
__declspec(dllexport) XLOPER12 *xll_version(void) {
    static _Thread_local XCHAR text[256];
    if (string_operand(&result, text, rm_fluidtwophase_version()) == 0) { return error_result(xlerrValue); }
    return &result;
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *types, const char *labels, const char *name, const char *help) {
    const char *texts[] = {procedure, types, name, labels, "", "ricemath fluidtwophase", "", "", help};
    XLOPER12 operands[10] = {0}; XCHAR strings[9][256] = {{0}}; XLOPER12 *args[10];
    operands[0] = *module; args[0] = &operands[0];
    for (unsigned i = 0; i < 9; ++i) {
        if (string_operand(&operands[i + 1], strings[i], texts[i]) == 0) { return 0; }
        args[i + 1] = &operands[i + 1];
    }
    *args[5] = (XLOPER12){.val.w = 1, .xltype = xltypeInt};
    XLOPER12 registered = {0};
    return excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
static const struct { const char *procedure; const char *types; const char *labels; const char *name; const char *help; } udfs[] = {
    {"xll_version", "Q$", "", "FLUIDTWOPHASE.VERSION", "Return the C library version."},
#define REGISTER(name, params, core_params, core_args, udf_args, prep, types, labels, replay_args, count, native_args) types, labels
#define UDF(name, id, shape, help) {"xll_" #name, shape(REGISTER, name), "FLUIDTWOPHASE." #id, help},
#define UDFU(name, id, count, help) {"xll_" #name "_u", "QQQQ$", "values,std_devs,corr", "FLUIDTWOPHASE." #id "_U", help},
#include "udf_list.h"
#undef UDF
#undef UDFU
};
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof callback == sizeof address, "Windows function pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int valid = 1;
    for (unsigned i = 0; i < sizeof udfs / sizeof udfs[0]; ++i) {
        valid &= register_udf(&module, udfs[i].procedure, udfs[i].types, udfs[i].labels, udfs[i].name, udfs[i].help);
    }
    XLOPER12 *args[] = {&module}; (void)excel12v(xlFree, NULL, 1, args); return valid;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR text[256];
    if (action == NULL || !((action->xltype == xltypeNum && action->val.num == 1.0) ||
                           (action->xltype == xltypeInt && action->val.w == 1))) { return error_result(xlerrValue); }
    (void)string_operand(&result, text, "ricemath fluidtwophase"); return &result;
}
