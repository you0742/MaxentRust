//! 원본 자바 GUI와 같은 흐름을 제공하는 egui GUI.
//! 메뉴·설정 dialog·진행/취소·파일 단위 출력을 갖춘다.
#![windows_subsystem = "windows"]

use eframe::egui;
use maxent_core::engine::Engine;
use maxent_core::grid::Grid;
use maxent_core::samples::read_points;
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

/// 빌드 번호: build.rs가 컴파일 시각을 심는다(Build:yyMMddHHmm).
const BUILD: &str = env!("MAXENT_BUILD");

/// 창 제목과 도우미 라벨에 쓰는 버전 문구.
fn version_text() -> String {
    format!("MaxentRust {} (Build:{})", env!("CARGO_PKG_VERSION"), BUILD)
}

/// 원본 설정 dialog의 파라미터. parameters.csv의 CORE/BASIC/ADVANCED/EXPERIMENTAL 항목을
/// 모두 담는다. 엔진이 바로 쓰는 것만 run()에서 적용하고, 나머지는 저장·전달만 한다.
#[derive(Clone)]
struct Settings {
    // 핵심
    maximumbackground: usize,
    maximumiterations: usize,
    convergencethreshold: f64,
    betamultiplier: f64,
    outputformat: String,
    outputfiletype: String,
    extrapolate: bool,
    doclamp: bool,
    minclamping: bool,
    writemess: bool,
    writeclampgrid: bool,
    jackknife: bool,
    responsecurves: bool,
    pictures: bool,
    logscale: bool,
    // 기본
    randomseed: bool,
    replicates: usize,
    replicatetype: String,
    givevisualwarnings: bool,
    showtooltips: bool,
    randomtestpoints: usize,
    testsamplesfile: String,
    remove_duplicates: bool,
    // 고급
    biasfile: String,
    addsamplestobackground: bool,
    addallsamplestobackground: bool,
    outputgrids: bool,
    plots: bool,
    writeplotdata: bool,
    writebackgroundpredictions: bool,
    perspeciesresults: bool,
    appendtoresultsfile: bool,
    skipifexists: bool,
    askoverwrite: bool,
    threads: usize,
    // 메인화면 선택: 싱글코어는 1스레드, 멀티코어는 코어 수와 가용 메모리(4GB당 1스레드)로 제한.
    multicore: bool,
    applythresholdrule: String,
    adjustsamplerradius: f64,
    logfile: String,
    defaultprevalence: f64,
    cacheascii: bool,
    // 특성 임계값·베타
    lq2lqpthreshold: usize,
    l2lqthreshold: usize,
    hingethreshold: usize,
    beta_threshold: f64,
    beta_categorical: f64,
    beta_lqp: f64,
    beta_hinge: f64,
    dosqrtcat: bool,
    showexponent: bool,
    fadebyclamping: bool,
    // 기타
    autofeature: bool,
    nodata: i32,
    verbose: bool,
    allowpartialdata: bool,
}

impl Settings {
    fn default() -> Settings {
        Settings {
            maximumbackground: 10000, maximumiterations: 500, convergencethreshold: 1e-5,
            betamultiplier: 1.0, outputformat: "cloglog".into(), outputfiletype: "asc".into(),
            extrapolate: true, doclamp: true, minclamping: false, writemess: false,
            writeclampgrid: true, jackknife: false, responsecurves: false, pictures: true, logscale: true,
            randomseed: false, randomtestpoints: 0, testsamplesfile: String::new(), remove_duplicates: true,
            replicates: 1, replicatetype: "Crossvalidate".into(), givevisualwarnings: true, showtooltips: true,
            biasfile: String::new(), addsamplestobackground: true, addallsamplestobackground: false,
            outputgrids: true, plots: true, writeplotdata: false, writebackgroundpredictions: false,
            perspeciesresults: false, appendtoresultsfile: false, skipifexists: false, askoverwrite: true,
            threads: 0, multicore: false, applythresholdrule: String::new(),
            adjustsamplerradius: 0.0, logfile: "maxent.log".into(), defaultprevalence: 0.5, cacheascii: true,
            lq2lqpthreshold: 80, l2lqthreshold: 10, hingethreshold: 15,
            beta_threshold: -1.0, beta_categorical: -1.0, beta_lqp: -1.0, beta_hinge: -1.0,
            dosqrtcat: false, showexponent: false, fadebyclamping: false,
            autofeature: true, nodata: -9999, verbose: false, allowpartialdata: false,
        }
    }
    fn to_str(&self) -> String {
        format!(
            "maximumbackground={}\nmaximumiterations={}\nconvergencethreshold={}\nbetamultiplier={}\noutputformat={}\noutputfiletype={}\nextrapolate={}\ndoclamp={}\nminclamping={}\nwritemess={}\nwriteclampgrid={}\njackknife={}\nresponsecurves={}\npictures={}\nlogscale={}\nrandomseed={}\nrandomtestpoints={}\ntestsamplesfile={}\nremove_duplicates={}\nreplicates={}\nreplicatetype={}\ngivevisualwarnings={}\nshowtooltips={}\nbiasfile={}\naddsamplestobackground={}\naddallsamplestobackground={}\noutputgrids={}\nplots={}\nwriteplotdata={}\nwritebackgroundpredictions={}\nperspeciesresults={}\nappendToResultsFile={}\nskipIfExists={}\naskoverwrite={}\nthreads={}\napplyThresholdRule={}\nadjustSampleRadius={}\nlogFile={}\ndefaultprevalence={}\ncacheAscii={}\nlq2lqptThreshold={}\nl2lqThreshold={}\nhingeThreshold={}\nbeta_threshold={}\nbeta_categorical={}\nbeta_lqp={}\nbeta_hinge={}\ndoSqrtCat={}\nshowExponent={}\nfadeByClamping={}\nautofeature={}\nnodata={}\nverbose={}\nallowpartialdata={}\nmulticore={}\n",
            self.maximumbackground, self.maximumiterations, self.convergencethreshold,
            self.betamultiplier, self.outputformat, self.outputfiletype, self.extrapolate,
            self.doclamp, self.minclamping, self.writemess, self.writeclampgrid, self.jackknife,
            self.responsecurves, self.pictures, self.logscale, self.randomseed, self.randomtestpoints,
            self.testsamplesfile, self.remove_duplicates, self.replicates, self.replicatetype,
            self.givevisualwarnings, self.showtooltips, self.biasfile, self.addsamplestobackground,
            self.addallsamplestobackground, self.outputgrids, self.plots, self.writeplotdata,
            self.writebackgroundpredictions, self.perspeciesresults, self.appendtoresultsfile,
            self.skipifexists, self.askoverwrite, self.threads, self.applythresholdrule,
            self.adjustsamplerradius, self.logfile, self.defaultprevalence, self.cacheascii,
            self.lq2lqpthreshold, self.l2lqthreshold, self.hingethreshold, self.beta_threshold,
            self.beta_categorical, self.beta_lqp, self.beta_hinge, self.dosqrtcat,
            self.showexponent, self.fadebyclamping, self.autofeature,
            self.nodata, self.verbose, self.allowpartialdata, self.multicore)
    }
    /// 저장: 자바 GetIniValueParser 형식([maxent] 섹션)으로 쓴다.
    fn save(&self, path: &str) {
        let mut ini = match maxent_core::params::IniFile::new(path, false) { Ok(i) => i, Err(_) => return };
        for line in self.to_str().lines() {
            if let Some((k, v)) = line.split_once('=') { ini.set_value("maxent", k, v).ok(); }
        }
        ini.save_file().ok();
    }
    /// 저장해 둔 설정을 읽는다. 섹션 없는 예전 형식은 그대로 읽고, 섹션이 있으면 자바 파서로 읽는다.
    fn load(&mut self, path: &str) {
        let txt = match std::fs::read_to_string(path) { Ok(t) => t, Err(_) => return };
        if txt.lines().any(|l| l.starts_with('[')) {
            if let Ok(ini) = maxent_core::params::IniFile::new(path, false) {
                let mut out = String::new();
                for line in self.to_str().lines() {
                    let k = line.split_once('=').unwrap().0;
                    let v = ini.get_value("maxent", k);
                    if !v.is_empty() { out.push_str(&format!("{}={}\n", k, v)); }
                }
                self.load_str(&out);
            }
        } else {
            self.load_str(&txt);
        }
    }
    fn load_str(&mut self, txt: &str) {
        let mut m = std::collections::HashMap::new();
        for line in txt.lines() { if let Some((k, v)) = line.split_once('=') { m.insert(k.trim(), v.trim()); } }
        let bi = |k: &str, d: usize| m.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
        let bf = |k: &str, d: f64| m.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
        let bb = |k: &str, d: bool| m.get(k).map(|s| *s == "true").unwrap_or(d);
        let bs = |k: &str, d: String| m.get(k).map(|s| s.to_string()).unwrap_or(d);
        self.maximumbackground = bi("maximumbackground", self.maximumbackground);
        self.maximumiterations = bi("maximumiterations", self.maximumiterations);
        self.convergencethreshold = bf("convergencethreshold", self.convergencethreshold);
        self.betamultiplier = bf("betamultiplier", self.betamultiplier);
        self.outputformat = bs("outputformat", self.outputformat.clone());
        self.outputfiletype = bs("outputfiletype", self.outputfiletype.clone());
        self.extrapolate = bb("extrapolate", self.extrapolate);
        self.doclamp = bb("doclamp", self.doclamp);
        self.minclamping = bb("minclamping", self.minclamping);
        self.writemess = bb("writemess", self.writemess);
        self.writeclampgrid = bb("writeclampgrid", self.writeclampgrid);
        self.jackknife = bb("jackknife", self.jackknife);
        self.responsecurves = bb("responsecurves", self.responsecurves);
        self.pictures = bb("pictures", self.pictures);
        self.logscale = bb("logscale", self.logscale);
        self.randomseed = bb("randomseed", self.randomseed);
        self.randomtestpoints = bi("randomtestpoints", self.randomtestpoints);
        self.testsamplesfile = bs("testsamplesfile", self.testsamplesfile.clone());
        self.remove_duplicates = bb("remove_duplicates", self.remove_duplicates);
        self.replicates = bi("replicates", self.replicates);
        self.replicatetype = bs("replicatetype", self.replicatetype.clone());
        self.givevisualwarnings = bb("givevisualwarnings", self.givevisualwarnings);
        self.showtooltips = bb("showtooltips", self.showtooltips);
        self.biasfile = bs("biasfile", self.biasfile.clone());
        self.addsamplestobackground = bb("addsamplestobackground", self.addsamplestobackground);
        self.addallsamplestobackground = bb("addallsamplestobackground", self.addallsamplestobackground);
        self.outputgrids = bb("outputgrids", self.outputgrids);
        self.plots = bb("plots", self.plots);
        self.writeplotdata = bb("writeplotdata", self.writeplotdata);
        self.writebackgroundpredictions = bb("writebackgroundpredictions", self.writebackgroundpredictions);
        self.perspeciesresults = bb("perspeciesresults", self.perspeciesresults);
        self.appendtoresultsfile = bb("appendToResultsFile", self.appendtoresultsfile);
        self.skipifexists = bb("skipIfExists", self.skipifexists);
        self.askoverwrite = bb("askoverwrite", self.askoverwrite);
        self.threads = bi("threads", self.threads);
        // 워커 선택은 자동/2~6이다. 예전 설정의 1은 자동 의미로 본다.
        if self.threads == 1 { self.threads = 0; }
        self.multicore = bb("multicore", self.multicore);
        self.applythresholdrule = bs("applyThresholdRule", self.applythresholdrule.clone());
        self.adjustsamplerradius = bf("adjustSampleRadius", self.adjustsamplerradius);
        self.logfile = bs("logFile", self.logfile.clone());
        self.defaultprevalence = bf("defaultprevalence", self.defaultprevalence);
        self.cacheascii = bb("cacheAscii", self.cacheascii);
        self.lq2lqpthreshold = bi("lq2lqptThreshold", self.lq2lqpthreshold);
        self.l2lqthreshold = bi("l2lqThreshold", self.l2lqthreshold);
        self.hingethreshold = bi("hingethreshold", self.hingethreshold);
        self.beta_threshold = bf("beta_threshold", self.beta_threshold);
        self.beta_categorical = bf("beta_categorical", self.beta_categorical);
        self.beta_lqp = bf("beta_lqp", self.beta_lqp);
        self.beta_hinge = bf("beta_hinge", self.beta_hinge);
        self.dosqrtcat = bb("doSqrtCat", self.dosqrtcat);
        self.showexponent = bb("showExponent", self.showexponent);
        self.fadebyclamping = bb("fadeByClamping", self.fadebyclamping);
        self.autofeature = bb("autofeature", self.autofeature);
        self.nodata = bi("nodata", self.nodata as usize) as i32;
        self.verbose = bb("verbose", self.verbose);
        self.allowpartialdata = bb("allowpartialdata", self.allowpartialdata);
    }
}

