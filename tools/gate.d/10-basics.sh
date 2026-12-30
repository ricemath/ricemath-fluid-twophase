# Gate step of TWOPH-REPOSITORY-BASICS: the small rules, the parts list and the pkg-config file.
step "basics: self-test of the check tool"
python3 -I tools/check_basics.py --self-test
step "basics: files, versions, workflows, links, words, package"
python3 -I tools/parts.py --write
python3 -I tools/bibliography.py --write
python3 -I tools/check_basics.py
step "basics: parts list and pkg-config file of the C library"
BASICS_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fluid-twophase-capi "$BASICS_DIR/capi.cdx.json"
test -s "$BASICS_DIR/capi.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/*.h "$BASICS_DIR/pkg/include/"
cp target/release/libricemath_fluid_twophase_capi.so "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" ricemath_fluid_twophase_capi
read -r -a BASICS_FLAGS <<< "$(PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_fluid_twophase_capi)"
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c "${BASICS_FLAGS[@]}" -o "$BASICS_DIR/example"
LD_LIBRARY_PATH="$BASICS_DIR/pkg/lib" "$BASICS_DIR/example" > /dev/null
