fn main() {
    const RAYLIB_PATH: &str = "/opt/homebrew/opt/raylib/lib";
    println!("cargo:rustc-link-search={}", RAYLIB_PATH);
    println!("cargo:rustc-link-lib=dylib=raylib");
}
