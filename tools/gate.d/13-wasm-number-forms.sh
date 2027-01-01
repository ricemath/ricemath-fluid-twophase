step "WebAssembly number forms"
cargo build --offline --locked -j 2 --release -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown
node --test wasm/tests/number-forms.mjs
