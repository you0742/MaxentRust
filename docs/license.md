# 라이선스·기준 커밋

## 기준 소스

- 저장소: github.com/mrmaxent/Maxent
- 기준 커밋: `963d0114e05a39f92f832dfbe800c22442d9d8a6`
- 버전: MaxEnt 3.4.4(`density.Utils.version`)
- 로컬 사본: `_javasrc`

## 원본 라이선스

원본 자바 소스 전체는 아래 MIT형 라이선스를 따른다. 저자는 Steven Phillips, Miro Dudik,
Rob Schapire이다.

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

## 러스트 이식본

러스트 이식본(`maxent-rust`)은 위 원본 라이선스를 상속한다. 각 모듈은 대응하는 자바 클래스를
1:1로 재현하며, 원본의 계산식·처리 순서·기본값을 보존한다. 외부 크레이트 의존은 egui 0.27,
eframe, rfd이며 각 크레이트의 라이선스는 해당 저장소에 있다.

## 기록

- 이식 기준 커밋: `963d0114e05a39f92f832dfbe800c22442d9d8a6`
- 이식본 버전: 1.0.0