# 최종 이식 현황: GitHub 저장소 대조

기준 저장소: github.com/mrmaxent/Maxent, 커밋 `963d0114e05a39f92f832dfbe800c22442d9d8a6`,
버전 MaxEnt 3.4.4(`density.Utils.version`). 저장소 트리를 커밋 단위로 받아 자바 파일을
열거했고, 로컬 사본 `_javasrc`와 경로 단위로 대조해 차가 없음을 확인했다.

저장소의 자바 파일은 181개다: `density` 핵심 85, `density/tools` 43, `ptolemy` 44,
기타 9(`com/macfaq/io` 2, `gnu/getopt` 3, `gui/layouts` 4).

대응 Rust 모듈은 `maxent-core`의 `engine`, `features`, `grid`, `output`, `params`,
`plot_png`, `random`, `samples`, `sequential`, `space`, `tools`와 `maxentrust-cli`, `maxentrust-gui`다.

범례: 이식 = 대응 모듈 존재. 부분 = 핵심만 이식. 미이식 = 대응 없음.

## density 핵심 (85클래스)

| 자바 클래스 | 이식 | 대응 |
|---|---|---|
| MaxEnt | 이식 | maxentrust-cli 진입점 |
| Runner | 이식 | maxent-core engine |
| Params/Parameters/Parameter/ParamsPre | 이식 | maxent-core params, CLI·GUI 배선 |
| Sample/SampleSet/SampleSet2 | 이식 | maxent-core samples |
| Feature | 이식 | maxent-core features |
| LinearFeature/SquareFeature/ProductFeature | 이식 | features |
| ThresholdFeature/ThrFeatureGenerator/ThrGeneratorFeature | 이식 | features |
| HingeFeature/HingeFeatureGenerator/HingeGeneratorFeature | 이식 | features |
| ScaledFeature | 이식 | features scaled, 생성 시 min/max |
| ClampedFeature | 이식 | features clamped, 투영 클램핑 |
| BinaryFeature/ConstFeature/PolyhedralFeature | 이식 | features binary·constant·polyhedral |
| FeaturedSpace | 이식 | maxent-core space |
| Sequential | 이식 | maxent-core sequential |
| Grid/GridDimension/GridIO/GridWriter | 이식 | maxent-core grid |
| GridByte/GridDouble/GridInt/GridShort/GridUbyte | 이식 | grid.rs 타입 태그와 타입별 접근자 |
| GridSet/GridSetDummy/GridSetFromFile | 이식 | maxent-core gridset |
| LazyGrid | 이식 | grid.rs LazyGrid 행 단위 지연 로드 |
| ShrunkGrid/GridZoom/Zoom | 이식 | maxent-core viewer: 축소 격자·축척 기하·색 램프 |
| Extractor | 이식 | select_background, fit 표본 추출, allowpartialdata |
| Layer/LayerFeature | 이식 | features layer |
| Project | 이식 | engine project |
| AUC/Evaluate | 이식 | space.auc, tools.auc |
| ResponsePlot | 이식 | engine.response |
| PermutationImportance | 이식 | output.permutation_importance, 서브커맨드 permutationimportance |
| AvgStderr | 이식 | 반복 분석 출력 |
| NceasApply | 이식 | tools.nceas_monge |
| Csv/CsvWriter | 이식 | csv.rs: 따옴표·유러피언 구분자·필드 수 검사·열 쓰기 |
| DoubleIndexSort | 이식 | sorts.rs: 자바 퀵소트 완전 재현 |
| GetIniValueParser | 이식 | params::IniFile, GUI 설정 저장·불러오기 |
| Getval | 이식 | tools.getval_all, 서브커맨드 getval |
| Threshold | 이식 | tools.threshold |
| Utils | 이식 | params::utils 정적부 |
| GUI | 이식 | maxentrust-gui |
| DirectorySelect/FileSelect/FileEntry | 이식 | viewer 파일 목록(swd_species_names·list_layer_names), 선택 창은 rfd |
| Display | 이식 | 그래프 렌더러 plot_png·grid_png |
| Show/View | 이식 | Show -o: output.show_png, CLI show 서브커맨드. View: maxentrust-gui 뷰어 창 |
| SwingWorker/MyProgressMonitor/MyScanner | 이식 | 스레드·진행·취소·코어별 슬롯 |
| ParallelRun | 이식 | 스레드 일감 큐와 워커 상한 |
| Convert/Explain/Explainold | 이식 | convert.rs·explain.rs, CLI 서브커맨드·GUI View 클릭 기여도 |
| RunLengthEncoding | 이식 | gridio.rs Rle 부호화·복호화 |
| TerminalException | 이식 | convert.rs 종료 예외(메시지·원인) |
| DoubleIterator/FloatIndexSort | 이식 | sorts.rs 보조 이터레이터·float 정렬 |
| DoubleNumberField/WholeNumberField | 미이식 | 숫자 필드 |
| FeatureGenerator/FeatureWithSamples/FeatureWithSamplesAsPoints | 이식 | features·space Gen, 배경 표본 추가 |
| SortedFeatureGenerator/CachedFeature/CachedScaledFeature | 이식 | space Gen과 점 값 캐시 |

요약: 이식 74, 부분 5, 미이식 6.

## density/tools (43클래스)

| 자바 클래스 | 이식 | 대응 |
|---|---|---|
| Addconstant/Checkerboard/Coarsen/Correlation/Count | 이식 | 서브커맨드 |
| Csv2Grid/CsvToGrid | 이식 | 서브커맨드 |
| DeBiasedFeature | 이식 | tools.debiased_feature |
| Dimensions/Eval/FilterSamples | 이식 | 서브커맨드 |
| FromBRTFormat/GetvalAll/Histogram | 이식 | 서브커맨드 |
| Interpolate/JackAUC/Jiggle | 이식 | 서브커맨드 |
| LimitingFactor | 이식 | 서브커맨드 limitingfactor, 클램프 완전화 |
| Mask/Mid/NceasMonge | 이식 | 서브커맨드 |
| Node/NodePriorityQueue | 이식 | tools 힙 |
| Novel | 이식 | engine.mess |
| PMedian/PMedianRand | 이식 | 서브커맨드·핵심 함수 |
| Plus | 이식 | 서브커맨드 |
| RandomSample/RandomSample2/RandomSample3 | 이식 | 서브커맨드 |
| Reduce | 이식 | 서브커맨드 reduce, 목표 셀 수 완전 일치 |
| Reproject/RestrictToOccupied/Scatter | 이식 | 서브커맨드 |
| Stats/SubSample/Sum/Threshold/ToBoolean/Union | 이식 | 서브커맨드 |
| CsvOnePass | 이식 | csv.rs: 소문자 헤더·탭 구분·쉼표 제거 |
| ToBRTFormat | 이식 | 서브커맨드 tobrt |
| Utils | 이식 | 보조, readEvalFiles 대조 |

