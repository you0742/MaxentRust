//! 자바 Params/Parameters/Parameter/ParamsPre/Params와 GetIniValueParser, Utils 정적부를
//! 그대로 옮긴 파라미터·설정 체계. parameters.csv를 내장해 자바와 같은 정의·기본값·검증을 쓴다.

use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

/// 자바 Parameter.Level.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level { Special, Core, Basic, Advanced, Experimental, Hidden, Startup }

/// 자바 Parameter.Type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PType { Boolean, Integer, Double, File, FileDirectory, Directory, Str, Hidden }

/// 자바 Parameter.value의 자료형.
#[derive(Clone, Debug, PartialEq)]
pub enum PVal { Bool(bool), Int(i64), Doub(f64), Str(String) }

impl PVal {
    /// 자바 toString과 같은 표기.
    pub fn to_display(&self) -> String {
        match self {
            PVal::Bool(b) => b.to_string(),
            PVal::Int(i) => i.to_string(),
            PVal::Doub(d) => {
                // 자바 Double.toString: 정수값도 소수부를 붙이고 특수값은 영어 표기로 둔다.
                if d.is_nan() { "NaN".to_string() }
                else if d.is_infinite() { if *d > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() } }
                else {
                    let s = format!("{}", d);
                    if s.contains('.') || s.contains('e') || s.contains('E') { s } else { format!("{}.0", s) }
                }
            }
            PVal::Str(s) => s.clone(),
        }
    }
}

/// 자바 Parameter.
#[derive(Clone, Debug)]
pub struct Parameter {
    pub name: String,
    pub displaytext: String,
    pub abbreviations: String,
    pub tooltip: String,
    pub filetype: Option<String>,
    pub level: Level,
    pub ptype: PType,
    pub value: Option<PVal>,
    pub default: PVal,
    pub allowed: Vec<String>,
    pub minint: i64,
    pub maxint: i64,
}

fn level_of(s: &str) -> Level {
    match s.to_uppercase().as_str() {
        "SPECIAL" => Level::Special,
        "CORE" => Level::Core,
        "BASIC" => Level::Basic,
        "ADVANCED" => Level::Advanced,
        "EXPERIMENTAL" => Level::Experimental,
        "HIDDEN" => Level::Hidden,
        "STARTUP" => Level::Startup,
        _ => Level::Hidden,
    }
}

fn type_of(values: &str) -> PType {
    let head = values.split('/').next().unwrap_or("").to_uppercase();
    match head.as_str() {
        "BOOLEAN" => PType::Boolean,
        "INTEGER" => PType::Integer,
        "DOUBLE" => PType::Double,
        "FILEDIRECTORY" => PType::FileDirectory,
        "DIRECTORY" => PType::Directory,
        "FILE" => PType::File,
        "STRING" => PType::Str,
        _ => PType::Hidden,
    }
}

impl Parameter {
    /// 자바 Parameter 생성자와 같은 파싱. values는 "타입" 또는 "타입/추가" 형식.
    pub fn new(s: &str, abbreviations: &str, display: &str, values: &str, deflt: &str,
        level: &str, tooltip: &str) -> Parameter {
        let name = s.to_lowercase();
        let level = level_of(level);
        let ptype = type_of(values);
        let mut value: Option<PVal> = None;
        let default;
        let mut allowed: Vec<String> = vec![];
        let mut filetype: Option<String> = None;
        let mut minint = 0i64;
        let mut maxint = 1000000i64;
        let parts: Vec<&str> = values.split('/').collect();
        if ptype == PType::Boolean {
            default = PVal::Bool(deflt.eq_ignore_ascii_case("true"));
        } else if ptype == PType::Integer {
            default = PVal::Int(deflt.parse().unwrap_or(0));
            if parts.len() > 1 { minint = parts[1].parse().unwrap_or(0); }
            if parts.len() > 2 { maxint = parts[2].parse().unwrap_or(1000000); }
        } else if ptype == PType::Double {
            default = PVal::Doub(deflt.parse().unwrap_or(0.0));
        } else {
            default = PVal::Str(deflt.to_lowercase());
        }
        if values.to_lowercase().starts_with("file/") { filetype = Some(parts[1].to_string()); }
        if values.to_lowercase().starts_with("string/") {
            for i in 1..parts.len() { allowed.push(parts[i].to_string()); }
        }
        let _ = &mut value;
        Parameter { name, displaytext: display.to_string(), abbreviations: abbreviations.to_string(),
            tooltip: tooltip.to_string(), filetype, level, ptype, value, default, allowed, minint, maxint }
    }

