# LLVM's tests, folder by folder

Every folder of `llvm/test` in LLVM 23.1.4 has a row. "When" is a stage of the
[design](design.md), `later` (stage 6, the order is still open) or `never`. A dot means the files
directly in the folder. Until its stage, a folder is "not covered", with the reason in its row.

A stage's number says when we start counting a folder. It doesn't promise that all of it passes.

| When | In | Folders | Why |
|---|---|---|---|
| 1 | . | Assembler Verifier Feature Integer | The text, the verifier and the IR itself |
| 1 | tools | llvm-as llvm-dis opt | The commands that read and print a module |
| 2 | tools | llubi | LLVM's own interpreter that knows undefined behaviour. The best test of ours |
| 2 | ExecutionEngine | . Interpreter | Programs for `lli`, run in our interpreter |
| 3 | . | Other | Mostly the pass manager and pipeline text. Files that print O1 to O3 wait for stage 4 |
| 3 | Transforms | Mem2Reg SROA InstSimplify DCE ADCE EarlyCSE SCCP SimplifyCFG | The first passes |
| 3 | Analysis | Dominators PostDominators DominanceFrontier LoopInfo LoopNestAnalysis ValueTracking AssumptionCache BasicAA ScopedNoAliasAA TypeBasedAliasAnalysis AliasSet MemorySSA PhiValues | What the first passes ask for |
| 4 | Transforms | InstCombine GVN DeadStoreElimination LICM Inline GlobalOpt PhaseOrdering | Named for this stage, and the tests of whole pipelines |
| 4 | Transforms | LoopSimplify LCSSA LoopRotate LoopDeletion LoopIdiom LoopUnroll LoopInstSimplify LoopSimplifyCFG IndVarSimplify SimpleLoopUnswitch | The loop passes of O1 and O2 |
| 4 | Transforms | Reassociate JumpThreading CorrelatedValuePropagation MemCpyOpt TailCallElim BDCE FunctionAttrs InferFunctionAttrs DeadArgElim GlobalDCE ConstantMerge LowerExpectIntrinsic LowerConstantIntrinsics Util | The other passes of O1 and O2 that matter most to the result, and the helpers they share |
| 4 | Analysis | ScalarEvolution ScalarEvolutionDivision LazyValueAnalysis DemandedBits MemoryDependenceAnalysis GlobalsModRef CallGraph LazyCallGraph MustExecute BranchProbabilityInfo BlockFrequencyInfo | What the larger passes ask for |
| 4 | DebugInfo | . Generic KeyInstructions Inputs | The files that only need `opt`. The rest need `llc` or a DWARF reader |
| 5 | . | Bitcode Linker | Reading, writing and linking bitcode. Files from older releases are later |
| 5 | tools | llvm-bcanalyzer llvm-link llvm-extract llvm-diff llvm-reduce llvm-modextract | Tools on modules |
| 5 | ExecutionEngine | MCJIT Orc | Programs for `lli`, run as native code |
| later | Transforms | LoopVectorize SLPVectorizer VectorCombine LoadStoreVectorizer SandboxVectorizer LoopDistribute LoopLoadElim LoopVersioning LoopVersioningLICM LoopInterchange LoopFlatten LoopFusion LoopUnrollAndJam LoopBoundSplit LoopTransformWarning Scalarizer ScalarizeMaskedMemIntrin LowerMatrixIntrinsics InterleavedAccess | Vectorisers and the loop passes around them. They choose by a target's costs |
| later | Analysis | CostModel LoopAccessAnalysis DependenceAnalysis Delinearization DDG LoopCacheAnalysis IVUsers | What the vectorisers ask for. CostModel is a target's tables |
| later | Transforms | Coroutines | Stage 6 |
| later | Transforms | ConstraintElimination AggressiveInstCombine DFAJumpThreading Float2Int DivRemPairs MergeICmps MergedLoadStoreMotion NewGVN GVNHoist GVNSink NaryReassociate Sink SpeculativeExecution StraightLineStrengthReduce SeparateConstOffsetFromGEP LoopStrengthReduce LoopPredication GuardWidening IRCE AlignmentFromAssumptions InferAlignment InferAddressSpaces DropUnnecessaryAssumes MoveAutoInit CallSiteSplitting PartiallyInlineLibCalls CanonicalizeFreezeInLoops ConstantHoisting JumpTableToSwitch | Useful on their own, and no earlier stage needs them. Several are in O2, which names them as missing |
| later | Transforms | ArgumentPromotion Attributor CalledValuePropagation FunctionSpecialization GlobalSplit GlobalMerge HotColdSplit IROutliner MergeFunc PartialInlining EliminateAvailableExternally ForcedFunctionAttrs CanonicalizeAliases Internalize StripDeadPrototypes StripSymbols RelLookupTableConverter ExpandVariadics | Passes over whole modules |
| later | Transforms | AddDiscriminators AssignGUID BlockExtractor BranchFolding CodeExtractor EntryExitInstrumenter FixIrreducible HelloNew IRNormalizer InstNamer LowerAllowCheck LowerAtomic LowerCommentString LowerGlobalDestructors LowerGuardIntrinsic LowerInvoke LowerSwitch LowerWidenableCondition MakeGuardsExplicit MetaRenamer NameAnonGlobals Reg2Mem StripConvergenceIntrinsics StructurizeCFG UnifyLoopExits LowerIFunc | Small and separate. Added when somebody asks |
| later | Transforms | PGOProfile SampleProfile GCOVProfiling MemProfContextDisambiguation | They need LLVM's profile file formats |
| later | Transforms | FunctionImport ThinLTOBitcodeWriter FatLTOCleanup EmbedBitcode CrossDSOCFI LowerTypeTests SimplifyTypeTests WholeProgramDevirt | They work on summaries of many modules |
| later | Transforms | PlaceSafepoints RewriteStatepointsForGC | Garbage collection. The IR for it is read and printed from stage 1 |
| later | Analysis | CycleInfo RegionInfo UniformityAnalysis StructuralHash IRSimilarityIdentifier StackSafetyAnalysis Lint InstCount FunctionPropertiesAnalysis HashRecognize ProfileSummary CtxProfAnalysis ModuleSummaryAnalysis | Nothing earlier asks for them |
| later | . | ThinLTO LTO SafepointIRVerifier SymbolRewriter | Summaries, link-time optimisation, garbage collection, renaming |
| later | tools | llvm-split llvm-lto llvm-lto2 lto llvm-stress llvm-ir2vec | The same, as commands |
| later | DebugInfo | assignment-tracking | The IR for it is kept and printed from stage 1. The analysis serves the backend |
| later | Instrumentation | BoundsChecking | The only one that needs no runtime library |
| never | . | CodeGen MC MachineVerifier Object ObjectYAML DWARFCFIChecker JitListener TableGen Frontend | LLVM's backends, assemblers, object files and TableGen |
| never | . | Demangle YAMLParser Support Unit Examples Bindings | LLVM's own library code, and its C and OCaml bindings |
| never | . | FileCheck | Forklift's `filecheck` already answers these |
| never | Transforms | AtomicExpand CodeGenPrepare DwarfEHPrepare ExpandIRInsts ExpandMemCmp HardwareLoops IndirectBrExpand KCFI LoopDataPrefetch PreISelIntrinsicLowering SafeStack StackProtector TypePromotion | They prepare code for LLVM's backends. Cranelift does its own |
| never | Transforms | DXILUpgrade HipStdPar OpenMP ObjCARC | One language's or one GPU's runtime |
| never | Analysis | DXILMetadataAnalysis DXILResource KernelInfo DotMachineCFG IR2Vec | GPUs, machine code and learned embeddings |
| never | Instrumentation | . AddressSanitizer AllocToken DataFlowSanitizer HWAddressSanitizer HeapProfiler InstrProfiling Instrumentor JustMyCode MemorySanitizer NumericalStabilitySanitizer PGOForceFunctionAttrs RealtimeSanitizer SanitizerBinaryMetadata SanitizerCoverage ThreadSanitizer TypeSanitizer | They call runtime libraries that ship with Clang |
| never | ExecutionEngine | JITLink RuntimeDyld OrcLazy | LLVM's own loaders of object files |
| never | DebugInfo | AArch64 AMDGPU ARM BPF COFF CSKY Hexagon Lanai LoongArch M68k MIR MSP430 Mips NVPTX PDB PowerPC RISCV Sparc Symbolize SystemZ WebAssembly X86 XCOFF XCore | They check what a backend writes |
| never | tools | UpdateTestChecks dsymutil dxil-dis extract_symbols gold llc llvm-ar llvm-cas llvm-cfi-verify llvm-cgdata llvm-config llvm-cov llvm-ctxprof-util llvm-cvtres llvm-cxxdump llvm-cxxfilt llvm-cxxmap llvm-debuginfo-analyzer llvm-debuginfod-find llvm-debuginfod llvm-dlltool llvm-driver llvm-dwarfdump llvm-dwarfutil llvm-dwp llvm-exegesis llvm-gsymutil llvm-ifs llvm-isel-fuzzer llvm-jitlink llvm-lib llvm-libtool-darwin llvm-lipo llvm-lit llvm-locstats llvm-mc llvm-mca llvm-ml llvm-mt llvm-nm llvm-objcopy llvm-objdump llvm-offload-binary llvm-offload-wrapper llvm-opt-fuzzer llvm-opt-report llvm-original-di-preservation llvm-pdbutil llvm-profdata llvm-profgen llvm-ranlib llvm-rc llvm-readobj llvm-readtapi llvm-remarkutil llvm-rtdyld llvm-shlib llvm-sim llvm-size llvm-strings llvm-symbolizer llvm-tli-checker llvm-undname llvm-xray not obj2yaml opt-viewer sancov sanstats split-file yaml2obj | Machine code, object files, profiles and debug formats. Forklift has `not` and `split-file` |

## Reasons inside a covered folder

One file can need something that its folder doesn't. The reason is then found by a rule, so nobody
picks files by hand:

| Reason | How a file is recognised |
|---|---|
| needs a target | It is in a target's folder, or its result depends on a target's costs. 3,103 files of `Transforms` and 549 of `Analysis` are in such folders |
| needs LLVM with assertions | `REQUIRES: asserts`: 501 files of `Transforms` |
| needs another tool | A RUN line calls `llc`, `llvm-dwarfdump` or another tool with a `never` row |
| old text or bitcode | Its input was written by, or for, an earlier release |
| needs a pass that comes later | A pass in its pipeline has no row yet at this stage |

A file whose triple is named but whose result doesn't depend on it is covered.

MLIR's own tests aren't in `llvm/test`. Its folder `Target/LLVMIR` waits for `ingot-mlir`.
