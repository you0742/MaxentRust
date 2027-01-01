// 자바 PlotBox/MyPlot의 700x450 플롯을 래스터 PNG로 그린다.
// 외부 의존성이 없어 5x7 비트맵 글꼴로 축 라벨·제목·범례를 그리고,
// 선·범위 다각형은 직접 픽셀에 그린다.

/// 5x7 글리프: 각 문자는 7행, 각 행의 하위 5비트가 픽셀.
fn glyph(c: char) -> Option<[u8; 7]> {
    Some(match c {
        ' ' => [0,0,0,0,0,0,0],
        '0' => [0b01110,0b10001,0b10011,0b10101,0b11001,0b10001,0b01110],
        '1' => [0b00100,0b01100,0b00100,0b00100,0b00100,0b00100,0b01110],
        '2' => [0b01110,0b10001,0b00001,0b00010,0b00100,0b01000,0b11111],
        '3' => [0b11110,0b00001,0b00001,0b01110,0b00001,0b00001,0b11110],
        '4' => [0b00010,0b00110,0b01010,0b10010,0b11111,0b00010,0b00010],
        '5' => [0b11111,0b10000,0b11110,0b00001,0b00001,0b10001,0b01110],
        '6' => [0b01110,0b10000,0b10000,0b11110,0b10001,0b10001,0b01110],
        '7' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b01000,0b01000],
        '8' => [0b01110,0b10001,0b10001,0b01110,0b10001,0b10001,0b01110],
        '9' => [0b01110,0b10001,0b10001,0b01111,0b00001,0b00001,0b01110],
        '.' => [0,0,0,0,0,0b00100,0b00100],
        ',' => [0,0,0,0,0b00100,0b00100,0b01000],
        '-' => [0,0,0,0b11111,0,0,0],
        '+' => [0,0b00100,0b00100,0b11111,0b00100,0b00100,0],
        '(' => [0b00010,0b00100,0b01000,0b01000,0b01000,0b00100,0b00010],
        ')' => [0b01000,0b00100,0b00010,0b00010,0b00010,0b00100,0b01000],
        '=' => [0,0b11111,0,0b11111,0,0,0],
        '/' => [0b00001,0b00010,0b00010,0b00100,0b01000,0b01000,0b10000],
        'A' => [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'B' => [0b11110,0b10001,0b10001,0b11110,0b10001,0b10001,0b11110],
        'C' => [0b01110,0b10001,0b10000,0b10000,0b10000,0b10001,0b01110],
        'D' => [0b11110,0b10001,0b10001,0b10001,0b10001,0b10001,0b11110],
        'E' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
        'F' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b10000],
        'G' => [0b01110,0b10001,0b10000,0b10111,0b10001,0b10001,0b01111],
        'H' => [0b10001,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'I' => [0b01110,0b00100,0b00100,0b00100,0b00100,0b00100,0b01110],
        'J' => [0b00111,0b00010,0b00010,0b00010,0b00010,0b10010,0b01100],
        'K' => [0b10001,0b10010,0b10100,0b11000,0b10100,0b10010,0b10001],
        'L' => [0b10000,0b10000,0b10000,0b10000,0b10000,0b10000,0b11111],
        'M' => [0b10001,0b11011,0b10101,0b10101,0b10001,0b10001,0b10001],
        'N' => [0b10001,0b11001,0b10101,0b10011,0b10001,0b10001,0b10001],
        'O' => [0b01110,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'P' => [0b11110,0b10001,0b10001,0b11110,0b10000,0b10000,0b10000],
        'Q' => [0b01110,0b10001,0b10001,0b10001,0b10101,0b10010,0b01101],
        'R' => [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001],
        'S' => [0b01111,0b10000,0b10000,0b01110,0b00001,0b00001,0b11110],
        'T' => [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
        'U' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'V' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b01010,0b00100],
        'W' => [0b10001,0b10001,0b10001,0b10101,0b10101,0b11011,0b10001],
        'X' => [0b10001,0b10001,0b01010,0b00100,0b01010,0b10001,0b10001],
        'Y' => [0b10001,0b10001,0b01010,0b00100,0b00100,0b00100,0b00100],
        'Z' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b10000,0b11111],
        'a' => [0,0b01110,0b00001,0b01111,0b10001,0b10001,0b01111],
        'b' => [0b10000,0b10000,0b11110,0b10001,0b10001,0b10001,0b11110],
        'c' => [0,0b01111,0b10000,0b10000,0b10000,0b10000,0b01111],
        'd' => [0b00001,0b00001,0b01111,0b10001,0b10001,0b10001,0b01111],
        'e' => [0,0b01110,0b10001,0b11111,0b10000,0b10000,0b01110],
        'f' => [0b00110,0b01000,0b01000,0b11110,0b01000,0b01000,0b01000],
        'g' => [0,0b01111,0b10001,0b10001,0b01111,0b00001,0b01110],
        'h' => [0b10000,0b10000,0b11110,0b10001,0b10001,0b10001,0b10001],
        'i' => [0b00100,0,0b01100,0b00100,0b00100,0b00100,0b01110],
        'j' => [0b00010,0,0b00110,0b00010,0b00010,0b10010,0b01100],
        'k' => [0b10000,0b10000,0b10010,0b10100,0b11000,0b10100,0b10010],
        'l' => [0b01100,0b00100,0b00100,0b00100,0b00100,0b00100,0b01110],
        'm' => [0,0b11010,0b10101,0b10101,0b10101,0b10001,0b10001],
        'n' => [0,0b10110,0b11001,0b10001,0b10001,0b10001,0b10001],
        'o' => [0,0b01110,0b10001,0b10001,0b10001,0b10001,0b01110],
        'p' => [0,0b11110,0b10001,0b10001,0b11110,0b10000,0b10000],
        'q' => [0,0b01111,0b10001,0b10001,0b01111,0b00001,0b00001],
        'r' => [0,0b10110,0b11000,0b10000,0b10000,0b10000,0b10000],
        's' => [0,0b01111,0b10000,0b01110,0b00001,0b00001,0b11110],
        't' => [0b01000,0b01000,0b11110,0b01000,0b01000,0b01001,0b00110],
        'u' => [0,0b10001,0b10001,0b10001,0b10001,0b10011,0b01101],
        'v' => [0,0b10001,0b10001,0b10001,0b10001,0b01010,0b00100],
        'w' => [0,0b10001,0b10001,0b10101,0b10101,0b10101,0b01010],
        'x' => [0,0b10001,0b01010,0b00100,0b00100,0b01010,0b10001],
        'y' => [0,0b10001,0b10001,0b10001,0b01111,0b00001,0b01110],
        'z' => [0,0b11111,0b00010,0b00100,0b01000,0b10000,0b11111],
        _ => [0,0,0,0,0,0,0],
    })
}

