//! 원본 MaxEnt CLI와 호환되는 명령행 진입점.

use maxent_core::engine::Engine;
use maxent_core::fdlibm::JavaFloat;
use maxent_core::grid::Grid;
use maxent_core::samples::read_points;
use std::collections::HashSet;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // 부속 도구: 첫 인수가 도구 이름이면 해당 도구를 실행하고 끝낸다.
    if args.len() >= 2 {
        if run_tool(&args[1], &args[2..]) { return; }
    }
    // 자바 ParamsPre로 모든 인수를 파싱한다. 약어·키=값·no접두를 모두 받는다.
    let mut pp = maxent_core::params::ParamsPre::new();
    if pp.read_from_args(&args[1..]).is_some() { std::process::exit(1); }
    maxent_core::params::utils::apply_static_params(&pp);
    let samples = pp.params.get_string("samplesfile").unwrap_or_default();
    let layers = pp.params.get_string("environmentallayers").unwrap_or_default();
    // 자바 MaxEnt.main은 파싱 뒤 setSelections로 종·레이어·자료형을 정한다.
    pp.set_selections(&layers, &samples);
    let p = &pp.params;
    // 자바는 outputdirectory가 비어 있으면 현재 디렉터리에 쓴다.
    let mut out = p.get_string("outputdirectory").unwrap_or_default();
    if out.is_empty() { out = ".".to_string(); }
    // 자바 Runner.start는 로그를 열고 날짜·버전 줄을 찍는다.
    let verbose = p.get_boolean("verbose").unwrap_or(false);
    maxent_core::log::begin();
    maxent_core::log::echoln(&maxent_core::textio::date_string());
    maxent_core::log::echoln("MaxEnt version 3.4.4");
    let max_background = p.get_int("maximumbackground").unwrap_or(10000) as usize;
    let jackknife = p.get_boolean("jackknife").unwrap_or(false);
    let respcurves = p.get_boolean("responsecurves").unwrap_or(false);
    let writeplotdata = p.get_boolean("writeplotdata").unwrap_or(false);
    let limiting = args.iter().any(|a| a == "limitingfactor");
    let projdir = p.get_string("projectionlayers").unwrap_or_default();
    let output_format = p.get_string("outputformat").unwrap_or_default();
    let default_prevalence = p.get_double("defaultprevalence").unwrap_or(0.5);
    let replicates = p.get_int("replicates").unwrap_or(1) as usize;
    let replicatetype = p.get_string("replicatetype").unwrap_or_default();
    let randomtestpoints = p.get_int("randomtestpoints").unwrap_or(0) as usize;
    let regmult = p.get_double("betamultiplier").unwrap_or(1.0);
    let max_iter = p.get_int("maximumiterations").unwrap_or(500) as usize;
    let convergence = p.get_double("convergencethreshold").unwrap_or(1e-5);
    let mut threads = p.get_int("threads").unwrap_or(1) as usize;
    if args.iter().any(|a| a == "multicore") { threads = usize::MAX; }
    let feat_linear = p.get_boolean("linear").unwrap_or(true);
    let feat_quad = p.get_boolean("quadratic").unwrap_or(true);
    let feat_prod = p.get_boolean("product").unwrap_or(true);
    let feat_thresh = p.get_boolean("threshold").unwrap_or(false);
    let feat_hinge = p.get_boolean("hinge").unwrap_or(true);
    let polyhedral = p.get_boolean("polyhedral").unwrap_or(false);
    let allowpartialdata = p.get_boolean("allowpartialdata").unwrap_or(false);
    let points = read_points(&samples);
    if points.is_empty() { eprintln!("표본을 읽지 못했다"); std::process::exit(1); }
    std::fs::create_dir_all(&out).ok();
    // 선택된 레이어만 읽고, 토글로 바꾼 레이어는 범주형으로 둔다.
    let mut names = vec![];
    let mut grids = vec![];
    let mut cat: HashSet<String> = HashSet::new();
    for (i, name) in pp.layers.iter().enumerate() {
        let path = match maxent_core::params::utils::get_grid_absolute_path(&layers, name) {
            Some(p) => p,
            None => { eprintln!("레이어를 읽지 못했다: {}", name); continue; }
        };
        // 자바 Extractor.readGrids는 각 격자의 헤더를 검사하며 이 줄을 찍는다.
        maxent_core::log::report_doing(&format!("Checking header of {}", path));
        match Grid::read_grid(&path, -9999.0) {
            Ok(g) => {
                names.push(name.clone());
                if pp.layer_types.get(i).map(|t| t == "Categorical").unwrap_or(false) { cat.insert(name.clone()); }
                grids.push(g);
            }
            Err(e) => eprintln!("레이어를 읽지 못했다: {}: {e}", path),
        }
    }
    if grids.is_empty() { eprintln!("레이어를 읽지 못했다"); std::process::exit(1); }
    // 자바 SampleSet2.read의 로그: 표본 파일 이름, 메모리, 위도 열 경고, Extractor 메모리.
    let sample_name = Path::new(&samples).file_name().unwrap().to_string_lossy().to_string();
    maxent_core::log::report_doing(&format!("Reading samples from {}", sample_name));
    maxent_core::log::report_memory("Read samples");
    if let Some(w) = maxent_core::samples::lat_column_warning(&samples) {
        maxent_core::log::warn(&w);
    }
    maxent_core::log::report_memory("Extractor");
    let grids_clone = grids.clone();
    let mut eng = Engine::new(names, grids, cat);
    // 특성 클래스 문자열을 토글에서 만든다(원본 순서 l,q,p,t,h).
    let mut classes = String::new();
    if feat_linear { classes.push('l'); }
    if feat_quad { classes.push('q'); }
    if feat_prod { classes.push('p'); }
    if feat_thresh { classes.push('t'); }
    if feat_hinge { classes.push('h'); }
    if classes.is_empty() { classes = "lqph".to_string(); }
    eng.set_classes(&classes);
    eng.set_polyhedral(polyhedral);
    eng.set_allowpartialdata(allowpartialdata);
    eng.set_max_iterations(max_iter);
    eng.set_convergence(convergence);
    // 자바 Runner: randomseed가 참이면 현재 시간으로, 거짓이면 시드 0(엔진 기본값)으로 시작한다.
    if p.get_boolean("randomseed").unwrap_or(false) {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
        eng.set_random_seed(seed);
    }
    if !output_format.is_empty() { eng.set_output_format(&output_format); }
    eng.set_default_prevalence(default_prevalence);

    // 원본 Extractor.readSamples와 같은 난수 생성기 상태를 유지하도록 엔진이 직접 고른다.
    let bg = eng.select_background(max_background);
    eprintln!("배경 {} 표본 {}", bg.len(), points.len());
    eng.set_verbose(verbose);
    // 자바는 표본 파일의 종 이름 열을 쓴다. 종 목록이 비어 있으면 파일 이름을 쓴다.
    let species = pp.species.first().cloned()
        .unwrap_or_else(|| Path::new(&samples).file_stem().unwrap().to_string_lossy().to_string());
    eng.set_species(&species);
    // 자바 Runner: addSamplesToBackground가 참이면 이 줄을 찍는다(writeLog 앞).
    maxent_core::log::echoln("Adding samples to background in feature space");
    // 자바 Runner.writeLog: 명령행, 종, 레이어, 레이어 유형, 바뀐 파라미터를 찍는다.
    let mut changed_kv: Vec<String> = vec![format!("maximumbackground={}", max_background)];
    if verbose { changed_kv.push("verbose=true".to_string()); }
    if replicates > 1 { changed_kv.push(format!("replicates={}", replicates)); }
    if randomtestpoints > 0 { changed_kv.push(format!("randomtestpoints={}", randomtestpoints)); }
    if jackknife { changed_kv.push("jackknife=true".to_string()); }
    if respcurves { changed_kv.push("responsecurves=true".to_string()); }
    // outputformat은 명시적으로 바뀐 경우만 명령행에 덧붙인다(기본값 cloglog는 생략).
    if p.changed("outputformat") { changed_kv.push(format!("outputformat={}", output_format)); }
    let cmd = {
        let mut c = format!(" -s {} -e {} -o {}", samples, layers, out);
        for kv in &changed_kv { c.push(' '); c.push_str(kv); }
        c
    };
    let rep = {
        let mut r = format!("java density.MaxEnt nowarnings noprefixes outputdirectory={} samplesfile={} environmentallayers={}", out, samples, layers);
        for kv in &changed_kv { r.push(' '); r.push_str(kv); }
        r
    };
    maxent_core::log::echoln(&format!("Command line used: {}", cmd));
    maxent_core::log::echoln(&format!("Command line to repeat: {}", rep));
    maxent_core::log::echoln(&format!("Species: {}", pp.species.join(" ")));
    maxent_core::log::echoln(&format!("Layers: {}", eng.layer_names().join(" ")));
    let mut lts: Vec<String> = vec![];
    for i in 0..pp.layers.len() {
        lts.push(if pp.layer_types.get(i).map(|t| t == "Categorical").unwrap_or(false) { "Categorical" } else { "Continuous" }.to_string());
    }
    maxent_core::log::echoln(&format!("Layertypes: {}", lts.join(" ")));
    maxent_core::log::echoln(&format!("outputdirectory: {}", out));
    maxent_core::log::echoln(&format!("samplesfile: {}", samples));
    maxent_core::log::echoln(&format!("environmentallayers: {}", layers));
    maxent_core::log::echoln(&format!("maximumbackground: {}", max_background));
    if verbose { maxent_core::log::echoln("verbose: true"); }
    maxent_core::log::echoln("");
    // 자바 writeHtmlDetails의 바뀐 파라미터 줄(자바 allParams 순서).
    let mut changed_lines: Vec<String> = vec![
        format!("outputdirectory: {}", out),
        format!("samplesfile: {}", samples),
        format!("environmentallayers: {}", layers),
        format!("maximumbackground: {}", max_background),
    ];
    if verbose { changed_lines.push("verbose: true".to_string()); }
    if replicates > 1 { changed_lines.push(format!("replicates: {}", replicates)); }
    if randomtestpoints > 0 { changed_lines.push(format!("randomtestpoints: {}", randomtestpoints)); }
    if jackknife { changed_lines.push("jackknife: true".to_string()); }
    if respcurves { changed_lines.push("responsecurves: true".to_string()); }
    if p.changed("outputformat") { changed_lines.push(format!("outputformat: {}", output_format)); }
    // 자바 commandLine(theSpecies): -E "" -E 종 을 넣고 verbose는 값 없이.
    let cmd_repeat = {
        let mut r = format!("java density.MaxEnt nowarnings noprefixes -E \"\" -E {} outputdirectory={} samplesfile={} environmentallayers={}", species, out, samples, layers);
        r.push_str(&format!(" maximumbackground={}", max_background));
        if verbose { r.push_str(" verbose"); }
        r
    };
    // 자바 Runner: 종 루프에서 makeFeatures 앞에 getSamples 메모리를 찍는다.
    maxent_core::log::report_memory("getSamples");
    // featuresWithSamples가 배경점에 없는 표본 조합을 내부에서 추가한다.
    eng.fit(&points, &bg, regmult, None);
    let auc = eng.auc();
    println!("AUC {:.4}", auc);
    let n_points = eng.space().map(|s| s.num_points).unwrap_or(0);
    // 자바 Runner: maxentRun이 끝나면 정규화 이득을 찍는다.
    if let Some(sp) = eng.space() {
        let gain = (sp.num_points as f64).jlog() - (sp.loss() + sp.l1reg());
        maxent_core::log::echoln(&format!("Resulting gain: {}", maxent_core::brt::java_double_string(gain)));
    }
    // 잠키프가 켜져 있으면 각 변수 뺀 학습·변수 하나만 쓴 학습의 이득을 열로 더한다.
    let jk = if jackknife { Some(eng.jackknife_gains(1.0)) } else { None };
    // 한계 변수: 각 셀에서 표본 평균으로 바꾸면 예측이 가장 크게 올라가는 변수.
    if limiting {
        let (lp_pred, lp_lim) = eng.limiting_factor(&grids_clone);
        let mut lascc = String::new();
        lascc.push_str(&format!("ncols {}\nnrows {}\nxllcorner {}\nyllcorner {}\ncellsize {}\nNODATA_value -9999\n",
            grids_clone[0].cols, grids_clone[0].rows, grids_clone[0].xmin, grids_clone[0].ymin, grids_clone[0].cell));
        for r in 0..grids_clone[0].rows {
            let line: Vec<String> = (0..grids_clone[0].cols).map(|c| format!("{}", lp_lim[r * grids_clone[0].cols + c])).collect();
            lascc.push_str(&line.join(" "));
            lascc.push('\n');
        }
        maxent_core::textio::write_crlf(Path::new(&out).join(format!("{}_limiting.asc", species)), &lascc).ok();
        println!("Index to output grid:");
        for (i, name) in eng.layer_names().iter().enumerate() { println!("{} {}", i, name); }
        let _ = lp_pred;
    }
    // 자바는 반복 실행 때 기본 모델 파일을 쓰지 않는다.
    if replicates <= 1 {
        maxent_core::output::write_outputs(&eng, &out, &species, auc, &points, &bg, &classes, n_points, jk.as_deref());
        // 자바 startHtmlPage~writeHtmlDetails: 표준 실행 HTML을 쓴다.
        let mut feature_types: Vec<String> = vec![];
        if feat_hinge { feature_types.push("hinge".to_string()); }
        if feat_prod { feature_types.push("product".to_string()); }
        if feat_linear { feature_types.push("linear".to_string()); }
        if feat_quad { feature_types.push("quadratic".to_string()); }
        if feat_thresh { feature_types.push("threshold".to_string()); }
        feature_types.sort();
        let meta = maxent_core::output::HtmlMeta {
            changed: &changed_lines,
            cmd_used: &cmd,
            cmd_repeat: &cmd_repeat,
            reg_values: &eng.reg_values(),
            feature_types: &feature_types,
            max_iter,
            time_secs: maxent_core::log::elapsed_secs().round() as i64,
        };
        let space0 = eng.space().unwrap();
        let mut html_bw: Vec<f64> = space0.density.iter().map(|d| d / space0.density_norm).collect();
        html_bw.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        maxent_core::output::write_standard_html(&eng, &out, &species, auc, &points, &bg, &html_bw, &[], &meta);
    }

    // 반복 분석: replicates>1이면 표본을 나눠 반복마다 모델을 돌리고 반복별·요약 격자와 HTML을 쓴다.
    if replicates > 1 {
        let kind = if replicatetype.is_empty() { "crossvalidate" } else { replicatetype.as_str() };
        let (acc, _slots, jk_acc) = maxent_core::engine::run_replicates(
            eng.layer_names().to_vec(), grids_clone.clone(), &classes, &points, &bg,
            1.0, &output_format, default_prevalence, replicates, kind, &species, &out, max_background, randomtestpoints, max_iter, respcurves, jackknife, threads, None, None,
            std::sync::Arc::new(vec![std::sync::atomic::AtomicUsize::new(0)]));
        let has_test = kind != "crossvalidate" && randomtestpoints > 0;
        // 자바 ParamsPre.commandLine처럼 바뀐 파라미터를 모두 실은 명령행 문구를 만든다.
        let mut opts = vec![format!("maximumbackground={}", max_background)];
        opts.push(format!("replicates={}", replicates));
        opts.push(format!("replicatetype={}", kind));
        if randomtestpoints > 0 { opts.push(format!("randomtestpoints={}", randomtestpoints)); }
        if respcurves { opts.push("responsecurves".to_string()); }
        if jackknife { opts.push("jackknife".to_string()); }
        if writeplotdata { opts.push("writeplotdata".to_string()); }
        if limiting { opts.push("limitingfactor".to_string()); }
        if !output_format.is_empty() { opts.push(format!("outputformat={}", output_format)); }
        if (default_prevalence - 0.5).abs() > 1e-12 { opts.push(format!("defaultprevalence={}", default_prevalence)); }
        if max_iter != 500 { opts.push(format!("maximumiterations={}", max_iter)); }
        if (convergence - 1e-5).abs() > 1e-12 { opts.push(format!("convergence={}", convergence)); }
        if (regmult - 1.0).abs() > 1e-12 { opts.push(format!("betamultiplier={}", regmult)); }
        if !feat_linear { opts.push("linear=false".to_string()); }
        if !feat_quad { opts.push("quadratic=false".to_string()); }
        if !feat_prod { opts.push("product=false".to_string()); }
        if feat_thresh { opts.push("threshold=true".to_string()); }
        if !feat_hinge { opts.push("hinge=false".to_string()); }
        if threads > 1 { opts.push(format!("threads={}", threads)); }
        if !projdir.is_empty() { opts.push(format!("projectionlayers={}", projdir)); }
        let cmd = maxent_core::output::command_line(&samples, &layers, &out, &opts);
        maxent_core::output::write_replicate_outputs(&out, &species, &grids_clone[0], &acc, kind, &eng.layer_names(), has_test, &cmd, &jk_acc);
        eprintln!("반복 {} 종류 {} 완료", acc.len(), kind);
    }
    // 학습이 끝났으면 매니페스트의 모델 파트를 쓴다. 읽기와 질문은 GUI가 맡는다.
    maxent_core::manifest::record_model(&out, &species, &layers, &output_format, replicates);

    // 반응곡선: 각 변수를 최소~최대에서 100단계로 바꾸며의 예측 밀도를 PNG·CSV로 쓴다.
    // 반복이 있으면 곡선은 반복별로 쓰므로 기본 모델은 쓰지 않는다(자바와 동일).
    if respcurves && replicates <= 1 {
        maxent_core::output::write_response_curves(&eng, &out, &species, writeplotdata, true, &output_format);
    }

    // 투영: projectionlayers가 있으면 학습 모델을 그 레이어에 적용하고 MESS를 쓴다.
    if !projdir.is_empty() {
        let test = Engine::test_split(&points, randomtestpoints);
        // 자바처럼 쉼표로 연결한 여러 폴더를 한 번의 학습으로 모두 투영한다.
        for d in projdir.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if let Err(e) = maxent_core::output::write_projection(&eng, &out, &species, d, &points, &test, true) {
                eprintln!("projection: {e}");
            }
        }
        // CLI는 쓰기만 한다. 매니페스트에 투영 파일의 해시를 남긴다.
        maxent_core::manifest::record_projection(&out, &species, "", &[]);
    }
    // 자바 Runner는 마지막에 "Ending"을 찍고 로그를 닫는다.
    maxent_core::log::echoln("Ending");
    maxent_core::log::write_log(&out, "maxent.log");
}

