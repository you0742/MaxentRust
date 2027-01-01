# 테스트 보고서

기준 자바 실행: `java -mx2g -cp Maxent\maxent.jar density.MaxEnt -s <표본> -e <레이어> -o <출력> maximumbackground=1000`.
표본은 `01.SpeicesLIST\Kaloula_borealis.csv`(표본 260), 레이어는 `02.ASCII_DATA\GCM-Current\SSP-Current\Present`(asc 20종).

## 회귀 테스트

`crates/maxent-core/tests/regression.rs`의 4개 테스트와 `crates/maxent-core/tests/slots.rs`의
1개 테스트가 `cargo test --release -p maxent-core`에서 통과한다. 회귀 테스트는 자바 기준 출력과
러스트 출력을 비교하고, 슬롯 테스트는 멀티코어 실행 중 코어별 진행 슬롯이 갱신되는지 본다.

| 테스트 | 내용 | 허용 오차 |
|---|---|---|
| 배경 점 | 자바 `Extractor.readSamples`와 동일하게 고른 배경 점 좌표 | 완전 일치 |
| 손실·이득 | 초기·최종 손실과 정규화 이득 | 부동소수 오차 |
| 잭나이프 이득 | 변수별 이득 40값 | 최대차 5e-05 |
| 예측 격자 | 클램핑·비클램핑 예측 | 최대차 1e-6 |
| 코어 슬롯 | 실행 중 워커별 진행 슬롯 갱신 | 갱신 여부만 확인 |

## 수치 동등성

자바 기준 폴더와 러스트 출력의 최대 차이는 아래 표와 같다.

| 항목 | 자바 기준 | 최대차 |
|---|---|---|
| 배경 점 1000개 | `_jarout4` | 완전 일치 |
| 초기·최종 손실 | `_jarout4` | 부동소수 오차 |
| AUC | 0.8179(자바 0.8180) | 1e-4 |
| `.lambdas` 99행 | `_jarout4` | 완전 일치 |
| `.asc` 예측 | `_jarout4` | 1e-6 |
| `_samplePredictions.csv` | `_jarout4` | 완전 일치 |
| `maxentResults.csv` 85열 | `_jarout4` | 완전 일치 |
| `_omission.csv` 391행 | `_jarout4` | 완전 일치 |
| 잭나이프 40값 | `_jkout` | 5e-05 |
| 투영·MESS | `_pjout` | 5.1e-05 |
| 출력 형식 4종 | `_pjout` | Cloglog·Logistic·Raw 1e-6, Cumulative 0.003 |
| 교차검증 평균 격자 | 반복 분석 | 약 0.1(생성기 순서 차이) |
| 요약 격자 PNG | 반복 분석 | 확률 범위 0~1, 색 램프 자바와 동일 |
| 반응곡선 밴드 | 반복 분석 | 파란 채움 + 붉은 평균 선, 자바와 같은 겹침 순서 |
| 잭나이프 순서 | 반복 분석 | 반복마다 학습 직후, 요약은 평균 |
| 부속 도구 27종 | 각 자바 도구 | 완전 일치 또는 5e-05 |
| maxent.log | `_jarout4` | 3662행, 시각·메모리 줄 제외 구조·텍스트 일치 |
| HTML | `_jarout4` | 절 순서·문구·표 구조 일치, 날짜·경로·특성 순서만 다름 |
| 플롯 3종 | `_jarout4` | 치수·배치·색·계열 일치, 글꼴은 비트맵 근사 |

Cumulative 잔여 차이 0.003은 자바가 임계 행 약 390개로 보간하고 러스트가 점 밀도로 보간하는
인덱스 집합 차이에서 온다. 교차검증 평균 격자의 약 0.1 차이는 자바가 공유 생성기로 분할과
학습 난수를 이어 쓰는데 러스트는 반복별 생성기 상태가 달라서 발생한다.

## 재현 방법

```
cd maxent-rust
cargo build --release
cargo test --release -p maxent-core
.\target\release\maxentrust-cli.exe -s ..\01.SpeicesLIST\Kaloula_borealis.csv -e ..\02.ASCII_DATA\GCM-Current\SSP-Current\Present -o out maximumbackground=1000
```