# Darth Maul Rust

An example of a Beat Saber mod for Quest written in Rust. Use it to learn how a Rust mod fits together, or copy it to start your own.

The mod itself lets you play with a double-bladed saber, along with other play styles such as one saber, swapped controllers and one colour. It is a port of [QuestDarthMaul](https://github.com/ModdingPink/QuestDarthMaul), originally written by Pink in C++.

It targets **Beat Saber 1.47**. In the game, choose a play style in the **Enhanced Play** tab, under Mods next to the song list. The dominant hand, swapped controllers and rumble are in the mod settings. Options marked with `*` turn off score submission.

**New to Quest modding?** Start with the [Quest modding guide][wiki-intro] on the BSMG wiki. It covers what every Quest mod has in common, with C++ examples. This README covers what is different in Rust, and [translates the C++ in the guide](#from-the-c-guide-to-rust).

## Contents

- [Why Rust](#why-rust)
- [From the C++ guide to Rust](#from-the-c-guide-to-rust)
- [Build and run](#build-and-run)
- [How the project is laid out](#how-the-project-is-laid-out)
- [How the mod works](#how-the-mod-works)
- [Add a hook](#add-a-hook)
- [Start your own mod](#start-your-own-mod)
- [Update to a new game version](#update-to-a-new-game-version)
- [Troubleshooting](#troubleshooting)
- [Going further](#going-further)
- [License](#license)

## Why Rust

What you get:

- Memory safety in your own code, and safer wrappers around the game's objects
- Hooks whose signatures the compiler checks against the game's methods
- Logs with a backtrace when the mod panics
- The Rust ecosystem, such as Serde for config files

What it costs:

- Long first builds, because the game's bindings are large
- Every game class you use must be enabled as a Cargo feature
- Large debug builds
- C++ is still needed for BSML menus, `custom-types` classes and libraries with only a C++ API

## From the C++ guide to Rust

| Guide | In C++ | In Rust |
| --- | --- | --- |
| [Project setup][wiki-intro] | CMake, Ninja and a template | Cargo and `cargo-ndk`, and a copy of this repository |
| [Game classes][wiki-game] | `#include "GlobalNamespace/NoteData.hpp"` | `use bs_cordl::GlobalNamespace::NoteData`, and a Cargo feature |
| [Hooks][wiki-hooks] | `MAKE_HOOK_MATCH`, `INSTALL_HOOK` | `#[hook(Class::Method)]`, `.install()` |
| [Calling the original][wiki-hooks] | `MyHook(self, …)` | `MyHook.original(this, …)` |
| [C# strings][wiki-wrappers] | `StringW` | `Gc<Il2CppString>` |
| [Keeping objects alive][wiki-safeptr] | `safe_ptr<T*>` | `SafePtr<T>` |
| [Logging][wiki-logs] | `logger.info("x: {}", x)` | `info!("x: {x}")` |
| [Configs][wiki-configs] | `config-utils` | Serde |
| [Custom types][wiki-custom-types] and [BSML menus][wiki-bsml] | `custom-types`, BSML | Still C++, [connected to Rust](#menus) |

The guide was written for QPM 1. This project uses QPM 2, so type `qpm2` where the guide says `qpm`. The guide's `qpm s` scripts belong to its template; this project has [its own](#commands).

## Build and run

### What you need

- [Rust](https://rustup.rs). `rust-toolchain.toml` selects the right nightly, and `rustup` installs it.
- [QPM 2](https://github.com/QuestPackageManager/QPM.CLI/releases): put `qpm2`, version 2.0.0 or newer, in your `PATH`
- [`cargo-ndk`](https://github.com/bbqsrc/cargo-ndk): install it from its repository, because version 4.1.2 does not support the NDK this project uses:
  ```sh
  cargo install --locked cargo-ndk --git https://github.com/bbqsrc/cargo-ndk --rev 8cffdefbc9fc29b15ef50390b73258032b26734b
  ```
- [`mold`](https://github.com/rui314/mold), the linker, and `libclang`, which generates bindings. On Ubuntu: `sudo apt install mold libclang-dev`
- To test on a headset: `adb`, [PowerShell](https://github.com/PowerShell/PowerShell) (`pwsh`), and [a modded copy of the game](https://bsmg.wiki/quest-modding.html)

### Commands

```sh
qpm2 ndk resolve -d   # once: downloads the Android NDK
qpm2 qmod zip         # release build, creates darth_maul_rust.qmod
```

Install the `.qmod` with your usual mod manager. It lists the mods this one depends on, so the mod manager can download them.

While developing:

| Command | What it does |
| --- | --- |
| `cargo check` | Checks the code on your PC, without the NDK |
| `cargo test` | Tests the rules of the settings on your PC |
| `qpm2 s dev` | Debug build, in `build/debug/arm64-v8a` |
| `qpm2 s copy` | Debug build, copies it to the headset, restarts the game and saves the device log to `log.log` until you stop it |
| `qpm2 s ndk-stack` | Turns the addresses of a native crash in `log.log` into file names and line numbers |

`qpm2 s copy` only copies this mod, so install the `.qmod` once first to get its dependencies. Both install to the `mods` folder, so the copy replaces the installed version.

Android builds also write `build/compile_commands.json`, so that [clangd](https://clangd.llvm.org/installation) can complete and check the C++ in your editor. Run `qpm2 s dev` once to create it.

## How the project is laid out

| Path | What it is for |
| --- | --- |
| `src/lib.rs` | Entry points that the mod loader calls |
| `src/config.rs` | The settings, their rules, and the config file |
| `src/scores.rs` | Turns score submission on and off |
| `src/ui.rs` | Connects the menus to the settings |
| `src/hooks/` | The hooks, one file per topic |
| `cpp/scores.cpp` | Calls MetaCore, which has only a C++ API |
| `cpp/ui/` | The menus, built with BSML, one file per menu |
| `build.rs` | Restores the QPM packages, links them and compiles `cpp/` |
| `Cargo.toml` | Rust dependencies, and the game classes the mod uses |
| `qpm2.json` | Native dependencies, NDK version, scripts and packaging |
| `mod.template.json` | Template for the `mod.json` inside the `.qmod` |
| `.cargo/config.toml` | Faster linking and compiling |
| `.github/workflows/build.yml` | Builds the `.qmod` on GitHub |

Commit both lock files, `Cargo.lock` and `qpm2.shared.json`, so that everyone builds with the same versions.

### The libraries

| Crate | What it does |
| --- | --- |
| [`quest_hook`](https://github.com/QuestPackageManager/quest-hook-rs) | The `#[hook]` macro, and safe access to IL2CPP, the runtime the game's C# code runs on |
| [`bs_cordl`](https://github.com/QuestPackageManager/bs-cordl-rust) | Generated bindings for the game's classes |
| [`scotland2_rs`](https://github.com/QuestPackageManager/scotland2_rs) | Types for the mod loader, Scotland2 |
| [`paper2_log`](https://github.com/Fernthedev/paperlog) | Sends [`log`](https://docs.rs/log) messages to Paper, the logger that Quest mods share |
| `quest_build_helper` | Helpers for `build.rs`, from the `quest_hook` repository |

`quest_hook` installs hooks with [Flamingo](https://github.com/QuestPackageManager/Flamingo), through [`flamingo_rs`](https://github.com/QuestPackageManager/flamingo_rs). C++ mods use Flamingo too, so several mods can hook the same method.

## How the mod works

### Entry points

The mod is a shared library (`crate-type = ["cdylib"]`). Scotland2 finds its functions by name, so each is `extern "C"` and `#[unsafe(no_mangle)]`. This mod has two, in `src/lib.rs`, and the loader calls one after the other once Unity is ready:

1. **`setup`** gives the loader the mod's id and version. It also starts logging, and logs panics with a backtrace. Do not use the game's classes yet.
2. **`late_load`** loads the config, installs the hooks, sets score submission and adds the menus.

This is a *late mod*, listed under `lateModFiles` in `mod.template.json`, which suits most mods. If yours must run before Unity starts, list it under `modFiles` instead. It is then loaded when the app starts, and can also have a `load` function. In that case, change `mods` to `early_mods` in `scripts/copy.ps1`, or the game loads both copies.

### Hooks

A hook runs your function in place of one of the game's methods. The guide explains [the idea][wiki-hooks]. This one hides the effect of clashing sabers in some play styles:

```rust
#[allow(non_snake_case)]
#[hook(SaberClashEffect::LateUpdate)]
fn SaberClashEffect_LateUpdate(this: &mut SaberClashEffect) {
    let config = CONFIG.lock().unwrap();

    if config.unicorn_mode || config.one_saber {
        return;
    }
    SaberClashEffect_LateUpdate.original(this);
}
```

- **The target** is the method's path in `bs_cordl`. If the parameters or return type don't match, the mod does not compile.
- **`this`** is the object the method was called on. Leave it out for static methods, as in `NoteBasicCutInfoHelper_GetBasicCutInfo`.
- **`original`** runs the game's method, and the hooks of other mods on it. Call it unless you mean to replace the method.
- **When you call it matters.** `PlayerTransforms_Update` moves the hands first, because the original reads their positions. `NoteBasicCutInfoHelper_GetBasicCutInfo` calls it first, because it changes the result.

Hooks do nothing until you call `install()`. Each file in `src/hooks/` has an `install_hooks` function for its own hooks, and `src/hooks/mod.rs` calls them all.

### Game objects

`Gc<T>` is a reference to a C# object:

- **It can be null.** Check with `is_null()` where the game allows null, as `move_hands` does. Using a null `Gc` panics.
- **It does not keep the object alive.** Use it during the hook, but don't store it. To keep an object for later, store a `SafePtr<T>`. The guide explains [why][wiki-gc].
- **Unity can destroy it.** A `SafePtr` keeps the C# side of a Unity object, not the object in the scene. Check `is_awake()` before you use one you stored.

Generated methods return a `Result`, because C# methods can throw. C# fields are plain struct fields, such as `this._leftHandTransform`.

### Panics

A panic in a hook closes the game. This mod uses `unwrap` and `expect` for calls that should never fail, which keeps the example short. In your own mod, prefer to log the error and call `original` where you can:

```rust
let Ok(color) = note_data.get_colorType() else {
    error!("could not read the note's colour");
    return handle_note.original(this, note_data);
};
```

### Config

`src/config.rs` turns a struct into JSON with Serde. The file is on the headset at:

```
/sdcard/ModData/com.beatgames.beatsaber/Configs/darth_maul.json
```

The mod creates it with the default values. It reads the file again when the game refreshes the gameplay setup panel, next to the song list, so you can edit it without restarting the game. If the file can't be read, the mod logs an error and keeps its current settings.

Hooks share the config through `CONFIG`, a `Mutex`. Don't lock it twice in the same call, including through a function you call, or the game freezes.

### Score submission

Some settings make the game easier or change the map, so they must not count on the leaderboards. `Config::disables_scores` decides which, and `src/scores.rs` tells [MetaCore](https://github.com/Metalit/MetaCoreBS), which lets several mods turn score submission off without getting in each other's way. The mod does this when it loads and whenever the config changes.

This is always built, even without the menus. If your mod gives players an advantage, do the same.

### Menus

BSML is a C++ library, so [its menus][wiki-bsml] are written in C++, in `cpp/ui/`. `GameplaySetupTab.cpp` and `SettingsMenu.cpp` each hold one menu, and `Menu.cpp` has what they share. They hold no settings of their own:

1. The player changes a setting, and C++ calls an `extern "C"` function in `src/ui.rs`.
2. Rust applies the rules, saves the file and updates score submission.
3. C++ reads the settings again, because one can change another. Unicorn Mode turns on Single Colour, for example.

Many C++ mods have a flow coordinator and view controllers, each in its own file. A flow coordinator moves between several screens. These menus have one screen each, so BSML's callbacks are enough. For a menu with more screens, add those classes to `cpp/ui/` with [`custom-types`][wiki-custom-types].

`build.rs` lists the C++ files, and compiles them with the include paths and flags of the QPM packages. To build without the menus, turn off the `ui` feature with `--no-default-features`.

### Logging

Use the `log` macros: `debug!`, `info!`, `warn!`, `error!`. To see the logs:

- Live: `adb logcat -s DarthMaul`
- On the headset: `/sdcard/ModData/com.beatgames.beatsaber/logs2/`

The name and the lowest level to log are set in `setup`, in `src/lib.rs`.

## Add a hook

1. **Find the method.** To see what the game's code does, [decompile the PC version][wiki-decompiling]. Then find the class in the [`bs_cordl` source](https://github.com/QuestPackageManager/bs-cordl-rust/tree/master/src): a file such as `src/GlobalNamespace/ColorManager_mod.rs` lists its fields and methods. Classes without a C# namespace are in `GlobalNamespace`.
2. **Enable the class** in the `bs_cordl` features in `Cargo.toml`. The feature is the full C# name with `+` between the parts, such as `"ColorManager"` or `"UnityEngine+Transform"`.
3. **Write the hook** with the same parameters, in the same order.
4. **Install it** in the file's `install_hooks`. For a new file, also add it to `src/hooks/mod.rs`.
5. **Run `cargo check`**, then test it in the game. The guide has a [checklist][wiki-testing].

Overloads have a suffix in Rust, because Rust has no overloading. Give the C# name separately:

```rust
#[hook(ColorManager::ColorForType_ColorType1, method = "ColorForType")]
```

The [`#[hook]` documentation](https://github.com/QuestPackageManager/quest-hook-rs/blob/master/proc_macros/src/lib.rs) covers the other options, such as running before or after another mod's hook.

## Start your own mod

Copy this repository, then replace its names:

| File | What to change |
| --- | --- |
| `Cargo.toml` | `name` and `version`. The mod uses them as its id and version, and its library is called `lib<name>.so` |
| `qpm2.json` | `id` and `qmod.id`, the same as `name` in `Cargo.toml`. Also `version`, `workspace.outBinaries` and `qmod.output` |
| `mod.template.json` | `name`, `author`, `description` and the library in `lateModFiles` |
| `src/lib.rs` | The log name |
| `src/config.rs` | `CONFIG_NAME` |
| `scripts/copy.ps1` | The library's file name, twice |
| `.github/workflows/build.yml` | `qmodName` and the library's file name |

Then:

1. Delete the hooks and config you don't need, and their `bs_cordl` features.
2. If you don't need menus, delete `cpp/ui/`, `src/ui.rs` and the `ui` feature. If your mod never affects scores, delete `cpp/scores.cpp` and `src/scores.rs` too, and `build_cpp` in `build.rs` once no C++ is left.
3. Remove unused packages from `qpm2.json`: `bsml` and `custom-types` are for the menus, `metacore-bs` for score submission. Players must otherwise install them for nothing.
4. Run `qpm2 restore`, then `qpm2 qmod zip`.

`"qmod"` in `qpm2.json` says whether players need a package: `required`, `optional` or `none`. Packages you only need to build go in `devDependencies`.

## Update to a new game version

1. In `qpm2.json`, raise `bs-cordl` to the version for the new game, and the other packages to versions that support it. The game version in the `.qmod` comes from `bs-cordl`.
2. In `Cargo.toml`, change the `bs_cordl` tag to match. The first two digits after `v` are the game's minor version: `v4700.4.0` is for 1.47.
3. Run `qpm2 restore`, then `cargo check`, and fix what no longer compiles. Classes and methods that moved or changed show up here.
4. **Test in the game.** The compiler can't tell when a method keeps its signature but behaves differently.

If the game's Unity version changed too, `quest_hook` may need another `il2cpp_v…` feature. `bs_cordl` and `quest_hook` must use the same one, and the same `quest-hook-rs` URL, or Cargo builds two copies of the IL2CPP types that don't work together.

## Troubleshooting

| Problem | Try |
| --- | --- |
| A class is missing from `bs_cordl` | Enable its feature in `Cargo.toml` |
| `NDK path … does not exist` | `qpm2 ndk resolve -d` |
| `qpm2` is not found | Put it in your `PATH`, or set `QPM2_PATH` to the executable |
| The mod does not load | Look for its library in `adb logcat`, and check that its dependencies are installed |
| The game closes when it starts or during a level | Search the log for `panicked at`. If there is nothing, it is a native crash: use `qpm2 s ndk-stack`, and see [Crashes][wiki-crashes] in the guide |

To speed up builds, see the Rust Performance Book on the [Cranelift backend](https://nnethercote.github.io/perf-book/build-configuration.html#cranelift-codegen-back-end) and the [parallel front end](https://nnethercote.github.io/perf-book/build-configuration.html#experimental-parallel-front-end). This project already uses both, with Cranelift only for debug builds.

## Going further

- **Async code or Zenject:** use [`lapiz_rs`](https://github.com/bsq-ports/lapiz_rs). It runs async Rust on Unity's main thread, and its affinity hooks exist only as long as a Zenject container. This mod needs neither.
- **Working with other mods:** the guide describes [mod APIs][wiki-apis]. In Rust, export `extern "C"` functions, as `src/ui.rs` does for the menus.
- **A larger mod:** [SongCore](https://github.com/raineaeternal/Quest-SongCore) is moving to Rust, with `lapiz_rs` and a C++ interface.

## Credits

- Pink, for the original [QuestDarthMaul](https://github.com/ModdingPink/QuestDarthMaul)
- Based on the [pink_cute_rust](https://github.com/Fernthedev/pink_cute_rust/) template

## License

[MIT](LICENSE)

<!-- The guide is moving to https://bsmg.wiki/modding/quest/. Once these pages are there,
     replace https://metalit.github.io/bsmg-wiki with https://bsmg.wiki below. -->
[wiki-intro]: https://metalit.github.io/bsmg-wiki/modding/quest/intro.html
[wiki-game]: https://metalit.github.io/bsmg-wiki/modding/quest/game-interaction.html
[wiki-hooks]: https://metalit.github.io/bsmg-wiki/modding/quest/game-interaction.html#hooking
[wiki-wrappers]: https://metalit.github.io/bsmg-wiki/modding/quest/game-interaction.html#wrapper-types
[wiki-gc]: https://metalit.github.io/bsmg-wiki/modding/quest/il2cpp.html#the-garbage-collector
[wiki-safeptr]: https://metalit.github.io/bsmg-wiki/modding/quest/il2cpp.html#safeptr-types
[wiki-logs]: https://metalit.github.io/bsmg-wiki/modding/quest/testing.html#logs
[wiki-testing]: https://metalit.github.io/bsmg-wiki/modding/quest/testing.html#checklist
[wiki-crashes]: https://metalit.github.io/bsmg-wiki/modding/quest/testing.html#crashes
[wiki-configs]: https://metalit.github.io/bsmg-wiki/modding/quest/configs-ui.html
[wiki-bsml]: https://metalit.github.io/bsmg-wiki/modding/quest/bsml-ui.html
[wiki-decompiling]: https://metalit.github.io/bsmg-wiki/modding/quest/decompiling.html
[wiki-apis]: https://metalit.github.io/bsmg-wiki/modding/quest/mod-apis.html
[wiki-custom-types]: https://metalit.github.io/bsmg-wiki/modding/quest/custom-types.html
