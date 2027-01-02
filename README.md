# MaxentRust v1.0.3

변경 내역은 [CHANGELOG.md](CHANGELOG.md)에 있다(영문 [docs/en/CHANGELOG.md](docs/en/CHANGELOG.md)).

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25865491.svg)](https://doi.org/10.5281/zenodo.25865491)

원본 Java MaxEnt 3.4.4를 독립 네이티브 Rust 프로그램으로 이식한 워크스페이스다.
Windows 10/11 x64가 주요 대상이고, 리눅스 포팅 소스는 `maxent-rust-linux` 복사본
에서 같은 코드로 빌드·테스트했다.

프로그램 이름은 MaxentRust이고, 실행 파일은 Windows에서 maxentrust-cli.exe와
maxentrust-gui.exe, 리눅스에서 maxentrust-cli와 maxentrust-gui다.
JVM·JRE·JDK·JAR 의존 없이 동작하며, 자바의 계산식·처리 순서·기본값·
출력 파일 구성을 그대로 따른다.

크레이트 구성은 자바 클래스를 1:1로 대응시킨다.

- `maxent-core`: 학습·예측 엔진(`Engine`, `Space`, `Sequential`, `Feature`, `Grid`, `JRandom`)과
  출력 작성(`output`), 그래프 렌더러(`plot_png`).
- `maxentrust-cli`(디렉터리 crates/maxent-cli): 명령행 진입점. 원본 MaxEnt CLI와 같은 인수를 받고 부속 도구 27종을 서브커맨드로 제공한다.
- `maxentrust-gui`(디렉터리 crates/maxent-gui): egui 기반 GUI. 원본과 같은 실행 흐름과 설정·진행·취소·파일 선택을 제공한다.

## 빌드

```powershell
cd maxent-rust
& "$env:USERPROFILE\.cargo\bin\cargo.exe" build --release
```

전체 워크스페이스가 경고 없이 빌드된다. 실행 파일은 `target/release/maxentrust-cli.exe`와
`target/release/maxentrust-gui.exe`에 생성된다. 테스트는 다음이 통과한다.

```powershell
& "$env:USERPROFILE\.cargo\bin\cargo.exe" test --release -p maxent-core
```

리눅스는 복사본 `maxent-rust-linux`에서 같은 코드로 빌드한다. WSL Ubuntu에서 다음이
통과한다.

```bash
cd maxent-rust-linux
cargo build --release
cargo test --release
```

리눅스 GUI는 WSLg에서 Wayland/zink 경로가 불안정해 X11 백엔드와 소프트웨어 GL로
띄우는 것이 안정적이다.

```bash
WINIT_UNIX_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe ./target/release/maxentrust-gui
```

## 실행

명령행 사용 예는 다음과 같다.

```powershell
.\target\release\maxentrust-cli.exe `
  -e .\01.SpeicesLIST\Kaloula_borealis.csv `
  -x .\02.ASCII_DATA\GCM-Current\SSP-Current\Present `
  -o .\out `
  maximumbackground=1000
```

인수는 원본과 같은 이름을 쓴다.

- `-e`: 표본 파일.
- `-x`: 환경 레이어 디렉터리.
- `-o`: 출력 디렉터리. 비어 있으면 표본이 있는 폴더를 쓴다.
- `maximumbackground=N`: 배경 점 수(기본 10000).
- `jackknife`: 변수 중요도(잭나이프)를 결과 CSV와 요약 페이지에 더한다.
- `responsecurves`: 변수별 반응곡선 PNG와 `_responseCurves.csv`를 쓴다.
- `outputformat=형식`: 예측 격자 출력 형식(Cloglog/Logistic/Cumulative/Raw).
- `defaultprevalence=값`: Logistic 형식의 기본 출현율(기본 0.5).
- `replicates=N`: 반복 실행 수. `replicatetype=종류`(Crossvalidate/Bootstrap/Subsample)와 함께 쓴다.
- `randomtestpoints=N`: 반복별 테스트 점 비율.
- `projectionlayers=DIR`: 학습 모델을 DIR 레이어에 투영하고 MESS를 쓴다. 쉼표로 여러
  폴더를 연결하면 한 번의 학습으로 모두에 투영한다.
- `betamultiplier=값`: 정규화 배수(기본 1).
- `maximumiterations=N`, `convergence=값`: 훈련 반복 상한과 수렴 문턱.
- `randomseed=값`: 학습 난수 시드.
- `linear=`, `quadratic=`, `product=`, `threshold=`, `hinge=`: 특성 클래스 토글.
- `multicore`, `threads=N`: 병렬 실행과 워커 수(자동 또는 2~6).

투영하면 예측 `.asc`, 클램핑 차분 `.asc`, 신규성 `.asc`, 한계 변수 `.asc`와 점 겹침 PNG가
함께 기록된다. 반복 분석은 반복별 `.asc`·`.html`·ROC·반응곡선과 요약 격자 5종·요약 HTML을 쓴다.

## GUI

표본·레이어·출력·투영 경로를 고르고 특성(Linear/Quadratic/Product/Threshold/Hinge/Auto)을
선택한 뒤 실행한다. 원본과 같은 흐름을 제공한다.

- 상단 패널: Samples·Environmental layers·출력·투영 경로, 특성 체크, Output format·Output file type.
- 하단: 메뉴 두 줄은 박스로 감싼다. 첫 줄은 Preset(Select·이름·Save·Delete),
  Threads(Single/Multi-core), Workers(Auto 또는 2~6)이고 폭이 View 버튼까지
  맞는다. 두 번째 줄은 Theme(Auto/Light/Dark)와 투영만 체크, 상태 글자는 행
  끝 오른쪽이다. 그 아래 버튼 행에 Run·Settings·Help·View가 있고, 실행 중에는
  오른쪽에 Analysis Cancel이 뜬다. UI 문자열은 전부 영문이다.
- 설정 dialog: 원본 parameters.csv의 CORE/BASIC/ADVANCED/EXPERIMENTAL 항목과 툴팁,
  확인/취소. 확인은 설정을 적용하고 `maxent.ini`에도 저장한다.
- 실행은 별도 스레드에서 진행되고, 코어별 진행 줄이 단계(배경 점 선택·기본 적합·반복 적합·
  잭나이프)와 회차 진행을 보여 준다. 분석 취소 버튼(Analysis Cancel)이 있다.
  테마 행의 Auto 뒤 투영만 체크(Projection only)를 켜면 학습을 건너뛰고 출력
  폴더의 학습된 모델(.lambdas)로만 투영하며, 덮어쓰기 확인 dialog도 건너뛴다.
  기준 모델이 없으면 반복 모델 전체를 투영하고 요약 격자로 합친다.
- 출력 파일이 이미 있으면 지우고 다시 실행/덮어쓰기/취소를 묻는 확인 dialog가 뜬다.
  "Skip if output exists"가 켜져 있으면 건너뛴다.
- 투영 폴더 선택: Browse로 폴더를 고르면 .asc를 직접 담은 하위 리프 폴더로 넓혀
  체크박스 dialog를 띄운다(기본 전부 체크). 투영 결과는 선택한 루트와 같은 구조의
  하위 폴더를 출력 폴더 아래에 만들어 각각 기록된다. 상대 경로는 선택한 폴더
  이름부터 시작해 하위 구조가 그대로 미러된다. 폴더 하나를 워커 하나(최대 네
  개)가 맡아 병렬로 투영하고, 끊기면 합쳐진 폴더는 건너뛴다. 통합 파일은
  `<종>_<폴더>_avg.asc` 형식이고 반복별 투영은 HTML을 쓰지 않는다. Browse는
  경로를 누적하지 않고 선택한 폴더로 교체한다.
- 정합성 매니페스트: 학습이 끝날 때 출력 루트(학습 결과 폴더)의 `maxent_manifest.json`에
  모델 파트(람다스 해시, 반복 수, 학습 시각 등)를 쓰고, 투영 폴더 하나가 끝날 때마다
  그 기록을 복사해 폴더 안에 남긴다. Run을 누르면 루트 기록과 폴더 사본, 현재 파일을
  비교해 어긴 폴더가 있으면 재투영·건너뛰기·취소를 묻는 dialog가 뜬다.
- 창 제목과 도움말 버전 줄에 빌드 번호(`Build:yyMMddHHmm`, 컴파일 시각)가 보인다.
- Auto 특성은 원본과 달리 비활성화한다.

## 정합성

자바 기준 출력과 대조한 요약이다. 영역별 표와 남은 차이, 재현 명령은
`docs/consistency_report.md`에 있다.

- 배경 점 1000개, 초기·최종 손실, `.lambdas` 99행, `_samplePredictions.csv`, `maxentResults.csv`
  85열, `_omission.csv` 391행: 완전 일치.
- 예측 `.asc` 최대차 1e-6(Cumulative 0.003), 잭나이프 40 이득 5e-05, 투영·MESS 5.1e-05.
- 반복 분석은 분할·배경 점 완전 일치, 요약 격자 값 수준 일치, 평균 격자 최대차 약 0.1
  (생성기 순서 차이).
- 부속 도구 27종은 완전 일치 또는 5e-05.

## 부속 도구

원본 `density.tools`의 도구를 명령행 서브커맨드로 제공한다. 각 도구는 자바와 같은 인수를 받는다.

- `correlation 격자1 격자2`: 두 격자의 피어슨 상관계수를 출력한다.
- `mask 입력 마스크 출력`: 두 격자 모두 값이 있는 셀만 남긴다.
- `threshold 입력 임계값 출력`: 임계값 이상은 1, 미만은 0.
- `sum 격자...`: 각 격자의 유효 셀 합을 출력한다.
- `addconstant 오프셋 출력폴더 격자...`: 모든 셀에 오프셋을 더한 격자를 쓴다.
- `union 출력 격자...`: 적어도 하나에 값이 있는 셀은 1(nodata 0).
- `count [-t 임계값] [-c] 격자...`: 유효 셀 수·합·임계값 이상 비율(범주별 개수)을 출력한다.
- `scatter 격자...`: 무작위 셀 10000개를 뽑아 값을 한 줄에 출력한다.
- `coarsen 반경 출력폴더 격자...`: (2반경+1) 블록 합으로 격자를 줄인다.
- `plus 출력 격자...`: 여러 격자의 평균.
- `toboolean 입력 출력`: 값이 있는 셀은 1.
- `dimensions 격자...`: 격자 치수(열·행·모서리·셀크기)를 출력한다.
- `checkerboard 표본행렬 블록행 블록열 오프셋 접미사 격자`: 표본을 블록 홀짝으로 학습/시험 CSV로 나눈다.
- `histogram [-b 빈수] 격자...`: 레이어별 히스토그램(빈 중심·분수)을 출력한다.
- `interpolate 격자1 격자 연도1 연도2 간격 출력폴더 접미사`: 두 격자 사이를 선형 보간한다.
- `csvtogrid CSV x열 y열 차원격자 출력`: CSV 점으로 0/1 격자를 만든다.
- `subsample 입력폴더 출력폴더 간격 형식`: 격자를 간격으로 표본 추출한다.
- `reproject [-x -y -r -c -s -f] 출력폴더 격자...`: 새 차원으로 격자를 다시 샘플링한다.
- `filtersamples 표본 마이드스트 출력`: 마이드스트 이내 점제를 버리고 표본을 거른다.
- `jiggle [-p 백분율] CSV`: 레이어 값에 무작위 잡음을 더해 새 CSV를 쓴다.
- `reduce 입력폴더 출력폴더 [목표셀수]`: 유효 셀 수로 정한 간격으로 격자를 줄인다.
- `restrict [-s 표본] [-p 마이드스트] [-P 맥스디스트] 입력 출력`: 표본 거리에 따라 격자 값을 줄인다.
- `randomsample 개수 격자...`: 격자에서 무작위 배경 점을 뽑아 좌표와 레이어 값을 출력한다.
- `jackauc 종 표본폴더`: 잭나이프 격자별로 표본점 값과 그 아래 셀 비율을 출력한다.
- `eval 예측CSV 출현목록 미출현목록`: AUC·상관·제곱오차·오분류를 출력한다.
- `csv2grid [-r 행] [-c 열] 템플릿 CSV 값열 출력`: 행·열 색인 CSV로 격자를 만든다.
- `mid 격자폴더 출력`: 레이어 값의 중앙 영역 가중으로 출현 확률 격자를 쓴다.
- `getvalall 격자폴더`: 모든 레이어에 값이 있는 셀의 좌표와 값을 탭으로 출력한다.
- `randomsample3 개수 격자...`: 값이 있는 무작위 셀을 뽑아 좌표와 값을 출력한다.
- `nceasmonge 예측파일 표본파일 접미사`: 예측값과 표본 id를 짝지어 CSV를 쓴다.
- `frombrt 예측파일 행 열 출력`: BRT 예측 파일을 격자로 쓴다.
- `limitingfactor`(실행 플래그): 학습 후 각 셀의 한계 변수 격자와 변수 인덱스 표를 쓴다.

자바 기준과 대조해 상관계수·합·개수·임계값·합집합·히스토그램·치수·체크보드·randomsample·
restrict·reduce·eval·csv2grid·mid은 완전 일치(부동소수 반올림 5e-05 이내), 마스크·coarsen·
plus·서브샘플·재투영도 반올림 범위 안에서 일치한다. 필터샘플과 지글은 자바가 시간 시드를
써서 재현 대상이 아니고, 잭나이프 AUC는 잭나이프 격자(`_j*.mxe`)가 있을 때 동작한다.

## 문서

- `docs/consistency_report.md`: 영역별 이식 정합성, 남은 차이, 재현 방법.
- `docs/source_inventory.md`: 원본 자바 소스 인벤토리와 이식 상태.
- `docs/migration_matrix.md`: 자바 클래스별 Rust 대응 표.
- `docs/numerical_parity.md`: 자바 기준과 러스트의 수치 동등성.
- `docs/test_report.md`: 회귀 테스트와 수치 동등성 보고서.
- `docs/build_guide.md`: 빌드·실행·옵션 가이드.
- `docs/license.md`: 원본 라이선스와 기준 커밋(`963d0114`).
- `docs/porting_status.md`: GitHub 저장소와 대조한 클래스별 이식 현황.
- `docs/porting_roadmap.md`: 남은 항목의 단계별 이식 순서와 검증 기준.
- `docs/extra_features.md`: 원본에 없는 추가 기능(정합성 매니페스트, 빌드 번호).

## 라이선스

원본 자바 소스는 Steven Phillips, Miro Dudik, Rob Schapire의 MIT형 라이선스를 따르고,
러스트 이식본은 이를 상속한다. 원문은 `docs/license.md`에 있다.
