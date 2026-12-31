# Gate step of TWOPH-EXACT-LIBM-EDGE-PROPERTY-AND-PIN-TESTS: edge inputs, laws and the names of the plain functions.
step "edge inputs, properties and names of the plain functions"
python3 -I tools/parts.py --write
cargo test --offline --locked $J --test edge_inputs --test properties --test api_names
