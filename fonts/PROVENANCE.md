# Bundled math font provenance

Both fonts are stored unmodified and verbatim from upstream.
No glyphs were added, removed, renamed or subsetted.

## `latinmodern-math.otf`

- Font: **Latin Modern Math**, version 1.959 (2014-09-05), by Bogusław Jackowski, Piotr Strzelczyk and Piotr Pianowski.
- Source: <https://mirrors.ctan.org/fonts/lm-math/opentype/latinmodern-math.otf>
- Upstream description: `README-Latin-Modern-Math.txt` in this directory.
- License: **GUST Font License (GFL)**, an instance of the LaTeX Project Public License.
- License text: `GUST-FONT-LICENSE.txt`.
- CLI package copy: `crates/mathwright-cli/fonts/latinmodern-math.otf` and `crates/mathwright-cli/fonts/GUST-FONT-LICENSE.txt` are byte-identical copies for the bundled CLI feature.
- Size: 733 736 bytes.
- SHA-256: `6075562b771f8b82f0c179e363389684f2dd09de30038269e2628e504bd7be0f`

## `lmroman10-regular.otf`

- Font: **Latin Modern Roman 10 Regular** (LM Roman 10), by Bogusław Jackowski and Janusz M. Nowacki.
- Source: <https://mirrors.ctan.org/fonts/lm/opentype/public/lm/lmroman10-regular.otf>.
- License: **GUST Font License (GFL)**, an instance of the LaTeX Project Public License.
- License text: `GUST-FONT-LICENSE.txt`.
- Size: 111 536 bytes.
- SHA-256: `1aa18cfefa58132c52ce5de70db1fd1154201c19cd2b2cdaffba4906a33e6852`

## `STIXTwoMath-Regular.otf`

- Font: **STIX Two Math** (STIX Two Fonts 2.0, 2021-04-02), by The STIX Fonts Project Authors.
- Source: <https://mirrors.ctan.org/fonts/stix2-otf.zip>, file `stix2-otf/STIXTwoMath-Regular.otf`.
- License: **SIL Open Font License 1.1**.
- License text: `OFL-STIX-Two-Math.txt`.
- Reserved Font Name: "TM Math" per the license file.
- Size: 838 508 bytes.
- SHA-256: `95bc2729e41faf93b0bcae9e96c4dc4da45855067fd0581e621e30734fe8d90b`

## Modification and subsetting policy

Ship only unmodified binaries in distribution and tests.
A downstream host that subsets a font, for example with `pyftsubset`, must rename the result so it does not use a Reserved Font Name.
Use a name like `MathwrightLM-Subset`.
Verify the subset with `mathwright verify-font <subset.otf>`.
