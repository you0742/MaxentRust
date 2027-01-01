# Final porting status: comparison with the GitHub repository

Baseline repository: github.com/mrmaxent/Maxent, commit
`963d0114e05a39f92f832dfbe800c22442d9d8a6`, version MaxEnt 3.4.4
(`density.Utils.version`). The repository tree was taken commit by commit, the Java
files were enumerated, and the local copy `_javasrc` was compared path by path with no
differences.

The repository has 181 Java files: 85 in the `density` core, 43 in `density/tools`, 44
in `ptolemy`, and 9 others (`com/macfaq/io` 2, `gnu/getopt` 3, `gui/layouts` 4).

The corresponding Rust modules are `engine`, `features`, `grid`, `output`, `params`,
`plot_png`, `random`, `samples`, `sequential`, `space`, `tools` in `maxent-core`, plus
`maxentrust-cli` and `maxentrust-gui`.

Legend: ported = the matching module exists. Partial = only the core is ported. Not
ported = no match.

## density core (85 classes)

| Java class | Ported | Match |
|---|---|---|
| MaxEnt | ported | maxentrust-cli entry point |
| Runner | ported | maxent-core engine |
| Params/Parameters/Parameter/ParamsPre | ported | maxent-core params, CLI and GUI wiring |
| Sample/SampleSet/SampleSet2 | ported | maxent-core samples |
| Feature | ported | maxent-core features |
| LinearFeature/SquareFeature/ProductFeature | ported | features |
| ThresholdFeature/ThrFeatureGenerator/ThrGeneratorFeature | ported | features |
| HingeFeature/HingeFeatureGenerator/HingeGeneratorFeature | ported | features |
| ScaledFeature | ported | features scaled, min/max at creation |
| ClampedFeature | ported | features clamped, projection clamping |
| BinaryFeature/ConstFeature/PolyhedralFeature | ported | features binary, constant, polyhedral |
| FeaturedSpace | ported | maxent-core space |
| Sequential | ported | maxent-core sequential |
| Grid/GridDimension/GridIO/GridWriter | ported | maxent-core grid |
| GridByte/GridDouble/GridInt/GridShort/GridUbyte | ported | grid.rs type tag and per-type accessors |
| GridSet/GridSetDummy/GridSetFromFile | ported | maxent-core gridset |
| LazyGrid | ported | grid.rs LazyGrid row-wise lazy load |
| ShrunkGrid/GridZoom/Zoom | ported | maxent-core viewer: shrunk grid, zoom geometry, color ramp |
| Extractor | ported | select_background, fit sample extraction, allowpartialdata |
| Layer/LayerFeature | ported | features layer |
| Project | ported | engine project |
| AUC/Evaluate | ported | space.auc, tools.auc |
| ResponsePlot | ported | engine.response |
| PermutationImportance | ported | output.permutation_importance, permutationimportance subcommand |
| AvgStderr | ported | replicate analysis output |
| NceasApply | ported | tools.nceas_monge |
| Csv/CsvWriter | ported | csv.rs: quoting, European delimiter, field count check, column writing |
| DoubleIndexSort | ported | sorts.rs: exact reproduction of the Java quicksort |
| GetIniValueParser | ported | params::IniFile, GUI settings save and load |
| Getval | ported | tools.getval_all, getval subcommand |
| Threshold | ported | tools.threshold |
| Utils | ported | static part of params::utils |
| GUI | ported | maxentrust-gui |
| DirectorySelect/FileSelect/FileEntry | ported | viewer file lists (swd_species_names, list_layer_names), selection window is rfd |
| Display | ported | graph renderers plot_png and grid_png |
| Show/View | ported | Show -o: output.show_png, CLI show subcommand. View: maxentrust-gui viewer window |
| SwingWorker/MyProgressMonitor/MyScanner | ported | threads, progress, cancel, per-core slots |
| ParallelRun | ported | thread task queue and worker cap |
| Convert/Explain/Explainold | ported | convert.rs and explain.rs, CLI subcommands and GUI View click contributions |
| RunLengthEncoding | ported | gridio.rs RLE encode and decode |
| TerminalException | ported | convert.rs exit exception (message, cause) |
| DoubleIterator/FloatIndexSort | ported | sorts.rs helper iterator and float sort |
| DoubleNumberField/WholeNumberField | not ported | number fields |
| FeatureGenerator/FeatureWithSamples/FeatureWithSamplesAsPoints | ported | features and space Gen, background sample addition |
| SortedFeatureGenerator/CachedFeature/CachedScaledFeature | ported | space Gen and point value cache |

Summary: 74 ported, 5 partial, 6 not ported.

## density/tools (43 classes)

| Java class | Ported | Match |
|---|---|---|
| Addconstant/Checkerboard/Coarsen/Correlation/Count | ported | subcommands |
| Csv2Grid/CsvToGrid | ported | subcommands |
| DeBiasedFeature | ported | tools.debiased_feature |
| Dimensions/Eval/FilterSamples | ported | subcommands |
| FromBRTFormat/GetvalAll/Histogram | ported | subcommands |
| Interpolate/JackAUC/Jiggle | ported | subcommands |
| LimitingFactor | ported | limitingfactor subcommand, clamping completed |
| Mask/Mid/NceasMonge | ported | subcommands |
| Node/NodePriorityQueue | ported | tools heap |
| Novel | ported | engine.mess |
| PMedian/PMedianRand | ported | subcommands and core functions |
| Plus | ported | subcommand |
| RandomSample/RandomSample2/RandomSample3 | ported | subcommands |
| Reduce | ported | reduce subcommand, target cell count exact match |
| Reproject/RestrictToOccupied/Scatter | ported | subcommands |
| Stats/SubSample/Sum/Threshold/ToBoolean/Union | ported | subcommands |
| CsvOnePass | ported | csv.rs: lowercase header, tab delimiter, comma removal |
| ToBRTFormat | ported | tobrt subcommand |
| Utils | ported | helper, readEvalFiles comparison |

