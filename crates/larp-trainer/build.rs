#[cfg(not(feature = "cpp-backend"))]
fn main() {}

#[cfg(feature = "cpp-backend")]
fn watch(dir: &std::path::Path) {
    // `rerun-if-changed` on a directory only watches the directory entry itself: a file rewritten in place
    // (or a header edited) never triggers a rebuild, so the C++ backend kept linking the previous object
    // files after a source sync. Watch every file under the tree instead.
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            watch(&p);
        } else {
            println!("cargo:rerun-if-changed={}", p.display());
        }
    }
}

#[cfg(feature = "cpp-backend")]
fn main() {
    watch(std::path::Path::new("native"));
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        .include("native/kerosene/sdk")
        .include("native/kerosene/src")
        .define("_CRT_SECURE_NO_WARNINGS", None)
        .flag_if_supported("/utf-8")
        .flag_if_supported("/EHsc");
    let mut sources: Vec<_> = std::fs::read_dir("native/kerosene/src")
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "cpp"))
        .collect();
    sources.sort();
    for p in sources {
        build.file(p);
    }
    build.file("native/bridge.cpp").compile("trainer_features");
    for lib in ["user32", "gdi32", "psapi"] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
