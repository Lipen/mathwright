# Kani verification harness

This standalone Cargo workspace runs bounded Kani proofs for the shared FFI limit probing helpers in `crates/mathwright-ffi/src/limit_probe.rs`.

The production FFI crate contains C ABI entry points and panic guards that trigger a Kani compiler ICE, so the proof workspace includes the production helper module directly by path instead of compiling the whole cdylib.

Run from the repository root:

```sh
cargo kani --manifest-path verification/kani/Cargo.toml
```