Summary: 43 ported, 0 partial, 0 not ported.

## ptolemy (44 classes)

The graph behavior is reproduced as is by the `plot_png` raster renderer, following the
Java PlotBox layout, ticks, legend, colors, and reverse drawing (the last dataset is
drawn behind).

| Java class | Ported | Match |
|---|---|---|
| MyPlot/Plot/PlotBox/PlotPoint | ported | plot_png layout, ticks, legend, reverse lines |
| The rest (applet, servlet, plotml, demo, gui, util) | not ported | Swing GUI library, not needed for the run |

Summary: 4 ported, 40 not ported.

## Others (9 classes)

| Java class | Ported | Match |
|---|---|---|
| com/macfaq/io/LittleEndianInputStream and OutputStream | ported | gridio.rs little-endian I/O |
| gnu/getopt/Getopt, GetoptDemo, LongOpt | not ported | direct CLI argument parsing |
| gui/layouts/AspectBoundable, BoundableInterface, PreferredBoundable, PreferredSizeGridLayout | not ported | Swing layout not needed |

Summary: 2 ported, 7 not ported.

## Overall summary

- Of the 181 Java classes, 122 are ported, 6 partial, 53 not ported.
- The not-ported items are feature cache variants, number fields, and the Swing GUI
  library; they do not affect the core model computation (training, prediction,
  projection, evaluation, replicate analysis, jackknife).
- The partial items keep the core behavior and omit only side devices.

## Behavioral equivalence (final check)

- Training order, random numbers, loss, gain, and the coefficient file match Java
  exactly or within floating-point error.
- Prediction grid max diff 1e-6 (Cumulative 0.003), jackknife 40 gains 5e-05, projection
  and MESS 5.1e-05.
- Replicate analysis: splits and background points exact match, summary grid values
  match at value level, summary PNG probability range 0-1.
- Response curves: blue ±standard-error band filled, then the red mean line; thumbnail
  X-axis labels only at the two ends.
- Omission and ROC: the black predicted-omission line (random diagonal) is behind the
  band, like the Java reverse drawing.
- Jackknife trains right after each replicate; the summary is the replicate mean (the
  base jackknife is skipped when replicates exist).
- The 27 auxiliary tool subcommands match exactly or within 5e-05 (FilterSamples and
  Jiggle are not reproducible because Java uses a time seed).

The check commands are in `docs/build_guide.md`, the numerical comparison in
`docs/test_report.md` and `docs/consistency_report.md`, and the porting order of the
remaining items in `docs/porting_roadmap.md`.

## Step 1 completion record: parameters and settings (6)

- Targets: Params, Parameters, Parameter, ParamsPre, GetIniValueParser, Utils.
- Prior state: the CLI took only some flags through ad-hoc parsing, the GUI settings
  were a hardcoded struct, and the ini handled only plain key=value.
- New: `maxent-core/src/params.rs` ports the six Java classes as they are. It embeds
  parameters.csv and reads definitions, defaults, allowed values, ranges, and levels
  like Java; reproduces abbreviation, key=value, no/dont prefixes, optional key parsing,
  initialization errors, bias, predistribution and re-evaluation-type side effects,
  toggle selection, command-line text, section ini, and the static part (version,
  warnings, log, exit, seed rules).
- Files changed: `maxent-core/src/params.rs` (new), `maxent-core/src/lib.rs`,
  `maxent-core/src/samples.rs` (species and layer names),
  `maxent-core/data/parameters.csv` (copy), `maxentrust-cli/src/main.rs`,
  `maxentrust-gui/src/main.rs`, `maxent-core/tests/params.rs` (new).
- Comparison: against the Java baseline `_jarout4` and a single run, the first seven
  columns of the result row (species, samples, gain, iterations, AUC, background) and
  the coefficient file match. The differences are the documented AUC rounding (0.8180
  vs 0.8179) and the threshold interpolation columns only.
- Tests: the 8 tests in `tests/params.rs` (csv definitions, parsing, abbreviations and
  errors, command-line text, bias side effects, ini round trip, toggles, repository
  data selection) pass.
- Regression: the 4 tests in `tests/regression.rs` and the 1 in `tests/slots.rs` pass.
- Differences: Java picks the seed from a boolean randomseed while the old CLI took an
  integer value. Changed to the Java rule (time seed when true, 0 when false). The
  output directory default is the current directory like Java. The layers argument
  accepts SWD files as well as directories.
- Resolution: the differences above were confirmed against the Java original and
  applied.
- Remaining: grid loading of SWD file layers is attached in a later step (grid set).
  The GUI settings window still has hardcoded fields; the csv-based table is a later
  step.
- Status: COMPLETE.

## Step 2 completion record: feature pipeline (11)

