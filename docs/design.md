# Ingot: design

Follows **LLVM 23.1.4**, the release that Forklift follows. Licence: Apache-2.0 WITH LLVM-exception.

## Should this exist?

Yes, for four things together that no project has: function passes that run at the same time
without locks, one set of Python objects for building and reading IR, a checker that says whether
a change was right, and running the code, all without LLVM. As "LLVM IR in Rust" alone it would
not be worth starting, because llvmkit already covers much of that.

| Project | What it is | What we do with it |
|---|---|---|
| llvmkit | Pure Rust, LLVM 22.1.4, 343,000 lines. Text, verifier, known bits, alias analysis, MemorySSA, mem2reg and more | **Port parts.** Its store is `RefCell`s, a `Module` can't be shared between threads, its type parameters spread into the caller's code, and it has a build script. No bitcode, Python, interpreter or checker |
| LLVM-in-Rust | Pure Rust, 75,000 lines | Ideas only: Apache-2.0 without LLVM's exception, its own binary format, trusted input only |
| llvm-bitcode-rs | A reader of bitcode's outer format, MIT | Borrow in stage 5 |
| inkwell, llvm-ir, llvmlite | Bindings to the C++ LLVM | llvmlite's names and tests |
| Alive2 | Checks LLVM's passes, C++, MIT | Its method and its tests |
| Cranelift 0.139 | Machine code from Rust, Apache-2.0 WITH LLVM-exception | Use as it is |

llvmkit was read, not built or run. Its own documents say that 432 of 500 Assembler files are
ported; that is unchecked here.

**Write the core fresh, and port finished parts from llvmkit and LLVM into it.** A fork is allowed,
but what would have to change, the store and the types around it, is what everything else in
llvmkit stands on. The other choice is to help llvmkit instead. That is less work, and gives up the
four things above, or asks its author to rewrite the core for them.

### The size of it

LLVM's own C++ for what stages 3 and 4 name: InstCombine 55,000 lines, value tracking 11,000,
scalar evolution 16,500, instsimplify 8,000, and a good part of 100,000 in Scalar, 76,000 in Utils
and 68,000 in IPO. So stage 4 will not match LLVM's text on every file. The table says how far it
gets, and the checker says whether the rest is at least right.

## What comes first

Correct, then the four things below. Each has a number, and a command that fails when it is missed.

| | Measured by | The aim |
|---|---|---|
| Easy to maintain | `tests/score.py`, 100 points | at least 90 after each stage, and no part below half of its points |
| Easy to extend | seven tasks, done by somebody new to the code | all seven, within the number of files allowed |
| Hard to use wrongly | twelve tasks, done with only the public documentation | at least ten right at the first try, and no wrong result without an error |
| Very fast | `./bench`, beside the real `opt` and llvmlite | the table under Speed |

## Storage, from the trial

SQLite 3.50.4 compiled by clang without optimisation: 2,547 functions, 267,677 instructions. The
same mem2reg on both stores, four runs. Other sessions were busy, so the times spread; memory is
exact.

| | A: made for LLVM IR | B: Forklift's `forklift-ir` |
|---|---|---|
| memory per instruction | **78 bytes** (86 allocated) | 123 bytes (181 allocated) |
| rows for the same module | **267,677** | 298,578, because constants are operations too |
| build | **12-23 ms** | 65-113 ms |
| walk all operands | **4-5 ms** | 10-15 ms |
| mem2reg, 1 thread | **34-66 ms** | 47-83 ms |
| mem2reg, 8 threads | **9-15 ms** | 10-20 ms |

**A.** The two passes have the same shape, and `match` is checked in both. But B needs extra code
to pass values through jumps, for operand groups and for attributes, and its printer has to turn
all of that back into LLVM's form. MLIR's store pays for regions and open dialects, which LLVM IR
doesn't have.

Is the trial's pass right? Repeated until nothing changes, it leaves the same 950 variables and
8,269 phis as `opt`. `opt` accepts its output. SQLite compiled from that output gives the same
answers as a stock SQLite on a test script.