    /// 자바 getValue: 값이 없으면 기본값.
    pub fn get_value(&self) -> &PVal { self.value.as_ref().unwrap_or(&self.default) }
    pub fn changed(&self) -> bool { self.get_value() != &self.default }
    pub fn is_boolean(&self) -> bool { self.ptype == PType::Boolean }
    pub fn is_integer(&self) -> bool { self.ptype == PType::Integer }
    pub fn is_double(&self) -> bool { self.ptype == PType::Double }
    pub fn is_string(&self) -> bool { matches!(self.ptype, PType::Str | PType::File | PType::Directory | PType::FileDirectory) }
    pub fn is_selection(&self) -> bool { !self.allowed.is_empty() }
    pub fn is_hidden(&self) -> bool { self.level == Level::Hidden }
    pub fn is_toggle(&self) -> bool { self.name.starts_with("toggle") }

    /// 자바 isAllowedValue: 대소문자 무시.
    pub fn is_allowed_value(&self, s: &str) -> bool {
        self.allowed.iter().any(|a| a.to_lowercase() == s.to_lowercase())
    }

    /// 자바 setValue: 잘못된 입력은 IllegalArgumentException(여기선 Err)을 낸다.
    pub fn set_value(&mut self, s: &str) -> Result<(), ()> {
        if self.is_boolean() {
            if s.eq_ignore_ascii_case("true") { self.value = Some(PVal::Bool(true)); }
            else if s.eq_ignore_ascii_case("false") { self.value = Some(PVal::Bool(false)); }
            else { return Err(()); }
        } else if self.is_integer() {
            self.value = Some(PVal::Int(s.parse().map_err(|_| ())?));
        } else if self.is_double() {
            self.value = Some(PVal::Doub(s.parse().map_err(|_| ())?));
        } else if self.is_selection() {
            if !self.is_allowed_value(s) { return Err(()); }
            self.value = Some(PVal::Str(s.to_lowercase()));
        } else {
            self.value = Some(PVal::Str(s.to_string()));
        }
        Ok(())
    }
}

/// 자바 Parameters: 순서 목록, 이름·약어·선택 맵, 초기화 오류.
#[derive(Debug, Default)]
pub struct Parameters {
    pub ordered: Vec<Parameter>,
    map: HashMap<String, usize>,
    flags: HashMap<String, usize>,
    selections: HashMap<String, usize>,
    pub args: Vec<String>,
    pub init_error: Option<String>,
}

impl Parameters {
    /// 자바 addParam: 중복은 경고 문구를 출력하고 그대로 등록한다.
    pub fn add_param(&mut self, p: Parameter) {
        let key = p.name.to_lowercase();
        if self.map.contains_key(&key) { println!("Warning: duplicate parameter {}", key); }
        let idx = self.ordered.len();
        self.map.insert(key.clone(), idx);
        self.ordered.push(p);
        let a = self.ordered[idx].abbreviations.clone();
        for ch in a.chars() {
            if ch == '!' { continue; }
            if self.flags.contains_key(&ch.to_string()) { println!("Warning: duplicate flag {}", ch); }
            self.flags.insert(ch.to_string(), idx);
        }
        let allowed = self.ordered[idx].allowed.clone();
        for s in allowed {
            let low = s.to_lowercase();
            if self.map.contains_key(&low) || self.selections.contains_key(&low) { println!("Warning: duplicate flag {}", low); }
            self.selections.insert(low, idx);
        }
    }

    pub fn get_parameter(&self, p: &str) -> Option<&Parameter> { self.map.get(&p.to_lowercase()).map(|i| &self.ordered[*i]) }
    pub fn get_parameter_mut(&mut self, p: &str) -> Option<&mut Parameter> { let i = *self.map.get(&p.to_lowercase())?; self.ordered.get_mut(i) }
    pub fn all_params(&self) -> &Vec<Parameter> { &self.ordered }

