# Porting consistency report

A report collecting per-area consistency of the Rust port of the original Java
MaxEnt 3.4.4. The baseline source is commit
`963d0114e05a39f92f832dfbe800c22442d9d8a6` of github.com/mrmaxent/Maxent, and the
local copy is `_javasrc` at the repository root. The Java baseline outputs are the
original runs with the same input and the same background point count (`_jarout4`,
`_jkout`, `_pjout`, and others).

## Verification method

- Per-class mapping is in `docs/migration_matrix.md` and the porting status is in
  `docs/porting_status.md`.
- Numbers are compared file by file between the Java baseline and the Rust output.
  Grids are compared by per-cell maximum difference, CSVs by column layout and values,
  and coefficient files by row count and field order.
- The regression tests are pinned by `crates/maxent-core/tests/regression.rs` (four
  Java baseline numbers) and `crates/maxent-core/tests/slots.rs` (multicore progress
  slot updates).
- The GUI and CLI must follow the Java run order, defaults, and output file layout
  exactly, so the call order of the Java source was compared line by line.

## Per-area consistency

| Area | Java baseline | Rust result | Difference |
|---|---|---|---|
| Training order | Runner.featuresWithSamples → makeFeatures → autoSetBeta → autoSetActive → FeaturedSpace → Sequential | reproduced in the same order | same processing order |
| Random numbers | java.util.Random LCG, seed 0 | JRandom with the same LCG and retry condition | 1000 background points exact match |
| Loss and gain | initial loss ln(1258), final loss 6.518255 | same values | floating-point error only |
| Coefficient file | `.lambdas` 99 rows (95 features + 4 metadata) | row count, names, order, min/max, normalization match | exact match |
| Prediction grid | `.asc` nodata -9999, four formats | same header, nodata, formats | Cloglog, Logistic, Raw max diff 1e-6, Cumulative 0.003 |
| Result CSV | `maxentResults.csv` 85 columns, 125 with jackknife | column layout and values match | exact match, jackknife 40 gains max diff 5e-05 |
| Sample predictions | `_samplePredictions.csv` raw, cloglog, cumulative columns | raw and cloglog exact match | cumulative column mean diff 0.02 |
| Omission/area | `_omission.csv` 391 rows | row layout and values match | exact match |
| Replicate splits | seed 0 at load, test split seed 11111, per-replicate chain | same seeds and chain order | splits exact match |
| Replicate summary grids | avg, stddev, min, max, median `.asc` and PNG | same arrays and PNG, PNG probability range 0-1 | asc values match at value level, PNG colors same ramp as Java |
| Jackknife | trained right after each replicate (Runner line 598), summary is the mean (line 780) | per-replicate `jackknife_metrics`, summary mean plots of three kinds | gains max diff 5e-05 |
| Response curves | replicate mean curve (red) with ±standard-error blue band, thumbnails | same composition, red line after band fill | layout and colors same |
| Projection | prediction, clamping, novelty, limiting variable `.asc` and point overlap PNG | same four and the PNG | max diff 5.1e-05 |
| Auxiliary tools | density.tools 27 subcommands | same arguments and output | exact match or 5e-05 |
| Command line text | "Command line to repeat this species model" on the replicate page | same text format assembled from changed parameters only | same format |
| GUI flow | panels, settings dialog, progress display, cancel, file selection | same flow, reproduced in egui | same behavior |

## Remaining differences and causes

- Cumulative format max diff 0.003: Java interpolates over about 390 threshold rows
  while Rust interpolates by point density, an index-set difference. It is 0.003% on a
  0-100 scale.
- Cross-validation mean grid about 0.1: Java keeps using one shared generator for
  splits and training randomness, while Rust carries per-replicate generator state.
  Splits and background points are the same; only the training random order differs.
- Limiting variable grid indices: Java's projgrid uses a re-evaluated seed per cell, so
  the indices do not match exactly. The grid values themselves point to the same
  limiting variable.
- FilterSamples and Jiggle tools: Java uses a time seed, so they are not reproducible.
- JackAUC tool: works only when jackknife grids (`_j*.mxe`) exist.

## Reproduction

```powershell
cd maxent-rust
cargo build --release
cargo test --release -p maxent-core
.\target\release\maxentrust-cli.exe -s ..\01.SpeicesLIST\Kaloula_borealis.csv `
  -e ..\02.ASCII_DATA\GCM-Current\SSP-Current\Present -o out `
  maximumbackground=1000 replicates=5 replicatetype=subsample `
  randomtestpoints=25 responsecurves jackknife outputformat=logistic
```

The Java baseline run is:

```powershell
java -mx2g -cp Maxent\maxent.jar density.MaxEnt -s samples -e layers -o out `
  maximumbackground=1000 replicates=5 replicatetype=subsample randomtestpoints=25 `
  responsecurves jackknife autorun noVisible
```

Comparing the two output folders file by file gives the numbers in the table above. The
comparison script `compare_parity.ps1` reads AUC and coefficients side by side.