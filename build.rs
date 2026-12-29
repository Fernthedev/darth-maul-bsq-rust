use std::env;

use std::path::PathBuf;

use quest_build_helper::{linker, qpm};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    // run qpm2 restore
    let qpm_out = qpm::restore(&manifest_path, true).expect("Failed to restore dependencies");

    let lib_path = qpm_out.join("extern").join("libs");

    linker::setup_linker_defaults();

    #[cfg(feature = "cpp")]
    {
        // TODO: this links all libs in the extern libs folder, which may not be desired if UI is not used
        linker::linker_flags(&lib_path);
        build_cpp(&qpm_out)?;
    }

    // cbindgen::Builder::new()
    //   .with_crate(&manifest_path)
    //   .generate()
    //   .expect("Unable to generate bindings")
    //   .write_to_file("include/bindings.h");

    // // The bindgen::Builder is the main entry point
    // // to bindgen, and lets you build up options for
    // // the resulting bindings.
    // let bindings = bindgen::Builder::default()
    //     // The input header we would like to generate
    //     // bindings for.
    //     .header("wrapper.h")
    //     // Tell cargo to invalidate the built crate whenever any of the
    //     // included header files changed.
    //     .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
    //     // Finish the builder and generate the bindings.
    //     .generate()
    //     // Unwrap the Result and panic on failure.
    //     .expect("Unable to generate bindings");

    // // Write the bindings to the $OUT_DIR/bindings.rs file.
    // let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    // bindings
    //     .write_to_file(out_path.join("quest_compat.rs"))
    //     .expect("Couldn't write bindings!");

    Ok(())
}

/// Compiles the C++ UI with the include paths and flags of the restored
/// packages, which qpm2 writes to `toolchain.json`.
#[cfg(feature = "cpp")]
fn build_cpp(qpm_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    // only compile in android linux AARCH64
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let quest = target_os == "android" && target_arch == "aarch64";
    if !quest {
        return Ok(());
    }

    // only compile if the ui feature is enabled
    if !cfg!(feature = "ui") {
        return Ok(());
    }

    let toolchain: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(qpm_dir.join("toolchain.json"))?)?;
    let options = &toolchain["compileOptions"];
    let strings = |value: &serde_json::Value| -> Vec<String> {
        value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect()
    };

    let files = [
        "cpp/quest_compat.cpp",
        "cpp/ModifiersUI.cpp",
        "cpp/EnhancedPlayFlowCoordinator.cpp",
        "cpp/EnhancedPlaySettingsViewController.cpp",
    ];
    println!("cargo:rerun-if-changed=cpp");

    let mut build = cc::Build::new();
    build
        .cpp(true) // Switch to C++ library compilation.
        .std("gnu++23")
        .pic(true)
        .warnings(false)
        // linker::setup_linker_defaults links libc++
        .cpp_link_stdlib(None)
        .files(files)
        .include(qpm_dir.join("extern/includes"));
    for path in strings(&options["includePaths"]) {
        build.include(qpm_dir.join(path));
    }
    for path in strings(&options["systemIncludes"]) {
        build.flag(format!("-isystem{}", qpm_dir.join(path).display()));
    }
    for flag in strings(&options["cppFlags"]) {
        build.flag(flag);
    }
    build
        .flag("-frtti")
        .flag("-fexceptions")
        .define("QUEST", None)
        .compile("quest_compat");
    Ok(())
}