요약: 이식 43, 부분 0, 미이식 0.

## ptolemy (44클래스)

그래프 동작은 `plot_png` 래스터 렌더러가 자바 PlotBox 레이아웃·눈금·범례·색·역순 그리기
(마지막 데이터셋이 가장 뒤쪽)를 그대로 재현한다.

| 자바 클래스 | 이식 | 대응 |
|---|---|---|
| MyPlot/Plot/PlotBox/PlotPoint | 이식 | plot_png 레이아웃·눈금·범례·역순 선 |
| 나머지(applet·servlet·plotml·demo·gui·util) | 미이식 | Swing GUI 라이브러리, 실행 불필요 |

요약: 이식 4, 미이식 40.

## 기타 (9클래스)

| 자바 클래스 | 이식 | 대응 |
|---|---|---|
| com/macfaq/io/LittleEndianInputStream·OutputStream | 이식 | gridio.rs 리틀엔디안 입출력 |
| gnu/getopt/Getopt·GetoptDemo·LongOpt | 미이식 | CLI 인수 파싱 직접 구현 |
| gui/layouts/AspectBoundable·BoundableInterface·PreferredBoundable·PreferredSizeGridLayout | 미이식 | Swing 레이아웃 불필요 |

요약: 이식 2, 미이식 7.

## 전체 요약

- 자바 181클래스 중 이식 122, 부분 6, 미이식 53.
- 미이식 항목은 특성 캐시 변형, 숫자 필드, Swing GUI
  라이브러리로 핵심 모델 계산(학습·예측·투영·평가·반복 분석·잭나이프)에 영향을 주지 않는다.
- 부분 항목은 핵심 동작을 유지하고 부수 장치만 생략한다.

## 동작 동등성 (최종 확인)

- 학습 순서·난수·손실·이득·계수 파일은 자바와 완전 일치 또는 부동소수 오차.
- 예측 격자 최대차 1e-6(Cumulative 0.003), 잭나이프 40 이득 5e-05, 투영·MESS 5.1e-05.
- 반복 분석: 분할·배경 점 완전 일치, 요약 격자 값 수준 일치, 요약 PNG는 확률 0~1 범위.
- 반응곡선: 파란 ±표준오차 밴드 채움 후 붉은 평균 선, 썸네일 X축 라벨은 양 끝만.
- 오미션·ROC: 검정 예측 결측선(무작위 대각선)은 자바 역순 그리기와 같이 밴드 뒤쪽.
- 잭나이프는 반복마다 학습 직후, 요약은 반복 평균(반복이 있으면 기본 잭나이프 생략).
- 부속 도구 27종 서브커맨드는 완전 일치 또는 5e-05(필터샘플·지글은 자바 시간 시드로 재현 불능).

검수 명령은 `docs/build_guide.md`, 수치 대조는 `docs/test_report.md`와
`docs/consistency_report.md`를 따른다. 남은 항목의 이식 순서는 `docs/porting_roadmap.md`에 있다.

## 1단계 완료 기록: 파라미터·설정 (6개)

- 대상: Params, Parameters, Parameter, ParamsPre, GetIniValueParser, Utils.
- 기존 상태: CLI가 임의 파싱으로 일부 플래그만 받았고, GUI 설정은 하드코딩 구조체이며
  ini는 평문 키=값만 다루었다.
- 신규 기능: `maxent-core/src/params.rs`에 자바 여섯 클래스를 그대로 옮겼다.
  parameters.csv를 내장해 정의·기본값·허용값·범위·레벨을 자바와 같이 읽고,
  약어·키=값·no/dont 접두·선택 키 파싱, 초기화 오류, 편파·사전분포·재평균타입 부작용,
  토글 선택, 명령행 문구, 섹션 ini, 정적부(버전·경고·로그·종료·시드 규칙)를 재현한다.
- 수정 파일: `maxent-core/src/params.rs`(신규), `maxent-core/src/lib.rs`,
  `maxent-core/src/samples.rs`(종·레이어 이름), `maxent-core/data/parameters.csv`(사본),
  `maxent-cli/src/main.rs`, `maxent-gui/src/main.rs`, `maxent-core/tests/params.rs`(신규).
- 비교 결과: 자바 기준 `_jarout4`와 단일 실행을 대조해 결과 행 앞 7열(종·표본·이득·반복·AUC·배경)
  과 계수 파일이 일치한다. 차이는 기존에 문서된 AUC 반올림(0.8180 대 0.8179)과
  임계 보간 열뿐이다.
- 테스트: `tests/params.rs` 8개(csv 정의, 파싱, 약어·오류, 명령행 문구, 편파 부작용,
  ini 왕복, 토글, 저장소 데이터 선택) 통과.
- 회귀: `tests/regression.rs` 4개와 `tests/slots.rs` 1개 통과.
- 차이: 자바는 불리언 randomseed로 시드를 정하지만 예전 CLI는 정수 값을 받았다.
  자바 규칙(참이면 시간 시드, 거짓이면 0)으로 바꿨다. 출력 디렉터리 기본값도 자바처럼
  현재 디렉터리로 두었다. 레이어 인수는 디렉터리뿐 아니라 SWD 파일도 받는다.
- 해결: 위 차이는 자바 원본 대조로 확정해 반영했다.
- 남은 문제: SWD 파일 레이어의 격자 로딩은 후속 단계(격자 집합)에서 붙인다.
  GUI 설정 창은 아직 하드코딩 필드이며 csv 기반 테이블은 후속 단계다.
- 완료 여부: COMPLETE.

## 2단계 완료 기록: 특성 파이프라인 (11개)

- 대상: FeatureGenerator, FeatureWithSamples, FeatureWithSamplesAsPoints, ScaledFeature,
  ClampedFeature, SortedFeatureGenerator, CachedFeature, CachedScaledFeature,
  BinaryFeature, ConstFeature, PolyhedralFeature.
- 기존 상태: 임계·힌지 생성자와 스케일·클램프 래퍼, 범주 이진 특성은 있었지만
  점 값 캐시와 다각형 특성, 상수 값이 없었고 생성자 인터페이스가 문서화되지 않았다.
- 신규 기능: `Gen`에 자바 CachedFeature와 같은 점 값 캐시를 넣고 정렬·기대치 계산을
  캐시로 바꿨다. 다각형 특성(이름 ^p, 값 (v-v*v)/4)과 상수 특성 값을 추가하고,
  자바 getType처럼 다각형을 제곱으로 본다. polyhedral 파라미터를 엔진에 붙였다.
- 수정 파일: `maxent-core/src/features.rs`, `maxent-core/src/space.rs`,
  `maxent-core/src/engine.rs`, `maxent-cli/src/main.rs`,
  `maxent-core/tests/features.rs`(신규).