    pub fn get_string(&self, p: &str) -> Option<String> {
        match self.get_parameter(p)?.get_value() { PVal::Str(s) => Some(s.clone()), other => Some(other.to_display()) }
    }
    pub fn get_boolean(&self, p: &str) -> Option<bool> {
        match self.get_parameter(p)?.get_value() { PVal::Bool(b) => Some(*b), other => Some(other.to_display() == "true") }
    }
    pub fn get_int(&self, p: &str) -> Option<i64> {
        match self.get_parameter(p)?.get_value() { PVal::Int(i) => Some(*i), other => other.to_display().parse().ok() }
    }
    pub fn get_double(&self, p: &str) -> Option<f64> {
        match self.get_parameter(p)?.get_value() { PVal::Doub(d) => Some(*d), other => other.to_display().parse().ok() }
    }
    pub fn changed(&self, p: &str) -> bool { self.get_parameter(p).map(|p| p.changed()).unwrap_or(false) }
    pub fn is_param(&self, p: &str) -> bool { self.map.contains_key(&p.to_lowercase()) }
    pub fn is_boolean_param(&self, p: &str) -> bool { self.get_parameter(p).map(|p| p.is_boolean()).unwrap_or(false) }

    pub fn set_value(&mut self, p: &str, s: &str) -> Result<(), ()> {
        match self.get_parameter_mut(p) { Some(p) => p.set_value(s), None => Err(()) }
    }

    /// 자바 getParamKey/getParamVal.
    pub fn get_param_key(s: &str) -> String { s.split('=').next().unwrap_or("").to_lowercase() }
    pub fn get_param_val(s: &str) -> Option<String> {
        s.find('=').map(|eq| s[eq + 1..].to_string())
    }

    /// 자바 parseParam: 불리언은 값 없으면 켜고, no/dont 접두는 끄고, 선택 키는 해당 파라미터에 대입.
    pub fn parse_param(&mut self, p: &str) -> bool {
        let key = Self::get_param_key(p);
        let value = Self::get_param_val(p);
        if self.is_boolean_param(&key) && value.is_none() {
            self.set_value(&key, "true").ok();
        } else if key.starts_with("no") && self.is_boolean_param(&key[2..]) && value.is_none() {
            self.set_value(&key[2..], "false").ok();
        } else if key.starts_with("dont") && self.is_boolean_param(&key[4..]) && value.is_none() {
            self.set_value(&key[4..], "false").ok();
        } else if self.is_param(&key) && value.is_some() {
            if self.set_value(&key, &value.unwrap()).is_err() { return false; }
        } else if let Some(&idx) = self.selections.get(&key) {
            let name = self.ordered[idx].name.clone();
            self.set_value(&name, &key).ok();
        } else {
            return false;
        }
        true
    }

    pub fn add_initialization_error(&mut self, key: &str) {
        match &self.init_error {
            None => self.init_error = Some(key.to_string()),
            Some(e) => self.init_error = Some(format!("{}, {}", e, key)),
        }
    }

    /// 자바 readFromArgs: "-x" 한 글자 약어는 불리면 토글, 그 외는 다음 인수를 값으로 쓴다.
    pub fn read_from_args(&mut self, args: &[String]) -> Option<String> {
        self.args = args.to_vec();
        let mut i = 0;
        while i < args.len() {
            let arg = &args[i];
            if arg.starts_with('-') {
                if arg.chars().count() != 2 { self.add_initialization_error(arg); i += 1; continue; }
                let flag = arg[1..].to_string();
                if let Some(idx) = self.flags.get(&flag).copied() {
                    let name = self.ordered[idx].name.clone();
                    if self.ordered[idx].is_boolean() {
                        let cur = self.get_boolean(&name).unwrap_or(false);
                        let arg = if cur { format!("no{}", name) } else { name.clone() };
                        if !self.parse_param(&arg) { self.add_initialization_error(&arg); }
                    } else {
                        if i == args.len() - 1 || !self.parse_param(&format!("{}={}", name, args[i + 1])) {
                            self.add_initialization_error(arg);
                            i += 1;
                        }
                        i += 1;
                    }
                } else {
                    self.add_initialization_error(arg);
                }
            } else {
                if !self.parse_param(arg) { self.add_initialization_error(arg); }
            }
            i += 1;
        }
        self.init_error.clone()
    }

    /// 자바 Parameters.commandLine: 전달된 그대로의 명령행.
    pub fn command_line(&self) -> String {
        let mut result = String::new();
        for s in &self.args { result.push(' '); result.push_str(s); }
        result
    }
}

/// 쉼표로 구분하고 큰따옴표를 처리하는 자바 Csv 간략판.
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = vec![];
    let mut row: Vec<String> = vec![];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                if quoted {
                    if chars.peek() == Some(&'"') { field.push('"'); chars.next(); }
                    else { quoted = false; }
                } else { quoted = true; }
            }
            ',' if !quoted => { row.push(std::mem::take(&mut field)); }
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\r' => {}
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() { row.push(field); rows.push(row); }
    rows
}

