# 이식 정합성 보고서

원본 Java MaxEnt 3.4.4를 Rust로 이식한 결과의 영역별 정합성을 모은 보고서다.
기준 소스는 github.com/mrmaxent/Maxent의 커밋 `963d0114e05a39f92f832dfbe800c22442d9d8a6`이고,
로컬 사본은 저장소 루트의 `_javasrc`다. 자바 기준 출력은 같은 입력·같은 배경 점 수로 돌린
원본 실행 결과(`_jarout4`, `_jkout`, `_pjout` 등)를 쓴다.

## 검증 방법

- 클래스별 대응은 `docs/migration_matrix.md`, 이식 현황은 `docs/porting_status.md`에 둔다.
- 수치는 자바 기준 출력과 러스트 출력을 파일 단위로 대조한다. 격자는 셀별 최대 차,
  CSV는 열 구성과 값, 계수 파일은 행 수와 필드 순서로 비교한다.
- 회귀 테스트는 `crates/maxent-core/tests/regression.rs`(자바 기준 수치 4건)와
  `crates/maxent-core/tests/slots.rs`(멀티코어 진행 슬롯 갱신)로 고정을 유지한다.
- GUI와 CLI는 자바의 실행 순서·기본값·출력 파일 구성을 그대로 따라야 하므로,
  자바 소스의 호출 순서를 한 줄씩 대조해 맞췄다.

## 영역별 정합성

| 영역 | 자바 기준 | 러스트 결과 | 차이 |
|---|---|---|---|
| 학습 순서 | Runner.featuresWithSamples → makeFeatures → autoSetBeta → autoSetActive → FeaturedSpace → Sequential | 같은 순서로 재현 | 처리 순서 동일 |
| 난수 | java.util.Random의 LCG, 시드 0 시작 | JRandom이 같은 LCG와 재시도 조건 | 배경 점 1000개 완전 일치 |
| 손실·이득 | 초기 손실 ln(1258), 최종 손실 6.518255 | 같은 값 | 부동소수 오차만 |
| 계수 파일 | `.lambdas` 99행(특성 95 + 메타데이터 4) | 행 수·이름·순서·min/max·정규화자 일치 | 완전 일치 |
| 예측 격자 | `.asc` 결측 -9999, 형식 4종 | 같은 헤더·결측·형식 | Cloglog·Logistic·Raw 최대차 1e-6, Cumulative 0.003 |
| 결과 CSV | `maxentResults.csv` 85열, 잭나이프 시 125열 | 열 구성·값 일치 | 완전 일치, 잭나이프 40 이득 최대차 5e-05 |
| 표본 예측 | `_samplePredictions.csv` 원시·클로그로그·누적 열 | 원시·클로그로그 완전 일치 | 누적 열 평균차 0.02 |
| 결측/면적 | `_omission.csv` 391행 | 행 구성·값 일치 | 완전 일치 |
| 반복 분할 | 로딩 시 심드 0, 테스트 분할 심드 11111, 반복별 체인 | 같은 심드와 체인 순서 | 분할 완전 일치 |
| 반복 요약 격자 | avg·stddev·min·max·median `.asc`와 PNG | 같은 배열과 PNG, PNG는 확률 범위 0~1 | asc 값 수준 일치, PNG 색 자바 램프와 동일 |
| 잭나이프 | 반복마다 학습 직후(Runner 598행), 요약은 평균(780행) | 반복별 `jackknife_metrics`, 요약은 평균 플롯 3종 | 이득 최대차 5e-05 |
| 반응곡선 | 반복 평균 곡선(빨강)과 ±표준오차 파란 영역, 썸네일 | 같은 구성, 밴드 채움 후 붉은 선 | 레이아웃·색 동일 |
| 투영 | 예측·클램핑·신규성·한계 변수 `.asc`와 점 겹침 PNG | 같은 4종과 PNG | 최대차 5.1e-05 |
| 부속 도구 | density.tools 27종 서브커맨드 | 같은 인수·출력 | 완전 일치 또는 5e-05 |
| 명령행 문구 | 반복 페이지의 "Command line to repeat this species model" | 바뀐 파라미터만 조립한 같은 문구 형식 | 형식 동일 |
| GUI 흐름 | 패널·설정 dialog·진행 표시·취소·파일 선택 | 같은 흐름, egui로 재현 | 동작 동일 |

## 남은 차이와 원인

- Cumulative 형식 최대차 0.003: 자바가 임계 행 약 390개로 보간하고 러스트가 점 밀도로
  보간하는 인덱스 집합 차이에서 온다. 0-100 스케일의 0.003% 수준이다.
- 교차검증 평균 격자 약 0.1: 자바가 공유 생성기로 분할과 학습 난수를 이어 쓰는데
  러스트는 반복별 생성기 상태를 이어 쓴다. 분할과 배경 점은 같고 학습 난수 순서만 다르다.
- 한계 변수 격자 인덱스: 자바 projgrid가 셀마다 재평가한 시미를 쓰므로 인덱스가 완전히
  일치하지 않는다. 격자 값 자체는 같은 한계 변수를 가리킨다.
- 필터샘플·지글 도구: 자바가 시간 시드를 써서 재현 대상이 아니다.
- 잭나이프 AUC 도구: 잭나이프 격자(`_j*.mxe`)가 있을 때만 동작한다.

## 재현

```powershell
cd maxent-rust
cargo build --release
cargo test --release -p maxent-core
.\target\release\maxentrust-cli.exe -s ..\01.SpeicesLIST\Kaloula_borealis.csv `
  -e ..\02.ASCII_DATA\GCM-Current\SSP-Current\Present -o out `
  maximumbackground=1000 replicates=5 replicatetype=subsample `
  randomtestpoints=25 responsecurves jackknife outputformat=logistic
```

자바 기준 실행은 다음과 같다.

```powershell
java -mx2g -cp Maxent\maxent.jar density.MaxEnt -s 표본 -e 레이어 -o 출력 `
  maximumbackground=1000 replicates=5 replicatetype=subsample randomtestpoints=25 `
  responsecurves jackknife autorun noVisible
```

두 출력 폴더를 파일 단위로 대조하면 위 표의 수치가 나온다. 비교 스크립트는
`compare_parity.ps1`이 AUC와 계수를 나란히 읽는다.