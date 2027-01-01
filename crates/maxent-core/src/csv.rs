//! 원본 density.Csv, density.tools.CsvOnePass, density.CsvWriter 대응.
//! 따옴표가 묶은 필드와 줄바꿈을 가진 필드를 같은 규칙으로 토큰화한다.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// 파일 이름을 자바 규칙대로 보정한다: .csv/.CSV가 아니고 파일이 없으면 .csv를 붙인다.
fn fix_name(file_name: &str) -> String {
    let lower = file_name.to_lowercase();
    if (lower.ends_with(".csv") || file_name.ends_with(".CSV")) && Path::new(file_name).exists() {
        return file_name.to_string();
    }
    if lower.ends_with(".csv") || file_name.ends_with(".CSV") {
        return file_name.to_string();
    }
    if Path::new(file_name).exists() {
        return file_name.to_string();
    }
    format!("{}.csv", file_name)
}

/// 자바 density.Csv: 쉼표 구분, 따옴표 지원, 첫 줄에 세미콜론이 있고 쉼표가 없으면
/// 유러피언 모드로 세미콜론으로 바꾼다. 필드 수가 헤더와 다르면 경고하고 건너뛴다.
pub struct Csv {
    pub headers: Vec<String>,
    header_map: HashMap<String, usize>,
    pub file_name: String,
    separator: char,
    french_mode: bool,
    line_num: usize,
    initialized: bool,
    lines: std::vec::IntoIter<String>,
    current_record: Vec<String>,
}

impl Csv {
    pub fn open(file_name: &str) -> std::io::Result<Csv> {
        let name = fix_name(file_name);
        let text = fs::read_to_string(&name)?;
        Ok(Csv::from_str(&name, &text))
    }

    pub fn from_str(file_name: &str, text: &str) -> Csv {
        let lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
        let mut csv = Csv {
            headers: vec![],
            header_map: HashMap::new(),
            file_name: file_name.to_string(),
            separator: ',',
            french_mode: false,
            line_num: 0,
            initialized: false,
            lines: lines.into_iter(),
            current_record: vec![],
        };
        if let Some(head) = csv.get_tokens(csv.file_name.clone()) {
            csv.process_header(head);
        }
        csv
    }

    fn process_header(&mut self, headers: Vec<String>) {
        self.headers = headers;
        self.header_map.clear();
        for (i, h) in self.headers.iter().enumerate() {
            self.header_map.insert(h.clone(), i);
        }
    }

    /// 자바 checkEuropean: 첫 줄에 구분자가 없고 세미콜론이 있으면 세미콜론 모드로 바꾼다.
    fn check_european(&mut self, line: Option<&String>) {
        if let Some(s) = line {
            if !s.contains(self.separator) && s.contains(';') {
                self.french_mode = true;
                self.separator = ';';
                eprintln!("Detected \";\" as separator in {}", self.file_name);
            }
        }
        self.initialized = true;
    }

    /// 자바 getTokens: 따옴표 안의 쉼표와 줄바꿈을 살려 한 레코드를 모은다.
    /// 빈 줄(토큰 없음)에서 null을 돌려준다.
    fn get_tokens(&mut self, where_: String) -> Option<Vec<String>> {
        let mut tokens: Vec<String> = vec![];
        let mut token = String::new();
        let mut in_quote = false;
        loop {
            let s = self.lines.next();
            if !self.initialized {
                self.check_european(s.as_ref());
            }
            self.line_num += 1;
            match &s {
                None => {
                    if tokens.is_empty() {
                        return None;
                    }
                    panic!("End of file reached while parsing {}", where_);
                }
                Some(line) => {
                    for tok in line.chars() {
                        if tok == '"' {
                            in_quote = !in_quote;
                        } else if tok == self.separator && !in_quote {
                            tokens.push(token.trim().to_string());
                            token.clear();
                        } else {
                            token.push(tok);
                        }
                    }
                }
            }
            if in_quote {
                token.push('\n');
            } else {
                tokens.push(token.trim().to_string());
                if tokens.is_empty() || (tokens.len() == 1 && tokens[0].is_empty()) {
                    return None;
                }
                return Some(tokens);
            }
        }
    }

