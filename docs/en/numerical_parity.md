# Numerical parity

Baseline: the Java original (maxent.jar, same input, 1000 background points).

## Java baseline

- Training AUC: 0.8180
- Regularized training gain: 0.6190
- Iterations: 500
- Background points: 1258
- Nonzero coefficients: linear (bio3, bio4), quadratic (many), product (many)

## Rust (current)

- Training AUC: 0.81790235 (Java 0.8179, background 1000 + presence 260, max
  iterations 500)
- Final loss 6.518255, initial loss ln(1258), same as Java
- Background points: like the Java Extractor, reservoir sampling over all valid grid
  cells (144337), the same LCG as Java java.util.Random (seed 0)
- Active features: auto features (automatic choice among linear, quadratic, product,
  threshold, hinge)
- Output: `maxentResults.csv`, `*.asc`, `*.lambdas`, `*_samplePredictions.csv`, and the
  replicate, projection, and jackknife artifacts

## Fixed defects

The cause of runs not finishing was the AUC computation, not projection. Background
points with missing values (NaN) produced NaN predictions, and the merge loop in
`space.auc` could not advance on NaN comparisons and fell into an infinite loop.

- `space.auc`: excludes missing values and sorts with `total_cmp`
- `Engine::auc`: excludes non-finite predictions

## Remaining differences

- Cumulative format max diff 0.003: interpolation index-set difference (Java threshold
  rows, Rust point density).
- Cross-validation mean grid about 0.1: random order difference between the shared
  generator and per-replicate generator state.
- The other areas (prediction grid nodata notation, result file formats, replicate
  analysis and evaluation metrics) are compared; the numbers are in
  `docs/consistency_report.md` and `docs/test_report.md`.

Comparison method: `compare_parity.ps1` reads the AUC of the three programs side by
side, and coefficients are compared by the nonzero entries in `.lambdas`.