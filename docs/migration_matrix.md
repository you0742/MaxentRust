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
| 마스킹/노벨/MESS | Novel | engine.mess | 완료 |
| 반복 분석 | replicates | 엔진 반복 분석 | 완료 |
| 도구 | density/tools | 도구 서브커맨드 | 완료 |
| GUI | GUI | maxentrust-gui | 완료 |

수치 검증은 끝났으며, 결과는 `docs/test_report.md`와 `docs/consistency_report.md`에 있다.