# 수치 동등성

자바 원본(maxent.jar, 동일 입력·배경 1000) 기준.

## 자바 기준

- Training AUC: 0.8180
- Regularized training gain: 0.6190
- Iterations: 500
- Background points: 1258
- 비영 계수: 선형(bio3, bio4), 이차(다수), 곱(다수)

## 러스트 (현재)

- Training AUC: 0.81790235 (자바 0.8179, 배경 1000 + 출현 260, 최대반복 500)
- 최종 손실 6.518255, 초기 손실 ln(1258) 자바와 동일
- 배경점: 자바 Extractor와 같이 격자 전체 유효 셀(144337)에서 저수지 샘플링, 자바 java.util.Random(시드 0)과 동일한 LCG
- 활성 특성: 자동 특성(선형·이차·곱·문턱·힌지 중 자동 선택)
- 출력: `maxentResults.csv`, `*.asc`, `*.lambdas`, `*_samplePredictions.csv`, 반복·투영·잭나이프 산출물

## 수정한 결함

이전 실행이 끝나지 않던 원인은 투영이 아니라 AUC 계산이었다.
배경점 중 결측(NaN)이 있는 점이 예측값 NaN을 만들고, `space.auc`의 병합 루프가
NaN 비교에서 진행하지 못해 무한 루프에 빠졌다.

- `space.auc`: 결측값 제외 및 `total_cmp` 정렬로 변경
- `Engine::auc`: 비유한 예측값 제외

## 남은 차이

- Cumulative 형식 최대차 0.003: 보간 인덱스 집합 차이(자바 임계 행, 러스트 점 밀도).
- 교차검증 평균 격자 약 0.1: 공유 생성기 대 반복별 생성기 상태의 난수 순서 차이.
- 그 외 영역(출력 격자 결측 표기, 결과 파일 형식, 반복 분석·평가 지표)은 대조 완료이며
  수치는 `docs/consistency_report.md`와 `docs/test_report.md`에 있다.

비교 방법: `compare_parity.ps1`로 세 프로그램의 AUC를 나란히 읽고, 계수는 `.lambdas`에서 비영 항목을 대조한다.
