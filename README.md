# EnthusiASM

[![license-mit](https://img.shields.io/crates/l/enthusiasm-core.svg)](https://opensource.org/licenses/MIT)
[![repo-stars](https://img.shields.io/github/stars/veeso/enthusiasm?style=flat)](https://github.com/veeso/enthusiasm/stargazers)
[![downloads](https://img.shields.io/crates/d/enthusiasm-core.svg)](https://crates.io/crates/enthusiasm-core)
[![latest-version](https://img.shields.io/crates/v/enthusiasm-core.svg)](https://crates.io/crates/enthusiasm-core)
[![ko-fi](https://img.shields.io/badge/donate-ko--fi-red)](https://ko-fi.com/veeso)
[![conventional-commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-%23FE5196?logo=conventionalcommits&logoColor=white)](https://conventionalcommits.org)

[![build-test](https://github.com/veeso/enthusiasm/actions/workflows/cargo.yml/badge.svg)](https://github.com/veeso/enthusiasm/actions/workflows/cargo.yml)
[![Coverage Status](https://coveralls.io/repos/github/veeso/enthusiasm/badge.svg?branch=main)](https://coveralls.io/github/veeso/enthusiasm?branch=main)

## Introduction

EnthusiASM is a Rust-based framework for exploring CPU architectures and assembly language through a clear, observable,
and interactive execution model.

At its core, EnthusiASM provides a modular, multi-architecture assembly emulator designed as a reusable library. CPU
architectures are implemented as independent components, making it possible to experiment with different instruction
sets, execution models, and design choices without changing the surrounding tooling.

On top of the core library, EnthusiASM offers a terminal-based visual interface (**TUI**) that allows users to write and
execute assembly code, step through instructions, and inspect registers and memory in real time.

EnthusiASM is not a high-performance emulator, nor a full system simulator. Its primary goal is educational clarity:
making CPU behavior explicit, debuggable, and easy to reason about, both for learning low-level programming and for
experimenting with CPU and ISA design.

## Crates

The project is organized into several crates in order to make the core functionality reusable and extensible, to allow
user to implement custom frontends, and to decide which architectures to include.

- `enthusiasm-core`: The core library providing the assembly emulation framework, CPU abstractions, memory models, and
  instruction decoding/execution logic.

  [![downloads](https://img.shields.io/crates/d/enthusiasm-core.svg)](https://crates.io/crates/enthusiasm-core)
  [![latest-version](https://img.shields.io/crates/v/enthusiasm-core.svg)](https://crates.io/crates/enthusiasm-core)

- `enthusiasm-mips32`: An implementation of the MIPS32 architecture for the emulator, including instruction decoding and
  execution.

  [![downloads](https://img.shields.io/crates/d/enthusiasm-mips32.svg)](https://crates.io/crates/enthusiasm-mips32)
  [![latest-version](https://img.shields.io/crates/v/enthusiasm-mips32.svg)](https://crates.io/crates/enthusiasm-mips32)

- `enthusiasm-tui`: A terminal-based user interface based on [ratatui](https://github.com/ratatui/ratatui) for
  interacting with the emulator, writing assembly code, stepping through code, inspecting CPU state, and visualizing
  memory.

  [![downloads](https://img.shields.io/crates/d/enthusiasm-tui.svg)](https://crates.io/crates/enthusiasm-tui)
  [![latest-version](https://img.shields.io/crates/v/enthusiasm-tui.svg)](https://crates.io/crates/enthusiasm-tui)

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