Next to the real `opt` on this file: reading 1.2-2.1 s, mem2reg 0.13-0.16 s, printing 0.17 s,
verifying 0.06 s, 125 MB at the peak. This is no claim that Ingot is faster: the trial skips debug
info and most of the language. It is what we have to beat.

## The IR

- **A module** has tables for types, constants, attributes and metadata, each stored once and
  compared by id, and a list of functions, variables, aliases and ifuncs.
- **A function's body** is one arena: rows for instructions, blocks and arguments, and one list of
  uses. An id is a number of 32 bits. A `Value` is an id with a tag: instruction, argument, block,
  or something shared, which is a constant or a global.
- **An instruction** is a row: its kind, type, place, operands, first use, and links to the next
  and the one before. The kind is an enum, so a `match` is checked. `inst.kind()` gives a view with
  named parts, such as `Inst::Call(call)`.
- **Uses of shared values** are listed in each function, for that function. "All users of `@f`"
  asks each function. Passes over whole modules build an index first.
- **Working on functions at the same time.** The shared tables can only be read then. A new constant
  or type goes into a small table of the function. When all are done, these are added to the module
  in the order of the functions, and the function's ids are changed to match. So there are no locks,
  and the result doesn't depend on which thread was first.
- **Debug records** (`#dbg_value` and so on) hang on the instruction that follows them, as in LLVM.
  They don't count as uses, so they can't change what a pass does.
- **Metadata** nodes can point at each other in circles. Those that LLVM calls `distinct` are
  compared by who they are, the others by what they hold.
- **Unknown intrinsics** are calls whose name we don't know. They answer "may do anything".
- **Names** are kept beside the arena, so a pass that doesn't need them doesn't pay for them.

### Declarations

Nothing is typed twice, and all that a tool writes is committed.

- **Instructions** are declared in `instructions.toml`, the way MLIR declares its operations, and
  Forklift's loader reads it. Each has its operands, flags, jumps, traits and what it does to
  memory. `ingot-tables` turns that into the Rust view, the Python class, its type stub and its
  documentation. Tried: eleven instructions, `phi`, `switch` and `call` among them, load without a
  change to Forklift.
- **Intrinsics and attributes** come from the JSON of `llvm-tblgen`, smaller tables from the .def
  files. Tried: 16,423 intrinsics in 24.7 MB of JSON after 5 s, 534 of them not tied to a target;
  114 attributes with 30 rules about which fit together. Target intrinsics go in as a packed table,
  not as an enum, to keep the build short.

### Rewrite rules

A rule is written once, in Rust, with the macro `rules!`:

```rust
rules! {
    /// Adding a number to its complement sets every bit.
    add_not(x) { add(x, xor(x, -1)) => -1 }

    /// Two shifts are one, if the sum is still a shift.
    shl_shl(x, C1, C2) {
        shl(shl(x, C1), C2) if ult(add(C1, C2), width) => shl(x, add(C1, C2))
    }
}
```

It becomes the code that matches, and a constant that describes the rule. The documentation and the
question for Zorn are made from that constant, so they can't differ from the code. It is a plain
`macro_rules!`, which adds no crate. Tried: these two rules compile and match what they should and
nothing else. Zorn proved both, the first at 32 bits and the second at 16, from questions written
by hand. Rules with loops or analyses stay ordinary functions, and only the checker's runs on random
programs cover those.

Zorn proves a rule for each width from 1 to 16, 32 and 64. That isn't a proof for every width, and
the documentation says so.

## Crates

Each may use those named beside it, what these use, and nothing else of ours. A test checks this. "F" stands for
crates of Forklift, which have a section of their own below.

