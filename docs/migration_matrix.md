# 이식 매트릭스

기능별 자바→Rust 대응과 검증 상태.

| 기능 | 자바 | Rust | 상태 |
|---|---|---|---|
| 출현자료 읽기 | SampleSet | samples.read_points | 완료 |
| 환경변수 읽기 | GridSetFromFile | grid.from_asc | 완료 |
| 특성 생성 | makeFeatures | engine.fit | 완료 |
| 정규화 베타 | autoSetBeta | engine.fit | 완료 |
| 훈련 | Sequential | sequential | 완료 |
| AUC | getAUC | space.auc | 완료 |
| 예측 격자 | Project | engine.suitability | 완료 |
| 반응 곡선 | responsePlotData | engine.response | 완료 |
| 기여도 | contribution | engine.contribution | 완료 |
| 출력 파일 | Runner | output | 완료 |
| 클램핑/외삽 | ClampedFeature | features.clamped | 완료 |
| 마스킹/노벨/MESS | Novel | 미이식 | 진행 중 |
| 반복 분석 | replicates | 미이식 | 진행 중 |
| 도구 | density/tools | 미이식 | 진행 중 |
| GUI | GUI | 미이식 | 진행 중 |

수치 검증: 자바 원본(maxent.jar)과 동일 입력·설정 비교는 `_jarout` 확보 후 진행.