- Targets: FeatureGenerator, FeatureWithSamples, FeatureWithSamplesAsPoints,
  ScaledFeature, ClampedFeature, SortedFeatureGenerator, CachedFeature,
  CachedScaledFeature, BinaryFeature, ConstFeature, PolyhedralFeature.
- Prior state: threshold and hinge generators and the scale and clamp wrappers and the
  categorical binary feature existed, but the point value cache, polygonal features, and
  constant values were missing and the generator interface was undocumented.
- New: `Gen` got the same point value cache as the Java CachedFeature, and sorting and
  expectation computation now use the cache. Added polygonal features (name ^p, value
  (v-v*v)/4) and constant feature values, and polygonals are seen as squares like the
  Java getType. The polyhedral parameter was wired into the engine.
- Files changed: `maxent-core/src/features.rs`, `maxent-core/src/space.rs`,
  `maxent-core/src/engine.rs`, `maxentrust-cli/src/main.rs`,
  `maxent-core/tests/features.rs` (new).
- Comparison: the coefficient file and result row of the base run show only floating
  point accumulation differences up to 2.3e-10 relative and number format differences
  against the Java `_jarout4` (the result row difference is the same six columns: AUC
  rounding and threshold interpolation). With polyhedral=true the ^p features enter the
  coefficients as =min,max.
- Tests: the 4 tests in `tests/features.rs` (polygonal value, name, kind; constant
  value; cache match; binary first category) pass.
- Regression: `tests/regression.rs` 4, `tests/slots.rs` 1, `tests/params.rs` 8 pass.
- Differences: Java uses CachedScaledFeature when doCache is on, while Rust always uses
  the cached value. The values are the same and only re-evaluation is reduced.
- Resolution: the identity of training results with and without cache is pinned by a
  regression test.
- Remaining: none. The next step is samples, CSV, sorting.
- Status: COMPLETE.

## Step 3 completion record: samples, CSV, sorting (7)

- Targets: Extractor, Csv, CsvWriter, CsvOnePass, DoubleIndexSort, DoubleIterator,
  FloatIndexSort.
- Prior state: sample reading was simple comma splitting, sorting used the Rust stable
  sort, and the CSV write format was built directly by the output module. Quoted
  fields, the European delimiter, and the tie order peculiar to the Java quicksort were
  not reproduced.
- New: `csv.rs` got the Java Csv (quoted and newline fields, European semicolon
  detection, field count mismatch warning), CsvOnePass (lowercase header, tab
  delimiter, numeric comma removal), and CsvWriter (minimum 4 fraction digits, quoting
  of fields containing commas, header rewrite when columns are added). `sorts.rs` ports
  the Java DoubleIndexSort and FloatIndexSort quicksort and DoubleIterator, and split
  permutations, feature update order, contribution tables, and spatial filter index
  sorting now use them. The three sample reading functions and the tool CSV reading got
  the Java tokenizer, and the allowpartialdata flag was wired into the engine and CLI.
- Files changed: `maxent-core/src/csv.rs` (new), `maxent-core/src/sorts.rs` (new),
  `maxent-core/src/lib.rs`, `maxent-core/src/engine.rs`,
  `maxent-core/src/sequential.rs`, `maxent-core/src/output.rs`,
  `maxent-core/src/tools.rs`, `maxent-core/src/samples.rs`,
  `maxent-core/src/space.rs`, `maxentrust-cli/src/main.rs`,
  `maxent-core/tests/csv_sorts.rs` (new).
- Comparison: the Rust output is byte-identical before and after the step 3 changes
  (99 coefficient rows, same result row). The coefficient difference against the Java
  `_jarout4` is floating point accumulation up to 2.3e-10 relative and number format,
  and the result row difference is the same six columns as before.
- Tests: the 15 tests in `tests/csv_sorts.rs` (five Java tie order cases, quoting,
  European, field count, one-pass reading, write format, iterator) pass. Regression 4,
  slots 1, params 8, features 4 also pass.
- Differences: the Java FloatIndexSort is used only in the commented Project.toCumulative,
  so Rust has no call path either; it was only ported. The CsvWriter append mode is not
  used in the Rust path where the output module rewrites everything each time.
- Resolution: the Java quicksort tie order was matched by running the Java original
  through jjs and copying the index order of five inputs. The signed index underflow
  (Java lets c go down to -1) was reproduced by making the loop variable isize.
- Remaining: none. The next step is grid I/O.
- Status: COMPLETE.

## Step 4 completion record: grid types and binary I/O (12)

- Targets: Grid, GridDimension, GridIO, GridWriter, GridByte, GridDouble, GridInt,
  GridShort, GridUbyte, LazyGrid, RunLengthEncoding, and the com/macfaq/io little-endian
  streams. GridSet, GridSetDummy, and GridSetFromFile were ported together.
- Prior state: grids read and wrote only .asc and the only type was FLOAT. .mxe, .grd,
  and .bil could not be read or written, and there was no lazy load or point list CSV
  loader.
