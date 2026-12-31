# Gate step of TWOPH-LANGUAGE-PARITY-AND-C-NAMES: each language has the functions of the C header.
step "functions of each language and names of the C library"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_fluid_twophase_capi.so
