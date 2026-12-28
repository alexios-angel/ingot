# Ingot

LLVM's core remade in pure Rust, with Python on top: made to read, build, change, check and run
LLVM IR without installing LLVM. Ingot follows **LLVM 23.1.4**.

> [!NOTE]
> Work on it has just begun, and it can't read or run LLVM IR yet.

An ingot is metal cast into a standard shape, ready to be made into anything, which is what LLVM IR
is for code.

## Where it stands

| Part | State |
|---|---|
| Tables of LLVM's instructions, attributes and 16,423 intrinsics, [written from its own sources](crates/ingot-tables) | done |
| The IR, its text both ways, the verifier, the Rust and Python APIs | in work |
| An interpreter, and a checker that proves that a change to a program is right | planned |
| A pass manager, the analyses and the first passes, from mem2reg to simplifycfg | planned |

The [design](docs/design.md) says what each part will be, and [coverage](docs/coverage.md) which of
LLVM's own tests it aims at. Ingot doesn't replace LLVM: it has no backends, and Clang, LLD and
LLDB are no part of it.

## Work on it

You need [uv](https://docs.astral.sh/uv/), [Rust](https://rustup.rs) and
[pre-commit](https://pre-commit.com). [Forklift](https://github.com/alexios-angel/forklift), MLIR in
Rust, is a submodule. Then:

```sh
git clone --recurse-submodules https://github.com/alexios-angel/ingot
cd ingot
pre-commit install
./check
```

[Apache-2.0 with LLVM exceptions](LICENSE)