- New: `grid.rs` got read_grid with the extension branches of the Java
  GridIO.readGrid (.asc/.mxe/.grd/.gri/.bil), .mxe read and write (GZIP without magic
  plus 1024-byte blocks, big-endian values), .grd and .bil read and write (little
  endian, two GRD headers), row-wise lazy load LazyGrid (.asc, .mxe, .grd), and
  per-type accessors (eval_short, eval_byte, eval_int, eval_double, eval_ubyte,
  eval_typed). The five per-type grids are matched by the grid_type tag and accessors
  on Grid instead of separate subclasses. `gridio.rs` got endianness primitive I/O, .mxe
  block framing and stream reader, IniFile and BilHeader parsers, grd_type_name_of, and
  the Java RunLengthEncoding compress, decompress, and compression ratio. `gridset.rs`
  got GridSet, GridSetDummy, and GridSetFromFile (skipping missing rows, coordNames and
  coords). The missing contract is like Java: stored value NaN, has_data is
  !is_nan && != nodata, and writes put the nodata value in !has_data cells. DOUBLE
  grids keep the stored value as the original f64 and only at, sample, and eval_typed
  cut to float like the Java eval.
- Files changed: `maxent-core/src/grid.rs`, `maxent-core/src/gridio.rs` (new),
  `maxent-core/src/gridset.rs` (new), `maxent-core/src/lib.rs`,
  `maxent-core/Cargo.toml` (flate2), `maxentrust-cli/src/main.rs` (three layer loading
  sites), `maxent-core/src/output.rs` (two projection and summary loading sites),
  `maxentrust-gui/src/main.rs` (one layer loading site),
  `maxent-core/tests/grid_io.rs` (new), `maxent-core/tests/cross_java.rs` (new).
- Comparison: the cached bio1.mxe written by Java (661x872 FLOAT, nodata -9999) is read
  by the Rust reader with the same values as Java (dimensions, corners, cell values
  match), and the .mxe and .grd written by Rust are read by the Java GridIO.readGrid
  with the same values. The DOUBLE .mxe has a Java-side limitation: the Java reader
  warns "compressed double grid not yet implemented" and then crashes in the column,
  and the first row values (1.25, 2.5) match. The full Rust run output before and after
  step 4 (out4 vs out5) is byte-identical in six files.
- Tests: the 10 tests in `tests/grid_io.rs` (.asc and .mxe round trip, SHORT and BYTE
  round trip, .grd and .bil round trip, Java cached .mxe read, LazyGrid .asc and .mxe,
  GridSetFromFile loading, RLE round trip and ratio, read_grid branches) and the 1 test
  in `tests/cross_java.rs` pass. Regression 4, slots 1, params 8, features 4, CSV and
  sorting 15 also pass.
- Differences: Java cannot read a compressed DOUBLE grid and crashes after the warning,
  while Rust reads it normally. It is a Java-side limitation and the values match, so it
  was not reproduced in Rust. LazyGrid, like Java, reads the first row ahead and then
  flows row by row up to the requested row.
- Resolution: the .mxe block format was fixed against the Java original and jjs
  measurements (magic AC ED 00 05, length 0x77+1 byte when 255 or less, otherwise
  0x7a+4 bytes big endian, reads past the block boundary).
- Remaining: ShrunkGrid, GridZoom, and Zoom (shrunk grid) are not ported, and Java also
  defaults to maxRowsAndCols=-1 so they are not used in the actual training path. The
  next step is loader wiring (GetsGrid and others).
- Status: COMPLETE.

## Step 5 completion record: tool completion (3 plus 2 approximate)

- Targets: Getval, tools Utils, ToBRTFormat. Also completed the approximate modes of
  LimitingFactor and Reduce, and refined the number format compatibility just before
  the final output. Negative zero had been turned into positive zero. The ASC header
  alignment and scientific notation differed from the Java GridWriter.
- New: `extractor.rs` got the Java tie rules. java_double_tie_even decides ties by
  exact agreement between the truncated value and the truncated value plus one (not by
  prefix), and lowers 1 when the Rust last digit is odd. increment_last handles carry
  propagation, runs of 9, the '1' prepend on carry overflow, and skipping sign and
  decimal point. exact_decimal removes i128 overflow with string-based multiplication
  (mul_small_str) and puts leading zeros after the decimal point when int_len is 0 or
  less. format_brt in `brt.rs` expands the shortest decimal notation and then rounds
  with HALF_EVEN in round_fixed, preserving negative zero. write_asc in `grid.rs`
  aligns the header with spaces and writes NODATA_value as an integer like the Java
  GridWriter; integer-type grids are written as integers and FLOAT/DOUBLE in scientific
  notation `0.#####E0` (shortest decimal notation with 5 fraction digits, HALF_EVEN).
  ToBRTFormat moved to the tobrt subcommand (species filter, background count, prefix,
  train/pred CSV and index.mxe output). LimitingFactor puts clamp (clamp_ranges) into
  feval to reproduce doClamp=true (default). Product, square, and polyhedral bases use
  the linear feature range, Scaled is cut to [0,1], and a hinge becomes 1 when the raw
  value exceeds max. Reduce reproduces the target cell count mode completely
  (interval=sqrt(countData/targetSize), nearest-cell aggregation). Getval and Eval moved
  to the getval and eval subcommands. limiting.png matched the Java Display CLASS color
  table and the nodata black background.
- Files changed: `maxent-core/src/extractor.rs` (tie, increment, exact decimal,
  getval_lines and unit tests), `maxent-core/src/brt.rs` (format_brt, parse_lambdas,
  Lambdas.clamp_ranges, feval clamp, limiting_factor, eval_results, read_eval_files,
  auc_with_kappa, correlation, PNG nodata), `maxent-core/src/grid.rs` (write_asc,
  java_scientific), `maxent-core/src/engine.rs`,
  `maxentrust-cli/src/main.rs` (getval, tobrt, limitingfactor, eval, reduce
  subcommand wiring).