| Crate | What | Uses | Stage |
|---|---|---|---|
| `ingot-core` | The IR, its builder, the generated tables | F: `forklift-ir` | 1 |
| `ingot-text` | Reads and prints `.ll` | core | 1 |
| `ingot-analysis` | Dominators first, then all other analyses, and constant folding | core | 1 |
| `ingot-verify` | The verifier | core, analysis | 1 |
| `ingot-interp` | The interpreter | core | 2 |
| `ingot-check` | Questions in SMT-LIB 2, and Zorn | core, analysis | 2 |
| `ingot-pass` | The pass manager, the pipeline text, `rules!` | core, analysis, verify | 3 |
| `ingot-scalar` | Passes inside one function | pass | 3 |
| `ingot-combine` | instsimplify and instcombine, mostly rules | pass | 3 |
| `ingot-loops`, `ingot-ipo` | Loop passes; passes over modules | pass, scalar, combine | 4 |
| `ingot-bitcode`, `ingot-link` | Bitcode; linking | core | 5 |
| `ingot-reduce` | Makes a failing file smaller | pass, text | 5 |
| `ingot-native` | Cranelift. The only `unsafe` outside Python | core | 5 |
| `ingot-mlir` | Turns MLIR's `llvm` dialect into a module, and back | core, F: the dialects | once Forklift has it |
| `ingot` | The one crate that users name | all of the above | 1 |
| `ingot-tools` | The command `ingot` | ingot | 1 |
| `ingot-python` | The Python package | ingot | 1 |
| `ingot-tables` | Writes the generated tables. Only for us | F: `forklift-ir` | 1 |

`ingot` has three features that are off at first, because they make builds long: `check` brings in
Zorn, `mlir` Forklift's dialects and `native` Cranelift. The command and the Python package have
all.

From outside: `rustc-hash`, `smallvec`, `logos`, `clap`, `rayon`, and through Forklift
`rustc_apfloat` and `num-bigint`.
The pipeline text and patterns use `chumsky`. The reader of `.ll` doesn't: it is a hand-written
parser over tokens from `logos`, because the language needs to know types while reading, and reading
is the slowest step on large files.

## Rust

This is the aim:

```rust
use ingot::{Inst, Module};

let mut module = Module::from_file("prog.ll")?;
for function in module.functions() {
    for inst in function.instructions() {
        if let Inst::Call(call) = inst.kind() {
            println!("{} calls {}", function.name(), call.callee());
        }
    }
}
module.run("mem2reg,instcombine,simplifycfg")?;
module.verify()?;
println!("{module}");
```

Under it:

```rust
use ingot::{Module, Type, Predicate};

let mut module = Module::new("demo");
let i32 = module.types().int(32);
let max = module.add_function("max", i32, &[i32, i32]);

let mut f = module.edit(max);           // borrows the module until `f` is dropped
let entry = f.add_block("entry");
let (a, b) = (f.arg(0), f.arg(1));
let mut build = f.at_end(entry);
let more = build.icmp(Predicate::Sgt, a, b, "more");
let result = build.select(more, a, b, "result");
build.ret(result);

assert_eq!(module.call("max", &[2.into(), 3.into()])?, 3.into());
```

- Ids (`Value`, `Type`, `Function`) are `Copy` and have no lifetime, so they can be kept anywhere.
  Views such as `inst.kind()` borrow the module for as long as one looks at them.
- `Module` is `Send` and `Sync`. `text.parse::<Module>()`, `Module::from_file` and `println!` work.
- `module.call` uses the interpreter, so it needs no `unsafe`. Native code has its own call, which
  is `unsafe`.
- Each crate has its error type. An error in a file shows file, line, column and the line.

## Hard to use wrongly

Whoever writes code with Ingot, a person or a language model, will guess names, mix things up and
forget steps. A mistake should not compile. If it does, it should stop at the line where it was made
and say what to do. It must never give a wrong result silently.

| Mistake | What happens |
|---|---|
| A block given where a value belongs | Doesn't compile: each kind of id has its own type |
| A kind of instruction forgotten in a `match` | Doesn't compile, unless the code has a `_` |
| A value of another function | Stops at the caller's line, naming both functions |
| An instruction that was removed | Stops, and says what it was |
| `add` of an `i32` and an `i64` | Stops at the caller's line, with both types, and names `zext`, `sext` and `trunc` |
| A block without an end, a phi without a predecessor | `verify` names the block and the missing part |
| A pass name with a typing error | An error with the nearest name: "no pass `mem2rag`, did you mean `mem2reg`?" |
| Broken IR given to a pass | `run` verifies before and after, as `opt` does. It can be turned off |
| A pass says that it kept the dominators, and didn't | In tests every analysis that a pass claims to keep is computed again and compared |

