fn main() {
    cc::Build::new()
        .file("src/panik-attacc.c")
        .compile("panik-attacc");
    println!("cargo:rerun-if-changed=src/panik-attacc.c");
}