- Comparison: compared against the Java baseline `_t5out`. getval data matches (261
  rows, diff=0, Java warning row excluded). tobrt train 361 rows and pred 144338 rows
  all match (diff=0). limitingfactor limiting.asc header and all 661 data rows match
  (cells=0). reduce matches the dimensions and cell values of 20 MXE files (diff=0) and
  for target 50000 reduced to a 514x390 grid like Java. eval matches all 13 fields:
  AUC, correlation, squared error, prevalence, max kappa, threshold, three log losses,
  and misclassifications. brt_index.mxe matches 576392 cells (diff=0). limiting.png
  matches the fixed colors (0-9) in 57345 cells and the nodata black background.
- Tests: added 11 inline unit tests to extractor and brt. Ties cover even/odd last
  digits, positive/negative, and consecutive digits; precision covers 0.001, 0.0001,
  very small/large values, and beyond i128; negative zero covers +0.0, -0.0, and
  positive/negative zero rounding; boundaries compare the three values before, exact,
  and after as Java vs Rust strings. The whole cargo test suite of 54 tests passes.
- Regression: the train 70 row and pred 128 row mismatch is preserved as regression
  data (tests/regression.rs). After the fix the whole train/pred CSV matches and the
  previously matching rows stay matching.
- Differences: Java ties choose the even last digit (jjs measurements: last 2 goes down,
  last 8 goes up) while the raw Rust output rounded up on ties. The exact double value
  of 0.0005 is larger than 0.0005 and 1.2345 is smaller, so Java HALF_EVEN rounds them
  to 0 and 1.234, and Rust now matches. The getval warning "Warning: interpreting LAT
  column of sample file as latitude" goes to stdout in Java and stderr in Rust. Classes
  10-19 of limiting.png are time-seed random colors and cannot be reproduced, and the
  legend overlay differs.
- Resolution: the Java tie rule, the .mxe block format, the GridWriter format, and the
  doClamp clamp rule were fixed against jjs measurements and the original and applied.
  The `-0` to `0` substitution line was removed to preserve negative zero. Tie decision
  and decimal conversion are not duplicated and are done in one place only.
- Remaining: the random colors and legend of limiting.png are time-seeded and not
  reproducible. The getval warning output stream differs (Java stdout, Rust stderr).
  Neither affects numeric or grid output. The next step is PermutationImportance.
- Status: COMPLETE.

## Step 6 completion record: permutation importance (1)

- Target: PermutationImportance.
- Prior state: the permutation importance computation was already inline in
  result_line of output.rs and wrote the result CSV columns and the HTML contribution
  table, but the status table said not ported. The permutation logic was only inside
  result_line and could not be reused, and there was no Java-like standalone tool entry.
- New: the permutation importance logic was extracted into the shared function
  output.permutation_importance. With a fixed seed (11111) it makes one permutation per
  variable, shuffles that column, and takes the difference from the original AUC. The
  differences are clamped below 0 and normalized to sum 100. The random generator is
  shared across the variable loop so it consumes randomness in the same order as Java.
  result_line calls this function. Added the permutationimportance subcommand that
  reproduces the Java PermutationImportance.go(args): it takes two presence/background
  SWD files and a lambda file and prints a "name value" row per variable.
- Files changed: `maxent-core/src/output.rs` (permutation_importance shared function,
  result_line call, unit tests), `maxentrust-cli/src/main.rs` (permutationimportance
  subcommand wiring).
- Comparison: the internal computation matches the Java baseline `_jarout4` exactly in
  the 20 permutation importance columns of the result CSV, with the same column order
  (bio1 1.7015, bio10 39.5850, bio14 11.8986, …, elev 4.0398). The standalone tool,
  with presence and background SWD (260 and 1000 points) dumped from the fitted engine
  and the Java baseline lambda file, matches the Java standalone tool on all 20
  variables and equals the internal computation values.
- Tests: added 1 unit test for the shared function. It checks normalization (sum 100),
  non-negativity, fixed seed determinism, and zero importance for a constant variable.
  The whole cargo test suite of 55 tests passes.
- Regression: the 4 tests in tests/regression.rs pass. After the refactor the train/pred
  CSV and the permutation columns of the result CSV still match.
- Differences: the standalone tool first showed a tiny difference of about 0.02-0.08
  when compared with a lambda file from another run (Kaloula_borealis_0.lambdas); with
  the lambda file of the same model it matches exactly.
- Resolution: the cause was fixed to the lambda file itself. The two files have
  different normalization ranges (bio1: 5.8875-15.875 vs 5.4167-15.9792), confirmed by
  comparing all 99 rows, and the first sample row evaluation differed by about 4.5e-9
  (Java 0.2346993088722229 vs Rust 0.23469931334120064). It is a coefficient difference
  of different model fits, not the evaluation path, and the shared function uses the
  same random stream and permutation logic as the internal computation.
- Remaining: none. The next step is the viewer and file selection (step 7).
- Status: COMPLETE.

## Step 7 completion record: viewer and file selection (8)

- Targets: ShrunkGrid, GridZoom, Zoom, DirectorySelect, FileSelect, FileEntry, Show,
  View.
- Prior state: there was no shrunk grid, no zoom and pan geometry, no color ramp, and
  no file list, so Show and View were not ported. File selection was only replaced by
  rfd with no list or name cleanup logic, and LazyGrid silently returned wrong rows when
  read backwards.
