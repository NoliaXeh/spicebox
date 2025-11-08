fn main() {
let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
let out = format!("{crate_dir}/include/salt.h");
std::fs::create_dir_all(format!("{crate_dir}/include")).ok();
cbindgen::Builder::new()
.with_crate(crate_dir)
.with_language(cbindgen::Language::C)
.generate()
.expect("cbindgen")
.write_to_file(out);
println!("cargo:rerun-if-changed=src/lib.rs");
println!("cargo:rerun-if-changed=cbindgen.toml");
}
