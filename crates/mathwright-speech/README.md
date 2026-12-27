# mathwright-speech

Neutral `speech/1` plan from canonical Math IR and an optional basic English renderer.

The crate converts a valid `MathIrDocument` into a deterministic speech tree without fonts, layout, Scene, platform code or external speech-rule engines.
Each node keeps the originating `NodeId` and source span when the construct comes from IR.
Semantic normalization recognizes binomial coefficients, set-builder notation, absolute value, brace annotations, boxed and cancelled expressions, grid kinds and common function and large-operator forms.

## Usage

```sh
cargo add mathwright-speech
```

Given a `MathIrDocument` from `mathwright-core` or another Math IR producer:

```rust
use mathwright_core::{Limits, parse_tex_ir};
use mathwright_speech::{SpeechDocument, to_english_text, to_speech_document};

let ir = parse_tex_ir(r"\frac{a+b}{c}", &Limits::default(), true)?;
let document = to_speech_document(&ir);
let json = document.to_json()?;
let decoded = SpeechDocument::from_json(&json)?;
let text = to_english_text(&decoded);
```

Enable the crate without the default `english` feature to use only the neutral `speech/1` plan.

## Contract

The public schema is `speech/1` in `website/assets/schemas/speech-1.json`.
`SpeechDocument` validates schema version, unique node ids, ordered spans and child arity for every node kind.
The tree preserves semantic kinds that presentation MathML may miss, including grid kinds, binomial fractions, brace annotations and phantom nodes.

## Scope

The crate does not change MathML, SVG, PDF or Scene output.
The English renderer is intentionally basic and is not a replacement for SRE or MathCAT.
Hosts that need high-quality localized speech can consume `speech/1` or adapt MathML with an external engine.
Hosts that expose a speech operation should list `speech/1` in their schema metadata and add a speech output to their capabilities.