- New: `maxent-core/src/viewer.rs` ports the pure logic of the six Java classes.
  ShrunkGrid shrinks the grid by the ceil of the smaller of the two ratios (as in the
  Java original) and wires eval and has_data to the double cells of the original grid.
  ZoomView carries the Java Zoom recenter, zoom factor, diagonal move (sweep), and
  screen mapping (view, gridrow, gridcol, row2y, col2x). grid_zoom_color reproduces the
  Java GridZoom.showColor red to yellow to green to cyan to blue ramp and the missing
  black. sanitize_species_name and swd_species_names reproduce the species name cleanup
  of the Java SampleSet/FileSelect, and list_layer_names reproduces the suffix cutting
  and sorting of DirectorySelect.getFiles. `output.rs` got the flat-mode renderer
  show_png of the Java Show -o. It draws with min/max excluding missing values and the
  Java correction rules (tiny min when max==100, min>0 && max/min>1e15, logistic snap
  to 0-1 with 11 legend entries), the least overlapping legend position among the four
  corners, legend width from the measured Dialog font width table, and labels in the
  shortest decimal notation plus HALF_EVEN (reusing extractor.exact_decimal and
  brt.round_fixed). Added the show subcommand to the CLI (sibling PNG after stripping
  the .asc/.mxe extension, -O for the output folder) and the View window to
  maxentrust-gui: grid selection (output folder .asc/.mxe list, file selection), pan,
  zoom in, zoom out, and recenter buttons, and row, column, and value display on click,
  placed like the Java View toolbar. LazyGrid::eval now errors on backwards reads like
  Java.
- Files changed: `maxent-core/src/viewer.rs` (new), `maxent-core/src/lib.rs`,
  `maxent-core/src/output.rs` (show_png, legend helpers, unit tests),
  `maxent-core/src/extractor.rs` (exact_decimal visibility),
  `maxent-core/src/brt.rs` (round_fixed visibility), `maxent-core/src/grid.rs` (LazyGrid
  backwards read error), `maxentrust-cli/src/main.rs` (show subcommand),
  `maxentrust-gui/src/main.rs` (View window, Viewer state),
  `maxent-core/tests/viewer_java.rs` (new).
- Comparison: against Java measurements (_tmp_view7.js) the shrunk grid (limit 300
  gives 220x290, cell 0.025, eval(110,145)=11.162500381469727; limits 400 and 500 give
  330x436, cell 0.0166666666666666, eval(165,218)=11.329170227050781), the color ramp
  (minmax 0-16.104169845581055, cell (330,436) gives (208,255,0), missing gives black),
  the zoom geometry (factor 1.0169491525423728, start -5,-6, 2x gives 0.5084745762711864,
  start 148,197, round-trip mapping), and the file list (20 bio1-elev, species name
  [Kaloula_borealis]) are pinned by the 4 tests in tests/viewer_java.rs. Show -o on
  bio1.asc (661x872) matches the Java bio1.png in grid and swatch pixels, and only the
  legend glyphs differ due to font replacement (all 5333 mismatched cells are in the
  legend glyph area). The model grid (Kaloula_borealis.asc, logistic snap, 11 legend
  entries) has all 656 mismatched cells in legend glyphs, and bio1.asc (with negatives)
  has all 997 in legend glyphs.
- Tests: added 8 unit tests in viewer.rs (shrink interval, cell read, recenter, zoom
  factor, screen mapping, diagonal move, color ramp boundaries, species name cleanup,
  file list), 4 Java comparisons, and 1 legend label unit test (14 Java-measured labels
  and six scientific notations "0.#E0", binary rounding 4.955 to 5, 0.125 to 0.12,
  2.675 to 2.7). The whole cargo test suite of 68 tests passes.
- Regression: the 4 tests in tests/regression.rs pass and the train 361 row and pred
  144338 row comparison is kept. The 10 grid I/O tests pass after the LazyGrid fix.
- Differences: the Java legend swatch height is fm.getHeight()+2 and the Dialog 11
  height is 18, not 16 (measured: row boundaries at 18 spacing). It was first set to 16
  and the swatch was off; 18/28/36 were fixed by measurement. Legend glyphs are drawn
  with bitmap characters instead of the Java Dialog and do not match pixel by pixel.
  Grid pixels and swatch colors and positions match exactly.
- Resolution: the Java Show -o output was run through jjs and compared pixel by pixel,
  and the legend geometry (swatch (xOffset+4, y), text (xOffset+6+height, y+height-2),
  least overlapping of the four corners) and font widths were fixed by measurement. The
  scientific notation labels match Java under HALF_EVEN on the exact binary value
  (0.0012 to 1.2E-3 after reconfirming the one-significant-digit rounding rule).
- Remaining: none. The next step is the conversion and explanation devices (Convert,
  Explain).
- Status: COMPLETE.

## Step 8 completion record: conversion and explanation devices (4)

- Targets: Convert, Explain, Explainold, TerminalException.
- Prior state: Convert had no batch conversion and grids had to be run one by one;
  Explain and Explainold had no contribution computation so the per-variable
  contributions of a clicked point could not be seen; TerminalException had no match.