/// 자바 ParamsPre: parameters.csv 초기화와 maxent 전용 동작.
#[derive(Debug, Default)]
pub struct ParamsPre {
    pub params: Parameters,
    pub species: Vec<String>,
    pub layers: Vec<String>,
    pub layer_types: Vec<String>,
    pub unused_layers: Vec<String>,
    pub toggle_type: Vec<String>,
    pub toggle_selected_samples: Vec<String>,
    pub toggle_selected_layers: Vec<String>,
    pub beta_map: HashMap<String, String>,
}

pub const PARAMETERS_CSV: &str = include_str!("../data/parameters.csv");

impl ParamsPre {
    /// 자바 ParamsPre.init: parameters.csv를 읽어 모든 파라미터를 등록한다.
    pub fn new() -> ParamsPre {
        let mut pp = ParamsPre::default();
        let rows = csv_rows(PARAMETERS_CSV);
        let header: Vec<String> = rows[0].iter().cloned().collect();
        let col = |row: &Vec<String>, name: &str| -> String {
            header.iter().position(|h| h == name).map(|i| row.get(i).cloned().unwrap_or_default()).unwrap_or_default()
        };
        for row in rows.iter().skip(1) {
            if row.is_empty() { continue; }
            let p = Parameter::new(&col(row, "Parameter"), &col(row, "Abbreviations"), &col(row, "Display text"),
                &col(row, "Values"), &col(row, "Default"), &col(row, "Level"), &col(row, "Tooltip"));
            pp.params.add_param(p);
        }
        pp
    }

    /// 자바 ParamsPre.parseParam: 특수 키를 먼저 처리하고 나머지는 부모에 넘긴다.
    pub fn parse_param(&mut self, param: &str) -> bool {
        let key = Parameters::get_param_key(param);
        let value = Parameters::get_param_val(param);
        if key == "togglelayertype" { if let Some(v) = value { self.toggle_type.push(v); } true }
        else if key == "togglespeciesselected" { if let Some(v) = value { self.toggle_selected_samples.push(v); } true }
        else if key == "togglelayerselected" { if let Some(v) = value { self.toggle_selected_layers.push(v); } true }
        else if key == "setfeaturebeta" {
            match value { Some(v) => { let f: Vec<&str> = v.split(':').collect();
                if f.len() < 2 { false } else { self.beta_map.insert(f[0].to_string(), f[1].to_string()); true } }
                None => false }
        }
        else if key == "redoifexists" { self.params.parse_param("noaskoverwrite") }
        else { self.params.parse_param(param) }
    }

    /// 자바 ParamsPre.readFromArgs: 약어 파싱 뒤 편파·사전분포·재평균타입 부작용과 printversion을 처리한다.
    pub fn read_from_args(&mut self, args: &[String]) -> Option<String> {
        self.params.read_from_args(args);
        if self.params.get_boolean("printversion").unwrap_or(false) {
            println!("MaxEnt version {}", crate::params::utils::version());
            std::process::exit(0);
        }
        // 자바 Layer 상수: F_BIAS_OUT=3, DEBIAS_AVG=7.
        if self.params.changed("factorbiasout") {
            let v = self.params.get_string("factorbiasout").unwrap_or_default();
            self.params.set_value("biasfile", &v).ok();
            self.params.set_value("biastype", "3").ok();
        }
        if self.params.changed("priordistribution") {
            let v = self.params.get_string("priordistribution").unwrap_or_default();
            self.params.set_value("biasfile", &v).ok();
            self.params.set_value("biastype", "3").ok();
            self.params.set_value("biasisbayesianprior", "true").ok();
        }
        if self.params.changed("debiasaverages") {
            let v = self.params.get_string("debiasaverages").unwrap_or_default();
            self.params.set_value("biasfile", &v).ok();
            self.params.set_value("biastype", "7").ok();
        }
        let mut to_return = None;
        if self.params.init_error.is_some() {
            let err = self.params.init_error.clone().unwrap();
            // 자바는 오류 팝업 전에 Utils.visible을 파라미터에서 다시 읽는다.
            utils::set_visible(self.params.get_boolean("visible").unwrap_or(true));
            utils::popup_error(&format!("Initialization flags not understood: {}", err), None);
            to_return = Some(err);
            self.params.init_error = None;
        }
        to_return
    }

