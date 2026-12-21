# Verification and formal checks

Mathwright uses bounded and explicit-state verification where the risk is concrete and where a check can run repeatedly in CI without weakening normal builds.

## What runs on every CI run

- `cargo test --locked` runs contract, property, semantic-oracle, backend-agreement and Stateright lifecycle tests.
- `python3 tools/check-layout-determinism.py` rejects libm floating-point calls in layout sources.
- `python3 tools/check-unsafe-boundaries.py` keeps `unsafe` inside the allowed FFI, WASM and OHOS crates.
- `bash tools/check-fuzz-targets.sh` compiles every fuzz target, including layout, AST JSON, MathML roundtrip and all input frontends.

## Kani bounded proofs

Run:

```sh
cargo kani -p mathwright-ir
cargo kani -p mathwright-input
cargo kani --manifest-path verification/kani/Cargo.toml
```

The proofs cover the source-span acceptance predicate, exact input-byte limit acceptance and the bounds-checked unaligned C ABI limit field probing helpers shared with `mathwright-ffi`.
The production FFI crate contains C ABI entry points and panic guards that trigger a Kani compiler ICE, so the standalone `verification/kani` workspace includes the exact production helper module by path and proves that module instead of compiling the cdylib.

## Miri

Run:

```sh
bash tools/check-miri.sh
```

Miri runs the pure IR contract tests, non-proptest Scene tests and the FFI limit-probing unit tests.
Tests that need real fonts, filesystem fixtures or long-running property sampling are excluded.

## Explicit-state model checking

`crates/mathwright-core/tests/handle_model.rs` implements a Stateright model for engine lifecycle, cache invalidation, limit updates and portable Scene snapshots.
The model checks that:
- cached layout state matches the active limits generation;
- closing an engine clears its cache;
- Scene snapshots never refer to future limits;
- a Scene created before an engine close or limit change remains usable.

## Mutation and fuzz testing

- `./tools/run-mutation.sh quick` runs a fast baseline on `mathwright-ir` diagnostics and is expected to kill every viable mutant.
- `./tools/run-mutation.sh full` runs `mathwright-ir` plus critical input and core files.
- `./tools/run-mutation.sh all` runs the entire input, IR and core packages for local deep runs.
- `.github/workflows/nightly.yml` runs the quick mutation baseline, bounded fuzz smoke, Miri and Kani proofs on a schedule or manual dispatch.
- `.github/workflows/mutation-full.yml` runs the scoped full mutation audit on manual dispatch and uploads `mutants.out/` as a report.

## Decisions for techniques not adopted

- **Loom**: not adopted in this wave.
  Instrumenting the engine would require replacing mutexes in core and font caches with Loom primitives across crate boundaries; the finite lifecycle and cache protocol is instead checked with Stateright, while actual handle tests run under C, JVM, Android and Swift smoke suites.
- **TLA+ and Alloy**: not adopted because the checked protocol is small, single-language and already executable in Stateright.
  Revisit if a cross-service or multi-language protocol appears that cannot be represented in the Stateright model.
- **Abstract interpretation**: a full abstract interpreter is not a good fit for floating-point layout geometry.
  The repository keeps targeted static guards for deterministic arithmetic and unsafe boundaries, plus property tests, Miri and Kani for the low-level boundaries where tools give actionable guarantees.