/// 부속 도구를 실행한다. 도구 이름이면 true, 아니면 false를 돌려준다.
fn run_tool(name: &str, args: &[String]) -> bool {
    use maxent_core::tools;
    let read = |p: &str| Grid::read_grid(p, -9999.0).unwrap_or_else(|e| { eprintln!("격자 오류: {e}"); std::process::exit(1); });
    match name {
        "correlation" => {
            if args.len() < 2 { println!("Usage: Correlation gridfile1 gridfile2"); return true; }
            let g1 = read(&args[0]);
            let g2 = read(&args[1]);
            println!("{}", tools::correlation_grids(&g1, &g2));
        }
        "mask" => {
            if args.len() < 3 { println!("Usage: Mask infile maskfile outfile"); return true; }
            let g = read(&args[0]);
            let m = read(&args[1]);
            tools::mask_grid(&g, &m).write_asc(&args[2], -9999.0).ok();
        }
        "threshold" => {
            if args.len() < 3 { println!("Usage: Threshold infile threshold outfile"); return true; }
            let g = read(&args[0]);
            let t: f64 = args[1].parse().unwrap_or(0.0);
            tools::threshold_grid(&g, t).write_asc(&args[2], -9999.0).ok();
        }
        "sum" => {
            if args.is_empty() { println!("Usage: Sum infile1 infile2 ..."); return true; }
            for p in args {
                let g = read(p);
                println!("{} {}", p, tools::sum_grid(&g));
            }
        }
        "addconstant" => {
            if args.len() < 3 { println!("Usage: Addconstant offset outdir infile1 infile2 ..."); return true; }
            let offset: f64 = args[0].parse().unwrap_or(0.0);
            let outdir = &args[1];
            std::fs::create_dir_all(outdir).ok();
            for p in &args[2..] {
                let g = read(p);
                let fname = Path::new(p).file_name().unwrap().to_string_lossy().to_string();
                tools::add_constant(&g, offset).write_asc(&Path::new(outdir).join(fname).to_string_lossy(), -9999.0).ok();
            }
        }
        "union" => {
            if args.len() < 2 { println!("Usage: Union outfile infile1 infile2 ..."); return true; }
            let grids: Vec<Grid> = args[1..].iter().map(|p| read(p)).collect();
            // 자바 Union은 nodata를 0으로 둔다.
            tools::union_grid(&grids).write_asc(&args[0], 0.0).ok();
        }
        "count" => {
            let mut threshold = -1.0f64;
            let mut categories = false;
            let mut files: Vec<String> = vec![];
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "-t" => { threshold = args[i + 1].parse().unwrap_or(-1.0); i += 2; }
                    "-c" => { categories = true; i += 1; }
                    _ => { files.push(args[i].clone()); i += 1; }
                }
            }
            if files.is_empty() { println!("Usage: Count [-t threshold] [-c] file1 file2 ..."); return true; }
            for p in &files {
                let g = read(p);
                let (cnt, total, fraction, sum, cats) = tools::count_grid(&g, threshold, categories);
                println!("{} cnt {} out of {} fraction above threshold {} sum {}", p, cnt, total, fraction, sum);
                if categories {
                    for (v, n) in cats { println!("Category {}: {}", v, n); }
                }
            }
        }
        "scatter" => {
            if args.len() < 2 { println!("Usage: Scatter infile1 infile2 ..."); return true; }
            let grids: Vec<Grid> = args.iter().map(|p| read(p)).collect();
            for line in tools::scatter(&grids) { println!("{}", line); }
        }
        "coarsen" => {
            if args.len() < 3 { println!("Usage: Coarsen radius outdir file1 file2..."); return true; }
            let radius: usize = args[0].parse().unwrap_or(1);
            let outdir = &args[1];
            std::fs::create_dir_all(outdir).ok();
            for p in &args[2..] {
                let g = read(p);
                let name = Path::new(p).file_name().unwrap().to_string_lossy().to_string();
                println!("{}", name);
                tools::coarsen(&g, radius).write_asc(&Path::new(outdir).join(&name).to_string_lossy(), -9999.0).ok();
            }
        }
        "plus" => {
            if args.len() < 2 { println!("Usage: Plus outfile infile1 infile2 ..."); return true; }
            let grids: Vec<Grid> = args[1..].iter().map(|p| read(p)).collect();
            tools::plus_grid(&grids).write_asc(&args[0], 0.0).ok();
        }
        "toboolean" => {
            if args.len() < 2 { println!("Usage: ToBoolean infile outfile"); return true; }
            let g = read(&args[0]);
            tools::to_boolean(&g).write_asc(&args[1], 0.0).ok();
        }
        "dimensions" => {
            if args.is_empty() { println!("Usage: Dimensions file1 file2 ..."); return true; }
            for p in args {
                let g = read(p);
                println!("{}", p);
                println!("ncols         {}", g.cols);
                println!("nrows         {}", g.rows);
                println!("xllcorner     {}", g.xmin);
                println!("yllcorner     {}", g.ymin);
                println!("cellsize      {}", g.cell);
                println!();
            }
        }
        "checkerboard" => {
            if args.len() < 6 { println!("Usage: Checkerboard samplesFile blocksPerRow blocksPerColumn offset outSuffix envlayer"); return true; }
            let samples = &args[0];
            let bpr: usize = args[1].parse().unwrap_or(1);
            let bpc: usize = args[2].parse().unwrap_or(1);
            let offset: f64 = args[3].parse().unwrap_or(0.0);
            let suffix = &args[4];
            let g = read(&args[5]);
            let text = std::fs::read_to_string(samples).unwrap_or_default();
            let mut lines = text.lines();
            let header = lines.next().unwrap_or("").to_string();
            let rows: Vec<String> = lines.map(|s| s.to_string()).collect();
            let (train, test) = tools::checkerboard(&rows, &header, bpr, bpc, offset, &g);
            // 자바 Checkerboard는 행마다 println하므로 파일 끝에도 줄바꿈이 있다.
            maxent_core::textio::write_crlf(format!("{}_train.csv", suffix), &(train.join("\n") + "\n")).ok();
            maxent_core::textio::write_crlf(format!("{}_test.csv", suffix), &(test.join("\n") + "\n")).ok();
        }
        "histogram" => {
            let mut nbins = 100usize;
            let mut files: Vec<String> = vec![];
            let mut i = 0;
            while i < args.len() {
                if args[i] == "-b" { nbins = args[i + 1].parse().unwrap_or(100); i += 2; }
                else { files.push(args[i].clone()); i += 1; }
            }
            if files.is_empty() { println!("Usage: Histogram [-b nbins] env1 env2 ..."); return true; }
            let grids: Vec<Grid> = files.iter().map(|p| read(p)).collect();
            let (min, max, freq) = tools::histogram(&grids, nbins);
            let names: Vec<String> = files.iter().map(|p| Path::new(p).file_stem().unwrap().to_string_lossy().to_string()).collect();
            let mut head = String::from("Bin");
            for n in &names { head.push_str(&format!(",{} bin center,{} fraction of region", n, n)); }
            println!("{}", head);
            for b in 0..nbins {
                let mut line = format!("{}", b);
                for j in 0..grids.len() {
                    let center = min[j] + (b as f64 + 0.5) * (max[j] - min[j]) / nbins as f64;
                    line.push_str(&format!(",{},{}", center, freq[j][b]));
                }
                println!("{}", line);
            }
        }
        "interpolate" => {
            if args.len() < 7 { println!("Usage: Interpolate filename1 filename2 y1 y2 interval outdir outprefix"); return true; }
            let g0 = read(&args[0]);
            let g1 = read(&args[1]);
            let y0: i32 = args[2].parse().unwrap_or(0);
            let y1: i32 = args[3].parse().unwrap_or(1);
            let interval: i32 = args[4].parse().unwrap_or(1);
            let outdir = &args[5];
            let prefix = &args[6];
            std::fs::create_dir_all(outdir).ok();
            let mut year = y0;
            while year <= y1 {
                // 자바 GridWriter는 확장자 없는 경로에 .asc를 붙인다.
                tools::interpolate(&g0, &g1, y0, y1, year).write_asc(&Path::new(outdir).join(format!("{}{}.asc", prefix, year)).to_string_lossy(), 9.0).ok();
                year += interval;
            }
        }
        "csvtogrid" => {
            if args.len() < 5 { println!("Usage: CsvToGrid csvFile xcol ycol gridFileForDimension outFile"); return true; }
            let dim = read(&args[3]);
            let text = std::fs::read_to_string(&args[0]).unwrap_or_default();
            let mut lines = text.lines();
            let header = lines.next().unwrap_or("").to_string();
            let rows: Vec<String> = lines.map(|s| s.to_string()).collect();
            tools::csv_to_grid(&rows, &header, &args[1], &args[2], &dim).write_asc(&args[4], -9999.0).ok();
        }
        "subsample" => {
            if args.len() < 4 { println!("Usage: SubSample indir outdir interval outputtype"); return true; }
            let indir = &args[0];
            let outdir = &args[1];
            let interval: usize = args[2].parse().unwrap_or(1);
            let ext = &args[3];
            std::fs::create_dir_all(outdir).ok();
            let mut paths: Vec<_> = std::fs::read_dir(indir).map(|e| e.filter_map(|e| e.ok()).map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect()).unwrap_or_default();
            paths.sort();
            for p in paths {
                let g = read(&p.to_string_lossy());
                let name = p.file_stem().unwrap().to_string_lossy().to_string();
                println!("Processing {}", p.to_string_lossy());
                tools::subsample(&g, interval).write_asc(&Path::new(outdir).join(format!("{}.{}", name, ext)).to_string_lossy(), -9999.0).ok();
            }
        }
        "reproject" => {
            let mut xll = 0.0f64; let mut yll = 0.0f64; let mut cell = 0.0f64;
            let mut nr = 0usize; let mut nc = 0usize;
            let mut dimfile: Option<String> = None;
            let mut files: Vec<String> = vec![];
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "x" => { xll = args[i + 1].parse().unwrap_or(0.0); i += 2; }
                    "y" => { yll = args[i + 1].parse().unwrap_or(0.0); i += 2; }
                    "r" => { nr = args[i + 1].parse().unwrap_or(0); i += 2; }
                    "c" => { nc = args[i + 1].parse().unwrap_or(0); i += 2; }
                    "s" => { cell = args[i + 1].parse().unwrap_or(0.0); i += 2; }
                    "f" => { dimfile = Some(args[i + 1].clone()); i += 2; }
                    _ => { files.push(args[i].clone()); i += 1; }
                }
            }
            if files.len() < 2 { println!("Usage: Reproject [-xyrcs] outdir infile1 infile2 ..."); return true; }
            let outdir = &files[0];
            std::fs::create_dir_all(outdir).ok();
            let (dxmin, dymin, dcell, dnr, dnc) = match &dimfile {
                Some(f) => { let g = read(f); (g.xmin, g.ymin, g.cell, g.rows, g.cols) }
                None => (xll, yll, cell, nr, nc),
            };
            for p in &files[1..] {
                let g = read(p);
                let name = Path::new(p).file_name().unwrap().to_string_lossy().to_string();
                println!("{}", p);
                tools::reproject(&g, dxmin, dymin, dcell, dnr, dnc).write_asc(&Path::new(outdir).join(name).to_string_lossy(), -9999.0).ok();
            }
        }
        "filtersamples" => {
            if args.len() < 3 { println!("Usage: FilterSamples samplesfile mindist outfile"); return true; }
            let mindist: f64 = args[1].parse().unwrap_or(0.0);
            let pts = read_points(&args[0]);
            let mut rng = maxent_core::random::JRandom::new(0);
            let kept = tools::spatial_filter(&pts, mindist, &mut rng);
            let mut s = String::from("\"Species\",\"LAT\",\"LON\"\n");
            // read_points는 (경도, 위도)를 반환한다.
            for (lon, lat) in &kept { s.push_str(&format!("\"species\",{},{}\n", lat, lon)); }
            maxent_core::textio::write_crlf(&args[2], &s).ok();
        }
        "jiggle" => {
            let mut percent = 5.0f64;
            let mut csvfile = String::new();
            let mut i = 0;
            while i < args.len() {
                if args[i] == "-p" { percent = args[i + 1].parse().unwrap_or(5.0); i += 2; }
                else { csvfile = args[i].clone(); i += 1; }
            }
            if csvfile.is_empty() { println!("Usage: Jiggle [-p percent] csvfile"); return true; }
            let text = std::fs::read_to_string(&csvfile).unwrap_or_default();
            let mut lines = text.lines();
            let header = lines.next().unwrap_or("").to_string();
            let rows: Vec<String> = lines.map(|s| s.to_string()).collect();
            let nlayers = header.split(',').count().saturating_sub(3);
            let mut min = vec![f64::MAX; nlayers];
            let mut max = vec![f64::MIN; nlayers];
            for row in &rows {
                let f: Vec<&str> = row.split(',').collect();
                for i in 0..nlayers {
                    if let Ok(v) = f[i + 3].trim().trim_matches('"').parse::<f64>() {
                        if v < min[i] { min[i] = v; }
                        if v > max[i] { max[i] = v; }
                    }
                }
            }
            let mut rng = maxent_core::random::JRandom::new(0);
            let out = tools::jiggle_rows(&rows, &min, &max, percent, &mut rng);
            let mut s = header; s.push('\n');
            for line in &out { s.push_str(line); s.push('\n'); }
            maxent_core::textio::write_crlf(format!("{}.jiggle.csv", csvfile), &s).ok();
        }
        "reduce" => {
            if args.len() < 2 { println!("Usage: Reduce indir outdir [size]"); return true; }
            let indir = &args[0];
            let outdir = &args[1];
            let mut target: f64 = 1500000.0;
            if args.len() > 2 { target = args[2].parse().unwrap_or(1500000.0); }
            // 자바 해크: 네 번째 인수가 있으면 간격을 목표 크기로 고정한다.
            let mut interval1 = -1.0;
            if args.len() > 3 { interval1 = target; }
            std::fs::create_dir_all(outdir).ok();
            let paths = maxent_core::params::utils::grid_file_names(indir);
            for p in &paths {
                println!("{}", p);
                let g = read(p);
                // 자바는 첫 격자의 유효 셀 수로 간격을 정하고 나머지에 재사용한다.
                if interval1 == -1.0 {
                    let nvalid = g.values.iter().filter(|v| !v.is_nan()).count();
                    interval1 = ((nvalid as f64) / target).sqrt();
                }
                let interval = interval1;
                let out = tools::reduce_grid(&g, interval);
                let nwas = g.values.iter().filter(|v| !v.is_nan()).count();
                let nnow = out.values.iter().filter(|v| !v.is_nan()).count();
                println!("#cells was {}, now {}, interval {}", nwas, nnow, interval);
                let name = Path::new(p).file_stem().unwrap().to_string_lossy().to_string();
                out.write_mxe(&Path::new(outdir).join(format!("{}.mxe", name)).to_string_lossy()).ok();
            }
        }
        "restrict" => {
            let mut mindist = 0.0f64; let mut maxdist = f64::INFINITY;
            let mut samplefile = String::new();
            let mut files: Vec<String> = vec![];
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "-p" => { mindist = args[i + 1].parse().unwrap_or(0.0); i += 2; }
                    "-P" => { maxdist = args[i + 1].parse().unwrap_or(f64::INFINITY); i += 2; }
                    "-s" => { samplefile = args[i + 1].clone(); i += 2; }
                    _ => { files.push(args[i].clone()); i += 1; }
                }
            }
            if files.len() < 2 || samplefile.is_empty() { println!("Usage: RestrictToOccupied [-s sampleFile] [-p mindist] [-P maxdist] ingrid outfile"); return true; }
            let g = read(&files[0]);
            let pts = read_points(&samplefile);
            // read_points는 (경도, 위도)를 반환한다.
            let samples: Vec<(usize, usize)> = pts.iter().map(|(lon, lat)| {
                let r = g.rows - 1 - ((lat - g.ymin) / g.cell).floor() as usize;
                let c = ((lon - g.xmin) / g.cell).floor() as usize;
                (r, c)
            }).collect();
            tools::restrict_to_occupied(&g, &samples, mindist, maxdist).write_asc(&files[1], -9999.0).ok();
        }
        "randomsample" => {
            if args.len() < 2 { println!("Usage: RandomSample numSamples layer1 layer2 ..."); return true; }
            let n: usize = args[0].parse().unwrap_or(0);
            let grids: Vec<Grid> = args[1..].iter().map(|p| read(p)).collect();
            let mut rng = maxent_core::random::JRandom::new(0);
            let pts = tools::random_sample_grids(&grids, n, &mut rng);
            let mut s = String::from("species,x,y");
            for p in &args[1..] { s.push_str(&format!(",{}", Path::new(p).file_stem().unwrap().to_string_lossy())); }
            s.push('\n');
            for (x, y, vals) in &pts {
                s.push_str(&format!("background,{},{}", x, y));
                for v in vals { s.push_str(&format!(",{}", v)); }
                s.push('\n');
            }
            print!("{}", s);
        }
        "jackauc" => {
            if args.len() < 3 { println!("Usage: JackAUC species occurrencefile directory"); return true; }
            let species = &args[0];
            let pts = read_points(&args[1]);
            let dir = &args[2];
            let mut fracs = vec![];
            // read_points는 (경도, 위도)를 반환한다.
            for (i, (lon, lat)) in pts.iter().enumerate() {
                let path = Path::new(dir).join(format!("{}_j{}.asc", species, i + 1));
                let g = match Grid::read_grid(path.to_string_lossy().as_ref(), -9999.0) { Ok(g) => g, Err(_) => continue };
                let (val, frac) = tools::jackauc_frac(&g, *lon, *lat);
                println!("{} {:.3} {:.3}{}", i + 1, val, frac, if frac < 0.5 { "***" } else { "" });
                fracs.push(frac);
            }
            if !fracs.is_empty() {
                let mean: f64 = fracs.iter().sum::<f64>() / fracs.len() as f64;
                let var: f64 = fracs.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / fracs.len() as f64;
                println!("Avg {:.3}  Stddev {:.3}", mean, var.sqrt());
            }
        }
        "eval" => {
            if args.len() < 2 { println!("Usage: Eval resultsdir evalFileLocations.csv"); return true; }
            let expt = args.get(2).map(|s| s.as_str());
            if let Err(e) = maxent_core::brt::eval_results(&args[0], &args[1], expt) {
                eprintln!("{}", e);
            }
        }
        "permutationimportance" => {
            // 자바 PermutationImportance.go(args): 존재·배경 SWD와 람다 파일로 변수별
            // 순열 중요도를 구해 "변수명 값" 행을 찍는다.
            if args.len() < 3 {
                println!("Usage: PermutationImportance swdPresence swdBackground lmbdafile");
                return true;
            }
            let pres = &args[0];
            let back = &args[1];
            let mut prescsv = match maxent_core::csv::Csv::open(pres) {
                Ok(c) => c,
                Err(e) => { println!("Error reading {}: {}", pres, e); return true; }
            };
            let mut backcsv = match maxent_core::csv::Csv::open(back) {
                Ok(c) => c,
                Err(e) => { println!("Error reading {}: {}", back, e); return true; }
            };
            let nv = prescsv.headers.len().saturating_sub(3);
            if backcsv.headers.len().saturating_sub(3) != nv {
                println!("{} and {} have different numbers of fields", back, pres);
                return true;
            }
            let mut vars: Vec<String> = Vec::new();
            for i in 0..nv {
                vars.push(prescsv.headers[i + 3].clone());
                if backcsv.headers[i + 3] != vars[i] {
                    println!("Variable names in {} and {} differ: {} {}",
                        back, pres, backcsv.headers[i + 3], vars[i]);
                    return true;
                }
            }
            let mut pvals: Vec<Vec<f64>> = Vec::new();
            while prescsv.get_record().is_some() { pvals.push(prescsv.get_doubles(3)); }
            let mut bvals: Vec<Vec<f64>> = Vec::new();
            while backcsv.get_record().is_some() { bvals.push(backcsv.get_doubles(3)); }
            let lamtext = std::fs::read_to_string(&args[2]).unwrap_or_default();
            let lambdas = maxent_core::brt::parse_lambdas(&lamtext);
            let mut allvals = pvals.clone();
            allvals.extend(bvals);
            let np = pvals.len();
            let eval_vars = vars.clone();
            let perm = maxent_core::output::permutation_importance(&allvals, np, nv,
                &|vals: &[f64]| {
                    let mut map = std::collections::HashMap::new();
                    for (i, name) in eval_vars.iter().enumerate() { map.insert(name.clone(), vals[i]); }
                    lambdas.pred(&map)
                },
                &|p: &[f64], b: &[f64]| maxent_core::tools::auc(p, b));
            for i in 0..nv {
                println!("{} {}", vars[i], perm[i]);
            }
        }
        "show" => {
            // 자바 density.Show -o: 각 격자 파일을 형제 PNG로 그린다. -O로 출력
            // 폴더를 주면 그 폴더에 붙여 쓴다(자바처럼 구분자 없이 이어 붙인다).
            let mut outdir: Option<String> = None;
            let mut files: Vec<String> = vec![];
            let mut it = args.iter();
            while let Some(a) = it.next() {
                if a == "-O" { outdir = it.next().cloned(); }
                else { files.push(a.clone()); }
            }
            if files.is_empty() {
                println!("Usage: Show [-O outdir] datafile [datafile ...]");
                return true;
            }
            for f in &files {
                let path = std::path::Path::new(f);
                let g = match path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()) {
                    Some(ref e) if e == "mxe" => maxent_core::grid::Grid::from_mxe(f),
                    _ => maxent_core::grid::Grid::from_asc(f, -9999.0),
                };
                let g = match g {
                    Ok(g) => g,
                    Err(e) => { eprintln!("Error reading {}: {}", f, e); continue; }
                };
                // 자바 toPngName: .asc/.mxe 확장자를 떼고 .png를 붙인다.
                let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                let base = if name.ends_with(".asc") || name.ends_with(".mxe") { &name[..name.len() - 4] } else { name.as_str() };
                let out = match &outdir {
                    Some(d) => std::path::PathBuf::from(format!("{}{}.png", d, base)),
                    None => path.parent()
                        .map(|p| p.join(format!("{}.png", base)))
                        .unwrap_or_else(|| std::path::PathBuf::from(format!("{}.png", base))),
                };
                maxent_core::output::show_png(&out, &g);
            }
        }
        "convert" => {
            // 자바 density.Convert [-t] indir insuffix outdir outsuffix.
            // -t는 저장 적게 모드(readEfficient)를 꺾어 GridIO.readGrid로 읽힌다.
            let mut savemem = true;
            let mut rest: Vec<String> = vec![];
            for a in args.iter() {
                if a == "-t" { savemem = !savemem; } else { rest.push(a.clone()); }
            }
            if rest.len() != 4 {
                println!("Usage: density.Convert [-t] indir insuffix outdir outsuffix");
                return true;
            }
            if let Err(e) = maxent_core::convert::convert(&rest[0], &rest[1], &rest[2], &rest[3], savemem) {
                eprintln!("Error reading/writing files: {}", e);
                return true;
            }
        }
        "explain" | "explainold" => {
            // 자바 density.Explain·Explainold: 예측 격자와 예측변수, 라임다스로
            // 클릭 한 점의 변수별 기여도와 logit을 찍는다. -c는 제목만 바꾼다
            // (exponent 평가라 값은 같다). row col을 주면 그 셀, 없으면 중앙.
            let old = name == "explainold";
            let mut cloglog = false;
            let mut lambdafile: Option<String> = None;
            let mut rest: Vec<String> = vec![];
            let mut it = args.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "-c" if !old => cloglog = true,
                    "-l" => lambdafile = it.next().cloned(),
                    _ => rest.push(a.clone()),
                }
            }
            if rest.len() < 2 {
                if old {
                    println!("Usage: density.Explainold [-l lambdafile] predictionFile predictorsDirectory");
                } else {
                    println!("Usage: density.Explain [-c] [-l lambdafile] predictionFile predictorsDirectory");
                }
                return true;
            }
            let predfile = &rest[0];
            let griddir = &rest[1];
            let pred = match maxent_core::grid::Grid::read_grid(predfile, -9999.0) {
                Ok(g) => g,
                Err(e) => { println!("{}", e); return true; }
            };
            let lambdafile = lambdafile.unwrap_or_else(|| maxent_core::explain::default_lambdafile(predfile));
            let root = if lambdafile.ends_with(".lambdas") {
                maxent_core::explain::lambdas_root(&lambdafile)
            } else {
                predfile[..predfile.len().saturating_sub(4)].to_string()
            };
            let text = match std::fs::read_to_string(&lambdafile) {
                Ok(t) => t,
                Err(e) => { println!("{}", e); return true; }
            };
            let lambdas = maxent_core::brt::parse_lambdas(&text);
            let names = lambdas.used_names();
            let files = match maxent_core::explain::predictor_files(griddir, &names) {
                Ok(f) => f,
                Err(e) => { println!("{}", e); return true; }
            };
            let mut predictors: Vec<maxent_core::grid::Grid> = Vec::new();
            for f in &files {
                match maxent_core::grid::Grid::read_grid(f, -9999.0) {
                    Ok(g) => predictors.push(g),
                    Err(e) => { println!("Loading {}: {}", f, e); return true; }
                }
            }
            // 평균: Explain은 표본 평균 CSV, Explainold는 예측 격자에서 직접.
            let means: Vec<f64> = if old {
                maxent_core::explain::means_from_pred(&pred, &predictors)
            } else {
                let csvpath = format!("{}_sampleAverages.csv", root);
                match maxent_core::explain::sample_averages(&csvpath) {
                    Ok(m) => names.iter().map(|n| m.get(n).map(|(a, _)| *a).unwrap_or(f64::NAN)).collect(),
                    Err(e) => { println!("{}", e); return true; }
                }
            };
            let (r, c) = if rest.len() >= 4 {
                (rest[2].parse().unwrap_or(pred.rows as f64 / 2.0) as usize,
                 rest[3].parse().unwrap_or(pred.cols as f64 / 2.0) as usize)
            } else {
                (pred.rows / 2, pred.cols / 2)
            };
            let mut vals = Vec::new();
            let mut has = Vec::new();
            for g in predictors.iter() {
                if r < g.rows && c < g.cols && g.has_data(r, c) {
                    vals.push(g.at(r, c));
                    has.push(true);
                } else {
                    vals.push(f64::NAN);
                    has.push(false);
                }
            }
            // 자바 no-plots 분기의 행: "이름: 값  "을 변수마다 찍는다.
            // 자바는 eval의 float을 문자열로 붙이므로 float의 double 표현을 자바
            // 십진 표기로 찍는다. 최단 자리열 동률은 짝수 끝자리를 고르므로
            // 러스트 Display(위쪽 올림)와 한 칸 다를 수 있어 java_double_string을 쓴다.
            let mut line = String::new();
            for (i, n) in names.iter().enumerate() {
                line.push_str(&format!("{}: {}  ", n,
                    if has[i] { maxent_core::brt::java_double_string((vals[i] as f32) as f64) } else { "NA".to_string() }));
            }
            if !names.is_empty() { println!("{}", line); }
            let (logit, contribs) = maxent_core::explain::explain_cell(&lambdas, &names, &means, &vals, &has);
            let mut cl = String::new();
            for (i, n) in names.iter().enumerate() {
                cl.push_str(&format!("{}={}  ", n, contribs[i]));
            }
            println!("기여도: {}", cl);
            let title = if cloglog { "linear predictor" } else { "logit" };
            if pred.has_data(r, c) {
                println!("Contribution to {} (sum={})", title, format!("{}", logit));
            } else {
                println!("Contribution to {}", title);
            }
        }
        "mid" => {
            if args.len() < 2 { println!("Usage: Mid griddir outfile"); return true; }
            let indir = &args[0];
            let outfile = &args[1];
            let mut paths: Vec<_> = std::fs::read_dir(indir).map(|e| e.filter_map(|e| e.ok()).map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect()).unwrap_or_default();
            paths.sort();
            if paths.is_empty() { println!("레이어가 없다"); return true; }
            let grids: Vec<Grid> = paths.iter().map(|p| read(&p.to_string_lossy())).collect();
            tools::mid_apply(&grids).write_asc(outfile, -9999.0).ok();
        }
        "getvalall" => {
            if args.is_empty() { println!("Usage: GetvalAll directory"); return true; }
            let mut paths: Vec<_> = std::fs::read_dir(&args[0]).map(|e| e.filter_map(|e| e.ok()).map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect()).unwrap_or_default();
            paths.sort();
            let grids: Vec<Grid> = paths.iter().map(|p| read(&p.to_string_lossy())).collect();
            for line in tools::getval_all(&grids) { println!("{}", line); }
        }
        "getval" => {
            if args.len() < 2 { println!("Usage: density.Getval samplesFile coverageFile [coverageFile2...]"); return true; }
            let sample = &args[0];
            let files: Vec<String> = args[1..].to_vec();
            match maxent_core::extractor::getval_lines(sample, &files) {
                Ok(lines) => { for l in &lines { println!("{}", l); } }
                Err(e) => { eprintln!("Error reading file {}: {}", sample, e); }
            }
        }
        "tobrt" => {
            // 자바 Getopt "s:n:p:"와 같은 옵션 파싱.
            let mut species: Option<String> = None;
            let mut nsamples = 1000usize;
            let mut prefix = "brt".to_string();
            let mut pos: Vec<String> = vec![];
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "-s" if i + 1 < args.len() => { species = Some(args[i + 1].clone()); i += 2; }
                    "-n" if i + 1 < args.len() => { nsamples = args[i + 1].parse().unwrap_or(1000); i += 2; }
                    "-p" if i + 1 < args.len() => { prefix = args[i + 1].clone(); i += 2; }
                    _ => { pos.push(args[i].clone()); i += 1; }
                }
            }
            if pos.len() < 2 {
                println!("Usage: ToBRTFormat [-s species] [-n numbackground] [-p prefix] samplefile griddir");
                return true;
            }
            if let Err(e) = maxent_core::brt::to_brt(&pos[0], &pos[1], species.as_deref(), nsamples, &prefix) {
                println!("Error: {}", e);
            }
        }
        "limitingfactor" => {
            if args.len() < 3 {
                println!("Usage: density.tools.LimitingFactor lambdafile projectiondirectory outfile");
                return true;
            }
            if let Err(e) = maxent_core::brt::limiting_factor(&args[0], &args[1], &args[2]) {
                eprintln!("{}", e);
            }
        }
        "randomsample3" => {
            if args.len() < 2 { println!("Usage: RandomSample3 numSamples layer1 layer2 ..."); return true; }
            let n: usize = args[0].parse().unwrap_or(0);
            let grids: Vec<Grid> = args[1..].iter().map(|p| read(p)).collect();
            let mut rng = maxent_core::random::JRandom::new(0);
            let mut s = String::from("species,x,y");
            for p in &args[1..] { s.push_str(&format!(",{}", Path::new(p).file_stem().unwrap().to_string_lossy())); }
            s.push('\n');
            for (x, y, vals) in tools::random_sample3(&grids, n, &mut rng) {
                s.push_str(&format!("sample,{},{}", x, y));
                for v in vals { s.push_str(&format!(",{}", v)); }
                s.push('\n');
            }
            print!("{}", s);
        }
        "nceasmonge" => {
            if args.len() < 3 { println!("Usage: NceasMonge predFile sampleFile outPrefix"); return true; }
            let pred_text = std::fs::read_to_string(&args[0]).unwrap_or_default();
            let pred_values: Vec<f64> = pred_text.lines().skip(1).filter_map(|l| l.trim().parse().ok()).collect();
            let s_text = std::fs::read_to_string(&args[1]).unwrap_or_default();
            let samples: Vec<(String, String)> = s_text.lines().skip(1).filter_map(|l| {
                let f: Vec<&str> = l.split(',').collect();
                if f.len() >= 2 { Some((f[0].to_string(), f[1].to_string())) } else { None }
            }).collect();
            let rows = tools::nceas_monge(&pred_values, &samples);
            let mut s = String::from("dataset,siteid,pred\n");
            for (ds, sid, v) in &rows { s.push_str(&format!("{},{},{}\n", ds, sid, v)); }
            maxent_core::textio::write_crlf(format!("{}.csv", args[2]), &s).ok();
        }
        "frombrt" => {
            if args.len() < 4 { println!("Usage: FromBRTFormat predictionsfile nrows ncols outfile"); return true; }
            let pred_text = std::fs::read_to_string(&args[0]).unwrap_or_default();
            let pred_values: Vec<f64> = pred_text.lines().filter_map(|l| l.trim().parse().ok()).collect();
            let nrows: usize = args[1].parse().unwrap_or(0);
            let ncols: usize = args[2].parse().unwrap_or(0);
            tools::from_brt(&pred_values, nrows, ncols).write_asc(&args[3], -9999.0).ok();
        }
        "csv2grid" => {
            let mut rowname = "row".to_string();
            let mut colname = "column".to_string();
            let mut geographic = false;
            let mut files: Vec<String> = vec![];
            let mut i = 0;
            while i < args.len() {
                match args[i].as_str() {
                    "-r" => { rowname = args[i + 1].clone(); i += 2; }
                    "-c" => { colname = args[i + 1].clone(); i += 2; }
                    "-x" => { colname = args[i + 1].clone(); geographic = true; i += 2; }
                    "-y" => { rowname = args[i + 1].clone(); geographic = true; i += 2; }
                    _ => { files.push(args[i].clone()); i += 1; }
                }
            }
            if files.len() < 4 { println!("Usage: Csv2Grid [-r rowname] [-c colname] templateGrid csvFile convertColName outFile"); return true; }
            let dim = read(&files[0]);
            let text = std::fs::read_to_string(&files[1]).unwrap_or_default();
            let mut lines = text.lines();
            let header = lines.next().unwrap_or("").to_string();
            let rows: Vec<String> = lines.map(|s| s.to_string()).collect();
            tools::csv2grid(&rows, &header, &rowname, &colname, &files[2], &dim, geographic)
                .write_asc(&files[3], -9999.0).ok();
        }
        _ => return false,
    }
    true
}
