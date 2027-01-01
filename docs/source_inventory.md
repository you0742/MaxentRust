# 원본 자바 소스 인벤토리

기준 소스: `_javasrc`(github.com/mrmaxent/Maxent 클론). 라이선스: 원본은 자유 사용 라이선스(Steven Phillips, Miro Dudik, Rob Schapire).

## density 핵심

| 클래스 | 역할 | Rust 이식 |
|---|---|---|
| MaxEnt | 진입점, GUI/헤드리스 분기 | maxentrust-cli |
| Runner | 훈련·예측·출력 오케스트레이션 | maxent-core engine |
| Params/Parameters | 파라미터 정의와 읽기 | maxent-core params |
| Sample/SampleSet | 표본 점과 집합 | maxent-core samples |
| Feature 외 계층 | 특성 계산 | maxent-core features |
| FeaturedSpace | 특성 공간·밀도·정규화 | maxent-core space |
| Sequential | 최적화 훈련기 | maxent-core sequential |
| Grid/GridIO/GridWriter | 래스터 읽기/쓰기 | maxent-core grid |
| Project | 투영·클램핑 | maxent-core engine project |
| AUC/Threshold/Evaluate | 평가 지표 | maxent-core space.auc |
| PermutationImportance | 변형 중요도 | maxent-core output.permutation_importance |
| ResponsePlot | 반응 곡선 | maxent-core engine.response |
| Explain/Convert/Csv/CsvWriter/Utils/ParallelRun | 보조 | convert.rs·explain.rs·csv.rs·params::utils·스레드 큐 |
| GUI | 화면 | maxentrust-gui |

## density/tools

이식된 도구(명령행 서브커맨드): Addconstant, Checkerboard, Coarsen, Correlation, Count,
Csv2Grid, CsvToGrid, Eval, FilterSamples, Histogram, Interpolate, JackAUC, Jiggle,
LimitingFactor, Mask, Mid, Novel, RandomSample, Reproject, RestrictToOccupied, Scatter,
SubSample, Sum, Threshold, Union, Plus, ToBoolean, Dimensions.
나머지 내부 장치도 이식됐다: CsvOnePass는 csv.rs, PMedian·PMedianRand·NceasMonge·
DeBiasedFeature·RandomSample2·RandomSample3는 도구, FromBRTFormat은 tobrt, GetvalAll은
getval, Node·NodePriorityQueue는 도구 힙, Reduce는 목표 셀 수 모드까지 완전 재현한다.

## 이식 상태

- 완료: 격자, 표본, 특성, 생성자, 특성 공간, 최적화, AUC, 투영, 마스킹/노벨, 반응 곡선,
  기여도, 잠키프, 출력 형식 4종, 반복 분석, 부속 도구, CLI, GUI. 전체 현황은
  `docs/porting_status.md`와 같다.
- 미이식: 스윕 GUI 라이브러리(플롯 40, gnu/getopt 3, gui/layouts 4, 숫자 입력 필드 2)로
  계산·출력에 영향이 없다. 진행 중 항목은 없다.