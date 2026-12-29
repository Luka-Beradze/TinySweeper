# TinySweeper

A small native Minesweeper written in Rust for Windows and Linux x86-64. No third-party Rust crates, bundled fonts or game engine.

## [Download the latest release](https://github.com/Luka-Beradze/TinySweeper/releases/latest)

| Platform | Download | Requirements |
| --- | --- | --- |
| Windows 10 or 11 | [TinySweeper.exe](https://github.com/Luka-Beradze/TinySweeper/releases/latest/download/TinySweeper.exe) | Run directly. The executable is unsigned. |
| Linux | [TinySweeper-linux-x86_64.tar.gz](https://github.com/Luka-Beradze/TinySweeper/releases/latest/download/TinySweeper-linux-x86_64.tar.gz) | glibc 2.35 or newer, libX11 and X11 or XWayland |

On Linux, open a terminal in the download folder and run

    tar -xzf TinySweeper-linux-x86_64.tar.gz
    ./TinySweeper

The archive preserves the executable bit. Debian and Ubuntu supply libX11 in the libx11-6 package.

## Play

Clear the 71 safe squares on a 9 × 9 board. The first click and its neighbors are always safe. A number counts mines in the surrounding eight squares.

| Action | Control |
| --- | --- |
| Reveal a square | Left-click |
| Place or remove a flag | Right-click |
| Reveal unflagged neighbors when the flag count matches | Left-click a revealed number |
| Restart | F2 or New game |

The counter shows how many of your 10 flags remain. Incorrect flags can lead to a mine when opening neighboring squares.

## Build from source

Install stable Rust with [rustup](https://rustup.rs/). Run cargo test to check the game rules.

**Windows x64** requires the MSVC toolchain, Visual Studio Build Tools with Desktop development with C++ and the Windows SDK.

    cargo rustc --release -- -C linker=rust-lld.exe

**Linux x86-64** requires a C linker and the X11 development headers and libraries. On Ubuntu or Debian run

    sudo apt install build-essential libx11-dev
    cargo build --release

Look in target/release for the executable.

## Size and memory

The Windows 1.1 build is 7,680 bytes with its embedded icon. The executable size depends on the linker and toolchain. Release builds skip the Rust standard library. The board uses one byte per square, plus three bytes for game state. The operating system allocates additional memory for the process, stack, graphics, fonts and window. Some memory pages are shared with other processes.

The game rules and tests live in game.rs. The Win32 interface in main.rs and X11 interface in linux.rs use the same pixel art from icon.rs. Both wait for window events between moves.