- New: `convert.rs` ports the batch conversion (convert), efficient-mode reading
  (read_efficient), csv merging (to_csv), exit exception (TerminalException), and csv
  value format (format_csv_value) of the Java density.Convert. `explain.rs` ports the
  core computation of the Java density.Explain and Explainold (sample average file,
  prediction grid average, the logit and per-variable contributions of one clicked
  point). Added the CLI subcommands convert[-t] indir insuffix outdir outsuffix,
  explain[-c][-l lambdafile] predFile predDir [row col], and explainold[-l lambdafile]
  predFile predDir [row col]. The GUI View window prints the per-variable contributions
  and logit of a clicked point together when the prediction grid has sibling .lambdas
  and _sampleAverages.csv (predictors are read from the layers directory on the first
  click).
- Files changed: `maxent-core/src/convert.rs` (new), `maxent-core/src/explain.rs`
  (new), `maxent-core/src/lib.rs`, `maxent-core/src/engine.rs` (interp_cumulative
  visibility), `maxent-core/src/output.rs` (sample prediction cumulative interpolation
  replaced by the engine threshold index), `maxent-core/src/brt.rs`
  (format_java_decimal, java_double_string), `maxent-core/src/grid.rs` (write_asc,
  java_scientific carry fix), `maxent-core/src/csv.rs` (CsvWriter first row only CRLF),
  `maxent-core/src/textio.rs` (crlf, write_crlf, date_string shared),
  `maxentrust-cli/src/main.rs` (convert, explain, explainold subcommands, tool writes
  CRLF), `maxentrust-gui/src/main.rs` (Viewer contributions, Contrib).
- Comparison: 13 Java Convert pairs match (.gri binary hash, .grd header, .mxe payload
  and OS byte, in.csv row content), and .grd matches except the Created line (run
  time). Of the six standard run files, sampleAverages.csv, omission.csv, and
  maxentResults.csv match byte for byte. explain and explainold match the Java jjs
  baseline and the clicked point (330,436) logit (-2.259299421839909) and the 20
  per-variable contributions exactly. The sample prediction cumulative column matches
  the Java raw2cum threshold index interpolation within 4.3e-6.
- Tests: added 5 unit tests in explain.rs (logit and contributions, sum f32 rounding,
  missing variable contribution 0, average computation, path rules), 5 in convert.rs,
  and 2 java_scientific carry regressions. The 35 core library tests pass and the whole
  cargo test suite passes.
- Regression: the 4 tests in tests/regression.rs pass and the train and pred CSV
  comparison is kept. The three previously matching files still match in the standard
  run re-comparison.
- Differences: the sample prediction asc has a max relative diff of 9.9e-6 in 1181
  cells (last-digit floating point accumulation, example row 12 cell 449 Java
  8.76277E-3 vs Rust 8.76278E-3), lambdas has a last-digit difference in bio3 (Rust
  -0.6956426496505617 vs Java -0.6956426496517399), and the sample prediction raw and
  clglog keep last-digit floating point differences. The .grd Created line depends on
  run time, so only the format matches the Java Date.toString structure and the value
  differs. The bio3 of the GUI VAL row differs in the last digit between the Java float
  notation (29.785720825195312) and the Rust f64 notation (29.785720825195313).
  maxent.log, html, and the three plot PNGs are not written by Rust (included in the 57
  not ported, outside the step 8 scope).
- Resolution: the sample prediction cumulative column was changed from local
  interpolation (all background weights) to the engine threshold index
  (interp_cumulative), matching the Java raw2cum interpolation (diff 0.056 to 4.3e-6).
  java_scientific was fixed to add 1 to the exponent only when the rounding carry
  pushes a new leading "1" (previously it added 1 unconditionally to every cell, a
  10x error). The explain logit and contributions match Java exactly by rounding the
  sum to f32 and the sample averages to f32 (reproducing the mapGrid.eval cast), because
  the Java outGrid.eval returns float. Line endings were unified to the Java PrintWriter
  \r\n through Rust textio::crlf, and CsvWriter now follows the Java rule of CRLF only
  for the header (first row) and LF for data rows. The .mxe gzip header OS byte was set
  to 0 and now matches Java byte for byte.
- Remaining: the last-digit floating point differences (asc 1181 cells, lambdas bio3,
  sample prediction raw and clglog) are kept as floating point error left by training
  accumulation (existing decision). The .grd Created line depends on run time.
  maxent.log, html, and the three plots are not ported. The last-digit notation
  difference of bio3 in the GUI VAL row comes from the Java float notation quirk.
- Status: COMPLETE.

## Step 9 completion record: log, HTML, plots (output that only Java had)

- Targets: maxent.log, the species HTML, and the three plots (prediction picture,
  omission, ROC).
- Prior state: Rust did not write maxent.log, the HTML, or the three plots in the
  standard run.