    /// 자바 getRecord: 필드 수가 헤더와 맞을 때까지 경고하고 건너뛴다.
    pub fn get_record(&mut self) -> Option<Vec<String>> {
        loop {
            let rec = self.get_tokens(self.file_name.clone())?;
            let rec = if self.french_mode {
                rec.iter().map(|s| s.replace(',', ".")).collect()
            } else {
                rec
            };
            if rec.len() == self.headers.len() {
                self.current_record = rec.clone();
                return Some(rec);
            }
            let kind = if rec.len() > self.headers.len() { "Extra" } else { "Missing" };
            eprintln!("{} fields in {} line {}: skipping... ", kind, self.file_name, self.line_num);
        }
    }

    pub fn get(&self, i: usize) -> Option<&str> {
        self.current_record.get(i).map(|s| s.as_str())
    }

    pub fn get_field(&self, field: &str) -> Option<&str> {
        let i = *self.header_map.get(field)?;
        self.current_record.get(i).map(|s| s.as_str())
    }

    pub fn has_field(&self, s: &str) -> bool { self.header_map.contains_key(s) }

    pub fn field_index(&self, s: &str) -> usize {
        match self.header_map.get(s) {
            Some(&i) => i,
            None => {
                eprintln!("Field {} not found in {}", s, self.file_name);
                usize::MAX
            }
        }
    }

    /// 자바 getDoubles: start 열부터 끝까지 모두 숫자로.
    pub fn get_doubles(&self, start: usize) -> Vec<f64> {
        (start..self.headers.len())
            .map(|i| self.current_record.get(i).and_then(|s| s.parse().ok()).unwrap_or(f64::NAN))
            .collect()
    }

    /// 자바 toCsvFormat: 쉼표를 포함한 필드만 따옴표로 감싼다.
    pub fn to_csv_format(s: &[String]) -> String {
        if s.is_empty() {
            return String::new();
        }
        let mut result = s[0].clone();
        for item in &s[1..] {
            let quote = item.contains(',') && !item.starts_with('"') && !item.ends_with('"');
            result.push(',');
            if quote { result.push('"'); }
            result.push_str(item);
            if quote { result.push('"'); }
        }
        result
    }
}

/// 자바 density.tools.CsvOnePass: 헤더를 소문자·공백 제거로 정규화하고,
/// .tab 파일은 탭 구분으로 읽고, 숫자에서 쉼표를 지운다. 값 토큰은 자바와 같이 자르지 않는다.
pub struct CsvOnePass {
    pub headers: Vec<String>,
    header_map: HashMap<String, usize>,
    pub file_name: String,
    separator: String,
    lines: std::vec::IntoIter<String>,
    current_record: Vec<String>,
}

impl CsvOnePass {
    pub fn open(file_name: &str) -> CsvOnePass {
        let mut name = file_name.to_string();
        let lower = name.to_lowercase();
        if !(lower.ends_with(".csv") || file_name.ends_with(".CSV")) && !Path::new(&name).exists() {
            name.push_str(".csv");
        }
        let mut separator = String::from(",");
        if lower.ends_with(".tab") {
            separator = "\t".to_string();
        }
        let text = fs::read_to_string(&name).unwrap_or_default();
        CsvOnePass::from_str(&name, &text, &separator)
    }

    pub fn from_str(file_name: &str, text: &str, separator: &str) -> CsvOnePass {
        let lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
        let mut csv = CsvOnePass {
            headers: vec![],
            header_map: HashMap::new(),
            file_name: file_name.to_string(),
            separator: separator.to_string(),
            lines: lines.into_iter(),
            current_record: vec![],
        };
        if let Some(head) = csv.get_tokens() {
            csv.process_header(head);
        }
        csv
    }