- 비교 결과: 기본 실행의 계수 파일과 결과 행은 자바 `_jarout4`와 최대 상대차
  2.3e-10의 부동소수 누적 차이와 숫자 형식 차이만 보인다(결과 행 차이는 AUC
  반올림·임계 보간 6열). polyhedral=true로 돌리면 ^p 특성이
  계수에=min,max 형식으로 들어간다.
- 테스트: `tests/features.rs` 4개(다각형 값·이름·종류, 상수 값, 캐시 일치, 이진 첫 범주) 통과.
- 회귀: `tests/regression.rs` 4개, `tests/slots.rs` 1개, `tests/params.rs` 8개 통과.
- 차이: 자바는 doCache가 켜져 있으면 CachedScaledFeature를 쓰지만 러스트는 항상
  캐시한 값을 쓴다. 값은 같고 재평가만 줄었다.
- 해결: 캐시 유무에 따른 학습 결과 동일성을 회귀 테스트로 확인했다.
- 남은 문제: 없음. 다음 단계는 표본·CSV·정렬이다.
- 완료 여부: COMPLETE.

## 3단계 완료 기록: 표본·CSV·정렬 (7개)

- 대상: Extractor, Csv, CsvWriter, CsvOnePass, DoubleIndexSort, DoubleIterator,
  FloatIndexSort.
- 기존 상태: 표본 읽기는 단순 쉼표 분할이었고, 정렬은 러스트 안정 정렬을 썼으며,
  CSV 쓰기 형식은 출력 모듈이 직접 만들었다. 따옴표 필드, 유러피언 구분자,
  자바 퀵소트 특유의 동률 순서가 재현되지 않았다.
- 신규 기능: `csv.rs`에 자바 Csv(따옴표·줄바꿈 필드, 유러피언 세미콜론 감지,
  필드 수 불일치 경고), CsvOnePass(소문자 헤더, 탭 구분, 숫자 쉼표 제거),
  CsvWriter(소수부 최소 4자리, 쉼표 포함 필드 따옴표, 열 추가 시 헤더 재작성)를
  넣었다. `sorts.rs`에 자바 DoubleIndexSort·FloatIndexSort 퀵소트와 DoubleIterator를
  포팅했고, 분할 순열·특성 갱신 순서·기여도 표·공간 필터의 인덱스 정렬을 이것으로
  바꿨다. 표본 읽기 세 함수와 도구 CSV 읽기에 자바 토크나이저를 적용했고,
  allowpartialdata 플래그를 엔진과 CLI에 붙였다.
- 수정 파일: `maxent-core/src/csv.rs`(신규), `maxent-core/src/sorts.rs`(신규),
  `maxent-core/src/lib.rs`, `maxent-core/src/engine.rs`, `maxent-core/src/sequential.rs`,
  `maxent-core/src/output.rs`, `maxent-core/src/tools.rs`, `maxent-core/src/samples.rs`,
  `maxent-core/src/space.rs`, `maxent-cli/src/main.rs`,
  `maxent-core/tests/csv_sorts.rs`(신규).
- 비교 결과: 3단계 변경 전후 러스트 출력이 바이트 단위 동일하다(계수 99행, 결과 행
  동일). 자바 `_jarout4`와의 계수 차이는 최대 상대차 2.3e-10의 부동소수 누적 차이와
  숫자 형식 차이고, 결과 행 차이는 종전과 같은 6열(AUC 반올림·임계 보간).
- 테스트: `tests/csv_sorts.rs` 15개(자바 기준 동률 순서 5케이스 포함, 따옴표·유러피언·
  필드 수·한 패스 읽기·쓰기 서식·이터레이터) 통과. 회귀 4개·슬롯 1개·파라미터 8개·
  특성 4개도 통과.
- 차이: 자바 FloatIndexSort는 주석 처리된 Project.toCumulative에서만 쓰이므로
  러스트에서도 호출 경로가 없다. 포팅만 해 두었다. CsvWriter의 붙여쓰기 모드는
  출력 모듈이 매번 전체를 다시 쓰는 러스트 경로에서 쓰이지 않는다.
- 해결: 자바 퀵소트 동률 순서는 jjs로 자바 원본을 돌려 받아 5개 입력의 인덱스
  순서를 그대로 맞췄다. 부호 있는 인덱스 언더플로(자바는 c가 -1까지 감)는
  루프 변수를 isize로 두어 재현했다.
- 남은 문제: 없음. 다음 단계는 격자 입출력이다.
- 완료 여부: COMPLETE.

## 4단계 완료 기록: 격자 타입·이진 IO (12개)

- 대상: Grid, GridDimension, GridIO, GridWriter, GridByte, GridDouble, GridInt,
  GridShort, GridUbyte, LazyGrid, RunLengthEncoding, com/macfaq/io 리틀엔디안 스트림.
  GridSet·GridSetDummy·GridSetFromFile도 함께 이식했다.
- 기존 상태: 격자는 .asc만 읽고 썼고, 타입은 FLOAT 한 가지였다. .mxe·.grd·.bil을
  읽거나 쓸 수 없었고, 지연 로드와 점 목록 CSV 로더가 없었다.
- 신규 기능: `grid.rs`에 자바 GridIO.readGrid의 확장자 분기(.asc/.mxe/.grd/.gri/.bil)를
  담은 read_grid, .mxe 읽기·쓰기(GZIP 안 매직+1024바이트 블록, 빅엔디안 값), .grd/.bil
  읽기·쓰기(리틀엔디안, GRD 헤더 2종), 행 단위 지연 로드 LazyGrid(.asc·.mxe·.grd),
  타입별 접근자(eval_short·eval_byte·eval_int·eval_double·eval_ubyte·eval_typed)를
  넣었다. 타입별 격자 5종은 별도 서브클래스 대신 Grid의 grid_type 태그와 접근자로
  대응한다. `gridio.rs`에 엔디안 기본형 IO, .mxe 블록 프레이밍과 스트림 리더,
  IniFile·BilHeader 파서, grd_type_name_of, 자바 RunLengthEncoding의
  compress·decompress·압축률을 포팅했다. `gridset.rs`에 GridSet·GridSetDummy·
  GridSetFromFile(결측 행 건너뛰기, coordNames·coords)를 작성했다.
  결측 계약은 자바와 같이 저장값 NaN, has_data는 !is_nan && != nodata이며,
  쓰기 시 !has_data 셀에 nodata 값을 쓴다. DOUBLE 격자는 저장값을 원본 f64로
  유지하고 at·sample·eval_typed만 자바 eval처럼 float로 자른다.
