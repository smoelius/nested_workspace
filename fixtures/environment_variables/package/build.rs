fn main() {
    for name in [
        "CARGO",
        "CARGO_CFG_TARGET_ARCH",
        "CARGO_CFG_TARGET_ENDIAN",
        "CARGO_CFG_TARGET_ENV",
        "CARGO_CFG_TARGET_OS",
        "CARGO_ENCODED_RUSTFLAGS",
        "RUSTC",
        "RUSTUP_TOOLCHAIN",
    ] {
        println!("cargo::rerun-if-env-changed={name}");
    }
}