    fn process_header(&mut self, headers: Vec<String>) {
        self.headers = headers.iter().map(|h| h.to_lowercase().trim().to_string()).collect();
        self.header_map.clear();
        for (i, h) in self.headers.iter().enumerate() {
            self.header_map.insert(h.clone(), i);
        }
    }

    /// 자바 getTokens: StringTokenizer로 구분자와 따옴표를 나눠 모은다. 토큰을 자르지 않는다.
    fn get_tokens(&mut self) -> Option<Vec<String>> {
        let mut tokens: Vec<String> = vec![];
        let mut token = String::new();
        let mut in_quote = false;
        loop {
            let s = self.lines.next();
            match &s {
                None => {
                    if tokens.is_empty() {
                        return None;
                    }
                    panic!("End of file reached while parsing {}", self.file_name);
                }
                Some(line) => {
                    for tok in line.chars() {
                        if tok == '"' {
                            in_quote = !in_quote;
                        } else if self.separator.contains(tok) && !in_quote {
                            tokens.push(token.clone());
                            token.clear();
                        } else {
                            token.push(tok);
                        }
                    }
                }
            }
            if in_quote {
                token.push('\n');
            } else {
                tokens.push(token);
                if tokens.is_empty() || (tokens.len() == 1 && tokens[0].is_empty()) {
                    return None;
                }
                return Some(tokens);
            }
        }
    }

    pub fn get_record(&mut self) -> Option<Vec<String>> {
        self.current_record = self.get_tokens()?;
        Some(self.current_record.clone())
    }

    pub fn has_field(&self, s: &str) -> bool { self.header_map.contains_key(&s.to_lowercase()) }

    pub fn field_index(&self, s: &str) -> usize {
        match self.header_map.get(&s.to_lowercase()) {
            Some(&i) => i,
            None => {
                eprintln!("Field {} not found in {}", s, self.file_name);
                usize::MAX
            }
        }
    }

    pub fn get(&self, i: usize) -> Option<&str> {
        self.current_record.get(i).map(|s| s.as_str())
    }

    pub fn get_field(&self, field: &str) -> Option<&str> {
        let i = self.field_index(field);
        if i == usize::MAX { return None; }
        self.current_record.get(i).map(|s| s.as_str())
    }

    /// 자바 getDouble: 쉼표를 모두 지우고 숫자로 만든다.
    pub fn get_double(&self, field: &str) -> f64 {
        self.get_field(field)
            .and_then(|s| s.replace(',', "").parse().ok())
            .unwrap_or(f64::NAN)
    }

    pub fn get_double_at(&self, i: usize) -> f64 {
        self.get(i)
            .and_then(|s| s.replace(',', "").parse().ok())
            .unwrap_or(f64::NAN)
    }
}

/// 자바 density.CsvWriter: 열 이름으로 값을 쓰고 행을 확정한다.
/// 숫자는 소수부 최소 4자리, 천 단위 구분 없는 미국 로컬 형식으로 쓴다.
pub struct CsvWriter {
    path: String,
    append: bool,
    column_names: Vec<String>,
    column_map: HashMap<String, Option<String>>,
    is_first_row: bool,
    added_columns: bool,
    is_empty_row: bool,
    insertion_index: usize,
    buf: Vec<String>,
}

/// 자바 NumberFormat(getNumberInstance(Locale.US), 최소 소수부 4자리, 구분 없음) 대용.
pub fn number_format(f: f64) -> String {
    if f.is_nan() {
        return "NaN".to_string();
    }
    if f.is_infinite() {
        return if f > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() };
    }
    format!("{:.4}", f)
}

