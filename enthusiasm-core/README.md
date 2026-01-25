# EnthusiASM Core

[![license-mit](https://img.shields.io/crates/l/enthusiasm-core.svg)](https://opensource.org/licenses/MIT)
[![repo-stars](https://img.shields.io/github/stars/veeso/enthusiasm?style=flat)](https://github.com/veeso/enthusiasm/stargazers)
[![downloads](https://img.shields.io/crates/d/enthusiasm-core.svg)](https://crates.io/crates/enthusiasm-core)
[![latest-version](https://img.shields.io/crates/v/enthusiasm-core.svg)](https://crates.io/crates/enthusiasm-core)
[![ko-fi](https://img.shields.io/badge/donate-ko--fi-red)](https://ko-fi.com/veeso)
[![conventional-commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-%23FE5196?logo=conventionalcommits&logoColor=white)](https://conventionalcommits.org)

## Introduction

This library provides the core functionality for the EnthusiASM assembler and CPU emulator.

It exposes just the traits and types necessary for building assemblers and emulators, without any
command-line interface or user interaction components.

This allows the EnthusiASM project to easily provide different emulators for any architecture.

The purpose of this crate is to be a foundational building block for more specialized assemblers and emulators.

## Implementing New Architectures

Implementing a new architecture involves creating modules that define the specific instructions, registers,
the memory model, the assembly parser, and the CPU behavior for that architecture.

In this example I won't of course provide a full implementation, but the general steps would be:

1. Define the CPU **Registers** and their behavior.
2. Define the instruction set for the architecture.
3. Create a **Memory** model that represents the architecture's memory layout.
4. Implement the **CPU** logic to fetch, decode, and execute instructions.
5. Implement an **InstructionParser** that can read assembly lines and convert them into tokens
   that can be assembled.
6. Define an **Assembler** for the parsed tokens to assemble them into machine code. (e.g.
   I/R/J formats on MIPS).

You can find a complete guide and example
on [the EnthusiASM GitHub documentation](https://veeso.github.io/enthusiasm/docs/new-arch.html).

## Executing Assembly Code

Once the architecture is implemented, you can use the core library to assemble and execute assembly code.

The steps to follow are:

1. Parse the assembly code using the architecture-specific **Parser**.
2. Assemble the parsed instructions into machine code using the architecture-specific **Assembler**.
3. Set up the cpu and memory for the architecture.
4. Load the assembled machine code into memory using the `load_program` function.
5. Execute the program using the CPU's `step` function.

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.
