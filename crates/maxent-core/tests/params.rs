//! 자바 Params/Parameters/Parameter/ParamsPre/GetIniValueParser 포팅의 단위 테스트.
//! 기준은 _javasrc의 원본 동작과 parameters.csv의 정의다.

use maxent_core::params::{IniFile, Level, PType, PVal, ParamsPre};

fn data_dir() -> std::path::PathBuf {
    // 크레이트는 maxent-rust/crates/maxent-core 이므로 루트는 세 단계 위다.
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").to_path_buf()
}

fn samples_path() -> String {
    data_dir().join("01.SpeicesLIST/Kaloula_borealis.csv").to_string_lossy().to_string()
}

fn layers_dir() -> String {
    data_dir().join("02.ASCII_DATA/GCM-Current/SSP-Current/Present").to_string_lossy().to_string()
}

#[test]
fn csv_정의_불러오기() {
    let pp = ParamsPre::new();
    let params = &pp.params;
    // 헤더를 뺀 데이터 행 수와 같다.
    assert!(params.all_params().len() >= 80, "파라미터 수 {}", params.all_params().len());
    let s = params.get_parameter("samplesfile").expect("samplesfile");
    assert_eq!(s.abbreviations, "s");
    assert_eq!(s.level, Level::Special);
    assert_eq!(s.ptype, PType::File);
    let e = params.get_parameter("environmentallayers").expect("environmentallayers");
    assert_eq!(e.abbreviations, "e");
    let of = params.get_parameter("outputformat").expect("outputformat");
    assert!(of.is_selection());
    assert_eq!(of.default, PVal::Str("cloglog".into()));
    for v in ["cloglog", "logistic", "cumulative", "raw"] {
        assert!(of.is_allowed_value(v), "{}", v);
    }
    let t = params.get_parameter("threads").expect("threads");
    assert_eq!(t.default, PVal::Int(1));
    assert_eq!(t.minint, 1);
    assert_eq!(t.maxint, 10000);
    let b = params.get_parameter("betamultiplier").expect("betamultiplier");
    assert_eq!(b.default, PVal::Doub(1.0));
    let mb = params.get_parameter("maximumbackground").expect("maximumbackground");
    assert_eq!(mb.default, PVal::Int(10000));
}

#[test]
fn parse_param_키값과_접두() {
    let mut pp = ParamsPre::new();
    assert!(pp.parse_param("betamultiplier=2.0"));
    assert_eq!(pp.params.get_double("betamultiplier"), Some(2.0));
    assert!(pp.params.changed("betamultiplier"));
    assert!(pp.parse_param("nopictures"));
    assert_eq!(pp.params.get_boolean("pictures"), Some(false));
    assert!(pp.parse_param("dontlogscale"));
    assert_eq!(pp.params.get_boolean("logscale"), Some(false));
    assert!(pp.parse_param("jackknife"));
    assert_eq!(pp.params.get_boolean("jackknife"), Some(true));
    // 선택 키는 해당 파라미터에 대입된다.
    assert!(pp.parse_param("raw"));
    assert_eq!(pp.params.get_string("outputformat"), Some("raw".into()));
    // 알 수 없는 인수는 false.
    assert!(!pp.parse_param("zzz"));
    // 불리언에 값 을 붙이면 거부된다.
    assert!(!pp.parse_param("jackknife=maybe"));
}

#[test]
fn read_from_args_약어와_초기화_오류() {
    let mut pp = ParamsPre::new();
    let args: Vec<String> = ["-J", "-o", "dir", "betamultiplier=1.5"]
        .iter().map(|s| s.to_string()).collect();
    assert_eq!(pp.read_from_args(&args), None);
    assert_eq!(pp.params.get_boolean("jackknife"), Some(true));
    assert_eq!(pp.params.get_string("outputdirectory"), Some("dir".into()));
    assert_eq!(pp.params.get_double("betamultiplier"), Some(1.5));
    let mut pp2 = ParamsPre::new();
    let err = pp2.read_from_args(&["-Z".to_string()]);
    assert_eq!(err, Some("-Z".to_string()));
}