- **Two kinds of error.** What comes from outside, such as files, pass names and arguments, gives a
  `Result`. A mistake in the calling code panics with the caller's line, as an index out of range
  does in Rust. In Python both are exceptions.
- **How a value of another function is noticed.** A handle is 8 bytes: the id, and the number of its
  function. The arena still stores 4. A value from another *module* with the same function number
  gets through in Rust; Python notices it too. Stage 1 measures the cost. If it is over 5% of a walk
  over all operands, the check moves to debug builds.
- **One way to do each thing**, with LLVM's word for it, the same in Rust and Python. No `bool`
  arguments: `Volatile::Yes`, or a named argument in Python.
- **One page to read.** `docs/cookbook.md` has a short example for each common task, in Rust and in
  Python side by side, and all of them run as tests. It is short enough for a model to read whole.
- **The test.** `tests/use/` has twelve tasks, such as "count the loads in each loop" and "add a
  function that calls `printf`". A new agent, a small model, gets the documentation and a task, and
  not the source. What it wrote is kept and runs again as a test. Each mistake it made is answered
  by a better name, type, message or example, not by a longer warning.

## Python

llvmlite's names, for one set of objects:

```python
from ingot import ir

module = ir.Module(name="demo")
i32 = ir.IntType(32)
function = ir.Function(module, ir.FunctionType(i32, [i32, i32]), name="add")
builder = ir.IRBuilder(function.append_basic_block("entry"))
builder.ret(builder.add(*function.args))

module.call("add", 2, 3)  # 5
function.dominators().dominates(a, b)  # also loops(), known_bits(value), alias(a, b)
function.instructions(opcode="load")  # a bulk call: one list, no loop in Python
```

- **Handles.** An object says which module, and which id. It is made when Python first touches the
  thing, and it is always the same one, so `is` works. Using one that was removed raises
  `ingot.RemovedError`, with what it was. Ids of removed things aren't used again while a handle can
  still see them. Forklift's handles work like this, and their code is the start of ours.
- **Changing while walking.** A walk over a block visits the instructions that were there when it
  started, in order. Those that were removed since are left out, and those that were added aren't
  visited. The same goes for blocks, functions and uses.
- **Types without a module.** In llvmlite `ir.IntType(32)` belongs to nothing. So Python's types and
  constants are small values of their own, stored in a module when they are first used there.
- **Threads.** Long calls release the GIL. A module that another thread is working on raises an
  error. Ctrl-C stops a pass between functions, and leaves a module that is valid.
- **llvmlite's own tests**, unchanged, run with `ingot` in its place: `test_ir` 157, `test_binding`
  177, `test_valuerepr` 5. Its 19 tests of Numba's reference counting are not covered. Tests that
  want machine code for a named target aren't covered either.
- **Like Python.** Properties and not getters; `for`, `len`, `in` and `[...]` where they make sense
  (`module.functions["add"]`, `block.instructions[-1]`); `with` for a builder's place; `==`, `hash`
  and `copy.deepcopy`; `repr` shows the IR; `pathlib` paths. `isinstance` and `match` work:

  ```python
  match inst:
      case ir.Load(pointer=ir.Alloca() as slot):
          ...
      case ir.Call(callee=ir.Function(name="free")):
          ...
  ```
- **Errors** are also Python's own: a wrong type is a `TypeError`, a missing name a `KeyError`, an
  error in a file a `SyntaxError` with its line. All of them are an `ingot.Error` too.
- **From one table.** Each instruction is declared once. That gives the Rust view, the Python class,
  its type stub and its documentation, so they can't drift apart.
- `ingot.binding` keeps llvmlite's names for reading and running, so old code moves over.