    /// 자바 getSelectedBits: 토글 접두로 선택을 뒤집고, verbose이면 효과 없으면 경고한다.
    pub fn get_selected_bits(&mut self, names: &[String], toggle: &[String], verbose: bool) -> Vec<bool> {
        let mut choose = vec![true; names.len()];
        let prefixes = self.params.get_boolean("prefixes").unwrap_or(true);
        for prefix in toggle {
            let mut had_effect = false;
            for j in 0..names.len() {
                if names[j] == *prefix || (prefixes && names[j].starts_with(prefix.as_str())) {
                    choose[j] = !choose[j];
                    had_effect = true;
                }
            }
            if !had_effect && verbose { utils::warn2(&format!("Warning: toggle \"{}\" had no effect", prefix), "toggleNoEffect"); }
        }
        choose
    }

    /// 자바 getSelected: 선택된(또는 제외된) 이름을 정렬해 돌려준다. 자바는 selected를 verbose 인수로 넘긴다.
    pub fn get_selected(&mut self, names: &[String], toggle: &[String], selected: bool) -> Vec<String> {
        let choose = self.get_selected_bits(names, toggle, selected);
        let mut a: Vec<String> = vec![];
        for i in 0..names.len() { if choose[i] == selected { a.push(names[i].clone()); } }
        a.sort();
        a
    }

    /// 자바 setSelections: 레이어·종 목록을 토글로 좁힌다.
    pub fn set_selections(&mut self, layers_dir: &str, samples_file: &str) {
        // 자바 DirectorySelect.getFiles: 레이어 인수가 파일이면 CSV 헤더를, 디렉터리면 확장자를 뗀 이름을 정렬해 쓴다.
        let tmplayers: Vec<String> = if layers_dir.is_empty() {
            crate::samples::feature_names(samples_file)
        } else if Path::new(layers_dir).is_file() {
            crate::samples::feature_names(layers_dir)
        } else {
            let mut base: Vec<String> = crate::params::utils::grid_file_names(layers_dir).into_iter()
                .map(|p| {
                    let name = Path::new(&p).file_name().unwrap().to_string_lossy().to_string();
                    crate::params::utils::file_to_layer(&name)
                }).collect();
            base.sort();
            base
        };
        self.layers = self.get_selected(&tmplayers, &self.toggle_selected_layers.clone(), true);
        self.unused_layers = self.get_selected(&tmplayers, &self.toggle_selected_layers.clone(), false);
        let mut types = vec![];
        for _ in &self.layers { types.push("Continuous".to_string()); }
        // 토글로 바꾼 것만 Categorical. 자바는 verbose=true로 부른다.
        let bits = self.get_selected_bits(&self.layers.clone(), &self.toggle_type.clone(), true);
        for i in 0..bits.len() { if !bits[i] { types[i] = "Categorical".to_string(); } }
        self.layer_types = types;
        let tmpspecies = crate::samples::species_names(samples_file);
        self.species = self.get_selected(&tmpspecies, &self.toggle_selected_samples.clone(), true);
    }

    /// 자바 ParamsPre.commandLine(species): 반복 페이지의 명령행 문구.
    pub fn command_line(&self, species: Option<&str>) -> String {
        let mut result = String::from("java density.MaxEnt nowarnings noprefixes");
        if let Some(sp) = species { result.push_str(&format!(" -E \"\" -E {}", sp)); }
        for param in &self.params.ordered {
            if !param.changed() { continue; }
            let flag = if param.is_boolean() {
                let on = param.get_value() == &PVal::Bool(true);
                format!("{}{}", if on { "" } else { "no" }, param.name)
            } else {
                format!("{}={}", param.name, param.get_value().to_display())
            };
            let flag = if flag.contains(' ') { format!("\"{}\"", flag) } else { flag };
            result.push(' ');
            result.push_str(&flag);
        }
        for s in &self.unused_layers { result.push_str(&format!(" -N {}", s)); }
        for i in 0..self.layers.len() {
            if self.layer_types.get(i).map(|t| t == "Categorical").unwrap_or(false) {
                result.push_str(&format!(" -t {}", self.layers[i]));
            }
        }
        result
    }
}

/// 자바 GetIniValueParser: 섹션·대소문자 무시·라인 유지 ini.
#[derive(Debug, Default)]
pub struct IniFile {
    pub lines: Vec<String>,
    subjects: Vec<String>,
    variables: Vec<Vec<String>>,
    values: Vec<Vec<String>>,
    pub file_name: String,
    save_on_change: bool,
}