/// 한 문자를 (x,y)에 그린다. 색은 rgb 버퍼에 직접 쓴다.
fn draw_char(rgb: &mut [u8], w: usize, h: usize, x: usize, y: usize, c: char, col: (u8, u8, u8)) {
    let g = match glyph(c) { Some(g) => g, None => return };
    for (r, bits) in g.iter().enumerate() {
        for b in 0..5 {
            if bits & (1 << (4 - b)) != 0 {
                let px = x + b;
                let py = y + r;
                if px < w && py < h {
                    let i = (py * w + px) * 3;
                    rgb[i] = col.0; rgb[i + 1] = col.1; rgb[i + 2] = col.2;
                }
            }
        }
    }
}

/// 문자열을 그린다.
pub(crate) fn draw_text(rgb: &mut [u8], w: usize, h: usize, x: usize, y: usize, s: &str, col: (u8, u8, u8)) {
    let mut cx = x as usize;
    for c in s.chars() {
        draw_char(rgb, w, h, cx, y, c, col);
        cx += 6;
    }
}

/// 문자열 폭(픽셀).
fn text_w(s: &str) -> usize { s.chars().count() * 6 }

/// 자바 PlotBox의 -90도 회전 y축 라벨: 글자를 돌려 아래에서 위로 세운다.
fn draw_text_v(rgb: &mut [u8], w: usize, h: usize, x: usize, y_base: usize, s: &str, col: (u8, u8, u8)) {
    // 회전 좌표 변환: 글자의 열(오른쪽)은 위로, 행(아래)은 오른쪽으로 간다.
    for (i, c) in s.chars().enumerate() {
        let g = match glyph(c) { Some(g) => g, None => continue };
        let y0 = y_base as i64 - i as i64 * 8;
        for (r, bits) in g.iter().enumerate() {
            for b in 0..5 {
                if bits & (1 << (4 - b)) != 0 {
                    set_px(rgb, w, h, x + r, (y0 - b as i64) as usize, col);
                }
            }
        }
    }
}