## Easy to maintain

`tests/score.py` comes from Ferrule, where it was made for the same purpose. All of its tools have
fixed versions, so the same code always gets the same score, and each lost point names its place.

| Part | Points | Full points when |
|---|---|---|
| functions | 20 | every function has at most 48 lines, three levels of nesting and a cognitive complexity of 15 |
| files | 10 | no file has more than 500 lines. Generated tables don't count |
| repetition | 10 | at most 1% of lines are there twice, in Ingot or in Ingot and Forklift. Copied files count too |
| structure | 15 | no modules that need each other; crates use only what the table above allows; no table of passes or intrinsics written by hand |
| API | 15 | every public item is explained, and every public type in Rust and every function in Python has an example that runs |
| tests | 10 | at least 90% of lines run |
| extending | 20 | the seven tasks below are done within their files |

It is the first commit after the template, so the code grows up under it. Nothing is excluded or
excused to raise it. A port from LLVM's C++ gets no exception: long functions are split up as they
come over. InstCombine is where this will cost the most.

`score.py` takes about 20 minutes on Ferrule, so it runs at the end of a stage. `./check` has the
quick limits: function length, nesting, file length and which crate uses which.

### Easy to extend

| Add | Files changed, without tests and documents |
|---|---|
| a rewrite rule | 1 |
| a fold for an intrinsic | 1 |
| a pass | 2: itself, and the list of passes |
| an analysis | 2: itself, and the list of analyses |
| an instruction, declared, read, printed, verified and run | 6. The compiler names each `match` that lacks it |
| a pass and an analysis in somebody's own Rust crate | 0 |
| the same in somebody's own Python file | 0 |

Passes and analyses are given to a `PassManager` as values. There is no global list to register in.

## Speed

`./bench` runs each step on the same files as the real `opt`, with one thread and with eight, and
prints time, peak memory and bytes per instruction. "Faster" means at least 10% less time. The
files and steps are committed before the first tuning.

| Step | Beside | One thread | Eight threads |
|---|---|---|---|
| Read | `opt` | at least 2 times faster | at least 5 times faster |
| Print, verify | `opt` | faster | at least 3 times faster |
| Each pass inside a function | `opt` | no slower | at least 3 times faster |
| Peak memory | `opt` | no more | at most 1.5 times |
| Building IR in Python, one call at a time | llvmlite | at least 3 times faster | |
| Bulk calls in Python | the same in Rust | at most 10% slower | |

These are aims, not results. The only evidence so far is the trial, and it did less work than `opt`.
A missed aim stays in the table as missed.

What makes it possible: small rows and no pointers, tables stored once, no work for names or debug
info that a pass doesn't look at, and functions that are independent of each other. The last one
isn't only for passes. The text of a module is cut at its functions, and these are read, verified
and printed side by side, with the same small tables that parallel passes use.

If speed and simple code are in conflict, the simple code stays until `./bench` shows that it misses
an aim. The faster version is then hidden behind the same interface, with a comment that gives the
measurement.

## Correctness

| Check | What it finds | Stage |
|---|---|---|
| The verifier after every pass, in tests | Broken IR | 1 |
| The interpreter before and after a pass, on random programs | A changed result | 2 |
| `ingot check` on what a pass did | A changed meaning, for all inputs | 2 |
| The same programs through the real `opt`, `lli` and `llubi` | A mistake that we make everywhere | 2 |
| Each rule proved by Zorn | A wrong rule | 3 |

- **The interpreter** knows, for each bit, whether it is a value, undef or poison, and for each
  pointer which object it belongs to. Undefined behaviour stops it, with the reason and the place.
- **`llubi`** came with LLVM 23. It is LLVM's own interpreter that knows undefined behaviour, and is
  part of its prebuilt tools. All its 168 tests pass with it. It is the best judge for stage 2: `lli` can't see poison at all.
- **The checker** asks: is there an input for which the new function does something that the old
  one can't? The old one's free choices (undef, freeze) stand under a `forall`. This is Alive2's
  method. Zorn answered a small question of this kind correctly.