impl IniFile {
    /// 자바 생성자: 파일이 없으면 헤더를 써서 만들고 읽고 파싱한다.
    pub fn new(name: &str, save: bool) -> std::io::Result<IniFile> {
        let mut f = IniFile { lines: vec![], subjects: vec![], variables: vec![], values: vec![],
            file_name: name.to_string(), save_on_change: save };
        if !Path::new(name).exists() {
            crate::textio::write_crlf(name, &format!(";INI File: {}\n", name))?;
        }
        f.load_file()?;
        Ok(f)
    }

    pub fn load_file(&mut self) -> std::io::Result<()> {
        self.lines = vec![]; self.subjects = vec![]; self.variables = vec![]; self.values = vec![];
        let text = std::fs::read_to_string(&self.file_name)
            .map_err(|e| std::io::Error::new(e.kind(), format!("IniFile load failed: {}", e)))?;
        for line in text.lines() { self.lines.push(line.trim().to_string()); }
        self.parse_lines();
        Ok(())
    }

    fn parse_lines(&mut self) {
        let mut current: Option<String> = None;
        for line in self.lines.clone() {
            if line.starts_with('[') && line.ends_with(']') {
                current = Some(line[1..line.len() - 1].to_lowercase());
            } else if self.isan_assignment(&line) {
                self.add_assignment(current.clone(), &line);
            }
        }
    }

    fn isan_assignment(&self, line: &str) -> bool { line.contains('=') && !line.starts_with(';') }

    fn add_assignment(&mut self, subject: Option<String>, assignment: &str) {
        let index = assignment.find('=').unwrap();
        let variable = assignment[..index].to_lowercase();
        let value = assignment[index + 1..].to_string();
        if value.is_empty() || variable.is_empty() { return; }
        self.add_value(subject.as_deref(), &variable, &value, false);
    }

    fn add_value(&mut self, subject: Option<&str>, variable: &str, value: &str, add_to_lines: bool) -> bool {
        let subject = match subject { Some(s) if !s.is_empty() => s, _ => return false };
        if !self.subjects.contains(&subject.to_string()) {
            self.subjects.push(subject.to_string());
            self.variables.push(vec![]);
            self.values.push(vec![]);
        }
        let si = self.subjects.iter().position(|s| s == subject).unwrap();
        if !self.variables[si].contains(&variable.to_string()) {
            self.variables[si].push(variable.to_string());
            self.values[si].push(value.to_string());
        }
        let vi = self.variables[si].iter().position(|v| v == variable).unwrap();
        self.values[si][vi] = value.to_string();
        if add_to_lines { self.set_line(subject, variable, value); }
        true
    }

    fn set_line(&mut self, subject: &str, variable: &str, value: &str) {
        let mut subject_line = self.find_subject_line(subject);
        if subject_line == usize::MAX {
            self.lines.push(format!("[{}]", subject));
            subject_line = self.lines.len() - 1;
        }
        let end = self.end_of_subject(subject_line);
        let line_number = self.find_assignment_between(variable, subject_line, end);
        if line_number == usize::MAX { self.lines.insert(end, format!("{}={}", variable, value)); }
        else { self.lines[line_number] = format!("{}={}", variable, value); }
    }

    fn find_assignment_between(&self, variable: &str, start: usize, end: usize) -> usize {
        for i in start..end { if self.lines[i].starts_with(&format!("{}=", variable)) { return i; } }
        usize::MAX
    }

    fn find_subject_line(&self, subject: &str) -> usize {
        let formatted = format!("[{}]", subject);
        for i in 0..self.lines.len() { if self.lines[i] == formatted { return i; } }
        usize::MAX
    }

    fn end_of_subject(&self, start: usize) -> usize {
        let mut end_index = start + 1;
        if start >= self.lines.len() { return self.lines.len(); }
        for i in start + 1..self.lines.len() {
            if self.isan_assignment(&self.lines[i]) { end_index = i + 1; }
            if self.lines[i].starts_with('[') && self.lines[i].ends_with(']') { return end_index; }
        }
        end_index
    }

    /// 자바 getValue: 섹션·변수 대소문자 무시, 값은 trim, 없으면 빈 문자열.
    pub fn get_value(&self, subject: &str, variable: &str) -> String {
        let subject = subject.to_lowercase();
        let variable = variable.to_lowercase();
        let si = match self.subjects.iter().position(|s| *s == subject) { Some(i) => i, None => return String::new() };
        let vi = match self.variables[si].iter().position(|v| *v == variable) { Some(i) => i, None => return String::new() };
        self.values[si][vi].trim().to_string()
    }