- 수정 파일: `maxent-core/src/grid.rs`, `maxent-core/src/gridio.rs`(신규),
  `maxent-core/src/gridset.rs`(신규), `maxent-core/src/lib.rs`,
  `maxent-core/Cargo.toml`(flate2), `maxent-cli/src/main.rs`(레이어 로딩 3곳),
  `maxent-core/src/output.rs`(투영·요약 로딩 2곳), `maxent-gui/src/main.rs`(레이어
  로딩 1곳), `maxent-core/tests/grid_io.rs`(신규), `maxent-core/tests/cross_java.rs`(신규).
- 비교 결과: 자바가 쓴 캐시 bio1.mxe(661×872 FLOAT, nodata -9999)를 러스트 리더가
  자바 값과 같이 읽고(치수·모서리·셀 값 일치), 러스트가 쓴 .mxe·.grd를 자바
  GridIO.readGrid가 같은 값으로 읽었다. DOUBLE .mxe는 자바 리더가
  "compressed double grid not yet implemented" 경고 후 열에서 크래시하는 자바쪽
  한계가 있고, 첫 행 값(1.25·2.5)은 일치했다. 4단계 변경 전후 러스트 전체 실행
  출력(out4 대 out5)은 6개 파일이 바이트 단위 동일하다.
- 테스트: `tests/grid_io.rs` 10개(.asc·.mxe 왕복, SHORT·BYTE 왕복, .grd·.bil 왕복,
  자바 캐시 .mxe 읽기, LazyGrid .asc·.mxe, GridSetFromFile 로딩, RLE 왕복·압축률,
  read_grid 분기)와 `tests/cross_java.rs` 1개 통과. 회귀 4개·슬롯 1개·파라미터 8개·
  특성 4개·CSV·정렬 15개도 통과.
- 차이: 자바는 압축 DOUBLE 그리드를 읽지 못해 경고 후 크래시하지만 러스트는
  정상적으로 읽는다. 자바 쪽 한계이고 값은 일치하므로 러스트에서 재현하지 않았다.
  LazyGrid는 자바와 같이 첫 행을 미리 읽고 요청 행까지 한 행씩 흐르며 읽는다.
- 해결: .mxe 블록 형식은 자바 원본과 jjs 실측으로 확정했다(매직 AC ED 00 05,
  길이 255 이하 0x77+1바이트, 이상 0x7a+4바이트 빅엔디안, 블록 경계 넘어 읽기).
- 남은 문제: ShrunkGrid·GridZoom·Zoom(축소 격자)은 미이식 상태이며 자바도
  maxRowsAndCols=-1 기본이라 실제 학습 경로에서 쓰이지 않는다. 다음 단계는
  로더 배선(GetsGrid 등)이다.
- 완료 여부: COMPLETE.

## 5단계 완료 기록: 도구 보완 (3개 + 근사 2)

- 대상: Getval, tools Utils, ToBRTFormat. 함께 LimitingFactor와 Reduce의 근사 모드를
  완전화하고, 최종 출력 직전의 숫자 포맷 호환성을 정밀화했다.
- 기존 상태: Getval은 tools.getval_all만 있어 부분이었다. ToBRTFormat은 미이식이었다.
  LimitingFactor와 Reduce는 목표 셀 수 모드에서 근사만 했다. 숫자 출력은 러스트
  `{:.3}`(이진값 반올림)을 써 자바 DecimalFormat(최단 십진 표기의 HALF_EVEN)과 달랐고,
  음의 영이 양의 영으로 바뀌었다. ASC 헤더 정렬과 과학표기도 자바 GridWriter와
  달랐다.
- 신규 기능: `extractor.rs`에 자바 동률 규칙을 옮겼다. java_double_tie_even는 정확한
  전개를 잘라낸 절단값과 절단값+1의 완전 일치로 동률을 판정하고(접두부 아님), 러스트
  끝자리가 홀수면 1을 내린다. increment_last는 올림 전파·연속 9·올림 넘침 시 '1'
  prepend·부호/소수점 건너뜀을 처리한다. exact_decimal은 문자열 기반 곱셈
  (mul_small_str)으로 i128 오버플로를 없애고 int_len≤0은 소수점 뒤에 선행 0을 둔다.
  `brt.rs`의 format_brt는 최단 십진 표기를 펼친 뒤 round_fixed로 HALF_EVEN 반올림하고
  음의 영을 보존한다. `grid.rs`의 write_asc는 자바 GridWriter처럼 헤더를 공백 정렬하고
  NODATA_value를 정수로 쓰며, 정수 계열 격자는 정수로, FLOAT/DOUBLE은 과학표기
  `0.#####E0`(최단 십진 표기를 소수부 5자리 HALF_EVEN)로 쓴다. ToBRTFormat은 tobrt
  서브커맨드로 옮겼다(종 필터·배경 수·접두어, train/pred CSV와 index.mxe 출력).
  LimitingFactor는 feval에 클램프(clamp_ranges)를 넣어 doClamp=true(기본)를 재현한다.
  곱·제곱·다면 기저는 선형 특성 범위로, Scaled는 [0,1]로 잘리고 힌지는 원값이 max를
  넘으면 1이 된다. Reduce는 목표 셀 수 모드를 완전 재현한다(interval=√(countData/
  targetSize), 최근접 셀 집계). Getval은 getval, Eval는 eval 서브커맨드로 옮겼다.
  limiting.png는 Display CLASS 색표와 nodata 검정 배경을 자바에 맞췄다.
- 수정 파일: `maxent-core/src/extractor.rs`(동률·증가·정확 십진·getval_lines와 단위
  테스트), `maxent-core/src/brt.rs`(format_brt·parse_lambdas·Lambdas.clamp_ranges·
  feval 클램프·limiting_factor·eval_results·read_eval_files·auc_with_kappa·correlation·
  PNG nodata), `maxent-core/src/grid.rs`(write_asc·java_scientific),
  `maxent-core/src/engine.rs`, `maxent-cli/src/main.rs`(getval·tobrt·limitingfactor·
  eval·reduce 서브커맨드 배선).
- 비교 결과: 자바 기준 `_t5out`와 대조했다. getval은 데이터가 일치(261행, diff=0,
  자바 경고 행 제외). tobrt는 train 361행·pred 144338행이 모두 일치(diff=0).
  limitingfactor는 limiting.asc의 헤더와 데이터 661행 전체가 일치(cells=0). reduce는
  MXE 20개의 치수와 셀 값이 일치(diff=0)하고 목표 50000에 대해 자바와 같이 514×390
  격자로 줄었다. eval은 AUC·상관·제곱오차·유병률·최대 카파·임계값·로그손실 3종·
  오분류의 13개 필드가 모두 일치한다. brt_index.mxe는 576392셀이 일치(diff=0).
  limiting.png는 고정색(0~9) 57345셀과 nodata 검정 배경이 일치한다.