- Loops are unrolled to a limit, and the answer says so: "right up to 4 rounds", never just "right".
- Everything that it can't model, such as a call that it doesn't know in a new place, is "unknown".
- Alive2's 1,405 pairs of functions are the test. 439 of them say that they must be refused. The
  counts are right, wrong and unknown. "Wrong" has to be 0. How many will be unknown isn't known.

### Zorn, Ferrule and Plimsoll

- **Zorn** is linked in, through SMT-LIB 2 text, with its limits on time and memory. `--solver
  "z3 -in"` sends the same text to another program. Zorn isn't on crates.io, so Ingot can't be
  published there with `check` before Zorn is.
- **Ferrule: not now.** It would need LLVM IR's rules written in K. That would be a third opinion
  on what an instruction means, next to our interpreter and `llubi`, and a lot of work.
- **Plimsoll** is LGPL, so Ingot can't build it in. Tests can run it as a separate program, to
  judge folds of `sin`, `pow` and the like. LLVM folds these with the C library of the machine it
  runs on. Ingot leaves them alone until there is a way that gives the same digits everywhere.

## Forklift: used, not written again

Forklift is MLIR in Rust, under the same licence and by the same author. Before Ingot gets anything
that isn't about LLVM IR itself, Forklift is looked at first:

1. What is public there is **linked**.
2. What is a tool is **run**.
3. What is private is **copied**, with its file and commit in NOTICE. The copy goes when Forklift
   makes the part public.
4. Ingot writes **its own** only for a reason in the second table.

| From Forklift | How | For | There |
|---|---|---|---|
| `forklift-ir`: `ids`, `int`, `float` | linked | Typed ids and their tables, integers of any width, LLVM's float formats | now |
| `forklift-ir`: `location` | linked | Messages with file, line, column and the source line. Tried on three broken files: the same bytes as from `opt` | now |
| `forklift-ir`: `declare` | linked | MLIR's way to declare operations, for LLVM's instructions | now |
| `lit`, `filecheck`, `not`, `split-file` | run | LLVM's tests and MLIR's | now |
| `forklift-cli/src/options.rs` | copied | LLVM's ways on the command line. Tried: it takes `-passes=...`, `-S`, `-disable-output` and `-verify-each=false` as they are | now |
| `forklift-declare/src/records.rs` | copied | Reading `llvm-tblgen`'s JSON | now |
| `forklift-declare/src/generate.rs` | copied, then changed | Writing Rust from declarations | now |
| `forklift-ir/src/text/lex.rs` | copied, then changed | A lexer made with `logos` | now |
| `tests/record`, the fuzz test, `progress` | copied | Recording expected results, broken input, the table of tests | now |
| `forklift-python/src/arena.rs` | copied, then changed | Python's handles | now |
| the interpreter | run | A second opinion: the same program before and after it is lowered | later |
| the `llvm` dialect | linked, in `ingot-mlir` | MLIR in, LLVM IR out, and back | its stage 4 |
| `forklift tblgen`, `forklift reduce` | run | New releases of LLVM without LLVM's tools; our reducer in stage 5 | its stage 5 |

| Not from Forklift | Why |
|---|---|
| the store, `Body` | The trial: more memory, slower in every step, and extra code for phis, constants and attributes |
| dominance | It works on `Body` only, and gives no tree, which mem2reg needs |
| patterns, dataflow, the pass manager | They don't exist yet and are planned for `Body`. Looked at again before stage 3 |
| the reader and the printer | They are for MLIR's text, which is another language |
| `ppc_fp128` | It isn't there. `rustc_apfloat`, which Forklift uses, has it |

**One commit of it, inside Ingot.** Another session changes Forklift every hour. So Ingot holds one
commit as the git submodule `forklift/` and links the crates by their path there. Going on to a
newer one is a commit of its own, after `./check` passes. That happens before each stage, and when
something has come that Ingot waits for.

**The link goes one way.** Tried: if Forklift also links Ingot, Cargo finds two copies of
`forklift-ir` and refuses. So a bridge between MLIR and LLVM IR in one program has to be here.