    pub fn set_value(&mut self, subject: &str, variable: &str, value: &str) -> std::io::Result<bool> {
        let r = self.add_value(Some(subject), variable, value, true);
        if self.save_on_change { self.save_file()?; }
        Ok(r)
    }

    pub fn delete_value(&mut self, subject: &str, variable: &str) -> std::io::Result<()> {
        let si = match self.subjects.iter().position(|s| s == subject) { Some(i) => i, None => return Ok(()) };
        let vi = match self.variables[si].iter().position(|v| v == variable) { Some(i) => i, None => return Ok(()) };
        self.values[si].remove(vi);
        self.variables[si].remove(vi);
        let line = self.find_assignment_line(subject, variable);
        if line != usize::MAX { self.lines.remove(line); }
        if self.variables[si].is_empty() { self.delete_subject(subject)?; }
        if self.save_on_change { self.save_file()?; }
        Ok(())
    }

    fn find_assignment_line(&self, subject: &str, variable: &str) -> usize {
        let start = self.find_subject_line(subject);
        let end = self.end_of_subject(start);
        self.find_assignment_between(variable, start, end)
    }

    pub fn delete_subject(&mut self, subject: &str) -> std::io::Result<()> {
        let si = match self.subjects.iter().position(|s| s == subject) { Some(i) => i, None => return Ok(()) };
        self.values.remove(si); self.variables.remove(si); self.subjects.remove(si);
        let start = self.find_subject_line(subject);
        let end = self.end_of_subject(start);
        for _ in start..end { self.lines.remove(start); }
        if self.save_on_change { self.save_file()?; }
        Ok(())
    }

    pub fn get_subjects(&self) -> Vec<String> { self.subjects.clone() }
    pub fn get_variables(&self, subject: &str) -> Vec<String> {
        match self.subjects.iter().position(|s| s == &subject.to_lowercase()) {
            Some(i) => self.variables[i].clone(), None => vec![],
        }
    }

    pub fn save_file(&self) -> std::io::Result<()> {
        let mut out = std::fs::File::create(&self.file_name)
            .map_err(|e| std::io::Error::new(e.kind(), format!("IniFile save failed: {}", e)))?;
        for line in &self.lines { write!(out, "{}\r\n", line)?; }
        Ok(())
    }
}

/// 자바 Utils의 정적부: 버전, 입력 파일 형식, 경고·로그·종료.
pub mod utils {
    use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
    use std::sync::Mutex;
    use std::io::Write;
    use std::path::Path;

    pub fn version() -> &'static str { "3.4.4" }
    pub const INPUT_FILE_TYPES: [&str; 4] = [".mxe", ".asc", ".grd", ".bil"];

    static VERBOSE: AtomicBool = AtomicBool::new(false);
    static WARNINGS: AtomicBool = AtomicBool::new(true);
    static VISIBLE: AtomicBool = AtomicBool::new(true);
    static NODATA: AtomicI32 = AtomicI32::new(-9999);
    static ADJUST_SAMPLE_RADIUS: AtomicI32 = AtomicI32::new(0);
    static SCIENTIFIC_PATTERN: Mutex<String> = Mutex::new(String::new());
    static SUPPRESSED: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
    static LAST_REPORTED: Mutex<u64> = Mutex::new(0);

    pub fn verbose() -> bool { VERBOSE.load(Ordering::Relaxed) }
    pub fn warnings() -> bool { WARNINGS.load(Ordering::Relaxed) }
    pub fn visible() -> bool { VISIBLE.load(Ordering::Relaxed) }
    pub fn set_visible(v: bool) { VISIBLE.store(v, Ordering::Relaxed); }
    pub fn nodata() -> i32 { NODATA.load(Ordering::Relaxed) }
    pub fn adjust_sample_radius() -> i32 { ADJUST_SAMPLE_RADIUS.load(Ordering::Relaxed) }
    pub fn scientific_pattern() -> String {
        let s = SCIENTIFIC_PATTERN.lock().unwrap().clone();
        if s.is_empty() { "#.#####E0".to_string() } else { s }
    }

