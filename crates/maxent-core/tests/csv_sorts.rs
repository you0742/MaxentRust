//! 3단계 표본·CSV·정렬 단위 테스트: Csv 토크나이저, CsvOnePass, CsvWriter,
//! DoubleIndexSort·FloatIndexSort, DoubleIterator.

use maxent_core::csv::{Csv, CsvOnePass, CsvWriter, number_format};
use maxent_core::sorts::{DoubleIndexSort, FloatIndexSort, DoubleIterator};

#[test]
fn 이중_인덱스_정렬_자바_기준_순서() {
    // 자바 density.DoubleIndexSort를 jjs로 돌려 받은 동률 순서 그대로.
    let cases: Vec<(Vec<f64>, Vec<usize>)> = vec![
        (vec![3.0, 1.0, 2.0], vec![1, 2, 0]),
        (vec![1.0, 0.0, 1.0, 0.0], vec![1, 3, 0, 2]),
        (vec![0.5; 8], (0..8).collect()),
        (vec![2.0, 1.0, 2.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0],
         vec![3, 9, 6, 1, 5, 8, 11, 7, 10, 4, 0, 2]),
        (vec![5.0, 3.0, 9.0, 1.0, 7.0, 2.0, 8.0, 4.0, 6.0, 0.0,
              5.0, 3.0, 9.0, 1.0, 7.0, 2.0, 8.0, 4.0, 6.0, 0.0,
              5.0, 3.0, 9.0, 1.0, 7.0, 2.0, 8.0, 4.0, 6.0, 0.0,
              5.0, 3.0, 9.0, 1.0, 7.0, 2.0, 8.0, 4.0, 6.0, 0.0,
              5.0, 3.0, 9.0, 1.0, 7.0, 2.0, 8.0, 4.0, 6.0, 0.0],
         vec![39, 49, 29, 19, 9, 13, 43, 23, 3, 33, 5, 15, 25, 35, 45, 11, 41, 31,
              1, 21, 7, 47, 17, 27, 37, 30, 0, 10, 20, 40, 8, 38, 28, 18, 48, 4,
              44, 14, 24, 34, 46, 16, 26, 6, 36, 42, 2, 12, 32, 22]),
    ];
    for (vals, expect) in cases {
        assert_eq!(DoubleIndexSort::sort(&vals), expect, "입력 {:?}", vals);
    }
}

#[test]
fn 이중_인덱스_정렬_기초() {
    let vals = vec![3.0, 1.0, 2.0];
    let order = DoubleIndexSort::sort(&vals);
    assert_eq!(order, vec![1, 2, 0]);
    // 빈 배열과 한 원소.
    assert_eq!(DoubleIndexSort::sort(&[]), vec![]);
    assert_eq!(DoubleIndexSort::sort(&[7.0]), vec![0]);
}

#[test]
fn 이중_인덱스_정렬_동률은_삽입정렬_순서() {
    // 길이가 7 미만이면 삽입 정렬이라 동률은 원본 순서를 보존한다.
    let vals = vec![1.0, 0.0, 1.0, 0.0];
    let order = DoubleIndexSort::sort(&vals);
    assert_eq!(order, vec![1, 3, 0, 2]);
}

#[test]
fn 이중_인덱스_정렬_큰_배열은_값이_정렬된다() {
    // 길이 40 초과 경로를 태운다. 값만 확인하고 인덱스는 순열인지 본다.
    let mut vals: Vec<f64> = (0..100).map(|i| ((i * 37) % 100) as f64).collect();
    let order = DoubleIndexSort::sort(&vals);
    assert_eq!(order.len(), 100);
    let mut sorted = order.iter().map(|&i| vals[i]).collect::<Vec<f64>>();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(order.iter().map(|&i| vals[i]).collect::<Vec<f64>>(), sorted);
    let mut seen = vec![false; 100];
    for &i in &order { seen[i] = true; }
    assert!(seen.iter().all(|&s| s));
    // 음수 값도 정렬된다.
    vals = vec![-1.5, 2.5, 0.0, -1.5];
    let order = DoubleIndexSort::sort(&vals);
    assert_eq!(order.iter().map(|&i| vals[i]).collect::<Vec<f64>>(),
               vec![-1.5, -1.5, 0.0, 2.5]);
}

#[test]
#[should_panic(expected = "NaN encountered in DoubleIndexSort")]
fn 이중_인덱스_정렬_nan_예외() {
    DoubleIndexSort::sort(&[1.0, f64::NAN, 2.0]);
}

#[test]
fn float_인덱스_정렬() {
    let vals = vec![2.0f32, 0.5, 2.0];
    let order = FloatIndexSort::sort(&vals);
    assert_eq!(order, vec![1, 0, 2]);
}

#[test]
fn 이중_이터레이터_값_모으기() {
    let mut it = DoubleIterator::new(4, |i| i as f64 * 2.0);
    assert_eq!(it.get_vals(2.0), vec![0.0, 1.0, 2.0, 3.0]);
    // get_vals는 다시 시작한다.
    assert_eq!(it.get_vals(1.0), vec![0.0, 2.0, 4.0, 6.0]);
    assert!(!it.has_next());
    it.reset();
    assert!(it.has_next());
}

