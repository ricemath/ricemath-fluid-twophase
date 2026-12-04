#include "xll_abi.h"
#include "ricemath_fluidtwophase.h"
#include <stddef.h>
#include <stdint.h>
#include <windows.h> // NOLINT(misc-include-cleaner): Windows umbrella header establishes required platform types.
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
        for (size_t i = 0; i < 4; ++i) {
            const XLOPER12 *cell = &coerced.val.array.lparray[i];
            if (cell->xltype != xltypeNum) { valid = 0; break; }
            values[i] = cell->val.num;
        }
    }
    XLOPER12 *release[] = {&coerced}; (void)excel12v(xlFree, NULL, 1, release);
    if (valid != 0) { *phases = (rm_fluidtwophase_phases){values[0], values[1], values[2], values[3]}; }
    return valid;
}
#define DEFINE_BASIC(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double x, XLOPER12 *input); \
    __declspec(dllexport) XLOPER12 *xll_##name(double x, XLOPER12 *input) { \
        rm_fluidtwophase_phases phases; double value = 0.0; \
        if (phases_from_range(input, &phases) == 0) { return error_result(xlerrValue); } \
        int32_t status = rm_fluidtwophase_##name(x, &phases, &value, NULL); return finish(status, value); }
#define DEFINE_SLIP(name) \
    __declspec(dllexport) XLOPER12 *xll_##name(double x, XLOPER12 *input, double slip); \
    __declspec(dllexport) XLOPER12 *xll_##name(double x, XLOPER12 *input, double slip) { \
        rm_fluidtwophase_phases phases; double value = 0.0; \
        if (phases_from_range(input, &phases) == 0) { return error_result(xlerrValue); } \
        int32_t status = rm_fluidtwophase_##name(x, &phases, slip, &value, NULL); return finish(status, value); }
#define UDF(name, id, shape, help) DEFINE_##shape(name)
#include "udf_list.h"
#undef UDF
#undef DEFINE_BASIC
#undef DEFINE_SLIP
static int string_operand(XLOPER12 *operand, XCHAR *buffer, const char *text) {
    size_t length = strlen(text);
    if (length > 255) { return 0; }
    for (size_t i = 0; i < length; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    buffer[0] = (XCHAR)length; operand->xltype = xltypeStr; operand->val.str = buffer; return 1;
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *types, const char *name, const char *help) {
    const char *texts[] = {procedure, types, name, types[4] == '$' ? "x,phases,slip" : "x,phases", "", "ricemath fluidtwophase", "", "", help};
    XLOPER12 operands[10] = {0}; XCHAR strings[9][256] = {{0}}; XLOPER12 *args[10];
    operands[0] = *module; args[0] = &operands[0];
    for (size_t i = 0; i < 9; ++i) {
        if (string_operand(&operands[i + 1], strings[i], texts[i]) == 0) { return 0; }
        args[i + 1] = &operands[i + 1];
    }
    *args[5] = (XLOPER12){.val.w = 1, .xltype = xltypeInt};
    XLOPER12 registered = {0};
    return excel12v(xlfRegister, &registered, 10, args) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof callback == sizeof address, "Windows function pointer size");
    memcpy((void *)&callback, (const void *)&address, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int valid = 1;
#define UDF(name, id, shape, help) if (!register_udf(&module, "xll_" #name, TYPE_##shape, "FLUIDTWOPHASE." #id, help)) { valid = 0; }
#include "udf_list.h"
#undef UDF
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