struct App {
    samples: String,
    layers: String,
    out: String,
    projection: String,
    // 체크하면 학습을 건너뛰고 출력 폴더의 학습된 모델로 투영만 한다.
    projection_only: bool,
    preset_name: String,
    preset_sel: String,
    linear: bool,
    quadratic: bool,
    product: bool,
    threshold: bool,
    hinge: bool,
    settings: Settings,
    pending: Settings,
    show_settings: bool,
    show_help: bool,
    tab: usize,
    running: bool,
    // 실행이 끝난 뒤에도 진행 줄을 100%로 남기는 상태.
    ended: bool,
    // "Ask before overwriting" 확인 dialog. 열려 있는 동안 준비된 실행 인자를 보관한다.
    ask_prompt: bool,
    // 투영 폴더 선택 dialog. (경로, 루트 기준 상대 경로, 체크) 목록을 보관한다.
    ask_proj: bool,
    proj_choices: Vec<(String, String, bool)>,
    // 매니페스트 불일치 확인 dialog. 열려 있는 동안 어긴 폴더 목록을 보관한다.
    ask_manifest: Option<maxent_core::manifest::Mismatch>,
    prepared: Option<Prepared>,
    // 잭나이프 라벨의 총 횟수를 계산할 변수 수. 실행 시작 때 갱신한다.
    names_count: usize,
    status: String,
    cancel: Arc<AtomicBool>,
    progress: Arc<AtomicUsize>,
    // 워커별 진행 슬롯. 멀티코어에서 워커만큼 진행 줄을 그린다.
    slots: Arc<std::sync::Mutex<Arc<Vec<AtomicUsize>>>>,
    msg: Arc<std::sync::Mutex<String>>,
    done: Arc<AtomicBool>,
    err: Arc<std::sync::Mutex<Option<String>>>,
    layer_cat: HashSet<String>,
    layer_off: HashSet<String>,
    layer_scroll: f32,
    samples_scroll: f32,
    theme: usize,
    sys_light: bool,
    applied: Option<bool>,
    theme_check: std::time::Instant,
    // 자바 View: 격자 뷰어 창. 열려 있는 동안 선택한 격자와 축척 상태를 보관한다.
    show_viewer: bool,
    viewer: Option<Viewer>,
}

/// 자바 density.View의 뷰어 상태: 선택한 격자, 축척·이동, 클릭 값 표시.
struct Viewer {
    path: String,
    grid: Grid,
    zoom: maxent_core::viewer::ZoomView,
    min: f64,
    max: f64,
    click: String,
    // 자바 Explain: 예측 격자의 형제 .lambdas·_sampleAverages.csv가 있으면
    // 클릭 한 점의 변수별 기여도와 logit을 함께 찍는다.
    contrib: Option<Contrib>,
}

/// 예측 격자에 붙는 기여도 상태. 라임다스와 표본 평균, 그리고 클릭 때 사용하는
/// 예측변수 격자를 담는다. 예측변수는 레이어 디렉터리에서 첫 클릭 때 읽고
/// names 순으로 정렬해 보관한다.
struct Contrib {
    lambdas: maxent_core::brt::Lambdas,
    names: Vec<String>,
    means: Vec<f64>,
    layers: String,
    predictors: Vec<Option<Grid>>,
    loaded: bool,
}

impl Contrib {
    /// 예측 격자 경로에서 형제 .lambdas·_sampleAverages.csv를 찾아 만든다.
    /// 둘 중 하나라도 없으면 기여도를 찍지 않는다(자바 Explain의 파일 요구).
    fn new(predpath: &str, layers: &str) -> Option<Contrib> {
        let stem = if predpath.len() > 4 { &predpath[..predpath.len() - 4] } else { predpath };
        let lambdafile = format!("{}.lambdas", stem);
        let meanfile = format!("{}_sampleAverages.csv", stem);
        if !Path::new(&lambdafile).exists() || !Path::new(&meanfile).exists() {
            return None;
        }
        let text = std::fs::read_to_string(&lambdafile).ok()?;
        let lambdas = maxent_core::brt::parse_lambdas(&text);
        let names = lambdas.used_names();
        let m = maxent_core::explain::sample_averages(&meanfile).ok()?;
        let means: Vec<f64> = names.iter()
            .map(|n| m.get(n).map(|(a, _)| *a).unwrap_or(f64::NAN))
            .collect();
        Some(Contrib {
            lambdas, names, means,
            layers: layers.to_string(),
            predictors: Vec::new(), loaded: false,
        })
    }

    /// 레이어 디렉터리에서 예측변수 격자를 읽어 names 순으로 정렬해 보관한다.
    fn ensure_predictors(&mut self) {
        if self.loaded { return; }
        self.loaded = true;
        let files = match maxent_core::explain::predictor_files(&self.layers, &self.names) {
            Ok(f) => f,
            Err(_) => return,
        };
        let mut by_name: std::collections::HashMap<String, Grid> = std::collections::HashMap::new();
        for f in &files {
            if let Ok(g) = Grid::read_grid(f, -9999.0) {
                let name = Path::new(f).file_name()
                    .map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                by_name.insert(maxent_core::params::utils::file_to_layer(&name), g);
            }
        }
        self.predictors = self.names.iter().map(|n| by_name.remove(n)).collect();
    }
}

impl Viewer {
    fn open(path: &str, layers: &str) -> Option<Viewer> {
        let lower = path.to_lowercase();
        let g = if lower.ends_with(".mxe") {
            Grid::from_mxe(path).ok()?
        } else {
            Grid::from_asc(path, -9999.0).ok()?
        };
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for r in 0..g.rows {
            for c in 0..g.cols {
                if !g.has_data(r, c) { continue; }
                let v = g.values[r * g.cols + c];
                if v < min { min = v; }
                if v > max { max = v; }
            }
        }
        if min > max { min = 0.0; max = 1.0; }
        Some(Viewer {
            path: path.to_string(),
            zoom: maxent_core::viewer::ZoomView::new(g.rows, g.cols),
            grid: g, min, max,
            click: String::new(),
            contrib: Contrib::new(path, layers),
        })
    }
}

/// 확인 dialog가 열려 있는 동안 보관하는 준비된 실행 인자.
struct Prepared {
    points: Vec<(f64, f64)>,
    names: Vec<String>,
    grids: Vec<Grid>,
    cat: HashSet<String>,
    classes: String,
    out: String,
    species: String,
    samples_s: String,
    layers_s: String,
    projection_s: String,
    projection_only: bool,
    // 체크에서 통과한 투영 폴더와 출력 하위 경로(루트 기준 상대 경로).
    proj_sel: Vec<(String, String)>,
    st: Settings,
}

/// 투영 루트를 .asc를 직접 담은 리프 폴더로 넓힌다. 반환은 (경로, 선택한 폴더
/// 이름부터의 상대 경로). 출력 폴더 아래에 선택한 폴더 이름부터 하위 구조가
/// 그대로 생기도록 상대 경로에 루트 이름을 앞쪽에 붙인다.
fn expand_projection(root: &str) -> Vec<(String, String)> {
    let has_asc = |d: &std::path::Path| std::fs::read_dir(d).ok()
        .into_iter().flatten().filter_map(|e| e.ok())
        .any(|e| e.path().extension().map(|x| x == "asc").unwrap_or(false));
    let rootp = std::path::Path::new(root);
    let root_name = rootp.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if has_asc(rootp) { return vec![(root.to_string(), root_name)]; }
    fn walk(dir: &std::path::Path, rel: &std::path::Path, out: &mut Vec<(String, String)>) {
        let mut dirs: Vec<std::path::PathBuf> = std::fs::read_dir(dir).ok()
            .into_iter().flatten().filter_map(|e| e.ok()).map(|e| e.path())
            .filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let rel2 = rel.join(d.file_name().unwrap_or_default());
            // 매니페스트 키와 출력 하위 경로를 플랫폼과 무관하게 슬래시로 맞춘다.
            let rel_str = rel2.to_string_lossy().replace('\\', "/");
            let has = std::fs::read_dir(&d).ok().into_iter().flatten().filter_map(|e| e.ok())
                .any(|e| e.path().extension().map(|x| x == "asc").unwrap_or(false));
            if has { out.push((d.to_string_lossy().into_owned(), rel_str.clone())); }
            walk(&d, &rel2, out);
        }
    }
    let mut out = vec![];
    walk(rootp, std::path::Path::new(&root_name), &mut out);
    out
}

impl App {
    fn new() -> App {
        App {
            linear: true, quadratic: true, product: true, threshold: false, hinge: true,
            settings: Settings::default(), pending: Settings::default(),
            show_settings: false, show_help: false, tab: 0, running: false, ended: false,
            ask_prompt: false, ask_proj: false, proj_choices: vec![],
            ask_manifest: None,
            prepared: None, names_count: 0,
            status: "Ready".into(),
            cancel: Arc::new(AtomicBool::new(false)), progress: Arc::new(AtomicUsize::new(0)),
            slots: Arc::new(std::sync::Mutex::new(Arc::new(vec![]))),
            msg: Arc::new(std::sync::Mutex::new(String::new())),
            done: Arc::new(AtomicBool::new(false)), err: Arc::new(std::sync::Mutex::new(None)),
            layer_cat: HashSet::new(), layer_off: HashSet::new(),
            layer_scroll: 0.0, samples_scroll: 0.0,
            samples: String::new(), layers: String::new(), out: String::new(), projection: String::new(),
            projection_only: false,
            preset_name: String::new(), preset_sel: String::new(),
            theme: 0, sys_light: system_light(), applied: None,
            theme_check: std::time::Instant::now(),
            show_viewer: false, viewer: None,
        }
    }

    fn classes(&self) -> String {
        // 자바처럼 자동 기능이면 개별 선택을 무시하고 전체 특성 집합을 넘긴다.
        if self.settings.autofeature { return "lqpth".into(); }
        let mut c = String::new();
        if self.linear { c.push('l'); }
        if self.quadratic { c.push('q'); }
        if self.product { c.push('p'); }
        if self.threshold { c.push('t'); }
        if self.hinge { c.push('h'); }
        if c.is_empty() { c = "l".into(); }
        c
    }

