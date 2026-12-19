# Benchmark baselines

Sample measurements were recorded on the development Linux x86_64 machine with `--quick` profiling.
Treat them as smoke baselines and refresh them on your machine before optimizing.

| Package | Benchmark | Time |
|---|---|---|
| `mathwright-core` | `layout/quadratic` | 16.8 us |
| `mathwright-core` | `layout/frac_cache_hit` | 61.2 ns |
| `mathwright-core` | `layout/matrix_6x6` | 116 us |
| `mathwright-core` | `layout/delim_assembly_tall` | 28.7 us |
| `mathwright-scene` | `scene/postcard_8_glyphs` | 1.78 us |
| `mathwright-scene` | `scene/json_8_glyphs` | 3.47 us |
| `mathwright-svg` | `svg/quadratic` | 206 us |
| `mathwright-raster` | `raster/formula_400px_wide_2x` | 314 us |
| `mathwright-font` | `font/register_stix_two_math` | 818 us |
| `mathwright-font` | `font/glyph_lookup_italic_a` | 0.94 us |

Run a single target with `cargo bench -p <package> --bench <target>`.
Use `-- --quick` for smoke runs and the default criterion settings for release comparisons.
