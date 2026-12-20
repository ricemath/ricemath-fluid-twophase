/* Given the guide, exported UDF results and registered names must match it. */
static void docs_trim_line(char *line) {
    line[strcspn(line, "\r\n")] = '\0';
}
static unsigned docs_compare_example(FILE *document, const char *const lines[4]) {
    char line[1024];
    unsigned found = 0;
    while (fgets(line, sizeof line, document) != NULL) {
        docs_trim_line(line);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            found = 1; break;
        }
    }
    if (found == 0 || fgets(line, sizeof line, document) == NULL) {
        fprintf(stderr, "XLL docs: missing example marker or block\n"); return 1;
    }
    docs_trim_line(line);
    if (strcmp(line, "```text") != 0) {
        fprintf(stderr, "XLL docs: expected text block, found: %s\n", line); return 1;
    }
    for (unsigned i = 0; i < 4; ++i) {
        if (fgets(line, sizeof line, document) == NULL) { line[0] = '\0'; }
        docs_trim_line(line);
        if (strcmp(line, lines[i]) != 0) {
            fprintf(stderr, "XLL docs: example line %u differs\n  document: %s\n  UDF: %s\n", i + 1, line, lines[i]);
            return 1;
        }
    }
    if (fgets(line, sizeof line, document) == NULL) { line[0] = '\0'; }
    docs_trim_line(line);
    if (strcmp(line, "```") != 0) {
        fprintf(stderr, "XLL docs: expected end of example, found: %s\n", line); return 1;
    }
    return 0;
}
static unsigned docs_check_names(FILE *document) {
    unsigned errors = 0;
    for (unsigned i = 0; i < sizeof registrations_expected / sizeof registrations_expected[0]; ++i) {
        char needle[160]; char line[2048]; unsigned found = 0;
        (void)snprintf(needle, sizeof needle, "| `%s` |", registrations_expected[i].name);
        if (fseek(document, 0, SEEK_SET) != 0) { return 1; }
        while (fgets(line, sizeof line, document) != NULL) {
            if (strstr(line, needle) != NULL) { ++found; }
        }
        if (found != 1 || registrations_expected[i].seen != 1) {
            fprintf(stderr, "XLL docs: %s: %u table rows, %u registrations\n",
                    registrations_expected[i].name, found, registrations_expected[i].seen);
            ++errors;
        }
    }
    return errors;
}
typedef XLOPER12 *(*docs_three_fn)(double, double, double);
static unsigned docs_example(HMODULE library, char lines[4][160]) {
    XLOPER12 cells[4] = {{.val.num = 900.0, .xltype = xltypeNum},
                        {.val.num = 5.0, .xltype = xltypeNum},
                        {.val.num = 0.001, .xltype = xltypeNum},
                        {.val.num = 0.00001, .xltype = xltypeNum}};
    XLOPER12 phases = {.val.array = {cells, 1, 4}, .xltype = xltypeMulti};
    const char *const functions[] = {"homogeneous_void_fraction", "zivi_void_fraction"};
    for (unsigned i = 0; i < 2; ++i) {
        char symbol_name[160]; basic_fn call;
        (void)snprintf(symbol_name, sizeof symbol_name, "xll_%s", functions[i]);
        FARPROC address = GetProcAddress(library, symbol_name);
        memcpy((void *)&call, (const void *)&address, sizeof call);
        if (call == NULL) { fprintf(stderr, "XLL docs: missing %s\n", symbol_name); return 1; }
        const XLOPER12 *value = call(0.4, &phases);
        if (value == NULL || value->xltype != xltypeNum) { return 1; }
        (void)snprintf(lines[i], 160, "%s: %.12g", functions[i], value->val.num);
        if (i == 0) {
            value = call(-1.0, &phases);
            if (value == NULL || value->xltype != xltypeErr || value->val.err != xlerrNum) { return 1; }
            (void)snprintf(lines[3], 160, "invalid x: #NUM!");
        }
    }
    docs_three_fn quality;
    FARPROC address = GetProcAddress(library, "xll_equilibrium_quality");
    memcpy((void *)&quality, (const void *)&address, sizeof quality);
    if (quality == NULL) { fprintf(stderr, "XLL docs: missing equilibrium_quality\n"); return 1; }
    const XLOPER12 *value = quality(1400.0, 400.0, 2600.0);
    if (value == NULL || value->xltype != xltypeNum) { return 1; }
    (void)snprintf(lines[2], 160, "equilibrium_quality: %.12g", value->val.num);
    for (unsigned i = 0; i < 4; ++i) { puts(lines[i]); }
    return 0;
}
static unsigned docs_check(HMODULE library) {
    char lines[4][160] = {{0}};
    if (docs_example(library, lines) != 0) {
        fprintf(stderr, "XLL docs: exported example call failed\n"); return 1;
    }
    FILE *document = fopen("docs/excel-xll.md", "r");
    if (document == NULL) { fprintf(stderr, "XLL docs: cannot open docs/excel-xll.md\n"); return 1; }
    unsigned errors = docs_check_names(document);
    if (fseek(document, 0, SEEK_SET) != 0) { ++errors; }
    else {
        const char *const expected[] = {lines[0], lines[1], lines[2], lines[3]};
        errors += docs_compare_example(document, expected);
    }
    if (fclose(document) != 0) { ++errors; }
    printf("XLL docs: %u failures\n", errors);
    return errors;
}
