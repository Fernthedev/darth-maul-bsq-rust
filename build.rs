use std::env;

use std::path::PathBuf;
use std::sync::Arc;

use cc::compile_commands::{CompileCommandCollector, json_compilation_database};
use quest_build_helper::{linker, qpm};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_path = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    // run qpm2 restore
    let qpm_out = qpm::restore(&manifest_path, true).expect("Failed to restore dependencies");

    let lib_path = qpm_out.join("extern").join("libs");

    linker::setup_linker_defaults();

    // the libraries are for the Quest
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // only the ones the mod uses end up as its dependencies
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

/// Compiles the C++ code with the include paths and flags of the restored
/// packages, which qpm2 writes to `toolchain.json`.
fn build_cpp(qpm_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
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

    println!("cargo:rerun-if-changed=cpp");

    let mut build = cc::Build::new();
    build
        .cpp(true) // Switch to C++ library compilation.
        .std("gnu++23")
        .pic(true)
        .warnings(false)
        // linker::setup_linker_defaults links libc++
        .cpp_link_stdlib(None)
        .file("cpp/scores.cpp")
        .include(qpm_dir.join("extern/includes"));
    if cfg!(feature = "ui") {
        build.files([
            "cpp/ui/GameplaySetupTab.cpp",
            "cpp/ui/Menu.cpp",
            "cpp/ui/SettingsMenu.cpp",
            "cpp/ui/register.cpp",
        ]);
    }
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
        .define(
            "MOD_ID",
            format!("\"{}\"", env::var("CARGO_PKG_NAME")?).as_str(),
        );

    // build/compile_commands.json tells clangd how the C++ files are compiled. It is
    // also written if they don't compile, so that editors can show why.
    let (collector, commands) = CompileCommandCollector::new();
    let result = build
        .message_logger(Some(Arc::new(collector)))
        .try_compile("darth_maul_cpp");
    std::fs::create_dir_all("build")?;
    std::fs::write(
        "build/compile_commands.json",
        json_compilation_database(commands).to_string(),
    )?;
    result?;
    Ok(())
}
