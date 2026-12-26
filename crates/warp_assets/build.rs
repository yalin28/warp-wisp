fn main() {
    // RustEmbed tracks existing files, but adding a new icon also changes the embedded index.
    println!("cargo:rerun-if-changed=../../app/assets/bundled/svg");
}
