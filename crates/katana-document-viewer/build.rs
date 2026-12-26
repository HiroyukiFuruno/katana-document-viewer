use std::env;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // 初回起動時に読み込むサイズを抑え、デバッグ情報付きのビルドではローカルシンボルを残す。
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && env::var("PROFILE").as_deref() == Ok("release")
        && env::var("DEBUG").as_deref() == Ok("false")
    {
        println!("cargo:rustc-link-arg-bin=kdv-office-worker=-Wl,-x");
    }
}
