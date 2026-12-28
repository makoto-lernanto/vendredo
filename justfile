# Vendredo: konstruado, pruvoj kaj la loka kvalita pordego.

default: kontroli

# Rulu la unu-testojn de ĉiuj membroj.
testoj:
	cargo test --workspace

# Miri (detekto de nedifinita konduto). Postulas noktan ilĉenon:
#   rustup toolchain install nightly --profile minimal --component miri --component rust-src
miri:
	cargo +nightly miri test -p libvendredo

# Permesila kaj dependaĵa kontrolo laŭ `deny.toml` (postulas `cargo-deny`).
permesiloj:
	cargo deny check

# Komparu la pruvokatalogon kun la `#[kani::proof]`-atributoj.
pruvoj:
	bash tools/pruvoj.sh --kontroli

# Loka kvalita pordego (sen Kani; Kani ruliĝas nur en DI).
kontroli:
	bash tools/versio.sh --kontroli
	bash tools/kontroli-entjerecon.sh
	bash tools/pruvoj.sh --kontroli
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace
	RUSTDOCFLAGS='-D missing-docs' cargo doc --no-deps --workspace
	cargo build --workspace --release

# Formatu la fontotekston.
formati:
	cargo fmt --all