#[test]
fn command_line_형식과_실수_표기() {
    let mut pp = ParamsPre::new();
    pp.parse_param("betamultiplier=2");
    pp.parse_param("jackknife");
    let cmd = pp.command_line(None);
    assert!(cmd.starts_with("java density.MaxEnt nowarnings noprefixes"), "{}", cmd);
    // 자바 Double.toString은 정수값도 2.0으로 쓴다.
    assert!(cmd.contains("betamultiplier=2.0"), "{}", cmd);
    assert!(cmd.contains(" jackknife"), "{}", cmd);
}

#[test]
fn 편파_인수_부작용() {
    let mut pp = ParamsPre::new();
    pp.parse_param("factorbiasout=bias.asc");
    pp.read_from_args(&[]);
    assert_eq!(pp.params.get_string("biasfile"), Some("bias.asc".into()));
    assert_eq!(pp.params.get_string("biastype"), Some("3".into()));
    let mut pp2 = ParamsPre::new();
    pp2.parse_param("debiasaverages=avg.asc");
    pp2.read_from_args(&[]);
    assert_eq!(pp2.params.get_string("biastype"), Some("7".into()));
}

#[test]
fn ini_왕복과_대소문자() {
    let path = std::env::temp_dir().join("maxent_params_test.ini");
    let _ = std::fs::remove_file(&path);
    let name = path.to_string_lossy().to_string();
    {
        let mut ini = IniFile::new(&name, false).unwrap();
        assert!(ini.set_value("MaxEnt", "BetaMultiplier", "2.5").unwrap());
        assert!(ini.set_value("maxent", "outputformat", "logistic").unwrap());
        ini.save_file().unwrap();
    }
    let ini = IniFile::new(&name, false).unwrap();
    assert_eq!(ini.get_value("MAXENT", "betamultiplier"), "2.5");
    assert_eq!(ini.get_value("maxent", "OutputFormat"), "logistic");
    assert_eq!(ini.get_value("maxent", "nothing"), "");
    assert!(ini.get_subjects().contains(&"maxent".to_string()));
    let mut ini2 = IniFile::new(&name, false).unwrap();
    ini2.delete_value("maxent", "outputformat").unwrap();
    assert_eq!(ini2.get_value("maxent", "outputformat"), "");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn 토글_선택_뒤집기() {
    let mut pp = ParamsPre::new();
    let names: Vec<String> = ["a", "ab", "b"].iter().map(|s| s.to_string()).collect();
    // 기본 접두 허용이면 ab도 함께 뒤집힌다.
    let bits = pp.get_selected_bits(&names, &["a".to_string()], true);
    assert_eq!(bits, vec![false, false, true]);
    // prefixes=false면 완전 일치만.
    pp.params.set_value("prefixes", "false").unwrap();
    let bits = pp.get_selected_bits(&names, &["a".to_string()], true);
    assert_eq!(bits, vec![false, true, true]);
    // 호출마다 모두 참에서 시작하므로 효과 없는 토글은 그대로다.
    let bits = pp.get_selected_bits(&names, &["zz".to_string()], false);
    assert_eq!(bits, vec![true, true, true]);
}

#[test]
fn set_selections_저장소_데이터() {
    let mut pp = ParamsPre::new();
    pp.set_selections(&layers_dir(), &samples_path());
    assert!(!pp.layers.is_empty());
    assert_eq!(pp.species, vec!["Kaloula_borealis".to_string()]);
    assert!(pp.layer_types.iter().all(|t| t == "Continuous"));
    // 정렬 순서이고 미사용 목록과 겹치지 않는다.
    let mut sorted = pp.layers.clone();
    sorted.sort();
    assert_eq!(pp.layers, sorted);
    for u in &pp.unused_layers { assert!(!pp.layers.contains(u)); }
    // 토글로 첫 레이어를 범주형으로, 한 종을 제외한다.
    let mut pp2 = ParamsPre::new();
    let first = pp.layers[0].clone();
    pp2.parse_param(&format!("togglelayertype={}", first));
    pp2.parse_param("togglespeciesselected=Kaloula_borealis");
    pp2.set_selections(&layers_dir(), &samples_path());
    assert_eq!(pp2.layer_types[0], "Categorical");
    // 종 토글은 species에서 빠지고, 레이어 토글을 쓰지 않았으므로 unused_layers는 비어 있다.
    assert!(pp2.species.is_empty());
    assert!(pp2.unused_layers.is_empty());
    assert!(!pp2.layers.is_empty());
}