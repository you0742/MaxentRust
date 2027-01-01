# Original Java source inventory

Baseline source: `_javasrc` (clone of github.com/mrmaxent/Maxent). License: the
original is under a free-use license (Steven Phillips, Miro Dudik, Rob Schapire).

## density core

| Class | Role | Rust port |
|---|---|---|
| MaxEnt | entry point, GUI/headless branch | maxentrust-cli |
| Runner | training, prediction, output orchestration | maxent-core engine |
| Params/Parameters | parameter definition and reading | maxent-core params |
| Sample/SampleSet | sample points and sets | maxent-core samples |
| Feature hierarchy | feature computation | maxent-core features |
| FeaturedSpace | feature space, density, normalization | maxent-core space |
| Sequential | optimizer trainer | maxent-core sequential |
| Grid/GridIO/GridWriter | raster read/write | maxent-core grid |
| Project | projection and clamping | maxent-core engine project |
| AUC/Threshold/Evaluate | evaluation metrics | maxent-core space.auc |
| PermutationImportance | permutation importance | maxent-core output.permutation_importance |
| ResponsePlot | response curves | maxent-core engine.response |
| Explain/Convert/Csv/CsvWriter/Utils/ParallelRun | helpers | convert.rs, explain.rs, csv.rs, params::utils, thread queue |
| GUI | screen | maxentrust-gui |

## density/tools

Ported tools (command-line subcommands): Addconstant, Checkerboard, Coarsen,
Correlation, Count, Csv2Grid, CsvToGrid, Eval, FilterSamples, Histogram, Interpolate,
JackAUC, Jiggle, LimitingFactor, Mask, Mid, Novel, RandomSample, Reproject,
RestrictToOccupied, Scatter, SubSample, Sum, Threshold, Union, Plus, ToBoolean,
Dimensions.
The remaining internal devices are ported too: CsvOnePass lives in csv.rs,
PMedian, PMedianRand, NceasMonge, DeBiasedFeature, RandomSample2 and RandomSample3
are tools, FromBRTFormat is the tobrt subcommand, GetvalAll is the getval subcommand,
Node and NodePriorityQueue are the tool heap, and Reduce reproduces the target-cell-
count mode completely.

## Porting status

- Done: grids, samples, features, generators, feature space, optimization, AUC,
  projection, masking/Novel, response curves, contributions, jackknife, four output
  formats, replicate analysis, the auxiliary tools, CLI, GUI. The full status is in
  `docs/porting_status.md`.
- Not ported: the Swing GUI library (40 plot classes, 3 gnu/getopt, 4 gui/layouts,
  2 number fields), which does not affect computation or output. Nothing is in
  progress.