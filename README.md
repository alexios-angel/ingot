# Ingot

LLVM's core remade in pure Rust, with Python on top: read, build, change, check and run LLVM IR
without installing LLVM. Ingot follows **LLVM 23.1.4**.

An ingot is metal cast into a standard shape, ready to be made into anything, which is what LLVM IR
is for code.

Work on it has just begun. The [design](docs/design.md) says what it will be, and
[coverage](docs/coverage.md) which of LLVM's own tests it aims at. Ingot doesn't replace LLVM: it
has no backends, and Clang, LLD and LLDB are no part of it.

## Work on it

You need [uv](https://docs.astral.sh/uv/), [Rust](https://rustup.rs) and
[pre-commit](https://pre-commit.com). Then:

```sh
pre-commit install
./check
```

[Apache-2.0 with LLVM exceptions](LICENSE)