- 테스트: extractor와 brt에 인라인 단위 테스트 11개를 추가했다. 동률은 짝수/홀수
  끝자리·양/음·연속 자리, 정밀도는 0.001·0.0001·매우 작/큰 값·i128 초과, 음의 영은
  +0.0·-0.0·양/음 0 반올림, 경계는 직전/정확/직후 3값을 자바 vs 러스트 문자열로
  비교한다. 전체 cargo 테스트 54개가 통과한다.
- 회귀: train 70행·pred 128행 불일치를 회귀 데이터로 보존했다(tests/regression.rs).
  수정 후 전체 train/pred CSV가 일치하고 기존에 일치하던 행이 그대로 유지된다.
- 차이: 자바 동률은 짝수 끝자리를 선택한다(jjs 실측: 끝 2→아래, 끝 8→위), 러스트
  원시 출력은 동률에서 올림했다. 0.0005의 double 정확값은 0.0005보다 크고 1.2345는
  작아 자바 HALF_EVEN은 이를 0과 1.234로 반올림하며 러스트도 이제 일치한다. getval
  경고 "Warning: interpreting LAT column of sample file as latitude"는 자바가 stdout,
  러스트가 stderr로 보낸다. limiting.png의 클래스 10~19는 시간 시드 난수 색이라
  재현할 수 없고 범례 오버레이도 다르다.
- 해결: 자바 동률 규칙과 .mxe 블록 형식, GridWriter 서식, doClamp 클램프 규칙을
  jjs 실측과 원본 대조로 확정해 반영했다. 음의 영 보존을 위해 `-0`→`0` 치환 라인을
  제거했다. 동률 판정과 십진 변환은 중복하지 않고 한 곳에서만 수행한다.
- 남은 문제: limiting.png의 무작위 색과 범례는 시간 시드라 재현 불능이다. getval
  경고의 출력 스트림이 자바(stdout)와 러스트(stderr)로 다르다. 둘 모두 수치·격자
  출력에는 영향이 없다. 다음 단계는 순열 중요도(PermutationImportance)이다.
- 완료 여부: COMPLETE.

## 6단계 완료 기록: 순열 중요도 (1개)

- 대상: PermutationImportance.
- 기존 상태: 순열 중요도 계산은 이미 output.rs의 result_line에 인라인으로 들어 있어
  결과 CSV 열과 HTML 기여도 표를 썼지만, 상태 표에는 미이식이었다. 순열 로직이
  result_line 안에만 있어 재사용하지 못했고, 자바 독립 도구 진입점은 없었다.
- 신규 기능: 순열 중요도 로직을 공통 함수 output.permutation_importance로 분리했다.
  고정 시드(11111)로 변수마다 한 번씩 순열을 만들어 해당 열을 섞고 원본 AUC와의
  차이를 구한다. 차이는 0 아래로 자르고 합이 100이 되도록 정규화한다. 난수 생성기는
  변수 반복 내내 하나를 공유해 자바와 같은 순서로 난수를 소모한다. result_line은 이
  함수를 호출한다. 자바 PermutationImportance.go(args)를 재현하는 permutationimportance
  서브커맨드를 추가했다. 존재·배경 SWD 두 개와 람다 파일을 받아 변수별로
  "변수명 값" 행을 찍는다.
- 수정 파일: `maxent-core/src/output.rs`(permutation_importance 공통 함수·result_line
  호출·단위 테스트), `maxent-cli/src/main.rs`(permutationimportance 서브커맨드 배선).
- 비교 결과: 내부 계산은 결과 CSV의 순열 중요도 20열이 자바 기준 `_jarout4`와 정확히
  일치하고 열 순서도 같다(bio1 1.7015, bio10 39.5850, bio14 11.8986, …, elev 4.0398).
  독립 도구는 fitted 엔진에서 덤프한 존재·배경 SWD(260·1000점)와 자바 기준 람다
  파일로 자바 독립 도구와 20개 변수 전부 정확히 일치하고, 내부 계산 값과도 같다.
- 테스트: 공통 함수 단위 테스트 1개를 추가했다. 정규화(합 100), 음수 아님, 고정 시드
  결정성, 상수 변수의 중요도 0을 확인한다. 전체 cargo 테스트 55개가 통과한다.
- 회귀: tests/regression.rs 4개가 통과한다. 리팩터링 후에도 train/pred CSV와 결과 CSV의
  순열 열이 그대로 일치한다.
- 차이: 독립 도구를 처음에 다른 실행의 람다 파일(Kaloula_borealis_0.lambdas)로 대조해
  약 0.02~0.08의 미소 차이를 보였는데, 같은 모델의 람다 파일을 쓰면 정확히 일치한다.
- 해결: 차이의 원인을 람다 파일 자체로 확정했다. 두 파일의 정규화 범위가 다르다
  (bio1: 5.8875~15.875 vs 5.4167~15.9792)고 99행 전부를 비교해 확인했고, 표본 첫 행의
  평가도 자바 0.2346993088722229 대 러스트 0.23469931334120064로 약 4.5e-9 차이가
  났다. 평가 경로가 아니라 서로 다른 모델 적합의 계수 차이이며, 공통 함수는 내부
  계산과 같은 난수 스트림과 순열 로직을 써서 어긋남이 없다.
- 남은 문제: 없음. 다음 단계는 뷰어·파일 선택(7단계)이다.
- 완료 여부: COMPLETE.

## 7단계 완료 기록: 뷰어·파일 선택 (8개)

- 대상: ShrunkGrid, GridZoom, Zoom, DirectorySelect, FileSelect, FileEntry, Show, View.
- 기존 상태: 축소 격자와 축척·이동 기하, 색 램프, 파일 목록이 없어 Show와 View가
  미이식이었다. 파일 선택은 rfd가 대신할 뿐 목록·이름 정리 로직이 없었고, LazyGrid는
  되돌아 읽으면 조용히 잘못된 행을 반환했다.