- New:
  - `log.rs` got a global buffer matching the static log of the Java density.Utils
    (echoln/echo/reportMemory/reportDoing); lines are collected during the run and
    flushed to maxent.log at the output writing step. "Time since start" is inserted
    automatically after one second and reportMemory only matches the format (JVM heap
    numbers are not reproducible).
  - The verbose log of the Java Sequential was wired into the training loop of
    `sequential.rs` (Initial loss, per-iteration describeIteration, NewtonStep,
    increaseLambda, Search, Undoing, Loss was, Undoing contribution, Zeroing out,
    Converged, Terminated). The reportTime clock is the run() start time like Java, at
    millisecond precision.
  - `engine.rs` got the species name, the regularization value text, and verbose, and
    the logs "Making features", "makeFeatures", "{species}: ", Regularization values, N
    samples, Density, linearPredictor, Deactivating, FeaturedSpace, Sequential,
    Extracting random background, and Adding samples to background were wired in the
    Java order.
  - `main.rs` got writeLog (Command line used/repeat, Species/Layers/Layertypes,
    changed parameters), getSamples memory, Resulting gain, Projecting..., Writing
    file, Writing {plot}, Ending, and the maxent.log write.
  - `output.rs` got write_standard_html, which writes the HTML in the order of the Java
    startHtmlPage to writeHtmlDetails (omission/area section, threshold table, picture
    section, Explain note, contribution table, raw data and parameter section). The
    threshold table has nine rules, the contribution table is descending, and the
    settings lines carry the changed parameters and the two command lines.
  - `output.rs` got write_standard_plots, which draws the omission and expected area
    and ROC plots of the Java initPlots/addPlotPoints/writePlots at 700x450. The series
    colors follow the Java _colors order (red area, blue training omission, cyan test
    omission, black expected omission) and the start points are omission (0,0) and ROC
    (1,1), the end points (100,0)/(100,1) and (0,0). The prediction picture
    plots\<species>.png uses the existing grid_png_pts (ShrunkGrid plus Display
    approximation).
- Refactor: the sweep was extracted into `sweep_points` plus
  `omission_rows_from_pts`, contributions into `contributions_vec`, threshold rules into
  `rules_best`, and the max AUC into `space.auc_max`, so result_line and the HTML use
  the same computation. result_line's inline loop was replaced by helper calls and
  maxentResults.csv still matches byte for byte.
- Files changed: `maxent-core/src/log.rs` (new), `maxent-core/src/sequential.rs`,
  `maxent-core/src/engine.rs`, `maxent-core/src/space.rs` (auc_max),
  `maxent-core/src/output.rs` (write_standard_html, write_standard_plots, helpers),
  `maxent-core/src/plot_png.rs` (reuse), `maxentrust-cli/src/main.rs` (log and HTML
  wiring).
- Comparison: in the standard run with verbose=true, maxent.log has the same 3662 lines
  as Java (_jarout4), and excluding the time, memory, and Date-dependent lines and the
  time values of reportTime/describeIteration, the structure and text match (the only
  remaining difference is wall-clock time). The HTML matches Java in section order,
  wording, and table structure; only the creation date, elapsed time, absolute paths,
  and feature type order (Java HashSet order) differ. The three plots match Java in
  dimensions (700x450, 872x661), layout, colors, series, legend, and axis ticks; the
  font is a 5x7 bitmap approximation, so byte equality is not the target.
- Debug cleanup: removed the MAXENT_DUMP_IT, MAXENT_DUMP_LAM, MAXENT_TRACE,
  MAXENT_DUMP, MAXENT_AUC8, GENCNT, and GENCNT blocks and the temporary artifacts
  (_fixdiff2).
- Tests: the core library and regression tests pass (the full run is recorded
  separately).
- Remaining: the maxent.log time values, the HTML date, time, absolute paths, and
  feature type order, the plot font, and the .grd Created line depend on the run
  environment, so the values differ (the formats match).
- Status: COMPLETE.

- Build icon: `assets/icon.ico` (16-256px), drawn by `assets/make_icon.py`, is inserted
  into the executable resource by the build.rs of maxentrust-cli and maxentrust-gui
  with winres. On Windows both executables show the icon resource. The GUI passes the
  compiled-in icon.rgba to the viewport as the window icon, so the title bar and
  taskbar icons are the same.
- Extra features document: the features the Java original does not have (presets,
  multicore, theme, Korean font, settings persistence, overwrite confirmation, viewer,
  help, build icon) are collected in `docs/extra_features.md`.
- English docs: English mirrors of the docs above live in `docs/en/` and
  `README_en.md`.
## Step 10: Projection-only runs and restore verification

- Projection-only checkbox: sits on the theme row, right after the Auto combo.
  When checked, Run skips training and projects with the `<species>.lambdas`
  coefficients file in the output directory; if the base model is missing (as
  after a replicate run that wrote no base file), it projects every replicate
  model and combines the results into summary grids. The overwrite
  dialog is skipped because nothing is deleted. Not present in the Java original.
- Restore path: `Engine::from_lambdas` rebuilds the coefficients into the same
  feature chains as training (clamped bases, scale wrappers, hinges) and restores
  entropy with the same density scheme (unnormalized density stored). The point
  set is redrawn in training order (background plus extra samples) via
  `Engine::collect_pts`. A unit test compares the restored projection with the
  trained projection cell by cell.
- Two bug fixes: the sweep no longer loops forever when non-finite densities tie
  (release builds used to pile up rows and blow memory), and the small-grid PNG
  colorbar is clipped instead of underflowing when top > bot.

## Step 11: Projection folder choice dialog

- Picking a folder with the projection Browse expands it into the leaf subfolders
  that directly contain .asc files and opens a checkbox dialog (all checked by
  default). Chosen leaves are projected into subfolders under the output
  directory that mirror the selected root's structure; a single folder is written
  starting at the selected folder's name. One worker (up to four) takes each
  folder and projects in parallel; interrupted runs skip already-merged folders.
  When more than 100 leaves
  are found the status line shows the count. The expansion rule is
  `expand_projection`, covered by a unit test against the real data folders.
  Not present in the Java original.
