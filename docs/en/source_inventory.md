# Original Java source inventory

Baseline source: `_javasrc` (clone of github.com/mrmaxent/Maxent). License: the
original is under a free-use license (Steven Phillips, Miro Dudik, Rob Schapire).

## density core

| Class | Role | Rust port |
|---|---|---|
| MaxEnt | entry point, GUI/headless branch | maxentrust-cli |
| Runner | training, prediction, output orchestration | maxent-core engine |
| Params/Parameters | parameter definition and reading | in progress |
| Sample/SampleSet | sample points and sets | maxent-core samples |
| Feature hierarchy | feature computation | maxent-core features |
| FeaturedSpace | feature space, density, normalization | maxent-core space |
| Sequential | optimizer trainer | maxent-core sequential |
| Grid/GridIO/GridWriter | raster read/write | maxent-core grid |
| Project | projection and clamping | in progress |
| AUC/Threshold/Evaluate | evaluation metrics | maxent-core space.auc |
| PermutationImportance | permutation importance | not ported |
| ResponsePlot | response curves | maxent-core engine.response |
| Explain/Convert/Csv/CsvWriter/Utils/ParallelRun | helpers | not ported |
| GUI | screen | not ported (follow-up) |

## density/tools

Ported tools (command-line subcommands): Addconstant, Checkerboard, Coarsen,
Correlation, Count, Csv2Grid, CsvToGrid, Eval, FilterSamples, Histogram, Interpolate,
JackAUC, Jiggle, LimitingFactor, Mask, Mid, Novel, RandomSample, Reproject,
RestrictToOccupied, Scatter, SubSample, Sum, Threshold, Union, Plus, ToBoolean,
Dimensions.
Not ported: CsvOnePass (internal device), PMedian, PMedianRand, NceasMonge,
FromBRTFormat, GetvalAll, DeBiasedFeature, Node, NodePriorityQueue, RandomSample2,
RandomSample3, Reduce (interval conversion is ported, target-cell-count mode is
approximate).

## Porting status

- Done: grids, samples, features, generators, feature space, optimization, AUC,
  projection, masking/Novel, response curves, contributions, jackknife, four output
  formats, replicate analysis, 25 auxiliary tools, CLI, GUI.
- In progress: part of the parameters (threshold rules, bias file, threads), Csv2Grid,
  LimitingFactor, Mid.