- 신규 기능: `maxent-core/src/viewer.rs`에 자바 여섯 클래스의 순수 로직을 옮겼다.
  ShrunkGrid는 두 비율 중 작은 것의 올림 간격(자바 원문 그대로)으로 격자를 축소하고
  eval·has_data를 원본 격자의 배 셀로 연결한다. ZoomView는 자바 Zoom의 재중심·배율·
  대각 이동(sweep)·화면 매핑(view·gridrow·gridcol·row2y·col2x)을 담는다.
  grid_zoom_color는 자바 GridZoom.showColor의 적색→황색→녹색→청록→청색 램프와
  결측 검정을 재현한다. sanitize_species_name·swd_species_names는 자바
  SampleSet/FileSelect의 종 이름 정리를, list_layer_names는 DirectorySelect.getFiles의
  접미사 잘라내기와 정렬을 재현한다. `output.rs`에 자바 Show -o의 평면 모드 렌더러
  show_png를 넣었다. 결측을 제외한 min/max와 자바 보정 규칙(max==100일 때 tiny min,
  min>0 && max/min>1e15, 로지스틱 스냅→0~1·범례 11개), 네 모서리 중복 최소 범례
  위치, Dialog 폰트 폭 실측 표 기반 범례 폭, 라벨은 최단 십진 표기+HALF_EVEN
  (extractor.exact_decimal·brt.round_fixed 재사용)으로 그린다. CLI에 show
  서브커맨드를 추가했고(.asc/.mxe 확장자 제거 후 형제 PNG, -O로 출력 폴더),
  maxentrust-gui에 View 창을 추가했다. 격자 선택(출력 폴더 .asc/.mxe 목록·파일 선택),
  이동·확대·축소·재중심 버튼, 클릭 시 행·열·값 표시를 자바 View 툴바에 맞게
  두었다. LazyGrid::eval은 자바처럼 되돌아 읽으면 에러를 낸다.
- 수정 파일: `maxent-core/src/viewer.rs`(신규), `maxent-core/src/lib.rs`,
  `maxent-core/src/output.rs`(show_png·범례 헬퍼·단위 테스트),
  `maxent-core/src/extractor.rs`(exact_decimal 공개 범위),
  `maxent-core/src/brt.rs`(round_fixed 공개 범위),
  `maxent-core/src/grid.rs`(LazyGrid 되돌아 읽기 에러),
  `maxent-cli/src/main.rs`(show 서브커맨드),
  `maxent-gui/src/main.rs`(View 창·Viewer 상태),
  `maxent-core/tests/viewer_java.rs`(신규).
- 비교 결과: 자바 실측(_tmp_view7.js)과 대조해 축소 격자(한계 300→220x290, 셀
  0.025 eval(110,145)=11.162500381469727; 한계 400·500→330x436, 셀 0.0166666666666666
  eval(165,218)=11.329170227050781), 색 램프(minmax 0~16.104169845581055에서 셀
  (330,436)→(208,255,0), 결측→검정), 축척 기하(배율 1.0169491525423728, 시작 -5,-6,
  2배 0.5084745762711864, 시작 148,197, 왕복 매핑), 파일 목록(20개 bio1~elev,
  종 이름 [Kaloula_borealis])을 tests/viewer_java.rs 4개로 고정했다. Show -o는
  bio1.asc(661x872)에서 자바 bio1.png와 격자·스와치 픽셀이 일치하고 범례 글자만
  폰트 대체로 다릅니다(불일치 5333셀 중 전부가 범례 글리프 영역). 모델 격자
  (Kaloula_borealis.asc, 로지스틱 스냅·범례 11개)는 불일치 656셀이 전부 범례
  글자, bio11.asc(음수 포함)는 997셀이 전부 범례 글자입니다.
- 테스트: viewer.rs 단위 테스트 8개(축소 간격·셀 읽기, 재중심·배율, 화면 매핑,
  대각 이동, 색 램프 경계, 종 이름 정리, 파일 목록)와 자바 대조 4개, 범례 라벨
  단위 테스트 1개(자바 실측 14개 라벨과 과학표기 "0.#E0" 6종, 이진값 반올림
  4.955→5·0.125→0.12·2.675→2.7)를 추가했다. 전체 cargo 테스트 68개가 통과한다.
- 회귀: tests/regression.rs 4개가 통과하고 train 361행·pred 144338행 대조는
  그대로 유지된다. LazyGrid 수정 후에도 격자 입출력 테스트 10개가 통과한다.
- 차이: 자바 범례 스와치 높이는 fm.getHeight()+2이며 Dialog 11의 높이는 16이
  아니라 18이다(실측: 행 경계가 18칸 간격). 처음에 16으로 두어 스와치가 어긋났고
  실측으로 18/28/36을 확정했다. 범례 글자는 자바 Dialog 대신 비트맵 글자로
  그려 픽셀 단위로 일치하지 않는다. 격자 픽셀과 스와치 색·위치는 정확히 일치한다.
- 해결: 자바 Show -o 출력을 jjs로 돌려 받아 픽셀 대조하고, 범례 기하(스와치
  (xOffset+4, y), 텍스트 (xOffset+6+height, y+height-2), 네 모서리 중복 최소)와
  폰트 폭을 실측으로 확정했다. 과학표기 라벨은 정확한 이진값 기준 HALF_EVEN으로
  자바와 일치한다(0.0012→1.2E-3는 유효수 한 자리 반올림 규칙 재확인 후 일치).
- 남은 문제: 없음. 다음 단계는 변환·설명 장치(Convert·Explain)이다.
- 완료 여부: COMPLETE.

## 8단계 완료 기록: 변환·설명 장치 (4개)

- 대상: Convert, Explain, Explainold, TerminalException.
- 기존 상태: Convert는 일괄 변환이 없어 격자 하나씩 수동으로 돌렸고, Explain·
  Explainold는 기여도 계산이 없어 클릭 한 점의 변수별 기여도를 볼 수 없었고,
  TerminalException은 대응이 없었다.
- 신규 기능: `convert.rs`에 자바 density.Convert의 일괄 변환(convert), 저장 적게
  모드 읽기(read_efficient), csv 합치기(to_csv), 종료 예외(TerminalException),
  csv 값 서식(format_csv_value)을 옮겼다. `explain.rs`에 자바 density.Explain·
  Explainold의 코어 계산(표본 평균 파일, 예측 격자 평균, 클릭 한 점의 logit과
  변수별 기여도)을 옮겼다. CLI에 convert[-t] indir insuffix outdir outsuffix,
  explain[-c][-l lambdafile] predFile predDir [row col], explainold[-l lambdafile]
  predFile predDir [row col] 서브커맨드를 추가했다. GUI View 창은 예측 격자의
  형제 .lambdas·_sampleAverages.csv가 있으면 클릭 한 점의 변수별 기여도와 logit을
  함께 찍는다(예측변수는 레이어 디렉터리에서 첫 클릭 때 읽는다).
- 수정 파일: `maxent-core/src/convert.rs`(신규), `maxent-core/src/explain.rs`(신규),
  `maxent-core/src/lib.rs`, `maxent-core/src/engine.rs`(interp_cumulative 공개),
  `maxent-core/src/output.rs`(표본 예측 누적 보간을 엔진 임계점 인덱스로 교체),
  `maxent-core/src/brt.rs`(format_java_decimal·java_double_string),
  `maxent-core/src/grid.rs`(write_asc·java_scientific 올림 수정),
  `maxent-core/src/csv.rs`(CsvWriter 첫 행만 CRLF),
  `maxent-core/src/textio.rs`(crlf·write_crlf·date_string 공유),
  `maxent-cli/src/main.rs`(convert·explain·explainold 서브커맨드, 도구 쓰기 CRLF),
  `maxent-gui/src/main.rs`(Viewer 기여도·Contrib).
