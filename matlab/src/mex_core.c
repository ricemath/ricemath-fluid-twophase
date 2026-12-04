/* One MEX boundary over the checked C library. */
#include <mex.h>
#include <string.h>
#include <stdio.h>
#include "ricemath_fluidtwophase.h"
typedef int32_t (*Element)(size_t, const mxArray **, const mxArray *, rm_fluidtwophase_error_detail *);
typedef struct { const char *name; int inputs; int phases; Element wide; Element narrow; } Entry;
#include "ricemath_fluidtwophase_mex_table.h"
static const char *phase_fields[] = {"rho_liquid", "rho_gas", "mu_liquid", "mu_gas"};
static const size_t entry_count = sizeof(entries) / sizeof(entries[0]);
static void bad_call(const char *message) {
    mexErrMsgIdAndTxt("ricemath:fluidtwophase:invalid_input", "%s", message);
}
static mxArray *make_output(const Entry *entry, const mxArray *input) {
    const mwSize ndims = mxGetNumberOfDimensions(input);
    const mwSize *dims = mxGetDimensions(input);
    const mxClassID type = mxGetClassID(input);
    if (entry->phases == 0) { return mxCreateNumericArray(ndims, dims, type, mxREAL); }
    mxArray *result = mxCreateStructMatrix(1, 1, 4, phase_fields);
    for (int field = 0; field < 4; ++field) {
        mxSetFieldByNumber(result, 0, field, mxCreateNumericArray(ndims, dims, type, mxREAL));
    }
    return result;
}
static mxArray *evaluate(const Entry *entry, int nrhs, const mxArray *prhs[]) {
    if (nrhs - 1 != entry->inputs) { bad_call("Wrong argument count"); return NULL; }
    const mxArray *first = prhs[1];
    const mxClassID type = mxGetClassID(first);
    const size_t count = mxGetNumberOfElements(first);
    for (int arg = 1; arg < nrhs; ++arg) {
        const mxArray *value = prhs[arg];
        if ((type != mxDOUBLE_CLASS && type != mxSINGLE_CLASS) || mxGetClassID(value) != type ||
            mxIsComplex(value) || mxIsSparse(value) || mxGetNumberOfElements(value) != count ||
            mxGetNumberOfDimensions(value) != mxGetNumberOfDimensions(first) ||
            memcmp(mxGetDimensions(value), mxGetDimensions(first),
                   (size_t)mxGetNumberOfDimensions(first) * sizeof(mwSize)) != 0) {
            bad_call("Expected broadcast arrays of one real floating type and shape"); return NULL;
        }
    }
    mxArray *result = make_output(entry, first);
    for (size_t index = 0; index < count; ++index) {
        rm_fluidtwophase_error_detail detail = {0};
        const Element element = type == mxSINGLE_CLASS ? entry->narrow : entry->wide;
        const int32_t status = element(index, prhs + 1, result, &detail);
        if (status != 0) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidtwophase:%s",
                           rm_fluidtwophase_error_kind_name(status));
            mxDestroyArray(result);
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
            return NULL;
        }
    }
    return result;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { bad_call("Expected a function name"); return; }
    mxArray *result = NULL;
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        result = mxCreateString(rm_fluidtwophase_version());
    } else if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = mxCreateCellMatrix((mwSize)entry_count + 2, 1);
        for (size_t index = 0; index < entry_count; ++index) {
            mxSetCell(result, (mwIndex)index, mxCreateString(entries[index].name));
        }
        mxSetCell(result, (mwIndex)entry_count, mxCreateString("version"));
        mxSetCell(result, (mwIndex)entry_count + 1, mxCreateString("functions"));
    } else {
        for (size_t index = 0; index < entry_count; ++index) {
            if (strcmp(name, entries[index].name) == 0) {
                result = evaluate(&entries[index], nrhs, prhs); break;
            }
        }
    }
    if (result == NULL) { bad_call("Unknown function or wrong argument count"); return; }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