    // 설정 dialog의 기본 탭: 자바 Basic 수준 항목.
    fn settings_basic(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.pending;
        let showtips = s.showtooltips;
        let tip = |resp: egui::Response, text: &str| { if showtips { resp.on_hover_text(text); } };
        let r = ui.checkbox(&mut s.randomseed, "Random seed");
        tip(r, "If selected, a different random seed will be used for each run, so a different random test/train partition will be made and a different random subset of the background will be used, if applicable.");
        let r = ui.checkbox(&mut s.givevisualwarnings, "Give visual warnings");
        tip(r, "Pop up windows to warn about potential problems with input data. Regardless of this setting, warnings are always printed to the log file.");
        let r = ui.checkbox(&mut s.showtooltips, "Show tooltips");
        tip(r, "Show messages that explain various parts of the interface, like this message");
        let r = ui.checkbox(&mut s.askoverwrite, "Ask before overwriting");
        tip(r, "If output files already exist for a species being modeled, pop up a window asking whether to overwrite or skip.  Default is to overwrite.");
        let r = ui.checkbox(&mut s.skipifexists, "Skip if output exists");
        tip(r, "If output files already exist for a species being modeled, skip the species without remaking the model.");
        let r = ui.checkbox(&mut s.remove_duplicates, "Remove duplicate presence records");
        tip(r, "Remove duplicate presence records. If environmental data are in grids, duplicates are records in the same grid cell. Otherwise, duplicates are records with identical coordinates.");
        let r = ui.checkbox(&mut s.writeclampgrid, "Write clamp grid when projecting");
        tip(r, "Write a grid that shows the spatial distribution of clamping. At each point, the value is the absolute difference between prediction values with and without clamping.");
        let r = ui.checkbox(&mut s.writemess, "Do MESS analysis when projecting");
        tip(r, "A multidimensional environmental similarity surface (MESS) shows where novel climate conditions exist in the projection layers. The analysis shows both the degree of novelness and the variable that is most out of range at each point.");
        egui::Grid::new("basic_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Random test percentage");
            let r = ui.add(egui::DragValue::new(&mut s.randomtestpoints));
            tip(r, "Percentage of presence localities to be randomly set aside as test points, used to compute AUC, omission etc.");
            ui.end_row();
            ui.label("Regularization multiplier");
            let r = ui.add(egui::DragValue::new(&mut s.betamultiplier));
            tip(r, "Multiply all automatic regularization parameters by this number.  A higher number gives a more spread-out distribution.");
            ui.end_row();
            ui.label("Max number of background points");
            let r = ui.add(egui::DragValue::new(&mut s.maximumbackground));
            tip(r, "If the number of background points / grid cells is larger than this number, then this number of cells is chosen randomly for background points");
            ui.end_row();
            ui.label("Replicates");
            let r = ui.add(egui::DragValue::new(&mut s.replicates));
            tip(r, "Number of replicate runs to do when cross-validating, bootstrapping or doing sampling with replacement runs");
            ui.end_row();
            ui.label("Replicated run type");
            let r = egui::ComboBox::from_id_source("rtype").selected_text(s.replicatetype.clone())
                .show_ui(ui, |ui| {
                    for t in ["Crossvalidate", "Bootstrap", "Subsample"] {
                        ui.selectable_value(&mut s.replicatetype, t.to_string(), t);
                    }
                });
            tip(r.response, "If replicates > 1, do multiple runs of this type: Crossvalidate: samples divided into replicates folds; each fold in turn used for test data. Bootstrap: replicate sample sets chosen by sampling with replacement. Subsample: replicate sample sets chosen by removing random test percentage without replacement to be used for evaluation.");
            ui.end_row();
            ui.label("Test sample file");
            ui.horizontal(|ui| {
                let r = ui.text_edit_singleline(&mut s.testsamplesfile);
                tip(r, "Use the presence localities in this file to compute statistics (AUC, omission etc.) The file can contain different localities for different species. It takes precedence over the random test percentage.");
                if ui.button("Browse").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() { s.testsamplesfile = p.to_string_lossy().into(); }
                }
            });
            ui.end_row();
        });
    }

    // 설정 dialog의 고급 탭: 자바 Advanced 수준 항목.
    fn settings_advanced(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.pending;
        ui.checkbox(&mut s.addsamplestobackground, "Add samples to background");
        ui.checkbox(&mut s.addallsamplestobackground, "Add all samples to background");
        ui.checkbox(&mut s.writeplotdata, "Write plot data");
        ui.checkbox(&mut s.extrapolate, "Extrapolate");
        ui.checkbox(&mut s.doclamp, "Do clamping");
        ui.checkbox(&mut s.outputgrids, "Write output grids");
        ui.checkbox(&mut s.plots, "Write plots");
        ui.checkbox(&mut s.appendtoresultsfile, "Append summary results to maxentResults.csv file");
        ui.checkbox(&mut s.cacheascii, "Cache ascii files");
        egui::Grid::new("adv_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Maximum iterations");
            ui.add(egui::DragValue::new(&mut s.maximumiterations));
            ui.end_row();
            ui.label("Convergence threshold");
            ui.add(egui::DragValue::new(&mut s.convergencethreshold));
            ui.end_row();
            ui.label("Adjust sample radius");
            ui.add(egui::DragValue::new(&mut s.adjustsamplerradius));
            ui.end_row();
            ui.label("Log file");
            ui.text_edit_singleline(&mut s.logfile);
            ui.end_row();
            ui.label("Default prevalence");
            ui.add(egui::DragValue::new(&mut s.defaultprevalence));
            ui.end_row();
            ui.label("Apply threshold rule");
            egui::ComboBox::from_id_source("thr_rule").selected_text(if s.applythresholdrule.is_empty() { "None".to_string() } else { s.applythresholdrule.clone() })
                .show_ui(ui, |ui| {
                    for t in ["", "Equal training sensitivity and specificity",
                              "Maximum sensitivity plus specificity",
                              "Minimum training presence",
                              "10th percentile training presence"] {
                        ui.selectable_value(&mut s.applythresholdrule, t.to_string(),
                            if t.is_empty() { "None" } else { t });
                    }
                });
            ui.end_row();
            ui.label("Bias file");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut s.biasfile);
                if ui.button("Browse").clicked() {
                    if let Some(p) = rfd::FileDialog::new().pick_file() { s.biasfile = p.to_string_lossy().into(); }
                }
            });
            ui.end_row();
        });
    }

    // 설정 dialog의 실험 탭: 자바 Experimental 수준 항목.
    fn settings_experimental(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.pending;
        ui.checkbox(&mut s.logscale, "Logscale raw/cumulative pictures");
        ui.checkbox(&mut s.perspeciesresults, "Per species results");
        ui.checkbox(&mut s.writebackgroundpredictions, "Write background predictions");
        ui.checkbox(&mut s.showexponent, "Show exponent in response curves");
        ui.checkbox(&mut s.fadebyclamping, "Fade by clamping");
        ui.checkbox(&mut s.verbose, "Verbose");
        ui.checkbox(&mut s.allowpartialdata, "Use samples with some missing data");
        egui::Grid::new("exp_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            ui.label("Threads");
            ui.add(egui::DragValue::new(&mut s.threads));
            ui.end_row();
            ui.label("Lq to lqp threshold");
            ui.add(egui::DragValue::new(&mut s.lq2lqpthreshold));
            ui.end_row();
            ui.label("Linear to lq threshold");
            ui.add(egui::DragValue::new(&mut s.l2lqthreshold));
            ui.end_row();
            ui.label("Hinge threshold");
            ui.add(egui::DragValue::new(&mut s.hingethreshold));
            ui.end_row();
            ui.label("Beta threshold");
            ui.add(egui::DragValue::new(&mut s.beta_threshold));
            ui.end_row();
            ui.label("Beta categorical");
            ui.add(egui::DragValue::new(&mut s.beta_categorical));
            ui.end_row();
            ui.label("Beta lqp");
            ui.add(egui::DragValue::new(&mut s.beta_lqp));
            ui.end_row();
            ui.label("Beta hinge");
            ui.add(egui::DragValue::new(&mut s.beta_hinge));
            ui.end_row();
            ui.label("Default nodata value");
            ui.add(egui::DragValue::new(&mut s.nodata));
            ui.end_row();
        });
    }

    fn run(&mut self) {
        let points = read_points(&self.samples);
        if points.is_empty() { self.status = "Failed to read the samples".into(); return; }
        let mut names = vec![];
        let mut grids = vec![];
        if let Ok(entries) = std::fs::read_dir(&self.layers) {
            let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect();
            paths.sort();
            for p in paths {
                let stem = p.file_stem().unwrap().to_string_lossy().to_string();
                if self.layer_off.contains(&stem) { continue; }
                names.push(stem);
                if let Ok(g) = Grid::read_grid(&p.to_string_lossy(), -9999.0) { grids.push(g); }
            }
        }
        if grids.is_empty() { self.status = "Failed to read the layers".into(); return; }
        let cat: HashSet<String> = self.layer_cat.iter().filter(|n| names.contains(n)).cloned().collect();
        let classes = self.classes();
        // 출력 디렉터리가 비어 있으면 자바처럼 표본이 있는 폴더를 쓴다.
        if self.out.trim().is_empty() {
            self.out = Path::new(&self.samples).parent()
                .map(|p| p.to_string_lossy().into())
                .unwrap_or_default();
        }
        let out = self.out.clone();
        let samples_s = self.samples.clone();
        let layers_s = self.layers.clone();
        let projection_s = self.projection.clone();
        let species = Path::new(&self.samples).file_stem().unwrap().to_string_lossy().to_string();
        let st = self.settings.clone();
        let prepared = Prepared { points, names, grids, cat, classes, out, species, samples_s, layers_s, projection_s, projection_only: self.projection_only, proj_sel: vec![], st };
        // 투영 루트를 리프 폴더로 넓혀 체크 dialog를 연다. 리프가 없으면 그대로 진행.
        let leaves: Vec<(String, String)> = prepared.projection_s.split(',')
            .map(str::trim).filter(|s| !s.is_empty())
            .flat_map(expand_projection).collect();
        if !leaves.is_empty() {
            if leaves.len() > 100 {
                self.status = format!("{} projection folders found", leaves.len());
            }
            self.proj_choices = leaves.into_iter().map(|(p, r)| (p, r, true)).collect();
            self.prepared = Some(prepared);
            self.ask_proj = true;
            self.status = "Waiting for the projection check".into();
            return;
        }
        self.proceed(prepared);
    }

    /// 투영 선택이 끝난 뒤 덮어쓰기 확인을 처리하고 실행을 시작한다.
    /// 출력 파일이 이미 있으면 자바처럼 skipIfExists면 건너뛰고,
    /// askoverwrite면 지우고 다시/덮어쓰기/취소를 고르는 dialog를 연다.
    /// 투영만 할 때는 모델 파일을 지우지 않으므로 확인할 것이 없다.
    fn proceed(&mut self, prepared: Prepared) {
        if !prepared.projection_only && self.outputs_exist(&prepared.out, &prepared.species) {
            if prepared.st.skipifexists {
                self.status = format!("Skipped {}: output files already exist", prepared.species);
                return;
            }
            if prepared.st.askoverwrite {
                self.prepared = Some(prepared);
                self.ask_prompt = true;
                self.status = "Waiting for the overwrite check".into();
                return;
            }
        }
        // 매니페스트 검증: 선택한 투영 폴더의 기록이 현재 파일과 어기면 질문을 띄운다.
        // 매니페스트가 없으면(처음 실행) 물 것이 없으므로 그대로 진행한다.
        if !prepared.proj_sel.is_empty() {
            let rels: Vec<String> = prepared.proj_sel.iter().map(|(_, r)| r.clone()).collect();
            if let Some(mm) = maxent_core::manifest::check(&prepared.out, &prepared.species, &rels) {
                self.prepared = Some(prepared);
                self.ask_manifest = Some(mm);
                self.status = "Waiting for the consistency check".into();
                return;
            }
        }
        self.start_run(prepared, false);
    }

    /// 준비된 인자로 실행 스레드를 띄운다. delete가 참이면 기존 종 출력 파일을 지우고 시작한다.
    fn start_run(&mut self, prepared: Prepared, delete: bool) {
        let Prepared { points, names, grids, cat, classes, out, species, samples_s, layers_s, projection_s, projection_only, proj_sel, st } = prepared;
        // 투영만 할 때는 출력 폴더의 모델 파일을 지우지 않는다.
        if delete && !projection_only { self.delete_species_outputs(&out, &species); }
        let cancel = self.cancel.clone();
        let progress = self.progress.clone();
        let msg = self.msg.clone();
        let done = self.done.clone();
        let err = self.err.clone();
        // 잭나이프 라벨의 총 횟수를 계산할 변수 수를 기억한다.
        self.names_count = names.len();
        // 진행 슬롯은 시작 전에 만들어 발표한다. 워커별 줄이 도중에 진행을 보이게 한다.
        let workers = self.effective_workers();
        let rows_hint = workers;
        let slots = Arc::new((0..rows_hint).map(|_| AtomicUsize::new(0)).collect::<Vec<_>>());
        *self.slots.lock().unwrap() = slots.clone();
        cancel.store(false, Ordering::Relaxed);
        progress.store(0, Ordering::Relaxed);
        if let Ok(mut g) = msg.lock() { *g = String::new(); }
        done.store(false, Ordering::Relaxed);
        *err.lock().unwrap() = None;
        self.running = true;
        self.ended = false;
        self.status = "Running".into();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(|| {
                let lam_path = Path::new(&out).join(format!("{}.lambdas", species));
                // 투영만은 기준 모델 파일이 있을 때 그 모델로 투영한다. 없으면 반복
                // 모델(_0~_N) 전체를 투영하고 요약 격자로 합친다.
                if projection_only {
                    if lam_path.exists() {
                    match std::fs::read_to_string(&lam_path) {
                        Ok(text) => {
                            let lam = maxent_core::brt::parse_lambdas(&text);
                            // MESS와 엔트로피가 쓸 점 값을 학습과 같은 순서(배경+추가 표본)로 뽑는다.
                            let mut eng0 = Engine::new(names.clone(), grids.clone(), cat.clone());
                            if st.randomseed { eng0.set_random_seed(0); }
                            let bg = eng0.select_background(st.maximumbackground);
                            let pts = eng0.collect_pts(&points, &bg);
                            let mut eng = Engine::from_lambdas(names, std::sync::Arc::new(grids), cat, &lam, pts);
                            eng.set_output_format(&st.outputformat);
                            eng.attach_msg(msg.clone());
                            if let Ok(mut g) = msg.lock() { *g = "Projecting the trained model".into(); }
                            if !proj_sel.is_empty() {
                                let test = Engine::test_split(&points, st.randomtestpoints);
                                for (d, rel) in &proj_sel {
                                    let out_sub = if rel.is_empty() { out.clone() }
                                        else { Path::new(&out).join(rel).to_string_lossy().into_owned() };
                                    std::fs::create_dir_all(&out_sub).ok();
                                    if let Err(e) = maxent_core::output::write_projection(&eng, &out_sub, &species, d, &points, &test, true) {
                                        if let Ok(mut g) = msg.lock() { *g = e; }
                                    }
                                    // 폴더 하나가 끝나면 매니페스트에 그 폴더의 기록을 남긴다.
                                    maxent_core::manifest::record_projection(&out, &species, rel, &[0]);
                                }
                            }
                            // 투영은 반복 학습이 없으므로 끝날 때 막대를 100%로 채운다.
                            progress.store(st.maximumiterations.max(1) as usize, Ordering::Relaxed);
                            eng.mark_done();
                        }
                        Err(_) => {
                            if let Ok(mut g) = msg.lock() {
                                *g = format!("no trained model in the output directory ({})", lam_path.display());
                            }
                        }
                    }
                    } else {
                        // 기준 모델이 없으면 반복 모델 전체를 투영하고 요약 격자로 합친다.
                        let mut idxs: Vec<usize> = std::fs::read_dir(&out).ok()
                            .into_iter().flatten().filter_map(|e| e.ok()).map(|e| e.path())
                            .filter(|p| p.extension().map(|x| x == "lambdas").unwrap_or(false))
                            .filter_map(|p| {
                                let stem = p.file_stem()?.to_string_lossy().to_string();
                                let rest = stem.strip_prefix(&format!("{species}_"))?;
                                rest.parse::<usize>().ok()
                            }).collect();
                        idxs.sort();
                        if idxs.is_empty() {
                            if let Ok(mut g) = msg.lock() {
                                *g = format!("no trained model in the output directory ({})", lam_path.display());
                            }
                        } else {
                            let test = Engine::test_split(&points, st.randomtestpoints);
                            // 막대의 진행율은 투영 완료 폴더 수 / 전체 폴더 수로 올린다.
                            let total_folders = proj_sel.len().max(1) as f64;
                            let max_it = st.maximumiterations.max(1) as f64;
                            let next = Arc::new(AtomicUsize::new(0));
                            let folders_done = Arc::new(AtomicUsize::new(0));
                            // 폴더 하나를 워커 하나가 맡는다. 워커는 최대 네 개까지
                            // 배정하고, 폴더가 부족하면 그 수만큼만 띄운다. 중간에
                            // 끊기면 이미 합쳐진 폴더는 건너뛰어 이어서 한다.
                            let nthreads = proj_sel.len().min(4).max(1);
                            std::thread::scope(|s| {
                                for _ in 0..nthreads {
                                    s.spawn(|| loop {
                                        let k = next.fetch_add(1, Ordering::Relaxed);
                                        let Some((d, rel)) = proj_sel.get(k) else { break };
                                        let out_sub = if rel.is_empty() { out.clone() }
                                            else { Path::new(&out).join(rel).to_string_lossy().into_owned() };
                                        std::fs::create_dir_all(&out_sub).ok();
                                        let prefix = Path::new(d).file_name().unwrap_or_default().to_string_lossy().into_owned();
                                        if Path::new(&out_sub).join(format!("{species}_{prefix}_avg.asc")).exists() { continue; }
                                        for i in &idxs {
                                            let lp = Path::new(&out).join(format!("{}_{i}.lambdas", species));
                                            let text = std::fs::read_to_string(&lp).unwrap_or_default();
                                            let lam = maxent_core::brt::parse_lambdas(&text);
                                            let mut eng0 = Engine::new(names.clone(), grids.clone(), cat.clone());
                                            if st.randomseed { eng0.set_random_seed(0); }
                                            let bg = eng0.select_background(st.maximumbackground);
                                            let pts = eng0.collect_pts(&points, &bg);
                                            let mut eng = Engine::from_lambdas(names.clone(), std::sync::Arc::new(grids.clone()), cat.clone(), &lam, pts);
                                            eng.set_output_format(&st.outputformat);
                                            eng.attach_msg(msg.clone());
                                            // 문구에 완료 폴더/전체 폴더 수를 함께 실어
                                            // 백분율 대신 개수로 진행을 보여 준다.
                                            if let Ok(mut g) = msg.lock() { *g = format!("Projecting replicate {i} of {rel} [{}/{}]", folders_done.load(Ordering::Relaxed), proj_sel.len()); }
                                            // 반복별 투영은 HTML 페이지를 남기지 않는다.
                                            if let Err(e) = maxent_core::output::write_projection(&eng, &out_sub, &format!("{species}_{i}"), d, &points, &test, false) {
                                                if let Ok(mut g) = msg.lock() { *g = e; }
                                            }
                                            eng.mark_done();
                                        }
                                        maxent_core::output::write_projection_summary(&out_sub, &species, &prefix);
                                        // 폴더 하나가 끝나면 매니페스트에 그 폴더의 기록을 남긴다.
                                        maxent_core::manifest::record_projection(&out, &species, rel, &idxs);
                                        let c = folders_done.fetch_add(1, Ordering::Relaxed) + 1;
                                        progress.store(((c as f64 / total_folders as f64) * max_it) as usize, Ordering::Relaxed);
                                    });
                                }
                            });
                        }
                    }
                    0.0
                } else {
                let names_rep = names.clone();
                let grids_rep = grids.clone();
                let mut eng = Engine::new(names, grids, cat.clone());
                eng.set_classes(&classes);
                eng.set_max_iterations(st.maximumiterations);
                eng.set_convergence(st.convergencethreshold);
                eng.set_output_format(&st.outputformat);
                if st.randomseed { eng.set_random_seed(0); }
                // 반복 분석에도 같은 플래그를 넘기도록 복제본을 미리 만들어 둔다.
                let cancel_c = cancel.clone();
                let progress_c = progress.clone();
                eng.attach_cancel(cancel);
                eng.attach_progress(progress);
                eng.attach_msg(msg.clone());
                let bg = eng.select_background(st.maximumbackground);
                // 기본 적합 단계는 슬롯이 아니라 집계 카운터로 진행을 내보낸다. 문구를 미리 바꿔 둔다.
                if let Ok(mut g) = msg.lock() { *g = "Fitting the base model".into(); }
                eng.fit(&points, &bg, st.betamultiplier, None);
                eng.mark_done();
                let auc = eng.auc();
                std::fs::create_dir_all(&out).ok();
                let n_points = eng.space().map(|s| s.num_points).unwrap_or(0);
                // 잭나이프는 반복 분석의 각 반복이 끝난 뒤가 마지막 단계다. 반복이 있으면 기본 잭나이프는 생략한다.
                let jk = if st.jackknife && st.replicates <= 1 { Some(eng.jackknife_gains(st.betamultiplier)) } else { None };
                // 자바는 반복 실행 때 기본 모델 파일을 쓰지 않는다.
                if st.replicates <= 1 {
                    maxent_core::output::write_outputs(&eng, &out, &species, auc, &points, &bg, &classes, n_points, jk.as_deref());
                }
                if st.replicates > 1 {
                    let kind = st.replicatetype.to_lowercase();
                    let src0 = grids_rep[0].clone();
                    let names_csv = names_rep.clone();
                    let (acc, _slots, jk_acc) = maxent_core::engine::run_replicates(
                        names_rep, grids_rep, &classes, &points, &bg,
                        1.0, &st.outputformat, st.defaultprevalence, st.replicates, &kind, &species,
                        &out, st.maximumbackground, st.randomtestpoints, st.maximumiterations, st.responsecurves,
                        st.jackknife,
                        workers, Some(&cancel_c), Some(&progress_c), slots.clone());
                    let has_test = kind != "crossvalidate" && st.randomtestpoints > 0;
                    // 자바 ParamsPre.commandLine처럼 바뀐 파라미터를 모두 실은 명령행 문구를 만든다.
                    let mut opts = vec![format!("maximumbackground={}", st.maximumbackground)];
                    opts.push(format!("replicates={}", st.replicates));
                    opts.push(format!("replicatetype={}", kind));
                    if st.randomtestpoints > 0 { opts.push(format!("randomtestpoints={}", st.randomtestpoints)); }
                    if st.responsecurves { opts.push("responsecurves".to_string()); }
                    if st.jackknife { opts.push("jackknife".to_string()); }
                    if st.writeplotdata { opts.push("writeplotdata".to_string()); }
                    if !st.outputformat.is_empty() { opts.push(format!("outputformat={}", st.outputformat)); }
                    if (st.defaultprevalence - 0.5).abs() > 1e-12 { opts.push(format!("defaultprevalence={}", st.defaultprevalence)); }
                    if st.maximumiterations != 500 { opts.push(format!("maximumiterations={}", st.maximumiterations)); }
                    if (st.convergencethreshold - 1e-5).abs() > 1e-12 { opts.push(format!("convergence={}", st.convergencethreshold)); }
                    if (st.betamultiplier - 1.0).abs() > 1e-12 { opts.push(format!("betamultiplier={}", st.betamultiplier)); }
                    if !classes.contains('l') { opts.push("linear=false".to_string()); }
                    if !classes.contains('q') { opts.push("quadratic=false".to_string()); }
                    if !classes.contains('p') { opts.push("product=false".to_string()); }
                    if classes.contains('t') { opts.push("threshold=true".to_string()); }
                    if !classes.contains('h') { opts.push("hinge=false".to_string()); }
                    if !projection_s.is_empty() { opts.push(format!("projectionlayers={}", projection_s)); }
                    let cmd = maxent_core::output::command_line(&samples_s, &layers_s, &out, &opts);
                    maxent_core::output::write_replicate_outputs(&out, &species, &src0, &acc, &kind, &names_csv, has_test, &cmd, &jk_acc);
                }
                // 학습이 끝났으면 매니페스트의 모델 파트를 쓴다. 투영 파트는 그대로 둔다.
                maxent_core::manifest::record_model(&out, &species, &layers_s, &st.outputformat, st.replicates);
                // 반복이 있으면 곡선은 반복별로 쓰므로 기본 모델은 쓰지 않는다(자바와 동일).
                if st.responsecurves && st.replicates <= 1 {
                    maxent_core::output::write_response_curves(&eng, &out, &species, st.writeplotdata, true, &st.outputformat);
                }
                // 투영: 투영 폴더가 정해져 있으면 학습된 모델을 그 레이어에 적용한다(자바 projectionlayers와 동일).
                if !proj_sel.is_empty() {
                    let test = Engine::test_split(&points, st.randomtestpoints);
                    // 고른 리프 폴더를 같은 구조의 출력 하위 폴더에 각각 투영한다.
                    for (d, rel) in &proj_sel {
                        let out_sub = if rel.is_empty() { out.clone() }
                            else { Path::new(&out).join(rel).to_string_lossy().into_owned() };
                        std::fs::create_dir_all(&out_sub).ok();
                        // 투영이 실패하면 침묵하지 않고 진행 문구에 남긴다.
                        if let Err(e) = maxent_core::output::write_projection(&eng, &out_sub, &species, d, &points, &test, true) {
                            if let Ok(mut g) = msg.lock() { *g = e; }
                        }
                        // 폴더 하나가 끝나면 매니페스트에 그 폴더의 기록을 남긴다.
                        maxent_core::manifest::record_projection(&out, &species, rel, &[]);
                    }
                }
                auc
                }
            });
            match result {
                Ok(auc) => {
                    *err.lock().unwrap() = None;
                    let _ = auc;
                    done.store(true, Ordering::Relaxed);
                }
                Err(_) => {
                    *err.lock().unwrap() = Some("Stopped because of an error during the run".into());
                    done.store(true, Ordering::Relaxed);
                }
            }
        });
    }
}

