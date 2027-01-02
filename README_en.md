# MaxentRust v1.0.3

Changelog: [CHANGELOG.md](CHANGELOG.md) (Korean) and [docs/en/CHANGELOG.md](docs/en/CHANGELOG.md).

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25865491.svg)](https://doi.org/10.5281/zenodo.25865491)

A workspace that ports the original Java MaxEnt 3.4.4 to a standalone native Rust
program. Windows 10/11 x64 is the primary target, and the Linux porting source is
the `maxent-rust-linux` copy built and tested from the same code.

The program name is MaxentRust, and the executables are maxentrust-cli.exe and
maxentrust-gui.exe on Windows, maxentrust-cli and maxentrust-gui on Linux. It runs
without any JVM, JRE, JDK, or JAR dependency and follows the Java computation
formulas, processing order, default values, and output file layout exactly.

The crate structure maps the Java classes one to one.

- `maxent-core`: the training and prediction engine (`Engine`, `Space`, `Sequential`,
  `Feature`, `Grid`, `JRandom`) plus output writing (`output`) and the graph renderer
  (`plot_png`).
- `maxentrust-cli` (directory crates/maxent-cli): the command-line entry point. It takes
  the same arguments as the original MaxEnt CLI and exposes 27 auxiliary tools as
  subcommands.
- `maxentrust-gui` (directory crates/maxent-gui): an egui-based GUI. It provides the same
  run flow and settings, progress, cancel, and file selection as the original.

## Build

```powershell
cd maxent-rust
& "$env:USERPROFILE\.cargo\bin\cargo.exe" build --release
```

The whole workspace builds without warnings. The executables are produced at
`target/release/maxentrust-cli.exe` and `target/release/maxentrust-gui.exe`. The tests
pass with:

```powershell
& "$env:USERPROFILE\.cargo\bin\cargo.exe" test --release -p maxent-core
```

On Linux the copy `maxent-rust-linux` builds from the same code. On WSL Ubuntu:

```bash
cd maxent-rust-linux
cargo build --release
cargo test --release
```

The Linux GUI is most stable under WSLg with the X11 backend and software GL,
because the Wayland/zink path is flaky there:

```bash
WINIT_UNIX_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe ./target/release/maxentrust-gui
```

## Run

A command-line example:

```powershell
.\target\release\maxentrust-cli.exe `
  -e .\01.SpeicesLIST\Kaloula_borealis.csv `
  -x .\02.ASCII_DATA\GCM-Current\SSP-Current\Present `
  -o .\out `
  maximumbackground=1000
```

Arguments keep the original names.

- `-e`: samples file.
- `-x`: environmental layers directory.
- `-o`: output directory. Defaults to the folder holding the samples.
- `maximumbackground=N`: number of background points (default 10000).
- `jackknife`: adds variable importance (jackknife) to the result CSV and summary page.
- `responsecurves`: writes per-variable response curve PNGs and `_responseCurves.csv`.
- `outputformat=fmt`: prediction grid output format (Cloglog/Logistic/Cumulative/Raw).
- `defaultprevalence=value`: default prevalence for the Logistic format (default 0.5).
- `replicates=N`: number of replicates. Use with `replicatetype=kind`
  (Crossvalidate/Bootstrap/Subsample).
- `randomtestpoints=N`: test point ratio per replicate.
- `projectionlayers=DIR`: projects the trained model onto DIR layers and writes MESS.
  Several folders joined by commas are all projected from one training.
- `betamultiplier=value`: regularization multiplier (default 1).
- `maximumiterations=N`, `convergence=value`: training iteration cap and threshold.
- `randomseed=value`: training random seed.
- `linear=`, `quadratic=`, `product=`, `threshold=`, `hinge=`: feature class toggles.
- `multicore`, `threads=N`: parallel execution and worker count (auto or 2-6).

Projection writes the prediction, clamping difference, novelty, and limiting variable
`.asc` grids plus a point overlap PNG. Replicate analysis writes per-replicate `.asc`,
`.html`, ROC and response curves, five summary grids, and a summary HTML.

## GUI

Pick the samples, layers, output, and projection paths, choose features
(Linear/Quadratic/Product/Threshold/Hinge/Auto), and run. The flow matches the original.

- Top panels: Samples, Environmental layers, output and projection paths, feature
  checks, Output format and Output file type.
- Bottom: the two menu rows sit in a boxed frame. The first row holds Preset
  (Select, name, Save, Delete), Threads (Single/Multi-core) and Workers (Auto or
  2-6), and its width reaches the View button. The second row holds Theme
  (Auto/Light/Dark) and the projection-only checkbox, with the status text at the
  right end of the row. Below them the button row has Run, Settings, Help and
  View; while running, Analysis Cancel appears at the right. All UI strings are
  English.
- Settings dialog: the CORE/BASIC/ADVANCED/EXPERIMENTAL entries and tooltips of the
  original parameters.csv, with OK/Cancel. OK applies the settings and saves them to
  `maxent.ini`.
- Runs happen on a separate thread, and per-core progress lines show the stages
  (background point selection, base fit, replicate fits, jackknife) and round progress.
  An Analysis Cancel button is present. On the theme row, right after Auto, the
  "Projection only" checkbox skips training and projects with the trained model
  (.lambdas) already in the output directory; the overwrite check is skipped too.
  If the base model is missing, it projects every replicate model and combines
  the results into summary grids.
- If output files already exist, a confirmation dialog asks to delete and rerun,
  overwrite, or cancel. "Skip if output exists" skips the species.
- Projection folder choice: picking a folder with Browse expands it into the leaf
  subfolders that directly contain .asc files and opens a checkbox dialog (all
  checked by default). Projection results are written into subfolders under the
  output directory that mirror the selected root's structure. A single folder is
  the relative path starts at the selected folder's name, so the output mirrors
  the whole subtree under that name. One worker (up to four) takes each folder
  and projects in parallel; interrupted runs skip already-merged folders.
  Summary files are named `<species>_<folder>_avg.asc` and per-replicate
  projections write no HTML. Browse replaces the path instead of accumulating.
- Consistency manifest: when training ends, `maxent_manifest.json` at the output
  root (the training folder) holds the model part (lambdas hash, replicate count,
  training time, etc.), and each time one projection folder finishes that record
  is copied into the folder. On Run the root record, the folder copy, and the
  current files are compared, and when broken folders exist a
  Reproject/Skip/Cancel dialog appears.
- The window title and the Help version line show the build number
  (`Build:yyMMddHHmm`, the compile time).
- Auto features are deactivated, unlike the original.

## Consistency

A summary against the Java baseline output. Per-area tables, remaining differences, and
reproduction commands are in `docs/consistency_report.md`.

- 1000 background points, initial and final loss, the 99-row `.lambdas`,
  `_samplePredictions.csv`, and the 85-column `maxentResults.csv`, 391-row
  `_omission.csv`: exact match.
- Prediction `.asc` max diff 1e-6 (Cumulative 0.003), jackknife 40 gains 5e-05,
  projection and MESS 5.1e-05.
- Replicate analysis: splits and background points match exactly, summary grid values
  match at value level, mean grid max diff about 0.1 (generator order difference).
- The 27 auxiliary tools: exact match or within 5e-05.

## Auxiliary tools

The original `density.tools` are provided as command-line subcommands. Each takes the
same arguments as Java.

- `correlation grid1 grid2`: prints the Pearson correlation of two grids.
- `mask in mask out`: keeps cells present in both grids.
- `threshold in thresh out`: 1 above the threshold, 0 below.
- `sum grids...`: prints the valid-cell sum of each grid.
- `addconstant offset outdir grids...`: adds the offset to every cell.
- `union out grids...`: 1 where at least one grid has a value (nodata 0).
- `count [-t thresh] [-c] grids...`: valid cell count, sum, and fraction above the
  threshold (per-category counts).
- `scatter grids...`: prints 10000 random cell values on one line.
- `coarsen radius outdir grids...`: reduces grids by (2*radius+1) block sums.
- `plus out grids...`: the mean of several grids.
- `toboolean in out`: 1 where a value exists.
- `dimensions grids...`: prints grid dimensions (cols, rows, corners, cell size).
- `checkerboard samples blocks row block col offset suffix grids`: splits samples into
  train/test CSVs by block parity.
- `histogram [-b bins] grids...`: per-layer histograms (bin centers and fractions).
- `interpolate g1 g2 y1 y2 step outdir suffix`: linear interpolation between two grids.
- `csvtogrid CSV xcol ycol dimgrid out`: builds a 0/1 grid from CSV points.
- `subsample indir outdir step fmt`: subsamples grids at the given step.
- `reproject [-x -y -r -c -s -f] outdir grids...`: resamples grids to new dimensions.
- `filtersamples samples maid out`: drops points within the MADS distance and thins.
- `jiggle [-p pct] CSV`: adds random noise to layer values and writes a new CSV.
- `reduce indir outdir [targetcells]`: reduces grids to an interval chosen by valid
  cell count.
- `restrict [-s samples] [-p mads] [-P maxd] in out`: reduces grid values by sample
  distance.
- `randomsample n grids...`: draws random background points and prints coordinates and
  layer values.
- `jackauc species samplesdir`: prints sample point values and the fraction of cells
  below them, per jackknife grid.
- `eval predcsv presence absence`: prints AUC, correlation, squared error, and
  misclassifications.
- `csv2grid [-r rows] [-c cols] template CSV valuecol out`: builds a grid from a
  row/column index CSV.
- `mid griddir out`: writes a presence probability grid weighted by the central region
  of layer values.
- `getvalall griddir`: prints coordinates and values of cells with values in all
  layers, tab-separated.
- `randomsample3 n grids...`: draws random valid cells and prints coordinates and
  values.
- `nceasmonge pred samples suffix`: pairs predictions with sample ids and writes a CSV.
- `frombrt pred row col out`: writes a BRT prediction file as a grid.
- `limitingfactor` (run flag): after training, writes the limiting variable grid and a
  variable index table.

Against the Java baseline, correlation, sum, count, threshold, union, histogram,
dimensions, checkerboard, randomsample, restrict, reduce, eval, csv2grid, and mid match
exactly (within 5e-05 floating-point rounding); mask, coarsen, plus, subsample, and
reproject also match within rounding. FilterSamples and Jiggle use a time seed in Java
and are not reproducible; JackAUC works only when jackknife grids (`_j*.mxe`) exist.

## Docs

- `docs/consistency_report.md`: per-area porting consistency, remaining differences,
  reproduction.
- `docs/source_inventory.md`: original Java source inventory and porting status.
- `docs/migration_matrix.md`: Java class to Rust mapping table.
- `docs/numerical_parity.md`: numerical equivalence against the Java baseline.
- `docs/test_report.md`: regression tests and numerical equivalence report.
- `docs/build_guide.md`: build, run, and option guide.
- `docs/license.md`: original license and baseline commit (`963d0114`).
- `docs/porting_status.md`: per-class porting status against the GitHub repository.
- `docs/porting_roadmap.md`: step-by-step order for the remaining items.
- `docs/extra_features.md`: features added beyond the original.
- English mirrors of all docs live in `docs/en/`.

## License

The original Java source follows the MIT-style license of Steven Phillips, Miro Dudik,
and Rob Schapire, and the Rust port inherits it. The full text is in
`docs/license.md`.
