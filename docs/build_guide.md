# 빌드 가이드

## 요구 환경

- Windows 10/11 x64
- Rust 툴체인(`rust-toolchain.toml`에 고정)
- Cargo

JVM·JRE·JDK·JAR 의존은 없다. 최종 산출물은 네이티브 EXE다.

## 빌드

```
cd maxent-rust
cargo build --release
```

산출물:
- `target/release/maxentrust-cli.exe` — 명령행
- `target/release/maxentrust-gui.exe` — egui GUI

## 테스트

```
cargo test --release -p maxent-core
```

회귀 테스트 4개가 자바 기준 출력과 러스트 출력을 비교한다.

## 실행

명령행:
```
.\target\release\maxentrust-cli.exe -s <표본> -e <레이어폴더> -o <출력폴더> maximumbackground=1000
```

주요 옵션:
- `jackknife`, `responsecurves` — 잭나이프·반응 곡선
- `outputformat=cloglog|logistic|cumulative|raw` — 출력 형식
- `defaultprevalence=<값>` — 로지스틱 변환 기본 출현율
- `replicates=<수>`, `replicatetype=crossvalidate|bootstrap|subsample` — 반복 분석
- `projectionlayers=<폴더>` — 투영
- `betamultiplier=<값>`, `maximumiterations=<수>`, `convergence=<값>` — 훈련 매개변수
- `randomseed=<값>` — 학습 난수 시드
- `linear=`, `quadratic=`, `product=`, `threshold=`, `hinge=` — 특성 토글

부속 도구는 첫 인수가 도구 이름이면 실행한다. 예: `maxentrust-cli.exe correlation 격자1 격자2`.

GUI는 표본·레이어·출력 경로를 고르고 설정 dialog에서 원본 파라미터를 조정한 뒤 실행한다.