impl App {
    /// 실행에 쓸 워커 수: 싱글코어는 1, 멀티코어는 자동(워커 상한) 또는 고른 수와 상한 중 작은 값.
    fn effective_workers(&self) -> usize {
        if !self.settings.multicore { return 1; }
        let cap = maxent_core::engine::worker_cap();
        if self.settings.threads == 0 { cap } else { self.settings.threads.clamp(2, 6).min(cap) }
    }

    /// 진행 줄 수: 실행에 쓸 워커 수만큼.
    fn progress_rows(&self) -> usize {
        self.effective_workers()
    }

    /// 출력 폴더에 이 종의 출력 파일이 있는지 본다. 자바가 덮어쓰기 확인을 띄우는 조건과 같다.
    fn outputs_exist(&self, out: &str, species: &str) -> bool {
        let dir = Path::new(out);
        dir.join(format!("{}.html", species)).exists()
            || dir.join(format!("{}_0.asc", species)).exists()
            || dir.join(format!("{}.lambdas", species)).exists()
    }

    /// 이 종의 출력 파일을 지운다. 출력 폴더와 plots 폴더에서 종 이름으로 시작하는 파일을 지운다.
    fn delete_species_outputs(&self, out: &str, species: &str) {
        let pre = format!("{}_", species);
        for sub in ["", "plots"] {
            let dir = if sub.is_empty() { Path::new(out).to_path_buf() } else { Path::new(out).join(sub) };
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.filter_map(|e| e.ok()) {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name == species || name.starts_with(&pre) {
                        std::fs::remove_file(e.path()).ok();
                    }
                }
            }
        }
    }

    /// 현재 종·레이어·출력폴더·환경설정을 한 프리셋 파일로 저장한다.
    fn save_preset(&self, name: &str) {
        std::fs::create_dir_all("presets").ok();
        let mut s = self.settings.to_str();
        s.push_str(&format!("samples={}\nlayers={}\nout={}\nprojection={}\n",
            self.samples, self.layers, self.out, self.projection));
        maxent_core::textio::write_crlf(format!("presets/{}.ini", name), &s).ok();
    }
    /// 프리셋을 불러와 종·레이어·출력폴더·환경설정을 모두 되돌린다.
    fn load_preset(&mut self, name: &str) {
        let Ok(txt) = std::fs::read_to_string(format!("presets/{}.ini", name)) else { return; };
        self.settings.load_str(&txt);
        for line in txt.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "samples" => self.samples = v.to_string(),
                    "layers" => self.layers = v.to_string(),
                    "out" => self.out = v.to_string(),
                    "projection" => self.projection = v.to_string(),
                    _ => {}
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 테마는 윈도우 설정(자동/밝음/어두움)을 따르며 변경 시 다시 적용한다.
        let light = match self.theme {
            1 => true,
            2 => false,
            _ => {
                if self.theme_check.elapsed().as_secs() >= 5 {
                    self.theme_check = std::time::Instant::now();
                    self.sys_light = system_light();
                }
                self.sys_light
            }
        };
        if self.applied != Some(light) {
            apply_theme(ctx, light);
            self.applied = Some(light);
        }
        // 하단: Run·Settings·Help를 창 폭에 맞춰 세 개 등폭 버튼으로(자바 SOUTH).
        egui::TopBottomPanel::bottom("footer").show(ctx, |ui| {
            // 두 줄의 폭은 버튼 행의 Run~View 네 개까지와 같게 맞춘다.
            let bw = (ui.available_width() - 16.0 - 48.0) / 5.0;
            let row_w = bw * 4.0 + 36.0;
            // 프리셋: 종·레이어·출력폴더·환경설정을 이름으로 저장하고 불러온다.
            // 메뉴 두 줄은 박스로 감싸고, 박스 테두리가 위아래 선 역할을 한다.
            egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.set_width(row_w);
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label("Preset");
                // 저장된 프리셋이 먼저 오고, 신규 이름 칸과 저장이 뒤에 온다.
                // 프리셋 칸은 좁게 잡고, 남는 폭은 뒤 항목에 조금씩 싣는다.
                // 워커 조합상자가 마지막이라 남은 폭을 전부 가져가 줄 끝이
                // View와 같은 지점에 맞는다.
                let presets = list_presets();
                let w_combo = (ui.available_width() - 110.0 - 52.0 - 60.0 - 54.0 - 120.0 - 52.0 - 120.0 - 56.0).max(80.0);
                egui::ComboBox::from_id_source("preset").width(w_combo)
                    .selected_text(if self.preset_sel.is_empty() { "Select".to_string() } else { self.preset_sel.clone() })
                    .show_ui(ui, |ui| {
                        for p in &presets {
                            if ui.selectable_label(self.preset_sel == *p, p).clicked() {
                                self.load_preset(p);
                                self.preset_sel = p.clone();
                            }
                        }
                    });
                let w_edit = (ui.available_width() - 52.0 - 60.0 - 54.0 - 120.0 - 52.0 - 120.0 - 48.0).max(90.0);
                ui.add_sized([w_edit, 22.0], egui::TextEdit::singleline(&mut self.preset_name).hint_text("New preset name"));
                let w_save = (ui.available_width() - 60.0 - 54.0 - 120.0 - 52.0 - 120.0 - 40.0).max(40.0);
                if ui.add_sized([w_save, 26.0], egui::Button::new("Save")).clicked() {
                    // 이름 칸이 비어 있으면 현재 선택된 프리셋에 저장한다.
                    let name = if self.preset_name.trim().is_empty() { self.preset_sel.clone() } else { self.preset_name.trim().to_string() };
                    if !name.is_empty() {
                        self.save_preset(&name);
                        self.preset_sel = name;
                    }
                }
                // 선택된 프리셋을 삭제한다. 선택이 없으면 버튼이 비활성이다.
                let w_del = (ui.available_width() - 54.0 - 120.0 - 52.0 - 120.0 - 32.0).max(48.0);
                if ui.add_enabled(!self.preset_sel.is_empty(), |ui: &mut egui::Ui| ui.add_sized([w_del, 26.0], egui::Button::new("Delete"))).clicked() {
                    std::fs::remove_file(format!("presets/{}.ini", self.preset_sel)).ok();
                    self.preset_sel.clear();
                    self.preset_name.clear();
                }
                // 스레드 조합상자는 Delete 바로 뒤에 왼쪽으로 붙인다.
                ui.label("Threads");
                let w_cores = (ui.available_width() - 52.0 - 120.0 - 24.0).max(80.0);
                egui::ComboBox::from_id_source("cores").width(w_cores)
                    .selected_text(if self.settings.multicore { "Multi-core" } else { "Single-core" }.to_string())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.settings.multicore, false, "Single-core");
                        ui.selectable_value(&mut self.settings.multicore, true, "Multi-core");
                    });
                // 최대 워커 수는 윗줄 끝에 두고, 멀티코어일 때만 활성으로 둔다.
                ui.label("Workers");
                ui.add_enabled_ui(self.settings.multicore, |ui| {
                    let r = egui::ComboBox::from_id_source("workers").width(ui.available_width())
                        .selected_text(if self.settings.threads == 0 { "Auto".to_string() } else { format!("{}", self.settings.threads) })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.settings.threads, 0, "Auto");
                            for n in 2..=6 { ui.selectable_value(&mut self.settings.threads, n, format!("{}", n)); }
                        });
                    if self.settings.showtooltips {
                        r.response.on_hover_text("Maximum workers. Auto is the smaller of physical cores-2, one per 4GB of available memory, and 6; picking a number caps it there.");
                    }
                });
            });
            // 두 번째 줄: 테마와 투영만 체크만 남기고, 상태 글자는 행 끝 오른쪽에.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label("Theme");
                egui::ComboBox::from_id_source("theme").selected_text(["Auto", "Light", "Dark"][self.theme].to_string())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.theme, 0, "Auto");
                        ui.selectable_value(&mut self.theme, 1, "Light");
                        ui.selectable_value(&mut self.theme, 2, "Dark");
                    });
                // 투영만 체크는 테마 Auto 바로 뒤에 둔다.
                let r = ui.checkbox(&mut self.projection_only, "Projection only");
                if self.settings.showtooltips {
                    r.on_hover_text("Project without training: load the trained model (.lambdas) from the output directory and apply it to the projection layers.");
                }
                // 상태 표시는 행 끝 오른쪽에 붉은색 계열로 둔다. 실행 중이면 진행
                // 문구(예: "Projecting replicate 3")를 대신 띄워 투영 중임을 알린다.
                let detail = self.msg.lock().map(|g| g.clone()).unwrap_or_default();
                let status_text = if self.running && !detail.is_empty() { detail } else { self.status.clone() };
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let col = if light { egui::Color32::from_rgb(0xDC, 0x26, 0x26) } else { egui::Color32::from_rgb(0xF8, 0x71, 0x71) };
                    ui.label(egui::RichText::new(&status_text).color(col));
                });
            });
            });
            });
            ui.add_space(2.0);
            // 네 버튼과 취소 버튼을 등폭 분할(자바 SOUTH). 버튼 사이 간격 12px를 폭에 미리 뺀다.
            let w = (ui.available_width() - 16.0 - 48.0) / 5.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if ui.add_sized([w, 26.0], egui::Button::new("Run")).clicked() && !self.running && !self.ask_prompt && !self.ask_proj && self.ask_manifest.is_none() {
                    self.run();
                }
                if ui.add_sized([w, 26.0], egui::Button::new("Settings")).clicked() {
                    self.pending = self.settings.clone(); self.show_settings = true;
                }
                if ui.add_sized([w, 26.0], egui::Button::new("Help")).clicked() { self.show_help = true; }
                if ui.add_sized([w, 26.0], egui::Button::new("View")).clicked() {
                    // 자바 View: 출력 폴더의 격자를 골라 여는 뷰어 창을 연다.
                    self.show_viewer = true;
                }
                // 실행 중일 때만 다른 버튼과 같은 크기의 취소 버튼을 오른쪽에 둔다.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.running {
                        if ui.add_sized([w, 26.0], egui::Button::new("Analysis Cancel")).clicked() {
                            self.cancel.store(true, Ordering::Relaxed);
                        }
                    }
                });
            });
            // 버튼 행 아래에 여백을 두어 창 끝과 붙지 않게 한다.
            ui.add_space(6.0);
            // 진행 영역은 실행 중일 때만 워커 수만큼 늘린다. 끝난 뒤에는 100%로 남긴다.
            // 멀티코어는 워커별 진행 막대를 한 줄에 세 개씩 격자로 놓고, 대기 중에는 Space를 잡지 않는다.
            if self.running || self.ended {
                // ProgressBar 글자색은 selection.stroke를 따르므로, 라이트 테마(흰색)에서는 어두운 색으로 덮어쓴다.
                if light {
                    ui.visuals_mut().override_text_color = Some(egui::Color32::from_rgb(0x20, 0x20, 0x20));
                }
                // 줄 수는 워커 수와 반복 수 중 작은 값: 놀고 있는 워커 줄을 남기지 않는다.
                // 투영은 한 스레드가 폴더별로 도는 중이라 줄을 하나로 보여 준다.
                let detail0 = self.msg.lock().map(|g| g.clone()).unwrap_or_default();
                let rows = if detail0.starts_with("Projecting") { 1 }
                    else { self.progress_rows().min(self.settings.replicates.max(1)) };
                let slots = self.slots.lock().unwrap().clone();
                let max = self.settings.maximumiterations.max(1);
                let v = self.progress.load(Ordering::Relaxed);
                let detail = self.msg.lock().map(|g| g.clone()).unwrap_or_default();
                let per_row = 3usize;
                let w = (ui.available_width() - 8.0 * (per_row as f32 - 1.0)) / per_row as f32;
                for group in (0..rows).collect::<Vec<usize>>().chunks(per_row) {
                    ui.horizontal(|ui| {
                        for &k in group {
                            // 슬롯 값은 반복 번호와 현재 반복 수를 함께 싣는다. 한 줄이면 집계 카운터를 쓴다.
                            let sv = slots.get(k).map(|s| s.load(Ordering::Relaxed)).unwrap_or(0);
                            // 슬롯 값은 반복(10^9)·단계(10^6)·회차로 인코딩돼 있다.
                            // 슬롯이 아직 0이면 워커가 시작 전이라는 뜻이라 집계 카운터로 진행을 보여 준다.
                            let (rep_k, stage_k, it) = if rows == 1 || sv != 0 {
                                if rows == 1 { (v / 1_000_000_000, (v / 1_000_000) % 1000, v % 1_000_000) }
                                else { (sv / 1_000_000_000, (sv / 1_000_000) % 1000, sv % 1_000_000) }
                            } else {
                                (v / 1_000_000_000, (v / 1_000_000) % 1000, v % 1_000_000)
                            };
                            let p = (it as f32 / max as f32).min(1.0);
                            let pct = (p * 100.0).round() as usize;
                            // 반복 번호는 이 워커가 지금 맡은 반복(전체 중), 퍼센트는 그 단계의 회차 진행이다.
                            let base = if rep_k == 0 {
                                let stage_msg = if detail.is_empty() { "Preparing".to_string() } else { detail.clone() };
                                // 투영 문구는 이미 완료/전체 폴더 수를 싣므로 백분율을 붙이지 않는다.
                                if stage_msg.starts_with("Projecting") { stage_msg }
                                else if rows == 1 { format!("{} ({}%)", stage_msg, pct) }
                                else { format!("Worker {}, {} ({}%)", k + 1, stage_msg, pct) }
                            } else if stage_k >= 2 {
                                // 잭나이프는 변수당 빼고/단독 학습 두 번, 반복이 있으면 전체 모델 한 번이 더 추가된다.
                                let jk = stage_k - 2 + 1;
                                let total = 2 * self.names_count + if self.settings.replicates > 1 { 1 } else { 0 };
                                if rows == 1 { format!("Run {} Jackknife {}/{} ({}%)", rep_k, jk, total, pct) }
                                else { format!("Worker {}, Run {} Jackknife {}/{} ({}%)", k + 1, rep_k, jk, total, pct) }
                            } else if rows == 1 {
                                format!("Run {} ({}%)", rep_k, pct)
                            } else {
                                format!("Worker {}, Run {} ({}%)", k + 1, rep_k, pct)
                            };
                            let text = if rows == 1 && stage_k != 0 && !detail.is_empty() { format!("{} {}", base, detail) } else { base };
                            ui.add_sized([w, 20.0], egui::ProgressBar::new(p).text(text));
                        }
                    });
                }

            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let bg = if light { egui::Color32::from_rgb(0xF0, 0xF0, 0xF0) } else { egui::Color32::from_rgb(0x1B, 0x23, 0x36) };
            let white = if light { egui::Color32::from_rgb(0xFF, 0xFF, 0xFF) } else { egui::Color32::from_rgb(0x0F, 0x17, 0x2A) };
            let border = egui::Stroke::new(1.0_f32, if light { egui::Color32::from_rgb(0xA0, 0xA0, 0xA0) } else { egui::Color32::from_rgb(0x47, 0x55, 0x69) });
            // 자바 showtooltips와 같이 켜질 때만 호버 툴팁을 붙인다.
            let showtips = self.settings.showtooltips;
            let tip = |resp: egui::Response, text: &str| { if showtips { resp.on_hover_text(text); } };
            // 프레임 바깥 여백(내부 마진 8*2 + 테두리)을 반영해 두 패널이 창 안에 들어오게 한다.
            let half = (ui.available_width() - 12.0 - 44.0) / 2.0;
            // 목록 영역은 두 패널 모두 길게 고정한다(레이어 10행+버튼+남음 라벨이 들어오는 높이).
            let list_h = 324.0_f32;
            // 상단: Samples와 Environmental layers 테두리 패널(자바 FileSelect/DirectorySelect).
            ui.horizontal(|ui| {
                egui::Frame::group(ui.style()).fill(bg).stroke(border).inner_margin(8.0).show(ui, |ui| {
                    ui.set_width(half);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| { ui.centered_and_justified(|ui| { ui.strong("Samples"); }); });
                        ui.horizontal(|ui| {
                            ui.label("File");
                            let r = ui.text_edit_singleline(&mut self.samples);
                            tip(r, "Please enter the name of a file containing presence locations for one or more species.");
                            if ui.button("Browse").clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_file() { self.samples = p.to_string_lossy().into(); }
                            }
                        });
                        egui::Frame::group(ui.style()).fill(white).stroke(border).inner_margin(4.0).show(ui, |ui| {
                            ui.set_width(half - 18.0);
                            ui.vertical(|ui| {
                                ui.set_min_height(list_h);
                                if let Some(dir) = Path::new(&self.samples).parent() {
                                    if let Ok(entries) = std::fs::read_dir(dir) {
                                        let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path())
                                            .filter(|p| p.extension().map(|x| x == "csv").unwrap_or(false)).collect();
                                        paths.sort();
                                        // 목록은 고정 칸 안에 자르고 휠로 스크롤한다.
                                        let vis_h = list_h - 8.0;
                                        let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(half - 26.0, vis_h));
                                        let row_h = 25.0;
                                        let max_scroll = (paths.len() as f32 * row_h - vis_h).max(0.0);
                                        self.samples_scroll = self.samples_scroll.clamp(0.0, max_scroll);
                                        if ui.rect_contains_pointer(rect) {
                                            let d = ui.input(|i| i.smooth_scroll_delta.y);
                                            if d != 0.0 { self.samples_scroll = (self.samples_scroll + d).clamp(0.0, max_scroll); }
                                        }
                                        let old_clip = ui.clip_rect();
                                        ui.set_clip_rect(rect);
                                        let start = (self.samples_scroll / row_h).floor() as usize;
                                        let vis_rows = (vis_h / row_h).ceil() as usize + 1;
                                        for p in paths.iter().skip(start).take(vis_rows) {
                                            let name = p.file_name().unwrap().to_string_lossy().to_string();
                                            if ui.selectable_label(self.samples == p.to_string_lossy(), name).clicked() {
                                                self.samples = p.to_string_lossy().into();
                                            }
                                        }
                                        ui.set_clip_rect(old_clip);
                                        ui.allocate_rect(rect, egui::Sense::hover());
                                    }
                                }
                            });
                        });
                    });
                });
                ui.add_space(12.0);
                egui::Frame::group(ui.style()).fill(bg).stroke(border).inner_margin(8.0).show(ui, |ui| {
                    ui.set_width(half);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| { ui.centered_and_justified(|ui| { ui.strong("Environmental layers"); }); });
                        ui.horizontal(|ui| {
                            ui.label("Directory/File");
                            let r = ui.text_edit_singleline(&mut self.layers);
                            tip(r, "Environmental variables can be in a directory containing one file per variable, or all together in a .csv file in SWD format.  Please enter a directory name or file name.");
                            if ui.button("Browse").clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_folder() { self.layers = p.to_string_lossy().into(); }
                            }
                        });
                        egui::Frame::group(ui.style()).fill(white).stroke(border).inner_margin(4.0).show(ui, |ui| {
                            ui.set_width(half - 18.0);
                            ui.vertical(|ui| {
                                ui.set_min_height(list_h);
                                if let Ok(entries) = std::fs::read_dir(&self.layers) {
                                    let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path())
                                        .filter(|p| p.extension().map(|x| x == "asc").unwrap_or(false)).collect();
                                    paths.sort();
                                    let names: Vec<String> = paths.iter()
                                        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string()).collect();
                                    if names.len() > 10 {
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Select all").clicked() { self.layer_off.clear(); }
                                            if ui.small_button("Clear").clicked() {
                                                for n in &names { self.layer_off.insert(n.clone()); }
                                            }
                                        });
                                    }
                                    // 목록은 고정 칸 안에 자르고 휠로 스크롤한다.
                                    let vis_h = list_h - 28.0;
                                    let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(half - 26.0, vis_h));
                                    let row_h = 29.0;
                                    let max_scroll = (names.len() as f32 * row_h - vis_h).max(0.0);
                                    self.layer_scroll = self.layer_scroll.clamp(0.0, max_scroll);
                                    if ui.rect_contains_pointer(rect) {
                                        let d = ui.input(|i| i.smooth_scroll_delta.y);
                                        if d != 0.0 { self.layer_scroll = (self.layer_scroll + d).clamp(0.0, max_scroll); }
                                    }
                                    let old_clip = ui.clip_rect();
                                    ui.set_clip_rect(rect);
                                    let start = (self.layer_scroll / row_h).floor() as usize;
                                    let vis_rows = (vis_h / row_h).ceil() as usize + 1;
                                    for (i, name) in names.iter().enumerate().skip(start).take(vis_rows) {
                                        ui.horizontal(|ui| {
                                            // 변수명은 고정 폭 안에 놓고 콤보는 간격 뒤 같은 열에 정렬한다.
                                            // 체크박스 바로 옆에 변수명, 콤보는 행 오른쪽에 정렬한다.
                                            let mut on = !self.layer_off.contains(name);
                                            let resp = ui.checkbox(&mut on, name);
                                            if resp.changed() {
                                                if on { self.layer_off.remove(name); } else { self.layer_off.insert(name.clone()); }
                                            }
                                            // 콤보는 행 오른쪽(스크롤바 직전)에 정렬한다.
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.add_space(16.0);
                                                let mut cat = self.layer_cat.contains(name);
                                                egui::ComboBox::from_id_source(format!("lt{i}"))
                                                    .selected_text(if cat { "Categorical" } else { "Continuous" }.to_string())
                                                    .show_ui(ui, |ui| {
                                                        if ui.selectable_value(&mut cat, false, "Continuous").clicked() {
                                                            self.layer_cat.remove(name);
                                                        }
                                                        if ui.selectable_value(&mut cat, true, "Categorical").clicked() {
                                                            self.layer_cat.insert(name.clone());
                                                        }
                                                    });
                                            });
                                        });
                                    }
                                    // 우측 스크롤바: 손잡이 위치가 스크롤 비율을 보이고 드래그할 수 있다.
                                    let sb_w = 8.0;
                                    let track = egui::Rect::from_min_max(
                                        egui::pos2(rect.max.x - sb_w - 4.0, rect.min.y + 2.0),
                                        egui::pos2(rect.max.x - 4.0, rect.max.y - 2.0));
                                    let track_col = if light { egui::Color32::from_rgb(0xD0, 0xD0, 0xD0) } else { egui::Color32::from_rgb(0x2A, 0x34, 0x4A) };
                                    let handle_col = if light { egui::Color32::from_rgb(0xA0, 0xA0, 0xA0) } else { egui::Color32::from_rgb(0x55, 0x63, 0x7A) };
                                    ui.painter().rect_filled(track, 3.0, track_col);
                                    let total_h = names.len() as f32 * row_h;
                                    let view_frac = (vis_h / total_h).min(1.0);
                                    let handle_h = (track.size().y * view_frac).max(24.0);
                                    let frac = if max_scroll > 0.0 { self.layer_scroll / max_scroll } else { 0.0 };
                                    let handle = egui::Rect::from_min_size(
                                        egui::pos2(track.min.x, track.min.y + frac * (track.size().y - handle_h)),
                                        egui::vec2(sb_w, handle_h));
                                    ui.painter().rect_filled(handle, 3.0, handle_col);
                                    let sb_resp = ui.interact(track, ui.id().with("lsb"), egui::Sense::drag());
                                    if sb_resp.dragged() {
                                        if let Some(p) = sb_resp.interact_pointer_pos() {
                                            let f = ((p.y - track.min.y - handle_h / 2.0) / (track.size().y - handle_h)).clamp(0.0, 1.0);
                                            self.layer_scroll = f * max_scroll;
                                        }
                                    }
                                    ui.set_clip_rect(old_clip);
                                    ui.allocate_rect(rect, egui::Sense::hover());
                                }
                            });
                        });
                    });
                });
            });
            ui.add_space(8.0);
            // 중간: 좌측 특성 체크 열, 우측 우측정렬 옵션 행(자바 WEST checks / EAST 옵션).
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    // 자동 기능일 때는 개별 특성 체크가 잠기고, 풀면 개별 선택이 가능하다.
                    let r = ui.add_enabled(!self.settings.autofeature, egui::Checkbox::new(&mut self.linear, "Linear features"));
                    tip(r, "Allow linear features to be used");
                    let r = ui.add_enabled(!self.settings.autofeature, egui::Checkbox::new(&mut self.quadratic, "Quadratic features"));
                    tip(r, "Allow quadratic features to be used");
                    let r = ui.add_enabled(!self.settings.autofeature, egui::Checkbox::new(&mut self.product, "Product features"));
                    tip(r, "Allow product features to be used");
                    let r = ui.add_enabled(!self.settings.autofeature, egui::Checkbox::new(&mut self.threshold, "Threshold features"));
                    tip(r, "Allow threshold features to be used");
                    let r = ui.add_enabled(!self.settings.autofeature, egui::Checkbox::new(&mut self.hinge, "Hinge features"));
                    tip(r, "Allow hinge features to be used");
                    let r = ui.checkbox(&mut self.settings.autofeature, "Auto features");
                    tip(r, "Automatically select which feature classes to use, based on number of training samples");
                });
                // 우측 옵션 행: 창 오른쪽에서 20px 안쪽에 420px 고정 폭 열로(자바 EAST 옵션).
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.add_space(20.0);
                    ui.allocate_ui_with_layout(egui::vec2(420.0, 0.0),
                        egui::Layout::top_down(egui::Align::RIGHT), |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let r = ui.checkbox(&mut self.settings.responsecurves, "");
                            tip(r, "Create graphs showing how predicted relative probability of occurrence depends on the value of each environmental variable");
                            ui.label("Create response curves");
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let r = ui.checkbox(&mut self.settings.pictures, "");
                            tip(r, "Create a .png image for each output grid");
                            ui.label("Make pictures of predictions");
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let r = ui.checkbox(&mut self.settings.jackknife, "");
                            tip(r, "Measure importance of each environmental variable by training with each environmental variable first omitted, then used in isolation");
                            ui.label("Do jackknife to measure variable importance");
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let r = egui::ComboBox::from_id_source("fmt").selected_text(self.settings.outputformat.clone())
                                .show_ui(ui, |ui| {
                                    for f in ["cloglog", "logistic", "cumulative", "raw"] {
                                        ui.selectable_value(&mut self.settings.outputformat, f.to_string(), f);
                                    }
                                });
                            tip(r.response, "Representation of probabilities used in writing output grids.  See Help for details");
                            ui.label("Output format");
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let r = egui::ComboBox::from_id_source("oft").selected_text(self.settings.outputfiletype.clone())
                                .show_ui(ui, |ui| {
                                    for f in ["asc", "mxe", "grd", "bil"] {
                                        ui.selectable_value(&mut self.settings.outputfiletype, f.to_string(), f);
                                    }
                                });
                            tip(r.response, "File format used for writing output grids");
                            ui.label("Output file type");
                        });
                        // 라벨·입력·버튼을 고정 폭 열로 맞춰 두 행이 같은 줄에 정렬되게 한다.
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([70.0, 22.0], egui::Button::new("Browse")).clicked() {
                                if let Some(p) = rfd::FileDialog::new().pick_folder() { self.out = p.to_string_lossy().into(); }
                            }
                            let r = ui.add_sized([200.0, 22.0], egui::TextEdit::singleline(&mut self.out));
                            tip(r, "Directory where outputs will be written.  This should be different from the environmental layers directory.");
                            ui.add_sized([180.0, 22.0], egui::Label::new(egui::RichText::new("Output directory")));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_sized([70.0, 22.0], egui::Button::new("Browse")).clicked() {
                                // 선택한 폴더를 쉼표로 이어 붙여 여러 시나리오를 한 칸에 모은다.
                                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                    let s = p.to_string_lossy().into_owned();
                                    // Browse는 누적하지 않고 선택한 폴더로 교체한다.
                                    // 쉼표 목록은 직접 입력할 때만 쓴다.
                                    self.projection = s;
                                }
                            }
                            let r = ui.add_sized([200.0, 22.0], egui::TextEdit::singleline(&mut self.projection));
                            tip(r, "Location of an alternate set of environmental variables.  Maxent models will be projected onto these variables.  Can be a .csv file (in SWD format) or a directory containing one file per variable.  Multiple projection files/directories can be separated by commas.");
                            ui.add_sized([180.0, 22.0], egui::Label::new(egui::RichText::new("Projection layers directory/file")));
                        });
                    });
                });
            });
        });

        // 설정 dialog: 자바 Maximum Entropy Parameters의 Basic·Advanced·Experimental 탭.
        if self.show_settings {
            egui::Window::new("Maximum Entropy Parameters").default_width(560.0).default_height(600.0).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    for (i, name) in ["Basic", "Advanced", "Experimental"].iter().enumerate() {
                        if ui.selectable_label(self.tab == i, *name).clicked() { self.tab = i; }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.tab {
                        0 => self.settings_basic(ui),
                        1 => self.settings_advanced(ui),
                        _ => self.settings_experimental(ui),
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    // OK는 설정을 적용하고 maxent.ini에도 저장한다(별도 Save 버튼 없음).
                    if ui.button("OK").clicked() {
                        self.settings = self.pending.clone();
                        self.settings.save("maxent.ini");
                        self.show_settings = false;
                    }
                    if ui.button("Cancel").clicked() { self.show_settings = false; }
                });
            });
        }

        if self.show_help {
            egui::Window::new("Info").show(ctx, |ui| {
                ui.label(version_text());
                ui.label("Port of the original Java MaxEnt 3.4.4.");
                if ui.button("Close").clicked() { self.show_help = false; }
            });
        }

        // 뷰어 창: 자바 density.View. 격자 선택, 이동·축척·재중심 버튼, 클릭 값 표시를
        // 둔다. 격자는 출력 폴더의 .asc/.mxe 중 하나를 고르거나 파일 창으로 집는다.
        if self.show_viewer {
            let mut close = false;
            let mut open_new: Option<String> = None;
            egui::Window::new("View")
                .default_width(820.0)
                .default_height(640.0)
                .show(ctx, |ui| {
                    let mut files: Vec<String> = vec![];
                    if let Ok(rd) = std::fs::read_dir(&self.out) {
                        for e in rd.flatten() {
                            let n = e.file_name().to_string_lossy().to_lowercase();
                            if n.ends_with(".asc") || n.ends_with(".mxe") {
                                files.push(e.path().to_string_lossy().into());
                            }
                        }
                    }
                    files.sort();
                    ui.horizontal(|ui| {
                        ui.label("Grid");
                        let cur = self.viewer.as_ref().map(|v| v.path.clone()).unwrap_or_default();
                        egui::ComboBox::from_id_source("viewer_file")
                            .selected_text(if cur.is_empty() { "Select".to_string() } else { cur })
                            .show_ui(ui, |ui| {
                                for f in &files {
                                    let on = self.viewer.as_ref().map(|v| &v.path == f).unwrap_or(false);
                                    if ui.selectable_label(on, f).clicked() { open_new = Some(f.clone()); }
                                }
                            });
                        if ui.button("Choose file...").clicked() {
                            if let Some(p) = rfd::FileDialog::new().pick_file() {
                                open_new = Some(p.to_string_lossy().into());
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Close").clicked() { close = true; }
                        });
                    });
                    ui.separator();
                    let mut pan = (0.0f64, 0.0f64);
                    let mut zoomf = 0.0f64;
                    let mut recenter = false;
                    ui.horizontal(|ui| {
                        if ui.button("←").clicked() { pan.0 = -0.1; }
                        if ui.button("→").clicked() { pan.0 = 0.1; }
                        if ui.button("↑").clicked() { pan.1 = -0.1; }
                        if ui.button("↓").clicked() { pan.1 = 0.1; }
                        if ui.button("Zoom in").clicked() { zoomf = 2.0; }
                        if ui.button("Zoom out").clicked() { zoomf = 0.5; }
                        if ui.button("Recenter").clicked() { recenter = true; }
                    });
                    ui.separator();
                    if let Some(v) = self.viewer.as_mut() {
                        if pan.0 != 0.0 { v.zoom.right(pan.0); }
                        if pan.1 != 0.0 { v.zoom.down(pan.1); }
                        if zoomf != 0.0 { v.zoom.adjust_zoom(zoomf); }
                        if recenter { v.zoom.recenter(); }
                        let avail = ui.available_size();
                        let w = avail.x as f64;
                        let h = avail.y as f64;
                        let (scale, startrow, startcol) = v.zoom.view(w, h);
                        let rows_vis = (h / scale).ceil() as usize + 1;
                        let cols_vis = (w / scale).ceil() as usize + 1;
                        let mut pixels = vec![egui::Color32::BLACK; rows_vis * cols_vis];
                        for r in 0..rows_vis {
                            let gr = v.zoom.gridrow(r as i64, scale, startrow);
                            if gr < 0 || gr >= v.grid.rows as i64 { continue; }
                            for c in 0..cols_vis {
                                let gc = v.zoom.gridcol(c as i64, scale, startcol);
                                if gc < 0 || gc >= v.grid.cols as i64 { continue; }
                                if !v.grid.has_data(gr as usize, gc as usize) { continue; }
                                let val = v.grid.values[gr as usize * v.grid.cols + gc as usize];
                                let (rr, gg, bb) = maxent_core::viewer::grid_zoom_color(val, v.min, v.max);
                                pixels[r * cols_vis + c] = egui::Color32::from_rgb(rr, gg, bb);
                            }
                        }
                        let image = egui::ColorImage {
                            size: [cols_vis, rows_vis], pixels };
                        let tex = ctx.load_texture("viewer_grid", image, egui::TextureOptions::NEAREST);
                        let resp = ui.add(egui::Image::from_texture(&tex)
                            .fit_to_exact_size(egui::vec2(w as f32, h as f32)));
                        // 클릭한 화면 점을 격자 행·열로 바꿔 값을 표시한다(자바 View).
                        if resp.clicked() {
                            if let Some(p) = resp.interact_pointer_pos() {
                                let rel = p - resp.rect.min;
                                let gr = v.zoom.gridrow(rel.y as i64, scale, startrow);
                                let gc = v.zoom.gridcol(rel.x as i64, scale, startcol);
                                if gr >= 0 && gr < v.grid.rows as i64
                                    && gc >= 0 && gc < v.grid.cols as i64
                                    && v.grid.has_data(gr as usize, gc as usize) {
                                    let val = v.grid.values[gr as usize * v.grid.cols + gc as usize];
                                    v.click = format!("Row {} Col {} = {:.6}", gr, gc, val);
                                    // 자바 Explain: 형제 .lambdas·sampleAverages가 있으면
                                    // 클릭 점의 변수별 기여도와 logit을 함께 찍는다.
                                    if let Some(contrib) = v.contrib.as_mut() {
                                        contrib.ensure_predictors();
                                        let mut vals = Vec::new();
                                        let mut has = Vec::new();
                                        for pg in contrib.predictors.iter() {
                                            match pg {
                                                Some(g) if (gr as usize) < g.rows
                                                    && (gc as usize) < g.cols
                                                    && g.has_data(gr as usize, gc as usize) => {
                                                    vals.push(g.at(gr as usize, gc as usize));
                                                    has.push(true);
                                                }
                                                _ => { vals.push(f64::NAN); has.push(false); }
                                            }
                                        }
                                        let (logit, contribs) = maxent_core::explain::explain_cell(
                                            &contrib.lambdas, &contrib.names, &contrib.means,
                                            &vals, &has);
                                        let mut cl = String::new();
                                        for (i, n) in contrib.names.iter().enumerate() {
                                            cl.push_str(&format!("{}={}  ", n, contribs[i]));
                                        }
                                        v.click.push_str(&format!("\nlogit {} contributions: {}", logit, cl));
                                    }
                                } else {
                                    v.click = format!("Row {} Col {} = no data", gr, gc);
                                }
                            }
                        }
                        ui.label(&v.click);
                    } else {
                        ui.label("Choose a grid file.");
                    }
                });
            if close { self.show_viewer = false; }
            if let Some(p) = open_new { self.viewer = Viewer::open(&p, &self.layers); }
        }

        // 출력 파일이 이미 있을 때 여는 확인 dialog: 지우고 다시/덮어쓰기/취소.
        if self.ask_prompt {
            let sp = self.prepared.as_ref().map(|p| p.species.clone()).unwrap_or_default();
            egui::Window::new("Output files exist")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    // 본문은 한 줄에 두 문장이 읽히도록 폭을 고정하고, 버튼 세 개는 한 줄에 모은다.
                    ui.set_width(430.0);
                    ui.label(format!("The output folder already contains output files for {}.", sp));
                    ui.label("Choose whether to delete and rerun, overwrite, or cancel the analysis.");
                    ui.horizontal(|ui| {
                        // 버튼 여백을 넓혀 세 버튼 모두 크기를 키운다.
                        ui.spacing_mut().button_padding = egui::vec2(16.0, 8.0);
                        if ui.button("Delete and rerun").clicked() {
                            self.ask_prompt = false;
                            if let Some(p) = self.prepared.take() { self.start_run(p, true); }
                        }
                        if ui.button("Overwrite").clicked() {
                            self.ask_prompt = false;
                            if let Some(p) = self.prepared.take() { self.start_run(p, false); }
                        }
                        if ui.button("Cancel").clicked() {
                            self.ask_prompt = false;
                            self.prepared = None;
                            self.status = "Analysis cancelled".into();
                        }
                    });
                });
        }

        // 투영 폴더 선택 dialog: 루트 아래 리프 폴더를 체크로 고른다.
        if self.ask_proj {
            let mut ok = false;
            let mut cancel = false;
            egui::Window::new("Projection folders")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    // 긴 경로가 여러 줄로 접히지 않도록 폭과 높이를 넉넉히 잡는다.
                    // 스크롤 영역을 폭이 고정된 사각형에 넣어 스크롤바를 오른쪽 끝에 붙인다.
                    ui.set_width(760.0);
                    ui.label("Choose the projection folders to run. The subfolders of the selected roots are listed.");
                    ui.allocate_ui(egui::vec2(736.0, 430.0), |ui| {
                        // 자동 축소를 끄야 스크롤 영역이 할당된 폭을 채우고 스크롤바가
                        // 오른쪽 끝에 온다.
                        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                            for i in 0..self.proj_choices.len() {
                                let label = self.proj_choices[i].0.clone();
                                ui.checkbox(&mut self.proj_choices[i].2, label);
                            }
                        });
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().button_padding = egui::vec2(16.0, 8.0);
                        if ui.button("OK").clicked() { ok = true; }
                        if ui.button("Cancel").clicked() { cancel = true; }
                    });
                });
            if ok {
                self.ask_proj = false;
                let sel: Vec<(String, String)> = self.proj_choices.iter()
                    .filter(|(_, _, c)| *c)
                    .map(|(p, r, _)| (p.clone(), r.clone()))
                    .collect();
                if let Some(mut p) = self.prepared.take() { p.proj_sel = sel; self.proceed(p); }
            } else if cancel {
                self.ask_proj = false;
                self.prepared = None;
                self.status = "Analysis cancelled".into();
            }
        }

        // 매니페스트 불일치 확인 dialog: 재투영/건너뛰기/취소.
        // 재투영은 어긴 폴더만 다시 돌리고, 모델만 바뀌었으면 전체를 다시 돌린다.
        if let Some(mm) = self.ask_manifest.clone() {
            let mut act = 0;
            egui::Window::new("Projection consistency")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.set_width(460.0);
                    ui.label("The output manifest does not match the current files.");
                    if mm.model_changed {
                        ui.label("The trained model has changed since the last run.");
                    }
                    if !mm.folders.is_empty() {
                        ui.label(format!("Folders to reproject: {}", mm.folders.join(", ")));
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().button_padding = egui::vec2(16.0, 8.0);
                        if ui.button("Reproject").clicked() { act = 1; }
                        if ui.button("Skip").clicked() { act = 2; }
                        if ui.button("Cancel").clicked() { act = 3; }
                    });
                });
            if act != 0 {
                self.ask_manifest = None;
                if let Some(mut p) = self.prepared.take() {
                    match act {
                        1 => {
                            // 어긴 폴더만 남긴다. 폴더 목록이 비어 있으면(모델만 바뀜) 전체다.
                            let re: Vec<String> = if mm.folders.is_empty() {
                                p.proj_sel.iter().map(|(_, r)| r.clone()).collect()
                            } else {
                                mm.folders.clone()
                            };
                            p.proj_sel.retain(|(_, r)| re.contains(r));
                            self.start_run(p, false);
                        }
                        2 => { self.start_run(p, false); }
                        _ => { self.status = "Analysis cancelled".into(); }
                    }
                }
            }
        }

        // 실행 스레드가 끝났으면 상태를 갱신하고 다시 그린다.
        if self.running {
            if self.done.load(Ordering::Relaxed) {
                self.running = false;
                self.ended = true;
                // 각 워커의 막대를 끝난 반복의 100%로 맞춘다.
                let max = self.settings.maximumiterations.max(1);
                let slots = self.slots.lock().unwrap().clone();
                for s in slots.iter() {
                    let sv = s.load(Ordering::Relaxed);
                    // 반복 번호와 단계는 그대로 두고 회차만 최대 반복 수로 맞춘다.
                    let base = sv / 1_000_000_000 * 1_000_000_000 + (sv / 1_000_000) % 1000 * 1_000_000;
                    s.store(base + max, Ordering::Relaxed);
                }
                self.status = self.err.lock().unwrap().clone().unwrap_or_else(|| "Done".into());
            } else if !self.cancel.load(Ordering::Relaxed) {
                ctx.request_repaint();
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    // egui 기본 글꼴은 한글 글리프가 없으므로 시스템 한글 글꼴을 로드한다.
    let mut fonts = egui::FontDefinitions::default();
    let mut loaded = false;
    for path in [r"C:\Windows\Fonts\malgun.ttf", r"C:\Windows\Fonts\malgunbd.ttf"] {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert("korean".to_owned(), egui::FontData::from_owned(data));
            loaded = true;
            break;
        }
    }
    if loaded {
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            fam.insert(0, "korean".to_owned());
        }
        if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            fam.insert(0, "korean".to_owned());
        }
    }
    // 창·작업표시줄 아이콘은 exe 리소스와 별개로 뷰포트에 원시 RGBA를 넘긴다.
    const ICON_RGBA: &[u8] = include_bytes!("../../../assets/icon.rgba");
    let icon = egui::IconData { rgba: ICON_RGBA.to_vec(), width: 256, height: 256 };
    let opts = eframe::NativeOptions { viewport: egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 800.0])
        .with_resizable(false)
        .with_icon(icon), ..Default::default() };
    eframe::run_native(&version_text(), opts, Box::new(move |cc| {
        cc.egui_ctx.set_fonts(fonts);
        let mut app = App::new();
        // 저장해 둔 maxent.ini가 있으면 시작 설정으로 불러온다.
        app.settings.load("maxent.ini");
        app.pending = app.settings.clone();
        Box::new(app)
    }))
}

