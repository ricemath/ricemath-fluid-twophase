/* One MEX boundary over the checked C library. */
#include <mex.h>
#include <string.h>
#include <stdio.h>
#include "ricemath_fluidtwophase.h"
#include "ricemath_fluid_twophase_uncertain.h"
typedef int32_t (*Element)(size_t, const mxArray **, const mxArray *, rm_fluidtwophase_error_detail *);
typedef int32_t (*Propagate)(const double *, const double *, double *, double *, int32_t *, double *,
                             rm_fluidtwophase_error_detail *);
typedef struct { const char *name; int inputs; int phases; Element wide; Element narrow; Propagate prop; const char *labels; } Entry;
enum { MAX_UNCERTAIN_INPUTS = 32 };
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
static mxArray *integer_value(uint64_t value) {
    mxArray *result = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    *((uint64_t *)mxGetData(result)) = value;
    return result;
}
static mxArray *make_error(const rm_fluidtwophase_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "message", "code", "set", "field", "reason"};
    const char *kind = rm_fluidtwophase_error_kind_name(detail->code);
    char message[256];
    if (rm_fluidtwophase_error_kind(detail->code) == RM_FLUIDTWOPHASE_INVALID_INPUT) {
        (void)snprintf(message, sizeof(message), "invalid input %s: %s", detail->field, detail->reason);
    } else if (rm_fluidtwophase_error_kind(detail->code) == RM_FLUIDTWOPHASE_NO_VALUE) {
        (void)snprintf(message, sizeof(message), "no value: %s", detail->reason);
    } else {
        (void)snprintf(message, sizeof(message), "%s: %s", kind, detail->reason);
    }
    mxArray *result = mxCreateStructMatrix(1, 1, 7, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "kind_name", mxCreateString(kind));
    mxSetField(result, 0, "message", mxCreateString(message));
    mxSetField(result, 0, "code", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {detail->expected, detail->found, detail->index};
    const double values[] = {detail->expected_value, detail->found_value};
    for (unsigned int index = 0; index < 5; ++index) {
        if ((detail->set & (1U << index)) != 0) {
            const int field = mxAddField(result, optional[index]);
            mxSetFieldByNumber(result, 0, field, index < 3 ? integer_value(integers[index]) :
                               mxCreateDoubleScalar(values[index - 3]));
        }
    }
    return result;
}
static int scalar_number(const mxArray *value, double *out) {
    if ((mxGetClassID(value) != mxDOUBLE_CLASS && mxGetClassID(value) != mxSINGLE_CLASS) ||
        mxIsComplex(value) || mxIsSparse(value) || mxGetNumberOfElements(value) != 1) { return 0; }
    *out = mxGetScalar(value);
    return 1;
}
static void read_measured(const mxArray *arg, double *value, double *std_dev) {
    *std_dev = 0.0;
    if (mxIsStruct(arg)) {
        if (mxGetNumberOfElements(arg) != 1) {
            bad_call("Struct arrays are not accepted: pass one scalar struct with value and std_dev");
            return;
        }
        const mxArray *field_value = mxGetField(arg, 0, "value");
        const mxArray *field_dev = mxGetField(arg, 0, "std_dev");
        if (field_value == NULL || field_dev == NULL || !scalar_number(field_value, value) ||
            !scalar_number(field_dev, std_dev)) {
            bad_call("A measured input needs real scalar fields value and std_dev");
        }
        return;
    }
    if (!scalar_number(arg, value)) {
        bad_call("Uncertain calls take real scalar numbers or scalar structs with value and std_dev");
    }
}
static mxArray *evaluate_uncertain(const Entry *entry, int nrhs, const mxArray *prhs[], mxArray **error) {
    if (entry->prop == NULL) { bad_call("This function has no uncertain form"); return NULL; }
    if (nrhs - 1 != entry->inputs || entry->inputs > MAX_UNCERTAIN_INPUTS) {
        bad_call("Wrong argument count"); return NULL;
    }
    double values[MAX_UNCERTAIN_INPUTS] = {0};
    double std_devs[MAX_UNCERTAIN_INPUTS] = {0};
    double gradient[MAX_UNCERTAIN_INPUTS] = {0};
    for (int arg = 0; arg < entry->inputs; ++arg) {
        read_measured(prhs[arg + 1], &values[arg], &std_devs[arg]);
    }
    double value = 0.0;
    double std_dev = 0.0;
    int32_t note = 0;
    rm_fluidtwophase_error_detail detail = {0};
    if (entry->prop(values, std_devs, &value, &std_dev, &note, gradient, &detail) != 0) {
        *error = make_error(&detail);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *grad = mxCreateDoubleMatrix(1, (mwSize)entry->inputs, mxREAL);
    (void)memcpy(mxGetPr(grad), gradient, (size_t)entry->inputs * sizeof(double));
    const int32_t kind = note % 256;
    mxSetField(result, 0, "value", mxCreateDoubleScalar(value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(std_dev));
    mxSetField(result, 0, "gradient", grad);
    mxSetField(result, 0, "unavailable", mxCreateString(kind == 2 ? rm_fluidtwophase_note_text(note) : ""));
    if (kind == 1) {
        char label[96] = "";
        const char *start = entry->labels;
        for (int32_t skip = note / 256 - 1; skip > 0 && start != NULL; --skip) {
            start = strchr(start, ',');
            if (start != NULL) { ++start; }
        }
        if (start != NULL && note >= 256) {
            const char *stop = strchr(start, ',');
            const size_t length = stop != NULL ? (size_t)(stop - start) : strlen(start);
            (void)snprintf(label, sizeof(label), "%.*s", (int)length, start);
        }
        mexWarnMsgIdAndTxt("ricemath:fluidtwophase:near_limit", "near_limit: input %s: %s", label,
                           rm_fluidtwophase_note_text(note));
    }
    return result;
}
static mxArray *evaluate(const Entry *entry, int nrhs, const mxArray *prhs[], mxArray **error) {
    if (nrhs - 1 != entry->inputs) { bad_call("Wrong argument count"); return NULL; }
    for (int arg = 1; arg < nrhs; ++arg) {
        if (!mxIsNumeric(prhs[arg]) && !mxIsLogical(prhs[arg])) {
            return evaluate_uncertain(entry, nrhs, prhs, error);
        }
    }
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
            mxDestroyArray(result);
            *error = make_error(&detail);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return result;
}
static mxArray *dispatch(const char *name, int nrhs, const mxArray *prhs[], mxArray **error) {
    for (size_t index = 0; index < entry_count; ++index) {
        if (strcmp(name, entries[index].name) == 0) {
            return evaluate(&entries[index], nrhs, prhs, error);
        }
    }
    return NULL;
}
static void raise_error(mxArray *result, mxArray *error) {
    char identifier[96];
    char message[256];
    (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidtwophase:%s",
                   rm_fluidtwophase_error_kind_name((int32_t)mxGetScalar(mxGetField(error, 0, "status"))));
    (void)mxGetString(mxGetField(error, 0, "message"), message, sizeof(message));
    mxDestroyArray(result);
    mxDestroyArray(error);
    mexErrMsgIdAndTxt(identifier, "%s", message);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { bad_call("Expected a function name"); return; }
    mxArray *result = NULL;
    mxArray *error = NULL;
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
        result = dispatch(name, nrhs, prhs, &error);
    }
    if (result == NULL) { bad_call("Unknown function or wrong argument count"); return; }
    if (nlhs < 2 && error != NULL) {
        raise_error(result, error);
        return;
    }
    if (nlhs == 2) { plhs[1] = error != NULL ? error : mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (nlhs == 0) { mxDestroyArray(result); } else { plhs[0] = result; }
}