#[test]
fn csv_따옴표와_줄바꿈_필드() {
    let text = "a,b\n\"x,y\",z\n\"줄1\n줄2\",w\n";
    let mut csv = Csv::from_str("t.csv", text);
    assert_eq!(csv.headers, vec!["a", "b"]);
    let r1 = csv.get_record().unwrap();
    assert_eq!(r1, vec!["x,y", "z"]);
    let r2 = csv.get_record().unwrap();
    assert_eq!(r2, vec!["줄1\n줄2", "w"]);
    assert!(csv.get_record().is_none());
}

#[test]
fn csv_유러피언_구분자() {
    let text = "a;b\n1;2\n";
    let mut csv = Csv::from_str("t.csv", text);
    assert_eq!(csv.headers, vec!["a", "b"]);
    let r = csv.get_record().unwrap();
    assert_eq!(r, vec!["1", "2"]);
}

#[test]
fn csv_필드수_불일치는_건너뛴다() {
    let text = "a,b\n1,2,3\n4,5\n";
    let mut csv = Csv::from_str("t.csv", text);
    // 3필드 행은 경고 후 건너뛰고 2필드 행을 받는다.
    let r = csv.get_record().unwrap();
    assert_eq!(r, vec!["4", "5"]);
    assert!(csv.get_record().is_none());
}

#[test]
fn csv_형식_변환() {
    let s: Vec<String> = ["a", "b,c", "\"d\""].iter().map(|s| s.to_string()).collect();
    assert_eq!(Csv::to_csv_format(&s), "a,\"b,c\",\"d\"");
    assert_eq!(Csv::to_csv_format(&[]), "");
}

#[test]
fn csv_한_패스_읽기() {
    let text = "Species,LON\nKaloula,126.6\n";
    let mut csv = CsvOnePass::from_str("t.csv", text, ",");
    assert_eq!(csv.headers, vec!["species", "lon"]);
    assert!(csv.has_field("Species"));
    assert_eq!(csv.field_index("LON"), 1);
    let rec = csv.get_record().unwrap();
    assert_eq!(rec, vec!["Kaloula", "126.6"]);
    // 숫자에서 쉼표를 지운다. 자바는 세미콜론 구분 파일에서 쉼표가 든 숫자를 읽는다.
    let text2 = "v;w\n1,234.5;2\n";
    let mut csv2 = CsvOnePass::from_str("t2.csv", text2, ";");
    csv2.get_record().unwrap();
    assert_eq!(csv2.get_double("v"), 1234.5);
    // 탭 구분.
    let text3 = "a\tb\n1\t2\n";
    let mut csv3 = CsvOnePass::from_str("t3.tab", text3, "\t");
    let rec3 = csv3.get_record().unwrap();
    assert_eq!(rec3, vec!["1", "2"]);
}

#[test]
fn csv_쓰기_서식과_열_추가() {
    let dir = std::env::temp_dir().join("maxent_csv_writer_test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("out.csv");
    let _ = std::fs::remove_file(&path);
    let mut w = CsvWriter::new(path.to_str().unwrap(), false).unwrap();
    w.print_double("AUC", 0.81790235);
    w.print_str("Species", "a,b");
    w.println();
    // 새 열을 추가하면 헤더가 다시 쓰인다.
    w.print_int("N", 260);
    w.print_double("AUC", 1.0);
    w.println();
    // 빈 행은 쓰지 않는다.
    w.println();
    w.close().unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "AUC,Species");
    assert_eq!(lines[1], "0.8179,\"a,b\"");
    assert_eq!(lines[2], "AUC,Species,N");
    assert_eq!(lines[3], "1.0000,,260");
    assert_eq!(lines.len(), 4);
}

#[test]
fn 숫자_서식_최소_네_자리() {
    assert_eq!(number_format(1.0), "1.0000");
    assert_eq!(number_format(1.5), "1.5000");
    assert_eq!(number_format(-2.25), "-2.2500");
    assert_eq!(number_format(1234.5), "1234.5000");
    assert_eq!(number_format(f64::NAN), "NaN");
    assert_eq!(number_format(f64::INFINITY), "Infinity");
}

#[test]
fn 표본_읽기는_따옴표를_처리한다() {
    let dir = std::env::temp_dir().join("maxent_csv_samples_test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("s.csv");
    std::fs::write(&path, "\"Species\",\"LAT\",\"LON\"\n\"Kaloula_borealis\",35.7,126.6\n").unwrap();
    let pts = maxent_core::samples::read_points(path.to_str().unwrap());
    assert_eq!(pts, vec![(126.6, 35.7)]);
    let names = maxent_core::samples::species_names(path.to_str().unwrap());
    assert_eq!(names, vec!["Kaloula_borealis".to_string()]);
}