// build.rs runs before the crate is compiled. Here it compiles the C file
// into a static library and tells Cargo to link it.
fn main() {
    cc::Build::new().file("csrc/revcomp.c").compile("revcomp");
    println!("cargo::rerun-if-changed=csrc/revcomp.c");
}
