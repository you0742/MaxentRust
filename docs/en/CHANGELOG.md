# Changelog

## 1.0.1

### Added

- Projection-only runs: a "Projection only" checkbox sits after the Auto combo
  on the theme row. When checked, Run skips training and projects with the
  `<species>.lambdas` coefficients already in the output directory. The
  overwrite dialog is skipped too, and if the base model is missing (as after a
  replicate run that wrote no base file) it projects every replicate model and
  combines the results into summary grids. The coefficients are
  rebuilt into the same feature chains as training (`Engine::from_lambdas`) so
  predictions match the trained model, and the point set is redrawn in training
  order (`Engine::collect_pts`) so MESS and entropy stay identical.
- Projection folder choice: picking a folder with Browse expands it into the
  leaf subfolders that directly contain .asc files and opens a checkbox dialog
  (all checked by default). Results are written into subfolders under the output
  directory that mirror the selected root's structure; the relative path starts
  at the selected folder's name. When more than 100 leaves are found the status
  line shows the count.
- When the base lambdas file is missing, projection-only projects every
  replicate model (_0~_N) and combines them into summary grids
  (avg, stddev, min, max, median) with PNGs. The computation matches the
  training replicate summary; file names carry the folder name, like
  `<species>_<folder>_avg.asc`. Per-replicate projections write no HTML page.
- Parallel projection: one worker (up to four) takes each folder through a
  folder-level queue; interrupted runs skip already-merged folders.
- Projection progress: a single progress bar during projection, with the
  completed/total folder count and the current folder name in the text; the red
  status line shows the projection message too.
- Browse replaces the projection path with the chosen folder instead of
  accumulating.
- Bottom bar layout: the two menu rows sit in a boxed frame. The first row
  (Preset, Threads, Workers) reaches the View button width; the second row
  holds Theme and the projection-only checkbox with the status text at the
  right end. The button row (Run, Settings, Help, View; Analysis Cancel while
  running) sits below, and the bar keeps a 6px bottom margin.

### Fixed

- The sweep no longer loops forever when non-finite densities tie; release
  builds used to pile up rows and blow memory.
- The small-grid PNG colorbar is clipped instead of underflowing when top > bot.
- The log unit tests no longer deadlock by calling end() while holding the lock.
- Projection-only runs no longer show the overwrite dialog when output files
  already exist.

## 1.0.0

- First release of the independent port of Java MaxEnt 3.4.4: CLI and GUI,
  byte-identical standard-run outputs, matching maxent.log structure, HTML and
  plots, build icon, Korean and English docs.