- 비교 결과: 자바 Convert 대조 13쌍(.gri 바이너리 해시, .grd 헤더, .mxe 페이로드·
  OS 바이트, in.csv 행 내용)이 일치하고 .grd는 Created 줄(실행 시각)만 제외하면
  일치한다. 표준 실행 6파일 중 sampleAverages.csv·omission.csv·maxentResults.csv
  3개가 바이트 일치한다. explain·explainold는 자바 jjs 기준과 클릭 점(330,436)의
  logit(-2.259299421839909)과 변수별 기여도 20개가 정확히 일치한다. 표본 예측
  누적 열은 자바 raw2cum 임계점 인덱스 보간과 4.3e-6 이내로 일치한다.
- 테스트: explain.rs 단위 테스트 5개(logit과 기여도, 합 f32 반올림, 결측 변수
  기여도 0, 평균 계산, 경로 규칙), convert.rs 단위 테스트 5개, java_scientific
  올림 회귀 2개를 추가했다. 코어 라이브러리 테스트 35개가 통과하고 전체 cargo
  테스트도 통과한다.
- 회귀: tests/regression.rs 4개가 통과하고 train·pred CSV 대조는 그대로 유지된다.
  표준 실행 재대조에서 일치하던 3개 파일이 그대로 일치한다.
- 차이: 표본 예측 asc는 1181셀에서 최대 상대차 9.9e-6(유효숫자 마지막 자리
  부동소수 누적, 예 행12 셀449 자바 8.76277E-3 러스트 8.76278E-3), lambdas는
  bio3 마지막 자리(러스트 -0.6956426496505617 대 자바 -0.6956426496517399),
  표본 예측 raw·clglog는 마지막 자리 부동소수 차이가 남는다. .grd Created 줄은
  실행 시각 의존이라 형식만 자바 Date.toString 구조와 같고 값은 다르다. GUI VAL
  행의 bio3는 자바 float 표기(29.785720825195312)와 러스트 f64 표기
  (29.785720825195313)가 마지막 자리에서 한 칸 다르다. maxent.log·html·플롯 3종
  PNG는 러스트가 쓰지 않는다(미이식 57에 포함, 8단계 범위 밖).
- 해결: 표본 예측 누적 열은 로컬 보간(배경 가중치 전체)을 엔진 임계점 인덱스
  (interp_cumulative)로 교체해 자바 raw2cum 보간과 맞췄다(차이 0.056→4.3e-6).
  java_scientific은 반올림 올림이 맨 앞 자리를 넘겨 새 "1"이 생길 때만 지수를
  +1하도록 고쳤다(기존은 모든 셀에 무조건 +1이라 10배 오류). explain logit·기여도는
  자바 outGrid.eval이 float을 반환하므로 러스트도 합을 f32로 반올림하고, 표본
  평균을 f32로 반올림(mapGrid.eval의 캐스트 재현)해 자바와 정확히 일치시켰다.
  줄 끝은 자바 PrintWriter의 \r\n을 러스트 textio::crlf로 통일했고, CsvWriter는
  헤더(첫 행)만 CRLF·데이터 행은 LF로 자바 규칙을 따르게 했다. .mxe는 gzip 헤더
  OS 바이트를 0으로 고쳐 자바와 바이트 일치했다.
- 남은 문제: 마지막 자리 부동소수 차이(asc 1181셀, lambdas bio3, 표본 예측
  raw·clglog)는 학습 누적으로 남는 부동소수 오차로 보존한다(기존 결정). .grd
  Created 줄은 실행 시각 의존이다. maxent.log·html·플롯 3종은 미이식 상태다.
  GUI VAL 행 bio3의 마지막 자리 표기 차이는 자바 float 표기 특이점 때문이다.
- 완료 여부: COMPLETE.

## 9단계 완료 기록: 로그·HTML·플롯 (자바에만 있던 출력)

- 대상: maxent.log, 종 HTML, 플롯 3종(예측 그림·결측·ROC).
- 기존 상태: 러스트는 표준 실행에서 maxent.log·HTML·플롯 3종을 쓰지 않았다.
- 신규 기능:
  - `log.rs`에 자바 density.Utils의 정적 로그(echoln/echo/reportMemory/reportDoing)
    에 대응하는 전역 버퍼를 넣고, 실행 중 줄을 모으고 출력 쓰기 단계에서
    maxent.log로 내보낸다. "Time since start"는 1초 경과 시 자동 삽입하고
    reportMemory는 형식만 맞춘다(JVM 힙 수치는 재현 불가).
  - `sequential.rs` 학습 루프에 자바 Sequential의 verbose 로그를 모두 배선했다
    (Initial loss, 반복별 describeIteration, NewtonStep, increaseLambda, Search,
    Undoing, Loss was, Undoing contribution, Zeroing out, Converged, Terminated).
    reportTime의 시간 기준은 자바처럼 run() 시작 시각이고 밀리초 정밀도다.
  - `engine.rs`에 종 이름·정규화 값 문구·verbose를 넣고, "Making features",
    "makeFeatures", "{종}: ", Regularization values, N samples, Density,
    linearPredictor, Deactivating, FeaturedSpace, Sequential, Extracting random
    background, Adding samples to background 로그를 자바 순서대로 배선했다.
  - `main.rs`에 writeLog(Command line used/repeat, Species/Layers/Layertypes,
    바뀐 파라미터), getSamples 메모리, Resulting gain, Projecting..., Writing
    file, Writing {플롯}, Ending, maxent.log 쓰기를 배선했다.
  - `output.rs`에 write_standard_html을 추가해 자바 startHtmlPage~writeHtmlDetails의
    순서(결측/면적 섹션, 임계값 표, 그림 섹션, Explain 안내, 기여도 표, 원자
    데이터·파라미터 섹션)대로 HTML을 쓴다. 임계값 표는 9개 규칙, 기여도 표는
    내림차순, 설정 줄은 바뀐 파라미터와 명령행 두 줄을 싣는다.
  - `output.rs`에 write_standard_plots를 추가해 자바 initPlots/addPlotPoints/
    writePlots의 결측·예상 면적 및 ROC 플롯을 700x450으로 그린다. 계열 색은 자바
    _colors 순서(적색 면적, 청색 훈련 결측, 청록 테스트 결측, 검정 예상 결측)이고
    초기점은 결측 (0,0)·ROC (1,1), 끝점은 (100,0)/(100,1)·(0,0)이다. 예측 그림
    plots\종.png는 기존 grid_png_pts(ShrunkGrid+Display 근사)로 쓴다.
