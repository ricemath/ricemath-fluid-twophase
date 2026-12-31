# Assistant examples and search use the same C library as the Python gate step.
step "Assistant catalog: examples, search and checker self-test"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" \
    node --test tests/assistant.test.mjs
step "Assistant catalog: installed wheel package resource and compiled examples"
env -u PYTHONPATH -u RICEMATH_FLUID_TWOPHASE_LIB \
    ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" PYTHONDONTWRITEBYTECODE=1 \
    node --test tests/assistant.test.mjs