/// 배율로 키운 문자열을 그린다. 자바 제목처럼 변인명이 또렷하게 보이게 한다.
fn draw_text_s(rgb: &mut [u8], w: usize, h: usize, x: usize, y: usize, s: &str, col: (u8, u8, u8), scale: usize) {
    let mut cx = x as usize;
    for c in s.chars() {
        if let Some(g) = glyph(c) {
            for (r, bits) in g.iter().enumerate() {
                for b in 0..5 {
                    if bits & (1 << (4 - b)) != 0 {
                        for dy in 0..scale { for dx in 0..scale {
                            set_px(rgb, w, h, cx + b * scale + dx, y + r * scale + dy, col);
                        } }
                    }
                }
            }
        }
        cx += 6 * scale;
    }
}

/// 배율로 키운 기울임 문자열을 그린다.
fn draw_text_i_s(rgb: &mut [u8], w: usize, h: usize, x: usize, y: usize, s: &str, col: (u8, u8, u8), scale: usize) {
    let mut cx = x as usize;
    for c in s.chars() {
        if let Some(g) = glyph(c) {
            for (r, bits) in g.iter().enumerate() {
                let slant = scale * ((6usize).saturating_sub(r) / 2);
                for b in 0..5 {
                    if bits & (1 << (4 - b)) != 0 {
                        for dy in 0..scale { for dx in 0..scale {
                            set_px(rgb, w, h, cx + b * scale + slant + dx, y + r * scale + dy, col);
                        } }
                    }
                }
            }
        }
        cx += 6 * scale;
    }
}

fn set_px(rgb: &mut [u8], w: usize, h: usize, x: usize, y: usize, col: (u8, u8, u8)) {
    if x < w && y < h { let i = (y * w + x) * 3; rgb[i] = col.0; rgb[i + 1] = col.1; rgb[i + 2] = col.2; }
}

fn hline(rgb: &mut [u8], w: usize, h: usize, x0: usize, x1: usize, y: usize, col: (u8, u8, u8)) {
    for x in x0..=x1 { set_px(rgb, w, h, x, y, col); }
}
fn vline(rgb: &mut [u8], w: usize, h: usize, x: usize, y0: usize, y1: usize, col: (u8, u8, u8)) {
    for y in y0..=y1 { set_px(rgb, w, h, x, y, col); }
}

/// 두 점 사이를 그린다.
fn line(rgb: &mut [u8], w: usize, h: usize, x0: f64, y0: f64, x1: f64, y1: f64, col: (u8, u8, u8), width: usize) {
    let dx = (x1 - x0).abs(); let dy = (y1 - y0).abs();
    let steps = (dx.max(dy)) as usize;
    if steps == 0 { for k in 0..width { for j in 0..width { set_px(rgb, w, h, (x0 + k as f64) as usize, (y0 + j as f64) as usize, col); } } return; }
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = x0 + (x1 - x0) * t; let y = y0 + (y1 - y0) * t;
        for k in 0..width { for j in 0..width { set_px(rgb, w, h, (x + k as f64) as usize, (y + j as f64) as usize, col); } }
    }
}

