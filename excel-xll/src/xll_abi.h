#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interface declarations for 64-bit Windows only, without SDK headers.
 * The union occupies 24 bytes, including the reference/flow variants.
 * The 4-byte type follows at 24; alignment to 8 rounds the total to 32. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XCHAR) == 2, "Excel characters are UTF-16 units");
_Static_assert(sizeof(XLOPER12) == 32, "64-bit XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "64-bit XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64, xltypeMissing = 128, xltypeInt = 2048,
       xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149 };
#define TYPE_BASIC "QBQ$"
#define TYPE_SLIP "QBQB$"
#endif
