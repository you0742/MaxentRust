# Consolidated development guideline for the complete Rust port of the Maxent Java original

This document is the top-level development guideline of the project. The original
repository is https://github.com/mrmaxent/Maxent and the baseline source is the local
`_javasrc` clone.

## 1. Project goal

Port the whole existing Java-based Maxent program completely to Rust. The target is a
Windows 10/11 64-bit native executable, keeping both the GUI and the CLI and depending
on no Java runtime. The goal is not improvement or redesign but switching only the
implementation language and runtime to Rust while keeping every feature, algorithm,
computation formula, processing order, default value, analysis option, I/O format, GUI,
CLI, and auxiliary tool of the original.

## 2. Top-level development principles

Do not delete, simplify, or substitute original features. Preserve the algorithm
shapes (feature generation, combination, regularization, optimization, training,
prediction, output transform, contributions, Permutation Importance, Jackknife, AUC,
Threshold, Cross-validation, Bootstrap, Projection, Clamping, Extrapolation, MESS/Novel)
as they are. Species-specific fixes or calibrations are forbidden. Functional
completeness and numerical parity are managed as separate verification items, and the
port counts as complete only when both are done.

## 3. Development environment

Rust Stable, Cargo, Windows x86-64, MSVC toolchain, Windows SDK, Git, VS Code, Rust
Analyzer, Rustfmt, Clippy, Cargo Test. The toolchain is pinned at the start of the
project. The core engine is implemented in Rust and Java is used only as the reference
program.

## 4. Original investigation

Investigate the whole repository (density, density/tools, com/macfaq/io, gnu/getopt,
gui, ptolemy, scripts, settings, docs, resources, license) and record the baseline
commit. List the core classes (MaxEnt, Parameters, Sample, SampleSet, Feature,
BinaryFeature, CachedFeature, CachedScaledFeature, ClampedFeature, FeatureGenerator,
FeaturedSpace, Sequential, Grid, GridIO, GridWriter, Project, Extractor, Evaluate, AUC,
Threshold, AvgStderr, PermutationImportance, ResponsePlot, Explain, Convert, Csv,
CsvWriter, Utils, ParallelRun, GUI) and all of density/tools.

## 5. Rust project structure

Crates: maxent-core, maxent-parameters, maxent-samples, maxent-features,
maxent-optimizer, maxent-model, maxent-prediction, maxent-statistics,
maxent-evaluation, maxent-raster, maxent-grid, maxent-projection,
maxent-visualization, maxent-tools, maxentrust-cli, maxentrust-gui. Tests are split
into java_parity, numerical, integration, raster, cli, gui.

## 6. Complete port of the analysis engine

Implement data handling, Feature generation, model training and optimization,
prediction and output (Raw/Logistic/Cloglog), Projection/Clamping/Extrapolation/Novel/
MESS, statistics and evaluation (AUC/ROC/Omission/Threshold/contributions/Permutation/
Jackknife/response curves), and replicate analysis (Cross-validation/Bootstrap/
Subsample/Random seed) exactly as the original.

## 7. GIS and spatial data handling

Implement the formats the original supports (ASCII Grid and others), grid size,
coordinate systems, cell size, NoData, borders, sorting, spatial matching, reading and
writing, and large-volume handling.

## 8. Complete port of density/tools

Port every tool as an individually runnable command, keeping the command name,
arguments, default settings, I/O, computation, and error handling.

## 9. Complete port of the GUI

Choose among egui/iced/Slint through verification. Keep the existing GUI's input,
settings, run, progress, errors, log, results, and graph features without omission, and
separate the GUI from the engine.

## 10. Full CLI compatibility

Keep the original command-line options and defaults and document the mapping.

## 11. Comparison of Java original and Rust results

Compare down to the internal computation steps under identical input, settings, and
random conditions. Fix the numerical tolerance before testing and trace differences to
their root cause. Record, per feature, the Java result, the Rust result, the error, the
cause, the fix, and the verification.

## 12. Memory and performance management

Keep ownership and borrowing discipline, buffer reuse, large-array handling, leak
prevention, and safe parallel processing without changing computation results.

## 13. Initial technical validation

Validate the Windows native build, Korean paths, long paths, large arrays, raster
read/write, CSV, multithreading, random numbers, file/folder selection, GUI run, CLI
run, error handling, DLL dependencies, and execution in other environments.

## 14. Testing and quality management

Run unit, integration, regression, and error tests plus cargo fmt/clippy/test/check.

## 15. Windows distribution

Native EXE, execution without JVM, dependency checks, and validation in a clean
environment.

## 16. License

Check the licenses of the original, external components, and Rust dependencies and
document the notices.

## 17. Development progress

Proceed in the order: original investigation, environment validation, core engine,
analysis/evaluation, GIS, tools, GUI, parity verification, distribution. Track the
status per feature and do not stop at planning.

## 18. Final completion criteria

Completion is recognized only when the whole source survey, core algorithm port, all
options/outputs/spatial/evaluation/replicate analysis/tools/CLI/GUI implementation,
standalone execution, step-by-step comparison, regression, license, and distribution
docs are all satisfied.

## 19. Absolute prohibitions

Arbitrary algorithm changes, feature deletion/simplification/substitution,
species-specific fixes, replacement with other implementations such as maxnet,
arbitrary calibration, different default parameters, treating unverified results as
normal, calling into Java internals, replacing with other languages, skipping GUI or
tools, and declaring completion on build success alone.

## 20. Final instruction

Analyze the original Java source directly, implement each feature in Rust, and compare
results under identical input and settings. Completion requires functional completeness,
preserved computation algorithms, numerical parity, and standalone Windows native
execution.