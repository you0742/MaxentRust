# Follow-up porting order

The baseline is the final status in `docs/porting_status.md`. The remaining items are
22 partial and 79 not ported, 101 in total. The order below follows dependency and
output impact.

Order principles:

1. Finish the tables (parameters, settings) that every later step reads first.
2. Follow the order feature generation and caching, then samples and CSV I/O, then
   grid types and binary I/O, because lower steps consume the results of higher ones.
3. Defer tool completion, new analyses, the viewer, and conversion/exceptions, which
   have the lowest user visibility, to the back.
4. Do not introduce Swing libraries that the run does not need.

Each step must pass comparison against the Java baseline output before the next step.

## Step 1 Parameters and settings (6)

Targets: Params, Parameters, Parameter, ParamsPre, GetIniValueParser, Utils.

Reason: the CLI, GUI, verification, and warnings all read this table. parameters.csv
based validation and warning text, and maxent.ini save/load, must match Java so that
adding options in later steps does not collide.

Verification: per-parameter default, valid range, and warning text comparison; identical
behavior after ini save and restart; consistent option mapping between CLI and GUI.

## Step 2 Feature pipeline (11)

Targets: FeatureGenerator, FeatureWithSamples, FeatureWithSamplesAsPoints,
ScaledFeature, ClampedFeature, SortedFeatureGenerator, CachedFeature,
CachedScaledFeature, BinaryFeature, ConstFeature, PolyhedralFeature.

Reason: complete the feature generation path and caching, make projection clamping
complete with ClampedFeature, and fill scaled features with ScaledFeature. Caching
speeds up replicate and jackknife re-evaluation.

Verification: active feature count and coefficient file row comparison; clamped
projection grid max diff at most 1e-6; identical training results with and without
cache.

## Step 3 Samples, CSV, sorting (7)

Targets: Extractor, Csv, CsvWriter, CsvOnePass, DoubleIndexSort, DoubleIterator,
FloatIndexSort.

Reason: background and test sample extraction, CSV quoting and escaping, and streaming
reading are the input of every output. Completing Extractor makes per-replicate sample
splits match Java exactly.

Verification: exact match of background and test points per replicate kind; CSV row and
column layout and quoting comparison.

## Step 4 Grid types and binary I/O (12)

Targets: GridByte, GridShort, GridInt, GridDouble, GridUbyte, GridSet, GridSetDummy,
GridSetFromFile, LazyGrid, RunLengthEncoding, and the two com/macfaq/io classes.

Reason: add per-type grids, .mxe binary I/O, and lazy loading so that the memory
behavior of large layers and multi-format I/O match Java. GridSet is the base of the
tools that handle layer sets.

Verification: .asc and .mxe round-trip comparison; lazy loading memory use;
GridSetFromFile loading result comparison.

## Step 5 Tool completion (3)

Targets: Getval, tools Utils, ToBRTFormat. Also complete the approximate modes of
LimitingFactor and Reduce.

Reason: fill the remaining holes in the tool surface. ToBRTFormat is the BRT inverse
transform output.

Verification: per-tool output comparison against Java; the approximate mode matches the
target cell count exactly.

## Step 6 Additional analysis (1)

Target: PermutationImportance.

Reason: an independent metric attached after the core is frozen. Reproduce the Java
permutation importance column and plot as they are.

Verification: permutation importance values and column order comparison.

## Step 7 Viewer and file selection (8)

Targets: Show, View, ShrunkGrid, GridZoom, Zoom, DirectorySelect, FileSelect,
FileEntry.

Reason: grid value viewing with zoom and pan, and the file selection widgets. The parts
rfd replaces only need to match in behavior.

Verification: viewer value display and zoom behavior; file selection path return
comparison.

## Step 8 Conversion and exceptions (4)

Targets: Convert, Explain, Explainold, TerminalException.

Reason: the conversion and explanation devices have the lowest user visibility, and
TerminalException only handles the exit path.

Verification: conversion output comparison; explanation text comparison; exit code
comparison.

## Items not introduced (49)

- 40 ptolemy: applet, servlet, plotML, demo. Not needed for the run, and the graph
  behavior is already reproduced by plot_png.
- 3 gnu/getopt: direct CLI argument parsing replaces them.
- 4 gui/layouts: Swing layout managers. egui layout replaces them.
- 2 DoubleNumberField, WholeNumberField: number input widgets. egui DragValue replaces
  them.

These items are part of the Java GUI library and are unrelated to computation and
output. They are revisited only if an interactive plot window or Swing-like widget is
needed.