    /// 자바 Utils.applyStaticParams: 전역 정적 상태를 파라미터에서 채운다.
    pub fn apply_static_params(params: &super::ParamsPre) {
        *SCIENTIFIC_PATTERN.lock().unwrap() = params.params.get_string("scientificpattern")
            .unwrap_or_default().to_uppercase();
        VERBOSE.store(params.params.get_boolean("verbose").unwrap_or(false), Ordering::Relaxed);
        WARNINGS.store(params.params.get_boolean("warnings").unwrap_or(true), Ordering::Relaxed);
        VISIBLE.store(params.params.get_boolean("visible").unwrap_or(true), Ordering::Relaxed);
        NODATA.store(params.params.get_int("nodata").unwrap_or(-9999) as i32, Ordering::Relaxed);
        ADJUST_SAMPLE_RADIUS.store(params.params.get_int("adjustsampleradius").unwrap_or(0) as i32, Ordering::Relaxed);
    }

    /// 자바 fileToLayer: 확장자를 떼운 레이어 이름.
    pub fn file_to_layer(s: &str) -> String {
        for t in INPUT_FILE_TYPES {
            if s.to_lowercase().ends_with(t) { return s[..s.len() - t.len()].to_string(); }
        }
        s.to_string()
    }

    /// 자바 gridFileNames: 입력 형식 파일 경로 정렬 목록.
    pub fn grid_file_names(dir: &str) -> Vec<String> {
        let mut a: Vec<String> = vec![];
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if INPUT_FILE_TYPES.iter().any(|t| name.to_lowercase().ends_with(t)) {
                    a.push(e.path().to_string_lossy().to_string());
                }
            }
        }
        a.sort();
        a
    }

    /// 자바 getGridAbsolutePath: 대소문자 확장자를 모두 찾아 경로를 돌려준다.
    pub fn get_grid_absolute_path(dir: &str, grid_name: &str) -> Option<String> {
        for t in INPUT_FILE_TYPES {
            let lower = Path::new(dir).join(format!("{}{}", grid_name, t));
            if lower.exists() { return Some(lower.to_string_lossy().to_string()); }
            let upper = Path::new(dir).join(format!("{}{}", grid_name, t.to_uppercase()));
            if upper.exists() { return Some(upper.to_string_lossy().to_string()); }
        }
        None
    }

    /// 자바 capitalize.
    pub fn capitalize(s: &str) -> String {
        let mut c = s.chars();
        match c.next() {
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str().to_lowercase().as_str(),
            None => String::new(),
        }
    }

    /// 자바 protectFileName: 공백이 있으면 따옴표.
    pub fn protect_file_name(s: &str) -> String {
        if s.contains(' ') { format!("\"{}\"", s) } else { s.to_string() }
    }

    /// 자바 warn: 표준 에러와 로그에 남긴다.
    pub fn warn(s: &str) {
        eprintln!("Warning: {}", s);
        if let Ok(g) = LOG.lock() { if let Some(mut f) = g.as_ref() { let _ = write!(f, "Warning: {}\r\n", s); } }
    }

    /// 자바 warn2: 경고 후 시각 경고 팝업(여기선 콘솔)과유형별 억제.
    pub fn warn2(s: &str, warntype: &str) {
        warn(s);
        let suppressed = SUPPRESSED.lock().unwrap();
        if warnings() && !suppressed.iter().any(|t| t == warntype) {
            eprintln!("(시각 경고) {}", s);
        }
    }

    /// 자바 popupError.
    pub fn popup_error(s: &str, e: Option<String>) {
        eprintln!("Error: {}", s);
        let msg = match e { Some(e) => format!("{}: {}", s, e), None => s.to_string() };
        if let Ok(g) = LOG.lock() { if let Some(mut f) = g.as_ref() { let _ = write!(f, "{}\r\n", msg); } }
    }

    /// 자바 fatalException.
    pub fn fatal_exception(s: &str, e: Option<String>) -> ! {
        eprintln!("{}", match e { Some(e) => format!("{}: {}", s, e), None => s.to_string() });
        std::process::exit(1);
    }

    /// 자바 openLog.
    pub fn open_log(dir: &str, logfile: &str) {
        if let Ok(f) = std::fs::File::create(Path::new(dir).join(logfile)) {
            *LOG.lock().unwrap() = Some(f);
        }
    }

    /// 자바 echoln: 1초 이상 지났으면 경과 시간을 찍는다.
    pub fn echoln(s: &str) {
        if let Ok(g) = LOG.lock() {
            if let Some(mut f) = g.as_ref() {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
                let mut last = LAST_REPORTED.lock().unwrap();
                if now > *last + 1000 {
                    let _ = write!(f, "Time since start: {}\r\n", now as f64 / 1000.0);
                    *last = now;
                }
                let _ = write!(f, "{}\r\n", s);
            }
        }
    }
}