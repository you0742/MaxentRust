# License and baseline commit

## Baseline source

- Repository: github.com/mrmaxent/Maxent
- Baseline commit: `963d0114e05a39f92f832dfbe800c22442d9d8a6`
- Version: MaxEnt 3.4.4 (`density.Utils.version`)
- Local copy: `_javasrc`

## Original license

The whole original Java source follows the MIT-style license below. The authors are
Steven Phillips, Miro Dudik, and Rob Schapire.

```
Copyright (c) 2016 Steven Phillips, Miro Dudik and Rob Schapire

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## Rust port

The Rust port (`maxent-rust`) inherits the original license above. Each module
reproduces the corresponding Java class one to one and preserves the original
computation formulas, processing order, and default values. The external crate
dependencies are egui 0.27, eframe, and rfd; each crate's license is in its own
repository.

## Record

- Port baseline commit: `963d0114e05a39f92f832dfbe800c22442d9d8a6`
- Port version: 1.0.1