impl CsvWriter {
    pub fn new(path: &str, append: bool) -> std::io::Result<CsvWriter> {
        let mut w = CsvWriter {
            path: path.to_string(),
            append,
            column_names: vec![],
            column_map: HashMap::new(),
            is_first_row: true,
            added_columns: false,
            is_empty_row: true,
            insertion_index: 0,
            buf: vec![],
        };
        if append && Path::new(path).exists() {
            w.read_column_names()?;
        }
        Ok(w)
    }

    /// 자바 readColumnNames: 붙여 쓰는 파일의 헤더를 열 이름으로 읽는다.
    fn read_column_names(&mut self) -> std::io::Result<()> {
        let text = fs::read_to_string(&self.path)?;
        let head = text.lines().next().unwrap_or("").to_string();
        if !head.is_empty() {
            for h in head.split(',') {
                let h = h.trim().trim_matches('"').to_string();
                self.column_names.push(h.clone());
                self.column_map.insert(h, None);
            }
        }
        self.is_first_row = false;
        Ok(())
    }

    fn protect(s: &str) -> String {
        if s.contains(',') {
            format!("\"{}\"", s)
        } else {
            s.to_string()
        }
    }

    pub fn print_str(&mut self, column: &str, value: &str) {
        if !self.column_map.contains_key(column) {
            if !self.is_first_row {
                eprintln!("CsvWriter: printing into a non-existent column \"{}\" in file {}",
                          column, self.path);
            }
            self.column_names.insert(self.insertion_index, column.to_string());
            self.insertion_index += 1;
            self.added_columns = true;
        }
        self.column_map.insert(column.to_string(), Some(value.to_string()));
        self.is_empty_row = false;
    }

    pub fn print_int(&mut self, column: &str, value: i64) {
        self.print_str(column, &value.to_string());
    }

    pub fn print_double(&mut self, column: &str, value: f64) {
        self.print_str(column, &number_format(value));
    }

    /// 자바 println: 비어 있으면 아무것도 쓰지 않고, 첫 행이나 새 열이 있으면 헤더를 다시 쓴다.
    pub fn println(&mut self) {
        if self.is_empty_row {
            return;
        }
        if self.is_first_row || self.added_columns {
            let n = self.column_names.len();
            let mut line = String::new();
            for (i, name) in self.column_names.iter().enumerate() {
                if i < n - 1 {
                    line.push_str(&Self::protect(name));
                    line.push(',');
                } else {
                    line.push_str(&Self::protect(name));
                }
            }
            line.push('\n');
            self.buf.push(line);
            self.is_first_row = false;
            self.added_columns = false;
        }
        let n = self.column_names.len();
        let mut line = String::new();
        for (i, name) in self.column_names.iter().enumerate() {
            let value = self.column_map.get(name).and_then(|v| v.clone()).unwrap_or_default();
            line.push_str(&Self::protect(&value));
            line.push(if i < n - 1 { ',' } else { '\n' });
            self.column_map.insert(name.clone(), None);
        }
        self.buf.push(line);
        self.is_empty_row = true;
    }

    pub fn close(&mut self) -> std::io::Result<()> {
        let mut content = String::new();
        if self.append && Path::new(&self.path).exists() {
            content = fs::read_to_string(&self.path)?;
            if !content.ends_with('\n') && !content.is_empty() {
                content.push('\n');
            }
        }
        for line in &self.buf {
            content.push_str(line);
        }
        // 자바 CsvWriter: 파일의 첫 행(헤더)만 println의 CRLF로 끝나고,
        // 데이터 행은 print 뒤 "\n"으로 끝난다.
        let mut out = String::with_capacity(content.len() + 2);
        let mut prev_cr = false;
        let mut done = false;
        for c in content.chars() {
            if c == '\n' && !done {
                if !prev_cr {
                    out.push('\r');
                }
                out.push('\n');
                done = true;
            } else {
                out.push(c);
            }
            prev_cr = c == '\r';
        }
        fs::write(&self.path, out)
    }
}