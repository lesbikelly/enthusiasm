# EnthusiASM

[![license-mit](https://img.shields.io/badge/license-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![repo-stars](https://img.shields.io/github/stars/lesbikelly/enthusiasm?style=flat)](https://github.com/lesbikelly/enthusiasm/stargazers)
[![conventional-commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-%23FE5196?logo=conventionalcommits&logoColor=white)](https://conventionalcommits.org)

[![build-test](https://github.com/lesbikelly/enthusiasm/actions/workflows/cargo.yml/badge.svg)](https://github.com/lesbikelly/enthusiasm/actions/workflows/cargo.yml)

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
- `enthusiasm-mips32`: An implementation of the MIPS32 architecture for the emulator, including instruction decoding and
  execution.
- `enthusiasm-tui`: A terminal-based user interface based on [ratatui](https://github.com/ratatui/ratatui) for
  interacting with the emulator, writing assembly code, stepping through code, inspecting CPU state, and visualizing
  memory.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
