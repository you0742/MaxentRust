# 후속 이식 순서

기준은 `docs/porting_status.md`의 최종 현황이다. 남은 항목은 부분 22개와 미이식 79개로
총 101개다. 아래 순서는 의존성과 출력 영향력을 기준으로 정했다.

순서 원칙:

1. 모든 이후 단계가 읽는 표(파라미터·설정)부터 완성한다.
2. 특성 생성과 캐싱, 그다음 표본·CSV 입출력, 그다음 격자 타입과 이진 IO 순으로,
   아래 단계가 위 단계의 결과를 입력으로 쓰는 순서를 따른다.
3. 도구 보완, 새 분석, 뷰어, 변환·예외 순으로 사용자 가시성이 낮은 것부터 뒤로 미룬다.
4. 실행에 필요하지 않은 Swing 라이브러리는 도입하지 않는다.

각 단계는 자바 기준 출력과 대조해 통과해야 다음 단계로 넘어간다.

## 1단계 파라미터·설정 (6개)

대상: Params, Parameters, Parameter, ParamsPre, GetIniValueParser, Utils.

이유: CLI·GUI·검증·경고가 모두 이 표를 읽는다. parameters.csv 기반 검증과 경고 문구,
maxent.ini 저장·읽기가 자바와 같아져야 이후 단계의 옵션 추가가 충돌하지 않는다.

검증: 파라미터별 기본값·유효 범위·경고 문구 대조, ini 저장 후 재시작 시 동일 동작,
CLI와 GUI의 옵션 매핑 일관성.

## 2단계 특성 파이프라인 (11개)

대상: FeatureGenerator, FeatureWithSamples, FeatureWithSamplesAsPoints, ScaledFeature,
ClampedFeature, SortedFeatureGenerator, CachedFeature, CachedScaledFeature,
BinaryFeature, ConstFeature, PolyhedralFeature.

이유: 특성 생성 경로와 캐시를 완성하고, ClampedFeature로 투영 클램핑을 완전하게,
ScaledFeature로 스케일 특성을 채운다. 캐시는 반복·잭나이프의 재평가 속도를 올린다.

검증: 활성 특성 수와 계수 파일 행 대조, 클램핑 투영 격자 최대차 1e-6 이하,
캐시 유무에 따른 학습 결과 동일성.

## 3단계 표본·CSV·정렬 (7개)

대상: Extractor, Csv, CsvWriter, CsvOnePass, DoubleIndexSort, DoubleIterator, FloatIndexSort.

이유: 배경 점과 테스트 표본 추출, CSV 따옴표· 이스케이프, 스트리밍 읽기가 모든 출력의
입력이다. Extractor를 완성해야 반복 종류별 표본 분할이 자바와 정확히 일치한다.

검증: 반복 종류별 배경 점·테스트 점 완전 일치, CSV 행·열 구성과 따옴표 대조.

## 4단계 격자 타입·이진 IO (12개)

대상: GridByte, GridShort, GridInt, GridDouble, GridUbyte, GridSet, GridSetDummy,
GridSetFromFile, LazyGrid, RunLengthEncoding, com/macfaq/io 두 클래스.

이유: 타입별 격자와 .mxe 이진 IO, 지연 로드를 붙여 큰 레이어의 메모리 동작과
다중 형식 입출력을 자바와 맞춘다. GridSet은 레이어 집합을 다루는 도구의 기반이다.

검증: .asc와 .mxe 왕복 대조, 지연 로드의 메모리 사용, GridSetFromFile 로딩 결과 대조.

## 5단계 도구 보완 (3개)

대상: Getval, tools Utils, ToBRTFormat. 함께 LimitingFactor와 Reduce의 근사 모드를
완전화한다.

이유: 도구 표면의 남은 구멍을 메운다. ToBRTFormat은 BRT 역변환 출력이다.

검증: 각 도구 출력의 자바 기준 대조, 근사 모드가 목표 셀 수와 정확히 일치.

## 6단계 분석 추가 (1개)

대상: PermutationImportance.

이유: 핵심이 동결된 뒤 붙이는 독립 지표다. 자바의 순열 중요도 열과 플롯을 그대로 재현한다.

검증: 순열 중요도 값과 열 순서 대조.

## 7단계 뷰어·파일 선택 (8개)

대상: Show, View, ShrunkGrid, GridZoom, Zoom, DirectorySelect, FileSelect, FileEntry.

이유: 격자 값 보기와 축척 이동, 파일 선택 위젯이다. rfd가 대신하는 부분은 동작만 맞춘다.

검증: 뷰어의 값 표시·축척 동작, 파일 선택 경로 반환 대조.

## 8단계 변환·예외 (4개)

대상: Convert, Explain, Explainold, TerminalException.

이유: 변환·설명 장치는 사용자 가시성이 가장 낮고, TerminalException은 종료 경로만 다룬다.

검증: 변환 출력 대조, 설명 문구 대조, 종료 코드 대조.

## 도입하지 않는 항목 (49개)

- ptolemy 40개: 앱틀릿·서블릿·플롯ML·데모. 실행에 필요하지 않고, 그래프 동작은
  plot_png가 이미 재현한다.
- gnu/getopt 3개: CLI 인수는 직접 파싱이 대체한다.
- gui/layouts 4개: Swing 레이아웃 매니저. egui 레이아웃이 대체한다.
- DoubleNumberField, WholeNumberField 2개: 숫자 입력 위젯. egui DragValue가 대체한다.

이 항목들은 자바 GUI 라이브러리 일부로, 계산·출력과 무관하다. 인터랙티브 플롯 창이나
스윙형 위젯이 필요해지면 그때만 재검토한다.