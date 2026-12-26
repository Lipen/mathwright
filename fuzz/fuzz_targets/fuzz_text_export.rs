//! Fuzz target: TeX text export is deterministic and reparses with both frontends.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mathwright_core::{TextExportOptions, to_tex_document, to_unicode_math_document};
use mathwright_input::{
    Frontend, InputFormat, InputLimits, ParseOptions, TexFrontend, UnicodeMathFrontend,
};

fuzz_target!(|data: &[u8]| {
    let limits = InputLimits::default();
    let Ok(parsed) = TexFrontend.parse(data, &ParseOptions::default(), &limits) else {
        return;
    };
    parsed.document.validate().expect("TeX parse yields valid IR");
    let options = TextExportOptions::default();
    let tex = to_tex_document(&parsed.document, &options);
    let tex_again = to_tex_document(&parsed.document, &options);
    assert_eq!(tex, tex_again);
    let reparsed_tex = TexFrontend
        .parse(tex.text.as_bytes(), &ParseOptions::default(), &limits)
        .expect("TeX text export must parse as TeX");
    reparsed_tex
        .document
        .validate()
        .expect("reparsed TeX export is valid IR");
    let us = to_unicode_math_document(&parsed.document, &options);
    let us_again = to_unicode_math_document(&parsed.document, &options);
    assert_eq!(us, us_again);
    let reparsed_us = UnicodeMathFrontend
        .parse(us.text.as_bytes(), &ParseOptions::default(), &limits)
        .expect("UnicodeMath text export must parse as UnicodeMath");
    reparsed_us
        .document
        .validate()
        .expect("reparsed UnicodeMath export is valid IR");
    let _ = InputFormat::Tex;
});