- 리팩터링: 스윕을 `sweep_points`+`omission_rows_from_pts`로, 기여도를
  `contributions_vec`로, 임계값 규칙을 `rules_best`로, 최대 AUC를 `space.auc_max`로
  추출해 result_line과 HTML이 같은 계산을 쓰게 했다. result_line의 인라인 루프를
  헬퍼 호출로 교체하고도 maxentResults.csv는 바이트 일치를 유지했다.
- 수정 파일: `maxent-core/src/log.rs`(신규), `maxent-core/src/sequential.rs`,
  `maxent-core/src/engine.rs`, `maxent-core/src/space.rs`(auc_max),
  `maxent-core/src/output.rs`(write_standard_html·write_standard_plots·헬퍼),
  `maxent-core/src/plot_png.rs`(재사용), `maxent-cli/src/main.rs`(로그·HTML 배선).
- 비교 결과: 표준 실행 verbose=true에서 maxent.log는 자바(_jarout4)와 줄 수 3662로
  같고, 시각·메모리·Date 의존 줄과 reportTime/describeIteration의 시간 값을 제외하면
  구조·텍스트가 일치한다(남은 차이는 벽시계 시간뿐). HTML은 자바와 절 순서·문구·
  표 구조가 일치하고, 생성 날짜·소요 시간·절대 경로·특성 종류 순서(자바 HashSet
  순서)만 다르다. 플롯 3종은 치수(700x450, 872x661)·레이아웃·색·계열·범례·축 눈금이
  자바와 일치하고, 글꼴은 5x7 비트맵 근사라 바이트 일치는 대상이 아니다.
- 디버그 정리: MAXENT_DUMP_IT·MAXENT_DUMP_LAM·MAXENT_TRACE·MAXENT_DUMP·
  MAXENT_AUC8·GENCNT·GENDBG 블록과 임시 산출물(_fixdiff2)을 제거했다.
- 테스트: 코어 라이브러리·회귀 테스트가 통과한다(전체 실행은 별도 기록).
- 남은 문제: maxent.log의 시간 값, HTML의 날짜·시간·절대 경로·특성 종류 순서,
  플롯 글꼴, .grd Created 줄은 실행 환경 의존이라 값이 다르다(형식은 일치).
- 완료 여부: COMPLETE.

- 빌드 아이콘: `assets/make_icon.py`로 그은 `assets/icon.ico`(16~256px)를
  maxentrust-cli·maxentrust-gui의 build.rs가 winres로 실행 파일에 심는다. Windows에서
  두 실행 파일 모두 아이콘 리소스가 확인된다. GUI는 컴파일 때 넣은 icon.rgba를
  뷰포트 창 아이콘으로 넘겨 제목줄·작업표시줄 아이콘도 같다.
- 추가 기능 문서: 자바 원본에 없는 기능(프리셋·멀티코어·테마·한글 글꼴·설정 저장·
  덮어쓰기 확인·뷰어·도움말·빌드 아이콘)을 `docs/extra_features.md`에 정리했다.
- 영문 문서: 위 문서들의 영문 미러를 `docs/en/`과 `README_en.md`에 두었다.

## 10단계: 투영만 실행과 복원 검증

- 투영만 체크: GUI 테마 행의 Auto 바로 뒤에 "Projection only" 체크를 두었다.
  켜면 학습을 건너뛰고 출력 폴더의 `<종>.lambdas` 계수 파일로만 투영한다.
  기준 모델이 없으면(반복 분석처럼 기준 파일이 안 쓰인 경우) 반복 모델 전체를
  투영하고 요약 격자로 합친다.
  자바 원본에는 없는 편의 기능이다.
- 복원 경로: `Engine::from_lambdas`가 계수 파일을 학습 때와 같은 특성 체인
  (클램프 기저·스케일 래퍼·힌지)으로 되살리고, 학습 밀도와 같은 방식(정규화 전
  밀도 저장)으로 엔트로피를 복원한다. 점 집합은 `Engine::collect_pts`로 학습과
  같은 순서(배경+추가 표본)를 다시 뽑는다. 단위 테스트가 학습 투영과 복원 투영이
  같은지 전 셀 비교로 확인한다.
- 고친 버그 두 가지: 스윕에서 비유한값 밀도가 동률 비교를 못 넘겨 무한 반복(릴리
  스에서는 행이 쌓여 메모리 폭발)하던 것을 유한값만 남기도록 고쳤다. 작은 격자
  PNG의 색바가 top>bot이 되어 언더플로로 터지던 것을 자르기로 막았다.

## 11단계: 투영 폴더 선택 dialog

- 투영 경로 Browse로 폴더를 고르면 `expand_projection`이 그 아래 .asc를 직접
  담은 리프 폴더로 넓히고 체크박스 dialog(기본 전부 체크)를 띄운다. 고른 리프는
  출력 폴더 아래 선택한 루트와 같은 구조의 하위 폴더에 각각 투영된다. 단독
  폴더 이름부터 하위 구조가 미러된다. 폴더 하나를 워커 하나(최대 네 개)가
  맡아 병렬로 투영하고, 끊기면 합쳐진 폴더는 건너뛴다. 리프가
  100개를 넘으면 상태 줄에 개수를 띄워 과투영을 눈으로 잡게 한다. 자바 원본에
  없는 기능이며 단위 테스트가 실제 데이터 폴더(ACCESS-CM2/SSP126)로 확인한다.

## 12단계: 정합성 매니페스트와 빌드 번호 (1.0.2)

- 출력 루트의 `maxent_manifest.json`에 학습이 끝날 때 모델 파트(종 이름, 기준
  람다스 SHA-256, 반복 수, 반복 람다스 해시, 학습 시각, 레이어 경로, 출력 형식)를
  쓰고, 투영 폴더 하나가 끝날 때마다 그 폴더의 기록(상대 경로, 반복 번호, 종 접두
  .asc 파일 해시, 완료 시각)을 추가한다. 코드는 `crates/maxent-core/src/manifest.rs`.
- Run을 누르면 해시를 대조해 어긴 폴더가 있으면 재투영·건너뛰기·취소 dialog를
  띄운다. 재투영은 어긴 폴더만 다시 돌리고, 모델만 바뀌었으면 전체를 다시 돌린다.
  매니페스트가 없으면 처음 실행이므로 묻지 않는다. CLI는 쓰기만 한다.
- GUI `build.rs`가 컴파일 시각을 읽어 `Build:yyMMddHHmm` 빌드 번호를 만들고 창
  제목과 도움말 버전 줄에 보인다.
- 투영 폴더 상대 경로를 슬래시로 통일해 매니페스트 키와 출력 하위 경로가 플랫폼
  구분자에 묶이지 않게 했다. 자바 원본에는 없는 기능이다.
