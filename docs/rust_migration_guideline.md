# Maxent Java 원본의 Rust 완전 이식 프로젝트 통합 개발 지침

이 문서는 프로젝트의 최상위 개발 지침이다. 원본 저장소는 https://github.com/mrmaxent/Maxent 이고, 기준 소스는 로컬 `_javasrc` 클론이다.

## 1. 프로젝트 목표

기존 Java 기반 Maxent 프로그램 전체를 Rust로 완전히 이식한다. 대상은 Windows 10/11 64비트 네이티브 실행 파일이며, GUI와 CLI를 모두 유지하고 Java 실행 환경에 의존하지 않는다. 목적은 개선이나 재설계가 아니라 원본의 모든 기능, 알고리즘, 계산식, 처리 순서, 기본값, 분석 옵션, 입출력 형식, GUI, CLI 및 부속 도구를 유지하면서 구현 언어와 실행 환경만 Rust로 전환하는 것이다.

## 2. 최상위 개발 원칙

원본의 기능을 삭제·간소화·치환하지 않는다. 알고리즘의 원형(특성 생성, 조합, 정규화, 최적화, 학습, 예측, 출력 변환, 기여도, Permutation Importance, Jackknife, AUC, Threshold, Cross-validation, Bootstrap, Projection, Clamping, Extrapolation, MESS/Novel)을 그대로 보존한다. 특정 종에 맞춘 수정이나 보정을 금지한다. 기능적 완전성과 수치적 동등성을 별도 검증 항목으로 관리하며 두 가지 모두 완료되어야 이식 완료로 인정한다.

## 3. 개발 환경

Rust Stable, Cargo, Windows x86-64, MSVC toolchain, Windows SDK, Git, VS Code, Rust Analyzer, Rustfmt, Clippy, Cargo Test. 툴체인은 프로젝트 초기에 고정한다. 핵심 엔진은 Rust로 구현하고 Java는 참조 프로그램으로만 사용한다.

## 4. 원본 조사

저장소 전체(density, density/tools, com/macfaq/io, gnu/getopt, gui, ptolemy, 스크립트, 설정, 문서, 리소스, 라이선스)를 조사하고 기준 커밋을 기록한다. 핵심 클래스(MaxEnt, Parameters, Sample, SampleSet, Feature, BinaryFeature, CachedFeature, CachedScaledFeature, ClampedFeature, FeatureGenerator, FeaturedSpace, Sequential, Grid, GridIO, GridWriter, Project, Extractor, Evaluate, AUC, Threshold, AvgStderr, PermutationImportance, ResponsePlot, Explain, Convert, Csv, CsvWriter, Utils, ParallelRun, GUI)와 density/tools 전체를 목록화한다.

## 5. Rust 프로젝트 구조

크레이트: maxent-core, maxent-parameters, maxent-samples, maxent-features, maxent-optimizer, maxent-model, maxent-prediction, maxent-statistics, maxent-evaluation, maxent-raster, maxent-grid, maxent-projection, maxent-visualization, maxent-tools, maxentrust-cli, maxentrust-gui. 테스트는 java_parity, numerical, integration, raster, cli, gui로 분리한다.

## 6. 분석 엔진 완전 이식

데이터 처리, Feature 생성, 모델 학습 및 최적화, 예측 및 출력(Raw/Logistic/Cloglog), Projection/Clamping/Extrapolation/Novel/MESS, 통계 및 평가(AUC/ROC/Omission/Threshold/기여도/Permutation/Jackknife/반응 곡선), 반복 분석(Cross-validation/Bootstrap/Subsample/Random seed)을 원본과 동일하게 구현한다.

## 7. GIS 및 공간자료 처리

ASCII Grid 등 원본이 지원하는 형식, 격자 크기, 좌표계, 셀 크기, NoData, 경계, 정렬, 공간적 일치, 읽기/쓰기, 대용량 처리를 구현한다.

## 8. density/tools 전체 이식

모든 도구를 개별 실행 가능하게 이식하고 명령어, 인자, 기본 설정, 입출력, 계산, 오류 처리를 유지한다.

## 9. GUI 완전 이식

egui/iced/Slint 중 검증을 통해 선택한다. 기존 GUI의 입력, 설정, 실행, 진행, 오류, 로그, 결과, 그래프 기능을 누락 없이 유지하고 GUI와 엔진을 분리한다.

## 10. CLI 완전 호환

원본 명령행 옵션과 기본값을 유지하고 대응 관계를 문서화한다.

## 11. Java 원본과 Rust 결과 비교

동일 입력·설정·난수 조건에서 내부 계산 단계까지 비교한다. 수치 허용범위는 테스트 전에 정하고 차이는 근본 원인을 추적한다. 기능별 Java 결과, Rust 결과, 오차, 원인, 수정, 검증을 기록한다.

## 12. 메모리 및 성능 관리

소유권과 Borrowing 원칙, 버퍼 재사용, 대용량 배열 처리, 누수 방지, 안전한 병렬 처리를 유지하되 계산 결과를 바꾸지 않는다.

## 13. 초기 기술 검증

Windows 네이티브 빌드, 한글 경로, 긴 경로, 대용량 배열, 래스터 읽기/쓰기, CSV, 다중 스레드, 난수, 파일/폴더 선택, GUI 실행, CLI 실행, 오류 처리, DLL 의존, 타 환경 실행을 검증한다.

## 14. 테스트 및 품질 관리

단위, 통합, 회귀, 오류 테스트와 cargo fmt/clippy/test/check를 수행한다.

## 15. Windows 배포

네이티브 EXE, JVM 없이 실행, 의존성 확인, 깨끗한 환경 검증.

## 16. 라이선스

원본, 외부 구성요소, Rust 의존성의 라이선스를 확인하고 고지를 문서화한다.

## 17. 개발 진행

원본 조사 → 환경 검증 → 핵심 엔진 → 분석/평가 → GIS → 도구 → GUI → 동등성 검증 → 배포 순서로 진행합니다. 기능별 상태를 추적하고 계획만 작성하고 종료하지 않습니다.

## 18. 최종 완료 기준

전체 소스 조사, 핵심 알고리즘 이식, 모든 옵션/출력/공간/평가/반복 분석/도구/CLI/GUI 구현, 독립 실행, 단계별 비교, 회귀, 라이선스, 배포 문서까지 충족해야 완료로 인정합니다.

## 19. 절대 금지

알고리즘 임의 변경, 기능 삭제/간소화/치환, 종 맞춤 수정, maxnet 등 타 구현체 대체, 임의 보정, 다른 기본 파라미터, 미검증 결과 정상 간주, Java 내부 호출, 타 언어 대체, GUI/도구 생략, 빌드 성공만으로 완료 선언.

## 20. 최종 지시

원본 Java 소스를 직접 분석하고 각 기능을 Rust로 구현하며 동일 입력·설정 결과를 비교한다. 기능적 완전성, 계산 알고리즘 보존, 수치적 동등성, Windows 네이티브 독립 실행을 모두 달성해야 완료이다.