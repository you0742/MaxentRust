# Test report

Baseline Java run: `java -mx2g -cp Maxent\maxent.jar density.MaxEnt -s <samples> -e
<layers> -o <out> maximumbackground=1000`. The samples are
`01.SpeicesLIST\Kaloula_borealis.csv` (260 samples) and the layers are
`02.ASCII_DATA\GCM-Current\SSP-Current\Present` (20 asc files).

## Regression tests

The four tests in `crates/maxent-core/tests/regression.rs` and the one test in
`crates/maxent-core/tests/slots.rs` pass under `cargo test --release -p maxent-core`.
The regression tests compare the Java baseline output with the Rust output, and the
slot test checks that the per-core progress slots update during a multicore run.

| Test | Content | Tolerance |
|---|---|---|
| Background points | background point coordinates chosen like Java `Extractor.readSamples` | exact match |
| Loss and gain | initial and final loss and the regularized gain | floating-point error |
| Jackknife gains | 40 per-variable gains | max diff 5e-05 |
| Prediction grid | clamped and unclamped prediction | max diff 1e-6 |
| Core slots | per-worker progress slot updates during the run | update presence only |

## Numerical parity

The maximum differences between the Java baseline folder and the Rust output are as
follows.

| Item | Java baseline | Max diff |
|---|---|---|
| 1000 background points | `_jarout4` | exact match |
| Initial and final loss | `_jarout4` | floating-point error |
| AUC | 0.8179 (Java 0.8180) | 1e-4 |
| `.lambdas` 99 rows | `_jarout4` | exact match |
| `.asc` prediction | `_jarout4` | 1e-6 |
| `_samplePredictions.csv` | `_jarout4` | exact match |
| `maxentResults.csv` 85 columns | `_jarout4` | exact match |
| `_omission.csv` 391 rows | `_jarout4` | exact match |
| Jackknife 40 values | `_jkout` | 5e-05 |
| Projection and MESS | `_pjout` | 5.1e-05 |
| Four output formats | `_pjout` | Cloglog, Logistic, Raw 1e-6, Cumulative 0.003 |
| Cross-validation mean grid | replicate analysis | about 0.1 (generator order difference) |
| Summary grid PNG | replicate analysis | probability range 0-1, color ramp same as Java |
| Response curve band | replicate analysis | blue fill plus red mean line, same overlap order as Java |
| Jackknife order | replicate analysis | trained right after each replicate, summary is the mean |
| 27 auxiliary tools | each Java tool | exact match or 5e-05 |
| maxent.log | `_jarout4` | 3662 lines, structure and text match excluding time and memory lines |
| HTML | `_jarout4` | section order, wording, and table structure match; only date, paths, and feature order differ |
| Three plots | `_jarout4` | dimensions, layout, colors, and series match; font is a bitmap approximation |

The remaining Cumulative difference of 0.003 comes from Java interpolating over about
390 threshold rows while Rust interpolates by point density, an index-set difference.
The about 0.1 cross-validation mean grid difference comes from Java using one shared
generator for splits and training randomness while Rust carries per-replicate generator
state.

## Reproduction

```
cd maxent-rust
cargo build --release
cargo test --release -p maxent-core
.\target\release\maxentrust-cli.exe -s ..\01.SpeicesLIST\Kaloula_borealis.csv -e ..\02.ASCII_DATA\GCM-Current\SSP-Current\Present -o out maximumbackground=1000
```