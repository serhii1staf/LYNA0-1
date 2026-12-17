fn main() {
    println!("cargo:rustc-link-search=native=native");
    println!("cargo:rustc-link-arg=native/icon.o");
    println!("cargo:rerun-if-changed=native/icon.o");
}
