# TinySweeper

A 7 KiB Minesweeper for 64-bit Windows. One portable executable, written in Rust with the native Windows API. No installer, external assets or third-party crates.

## Play

Download **[TinySweeper.exe](https://github.com/Luka-Beradze/TinySweeper/releases/latest/download/TinySweeper.exe)** and run it on Windows 10 or 11 (x64). The executable is unsigned. The source archives are for building the game yourself.

Clear the 71 safe squares on a 9 × 9 board. The first click and its neighbors are always safe. A number counts mines in the surrounding eight squares.

| Action | Control |
| --- | --- |
| Reveal a square | Left-click |
| Place or remove a flag | Right-click |
| Reveal unflagged neighbors when the flag count matches | Left-click a revealed number |
| Restart | F2 or New game |

The counter shows how many of your 10 flags remain. Incorrect flags can lead to a mine when opening neighboring squares.

## Build from source

Install stable Rust for x86_64-pc-windows-msvc with [rustup](https://rustup.rs/) and the Visual Studio Build Tools with Desktop development with C++ and the Windows SDK. In PowerShell, from the project folder, run

    cargo test
    cargo rustc --release -- -C linker=rust-lld.exe

The result is in target/release/TinySweeper.exe. The 7,168-byte build used Rust 1.100.1. Size can vary with the toolchain. A regular cargo build --release also works with the MSVC linker.

## How it stays small

The release build skips the Rust standard library and C runtime. Windows handles the window, text and drawing. Each square uses one byte for its count and state. The app waits for window messages between clicks.

The board logic and tests live in game.rs. The native interface in main.rs targets 64-bit Windows only.