**The bridge waits.** Forklift writes LLVM IR as text itself, and that text is what Ingot reads. So
the two work together without a link. `ingot-mlir`, and MLIR's test folder `Target/LLVMIR` with its
402 files, wait until Forklift has the `llvm` dialect. It has no patterns and no passes yet either.

**What it costs.** The first build of `forklift-ir` took 66 s here, that of `ids`, `int` and `float`
alone 14 s, both with two jobs on a busy machine. A change after that takes 1 to 2 s. And Ingot
can't be published before Forklift is.

**What Forklift lacks.** Nobody changes it from here, so this is a list for its own session:

- a small crate with `ids`, `int`, `float` and the messages, because of the 52 s above
- `options.rs` and `records.rs` in a library, so that Ingot can link them
- `ppc_fp128`, which its `llvm` dialect needs too
- `grep`, `sort`, `count`, `chmod`, `llvm-cat` and `*` in `lit`: 164 files of the folders tried

General code for dominance and liveness comes from another project by the same author.

## Now, later, never

| | What | Why |
|---|---|---|
| Stage 1 | All of the language: types with vectors that scale, constants, attributes, metadata, debug records, comdats, inline assembly, funclets, operand bundles, use-list order | A reader that knows half of it can't be measured |
| Later | Text and bitcode of older releases. Until then refused by name where they changed | 13 files of Assembler and 159 of Bitcode are named for it |
| Stage 2 | Integers, floats, vectors of fixed length, memory, calls, exceptions in the interpreter; the same without exceptions in the checker | What the test programs use |
| Stages 3-4 | The passes named above, and 13 more that O1 and O2 use | Without jump-threading, function-attrs and so on the pipelines mean little |
| Stage 5 | Bitcode of this release, link, reduce, extract, native code | |
| Later | Vectorisers, coroutines, old bitcode, profiles, summaries of many modules | In an order that is still open |
| Never | LLVM's backends, assemblers, object files, sanitizers, C and C++ interfaces, plugins | Out of scope, or they need LLVM's runtime |

Every folder of `llvm/test` has its row in [coverage.md](coverage.md), and a script checks that none
is missing. LLVM's tree has about 64,400 test files:

| Stage 1 | Stage 2 | Stage 3 | Stage 4 | Stage 5 | Later | Never |
|---|---|---|---|---|---|---|
| 1,045 | 181 | 1,524 | 5,324 | 893 | 6,938 | 48,505 |

### What the numbers can reach

With the **real** tools, Forklift's `lit` gives 919 passed of 931 in Assembler and Verifier, and no
failures in any folder tried. That is the ceiling. The files it can't run (164 in the folders tried)
use `grep`, `sort`, `count`, `chmod` and the like, which Forklift's `lit` refuses.

234 files of Assembler, and 74 of Verifier, Feature and Integer, need `llvm-as` and `llvm-dis`.
Bitcode is stage 5. Until then our `llvm-as` sends text, and these files are counted in a column of
their own, "passed with text in place of bitcode". In stage 5 they run again with real bitcode.

## Expected results

A rootless podman image with conda-forge's LLVM 23.1.4 tools writes them once. They are committed,
with the script. The recipe is Forklift's, `tests/record/Containerfile`. It has every tool that is
needed, `lli`, `llubi` and `mlir-translate` too.

## Names

The published crate and the Python package are called **`ingot-llvm`**. It is
free on crates.io and PyPI. `use ingot`, `import ingot` and the command `ingot` stay. `ingot`,
`ingot-ir` and `ingot-cli` are taken on crates.io, which is why the crates above are `ingot-core`
and `ingot-tools`. All the other names in the table are free. Nothing has been registered.

## Not checked yet

- The language reference was read in part: memory, floats, poison and undef, constants. The rest is
  read section by section when it is implemented.
- Cranelift builds C only for its optional disassembler (`capstone`), by its list of dependencies.
  The whole tree is checked when it is added in stage 5.