/// 세그먼트를 직사각형으로 자른다(Liang-Barsky). 잘릴 게 없으면 참.
fn clip_seg(x0: &mut f64, y0: &mut f64, x1: &mut f64, y1: &mut f64,
    xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> bool {
    let dx = *x1 - *x0; let dy = *y1 - *y0;
    let mut t0 = 0.0f64; let mut t1 = 1.0f64;
    for (p, q) in [(-dx, *x0 - xmin), (dx, xmax - *x0), (-dy, *y0 - ymin), (dy, ymax - *y0)] {
        if p == 0.0 { if q < 0.0 { return false; } }
        else {
            let r = q / p;
            if p < 0.0 { if r > t1 { return false; } if r > t0 { t0 = r; } }
            else { if r < t0 { return false; } if r < t1 { t1 = r; } }
        }
    }
    *x0 += t0 * dx; *y0 += t0 * dy;
    *x1 = *x0 + (t1 - t0) * dx; *y1 = *y0 + (t1 - t0) * dy;
    true
}

const BLACK: (u8, u8, u8) = (0, 0, 0);
const GRAY: (u8, u8, u8) = (211, 211, 211);

fn hex(s: &str) -> (u8, u8, u8) {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    ((v >> 16) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8)
}

const PW: usize = 700; const PH: usize = 450;

/// 자바 PlotBox 레이아웃과 같은 700x450 플롯을 rgb 버퍼로 그린다.
#[allow(clippy::too_many_arguments)]
fn render(title: &str, title_italic: &str, xlab: &str, ylab: &str,
    xr: (f64, f64), yr: (f64, f64),
    lines: &[(&[(f64, f64)], &str)],
    bands: &[(&[(f64, f64)], &[(f64, f64)], &str)],
    legend: &[(String, &str)], w: usize, h: usize, end_labels: bool,
    back: &[(&[(f64, f64)], &str)]) -> Vec<u8> {
    // 썸네일은 자바 ResponsePlot처럼 210x140에 네이티브로 그린다.
    let mut rgb = vec![0u8; w * h * 3];
    for i in rgb.chunks_exact_mut(3) { i[0]=255; i[1]=255; i[2]=255; }

    let (mut x0, mut x1) = xr; let (mut y0, mut y1) = yr;
    if x0 > x1 { x0 = -1.0; x1 = 1.0; } if x0 == x1 { x0 -= 1.0; x1 += 1.0; }
    let span = x1 - x0; let xmn = x0 - span * 0.05; let xmx = x1 + span * 0.05;
    if y0 > y1 { y0 = -1.0; y1 = 1.0; } if y0 == y1 { y0 -= 1.0; y1 += 1.0; }
    let yspan = y1 - y0; let ymn = y0 - yspan * 0.05; let ymx = y1 + yspan * 0.05;

    let titley = 27.0; let uly = titley + 5.0; let lry = (h as f64) - 14.0 - 19.0 - 3.0; let height = lry - uly;
    let ny = 2 + (height / 24.0) as usize;
    let ystep = crate::output::round_up((ymx - ymn) / ny as f64);
    let ystart = ystep * (ymn / ystep).ceil();
    let mut ylabels: Vec<String> = vec![]; let mut yp = ystart;
    while yp <= ymx && ylabels.len() < ny { ylabels.push(crate::output::fmt_num(yp, crate::output::num_frac(ystep))); yp += ystep; }
    let mut widesty: f64 = 0.0; for l in &ylabels { widesty = widesty.max(l.len() as f64 * 6.0); }
    let mut maxlw: f64 = 0.0; for (n, _) in legend { maxlw = maxlw.max(n.len() as f64 * 6.0); }
    let legendwidth = 22.0 + maxlw;
    let ulx = widesty + 7.0 + 10.0; let lrx = w as f64 - legendwidth - 10.0; let width = lrx - ulx;
    let xscale = width / (xmx - xmn); let yscale = height / (ymx - ymn);
    let px = |x: f64| ulx + (x - xmn) * xscale; let py = |y: f64| lry - (y - ymn) * yscale;

    // 플롯 테두리.
    vline(&mut rgb, w, h, ulx as usize, uly as usize, lry as usize, BLACK);
    vline(&mut rgb, w, h, lrx as usize, uly as usize, lry as usize, BLACK);
    hline(&mut rgb, w, h, ulx as usize, lrx as usize, uly as usize, BLACK);
    hline(&mut rgb, w, h, ulx as usize, lrx as usize, lry as usize, BLACK);

    // y 눈금·격자·라벨.
    let mut yi = 0; yp = ystart;
    while yp <= ymx && yi < ylabels.len() {
        let yc = py(yp);
        vline(&mut rgb, w, h, ulx as usize, yc as usize, (yc + 5.0) as usize, BLACK);
        vline(&mut rgb, w, h, (lrx - 5.0) as usize, yc as usize, (yc + 5.0) as usize, BLACK);
        if yc != uly && yc != lry { hline(&mut rgb, w, h, (ulx + 5.0) as usize, (lrx - 5.0) as usize, yc as usize, GRAY); }
        let lab = &ylabels[yi];
        draw_text(&mut rgb, w, h, (ulx - text_w(lab) as f64 - 4.0) as usize, (yc - 3.0) as usize, lab, BLACK);
        yp += ystep; yi += 1;
    }
    // x 눈금·격자·라벨.
    let mut nx = 10usize;
    let (xstep, xnd);
    loop {
        let xs = crate::output::round_up((xmx - xmn) / nx as f64);
        let xnd2 = crate::output::num_frac(xs);
        let intdigits = crate::output::num_int(xmx).max(crate::output::num_int(xmn));
        let maxlw = 7.0 * (xnd2 + 2 + intdigits) as f64;
        let savenx = nx; nx = 2 + (width / (maxlw + 10.0)) as usize;
        if nx as i64 - savenx as i64 <= 1 || savenx as i64 - nx as i64 <= 1 { xstep = xs; xnd = xnd2; break; }
    }
    let xstart = xstep * (xmn / xstep).ceil();
    let mut xp = xstart;
    while xp <= xmx {
        let xc = px(xp);
        vline(&mut rgb, w, h, xc as usize, uly as usize, (uly + 5.0) as usize, BLACK);
        vline(&mut rgb, w, h, xc as usize, (lry - 5.0) as usize, lry as usize, BLACK);
        if xc != ulx && xc != lrx { vline(&mut rgb, w, h, xc as usize, (uly + 5.0) as usize, (lry - 5.0) as usize, GRAY); }
        // 전체 크기는 눈금마다, 썸네일은 양 끝에만 라벨을 찍는다.
        if !end_labels {
            let lab = crate::output::fmt_num(xp, xnd);
            draw_text(&mut rgb, w, h, (xc - text_w(&lab) as f64 / 2.0) as usize, (lry + 3.0) as usize, &lab, BLACK);
        }
        xp += xstep;
    }
    if end_labels {
        let flab = crate::output::fmt_num(xmn, xnd);
        let llab = crate::output::fmt_num(xmx, xnd);
        draw_text(&mut rgb, w, h, (px(xmn) - text_w(&flab) as f64 / 2.0) as usize, (lry + 3.0) as usize, &flab, BLACK);
        draw_text(&mut rgb, w, h, (px(xmx) - text_w(&llab) as f64 / 2.0) as usize, (lry + 3.0) as usize, &llab, BLACK);
    }
    // 제목·축 라벨. 학명(title_italic)은 이탤릭으로, 나머지는 정방향으로 그린다.
    // 제목은 원본 크기로 그린다. 썸네일 제목은 축소 뒤 별도 확대(아래 plot_thumb).
    let prefix = title.strip_suffix(title_italic).unwrap_or(title);
    let total = text_w(prefix) + text_w(title_italic);
    let tx = ((w - total) / 2) as usize;
    draw_text_s(&mut rgb, w, h, tx, 9, prefix, BLACK, 1);
    draw_text_i_s(&mut rgb, w, h, tx + text_w(prefix), 9, title_italic, BLACK, 1);
    draw_text(&mut rgb, w, h, ((w - text_w(xlab)) / 2) as usize, (h - 14) as usize, xlab, BLACK);
    // 세로 축 라벨은 자바처럼 -90도 회전해 아래에서 위로 세운다.
    let vl_h = ylab.chars().count() * 8;
    draw_text_v(&mut rgb, w, h, 4, ((uly + lry) / 2.0) as usize + vl_h / 2, ylab, BLACK);

    // 뒤쪽 선: 자바처럼 밴드와 앞쪽 선보다 먼저 그린다.
    for (pts, col) in back {
        let c = hex(col);
        for seg in pts.windows(2) {
            let (mut x0, mut y0) = (px(seg[0].0), py(seg[0].1));
            let (mut x1, mut y1) = (px(seg[1].0), py(seg[1].1));
            if !clip_seg(&mut x0, &mut y0, &mut x1, &mut y1, ulx, uly, lrx, lry) { continue; }
            line(&mut rgb, w, h, x0, y0, x1, y1, c, 2);
        }
    }
    // 범위 다각형(채움)과 선.
    for (up, lo, col) in bands {
        let c = hex(col);
        let mut pts: Vec<(usize, usize)> = up.iter().map(|(x, y)| (px(*x) as usize, py(*y) as usize)).collect();
        pts.extend(lo.iter().rev().map(|(x, y)| (px(*x) as usize, py(*y) as usize)));
        // 스캔라인 채움.
        let ymin = pts.iter().map(|p| p.1).min().unwrap_or(0); let ymax = pts.iter().map(|p| p.1).max().unwrap_or(0);
        for y in ymin..=ymax {
            let xs: Vec<usize> = (0..pts.len()).filter_map(|i| {
                let a = pts[i]; let b = pts[(i + 1) % pts.len()];
                if (a.1 <= y && b.1 > y) || (b.1 <= y && a.1 > y) {
                    // 픽셀 좌표는 usize라 뺄셈이 언더플로 나지 않도록 f64로 계산한다.
                    let t = (y as f64 - a.1 as f64) / (b.1 as f64 - a.1 as f64);
                    Some((a.0 as f64 + (b.0 as f64 - a.0 as f64) * t) as usize)
                } else { None }
            }).collect();
            let mut sx = xs; sx.sort();
            for pair in sx.chunks(2) { if pair.len() == 2 { hline(&mut rgb, w, h, pair[0], pair[1], y, c); } }
        }
    }
    for (pts, col) in lines {
        let c = hex(col);
        for seg in pts.windows(2) {
            // 세그먼트를 플롯 경계로 잘라 축 밖으로 선이 넘지 않게 한다.
            let (mut x0, mut y0) = (px(seg[0].0), py(seg[0].1));
            let (mut x1, mut y1) = (px(seg[1].0), py(seg[1].1));
            if !clip_seg(&mut x0, &mut y0, &mut x1, &mut y1, ulx, uly, lrx, lry) { continue; }
            line(&mut rgb, w, h, x0, y0, x1, y1, c, 2);
        }
    }
    // 범례.
    let mut ly = uly + 14.0;
    for (name, col) in legend {
        let c = hex(col);
        for dy in 0..6 { for dx in 0..6 { set_px(&mut rgb, w, h, 687 + dx, (ly - 3.0) as usize + dy, c); } }
        draw_text(&mut rgb, w, h, (675 - text_w(name)) as usize, (ly - 7.0) as usize, name, BLACK);
        ly += 14.0;
    }
    rgb
}

/// 자바 PlotBox 레이아웃과 같은 700x450 PNG 플롯을 그린다.
#[allow(clippy::too_many_arguments)]
pub fn plot_png(path: &std::path::Path, title: &str, title_italic: &str, xlab: &str, ylab: &str,
    xr: (f64, f64), yr: (f64, f64),
    lines: &[(&[(f64, f64)], &str)],
    bands: &[(&[(f64, f64)], &[(f64, f64)], &str)],
    legend: &[(String, &str)], back: &[(&[(f64, f64)], &str)]) {
    let rgb = render(title, title_italic, xlab, ylab, xr, yr, lines, bands, legend, PW, PH, false, back);
    crate::output::png_write(path, PW, PH, &rgb);
}

/// 자바 makeJackknifePlot과 같은 가로 막대 플롯: 변수별 without·only 막대와 전체 모델 선.
pub fn jackknife_png(path: &std::path::Path, title: &str, names: &[String],
    without: &[f64], only: &[f64], all: f64, what: &str) {
    const W: usize = 700;
    let n = names.len().max(1);
    let h = 24 * n + 114;
    let mut rgb = vec![0u8; W * h * 3];
    for i in rgb.chunks_exact_mut(3) { i[0] = 255; i[1] = 255; i[2] = 255; }
    let black = BLACK; let blue = (0, 0, 255); let red = (255, 0, 0);
    // 제목.
    let tx = ((W - text_w(title)) / 2) as usize;
    draw_text(&mut rgb, W, h, tx, 9, title, black);
    let uly = 27.0; let lry = (h as f64) - 40.0; let height = lry - uly;
    let mut widesty = 0.0f64; for l in names { widesty = widesty.max(l.len() as f64 * 6.0); }
    let ulx = widesty + 18.0; let lrx = (W - 10) as f64;
    let xmax = without.iter().chain(only.iter()).chain(std::iter::once(&all))
        .fold(0.0f64, |a, &b| a.max(b)).max(1e-9);
    let xs = |v: f64| ulx + (v / xmax) * (lrx - ulx - 30.0);
    // 테두리와 y 눈금 라벨.
    vline(&mut rgb, W, h, ulx as usize, uly as usize, lry as usize, black);
    vline(&mut rgb, W, h, lrx as usize, uly as usize, lry as usize, black);
    hline(&mut rgb, W, h, ulx as usize, lrx as usize, uly as usize, black);
    hline(&mut rgb, W, h, ulx as usize, lrx as usize, lry as usize, black);
    for (i, name) in names.iter().enumerate() {
        let yc = uly + (i as f64 + 0.5) * height / n as f64;
        draw_text(&mut rgb, W, h, (ulx - text_w(name) as f64 - 4.0) as usize, (yc - 3.0) as usize, name, black);
        let xw = xs(without[i]); let xo = xs(only[i]);
        for dy in [ -5.0f64, -4.0, -3.0, -2.0, -1.0 ] { hline(&mut rgb, W, h, ulx as usize, xw as usize, (yc + dy) as usize, blue); }
        for dy in [ 1.0f64, 2.0, 3.0, 4.0, 5.0 ] { hline(&mut rgb, W, h, ulx as usize, xo as usize, (yc + dy) as usize, red); }
    }
    // 전체 모델 선.
    let xa = xs(all);
    vline(&mut rgb, W, h, xa as usize, uly as usize, lry as usize, black);
    // x 눈금.
    let xstep = crate::output::round_up(xmax / 5.0);
    let mut xp = 0.0;
    while xp <= xmax {
        let xc = xs(xp);
        vline(&mut rgb, W, h, xc as usize, (lry - 5.0) as usize, lry as usize, black);
        let lab = crate::output::fmt_num(xp, 2);
        draw_text(&mut rgb, W, h, (xc - text_w(&lab) as f64 / 2.0) as usize, (lry + 3.0) as usize, &lab, black);
        xp += xstep;
    }
    draw_text(&mut rgb, W, h, ((W - text_w(what)) / 2) as usize, (h - 14) as usize, what, black);
    // 범례.
    let mut ly = uly + 6.0;
    for (col, name) in [(blue, "Without variable"), (red, "With only variable"), (black, "With all variables")] {
        for dy in 0..6 { for dx in 0..6 { set_px(&mut rgb, W, h, (lrx - 150.0) as usize + dx, (ly - 3.0) as usize + dy, col); } }
        draw_text(&mut rgb, W, h, (lrx - 156.0 - text_w(name) as f64) as usize, (ly - 7.0) as usize, name, black);
        ly += 14.0;
    }
    crate::output::png_write(path, W, h, &rgb);
}

/// 자바 ResponsePlot의 210x140 썸네일: 같은 플롯을 블록 평균으로 줄여 쓴다.
#[allow(clippy::too_many_arguments)]
pub fn plot_thumb(path: &std::path::Path, title: &str, xlab: &str, ylab: &str,
    xr: (f64, f64), yr: (f64, f64),
    lines: &[(&[(f64, f64)], &str)],
    bands: &[(&[(f64, f64)], &[(f64, f64)], &str)],
    legend: &[(String, &str)], back: &[(&[(f64, f64)], &str)]) {
    const TW: usize = 210; const TH: usize = 140;
    let rgb = render(title, "", xlab, ylab, xr, yr, lines, bands, legend, TW, TH, true, back);
    crate::output::png_write(path, TW, TH, &rgb);
}