/// presets 폴더의 .ini 이름(확장자 제외)을 정렬해 돌려준다.
fn list_presets() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir("presets").map(|rd| rd.filter_map(|e| e.ok())
        .map(|e| e.path()).filter(|p| p.extension().map(|x| x == "ini").unwrap_or(false))
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// 윈도우의 AppsUseLightMode 레지스트리를 읽어 밝음(1)인지 다크(0)인지 판정한다.
fn system_light() -> bool {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new("reg");
    cmd.args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "/v", "AppsUseLightMode"]);
    // 자식 콘솔 창이 깜빡이지 않게 숨긴다.
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd.output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("0x1"))
        .unwrap_or(true)
}

/// 테마를 egui에 적용한다. 밝음은 자바 Swing 회색 팔레트, 다크는 OLED 팔레트를 쓴다.
fn apply_theme(ctx: &egui::Context, light: bool) {
    let mut v = if light { egui::Visuals::light() } else { egui::Visuals::dark() };
    if light {
        let bg = egui::Color32::from_rgb(0xF0, 0xF0, 0xF0);
        let white = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
        let border = egui::Color32::from_rgb(0xA0, 0xA0, 0xA0);
        let btn = egui::Color32::from_rgb(0xE8, 0xE8, 0xE8);
        let btn_hover = egui::Color32::from_rgb(0xD8, 0xD8, 0xD8);
        let sel = egui::Color32::from_rgb(0x31, 0x6A, 0xC5);
        v.panel_fill = bg;
        v.window_fill = bg;
        v.faint_bg_color = bg;
        v.extreme_bg_color = white;
        v.hyperlink_color = sel;
        v.selection.bg_fill = sel;
        // 선택 행의 글자색이 선택 테두리를 따르므로 파란 배경 위에 보이는 흰색으로 둔다.
        v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0xFF, 0xFF, 0xFF));
        // 밝은 배경에서 모든 상태의 글자가 선명하도록 전경색을 명시한다.
        v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x20, 0x20, 0x20));
        v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x20, 0x20, 0x20));
        v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::BLACK);
        // strong 제목은 활성 전경색을 쓰므로 밝은 배경에 보이는 어두운 색으로 둔다.
        // 선택 행 글자는 선택 테두리(흰색)를 따로 쓴다.
        v.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x20, 0x20, 0x20));
        v.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x20, 0x20, 0x20));
        v.widgets.noninteractive.bg_fill = bg;
        v.widgets.noninteractive.weak_bg_fill = bg;
        v.widgets.inactive.bg_fill = btn;
        v.widgets.inactive.weak_bg_fill = btn;
        v.widgets.hovered.bg_fill = btn_hover;
        v.widgets.hovered.weak_bg_fill = btn_hover;
        v.widgets.active.bg_fill = sel;
        v.widgets.open.bg_fill = btn_hover;
        let stroke = egui::Stroke::new(1.0_f32, border);
        v.widgets.inactive.bg_stroke = stroke;
        v.widgets.hovered.bg_stroke = stroke;
        v.widgets.active.bg_stroke = stroke;
    } else {
        let bg = egui::Color32::from_rgb(0x0F, 0x17, 0x2A);
        let card = egui::Color32::from_rgb(0x1B, 0x23, 0x36);
        let primary = egui::Color32::from_rgb(0x1E, 0x29, 0x3B);
        let secondary = egui::Color32::from_rgb(0x33, 0x41, 0x55);
        let accent = egui::Color32::from_rgb(0x22, 0xC5, 0x5E);
        v.panel_fill = bg;
        v.window_fill = bg;
        v.faint_bg_color = card;
        v.extreme_bg_color = bg;
        v.hyperlink_color = accent;
        v.selection.bg_fill = secondary;
        v.selection.stroke.color = accent;
        v.widgets.noninteractive.bg_fill = primary;
        v.widgets.noninteractive.weak_bg_fill = card;
        v.widgets.inactive.bg_fill = primary;
        v.widgets.inactive.weak_bg_fill = card;
        v.widgets.hovered.bg_fill = secondary;
        v.widgets.hovered.weak_bg_fill = card;
        v.widgets.active.bg_fill = accent;
        v.widgets.open.bg_fill = secondary;
        let dstroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0x47, 0x55, 0x69));
        v.widgets.inactive.bg_stroke = dstroke;
        v.widgets.hovered.bg_stroke = dstroke;
        v.widgets.active.bg_stroke = dstroke;
    }
    ctx.set_visuals(v);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.window_margin = egui::Margin::same(10.0);
    ctx.set_style(style);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 루트를 리프 폴더로 넓히는 규칙을 실제 데이터 폴더로 확인한다.
    #[test]
    fn expand_projection_mirrors() {
        let root = "D:\\Py_code\\TEST\\REA_ArcMAP\\02.ASCII_DATA\\GCM-Future\\ACCESS-CM2\\SSP126";
        let v = expand_projection(root);
        assert_eq!(v.len(), 4);
        // 상대 경로는 선택한 폴더 이름(SSP126)부터 시작한다.
        assert!(v.iter().all(|(_, r)| r.starts_with("SSP126/")));
        let single = expand_projection(&v[0].0);
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].1, "2021-2040");
    }
}
