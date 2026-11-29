#![allow(unused_imports, unused_macros)]
use super::*;

impl ShxFont {
    pub(crate) fn special(&self, cmd: u8, data: &[u8], mut i: usize, s: &mut State) -> usize {
        match cmd {
            0 => {
                s.finalize();
                if s.flush_on_end && s.cur.len() > 1 {
                    s.polylines.push(std::mem::take(&mut s.cur));
                } else if s.flush_on_end {
                    s.cur.clear();
                }
                s.pen = false;
            }
            1 => {
                s.clear_pending();
                if !s.pen {
                    s.cur.push(s.current);
                }
                s.pen = true;
            }
            2 => {
                s.pen = false;
                if s.cur.len() > 1 {
                    s.polylines.push(std::mem::take(&mut s.cur));
                } else {
                    s.cur.clear();
                }
            }
            3 => {
                s.clear_pending();
                i += 1;
                if let Some(&d) = data.get(i) {
                    if d != 0 {
                        s.scale /= d as f64;
                    }
                }
            }
            4 => {
                s.clear_pending();
                i += 1;
                if let Some(&m) = data.get(i) {
                    s.scale *= m as f64;
                }
            }
            5 => {
                s.clear_pending();
                if s.stack.len() >= 4 {
                    return i;
                }
                s.stack.push(s.current);
            }
            6 => {
                s.clear_pending();
                s.current = s.stack.pop().unwrap_or(s.current);
                if s.cur.len() > 1 {
                    s.polylines.push(std::mem::take(&mut s.cur));
                }
                if s.pen {
                    s.cur.push(s.current);
                }
            }
            7 => {
                s.clear_pending();
                i = self.subshape(data, i, s);
            }
            8 => {
                i += 1;
                let dx = sbyte(data.get(i).copied().unwrap_or(0));
                i += 1;
                let dy = sbyte(data.get(i).copied().unwrap_or(0));
                s.current[0] += dx * s.scale;
                s.current[1] += dy * s.scale;
                if s.pen {
                    s.cur.push(s.current);
                } else {
                    s.pending = true;
                }
            }
            9 => {
                while i + 1 < data.len() {
                    i += 1;
                    let dx = sbyte(data.get(i).copied().unwrap_or(0));
                    i += 1;
                    let dy = sbyte(data.get(i).copied().unwrap_or(0));
                    if dx == 0.0 && dy == 0.0 {
                        break;
                    }
                    s.current[0] += dx * s.scale;
                    s.current[1] += dy * s.scale;
                    if s.pen {
                        s.cur.push(s.current);
                    } else {
                        s.pending = true;
                    }
                }
            }
            10 => {
                s.clear_pending();
                i += 1;
                let radius = data.get(i).copied().unwrap_or(0) as f64 * s.scale;
                i += 1;
                let raw = sbyte(data.get(i).copied().unwrap_or(0));
                let start_octant = ((raw as i32 & 112) >> 4) as u8;
                let mut octants = (raw as i32 & 7) as u8;
                let clockwise = raw < 0.0;
                if octants == 0 {
                    octants = 8;
                }
                let angle = std::f64::consts::FRAC_PI_4 * start_octant as f64;
                let center = [
                    s.current[0] - angle.cos() * radius,
                    s.current[1] - angle.sin() * radius,
                ];
                let pts = tessellate_octant(center, radius, start_octant, octants, clockwise);
                if s.pen {
                    s.cur.pop();
                    s.cur.extend_from_slice(&pts);
                }
                s.current = *pts.last().unwrap_or(&s.current);
            }
            11 => {
                s.clear_pending();
                i += 1;
                let start_off = data.get(i).copied().unwrap_or(0) as f64;
                i += 1;
                let end_off = data.get(i).copied().unwrap_or(0) as f64;
                i += 1;
                let b1 = data.get(i).copied().unwrap_or(0) as f64;
                i += 1;
                let b2 = data.get(i).copied().unwrap_or(0) as f64;
                let radius = (b1 * 255.0 + b2) * s.scale;
                i += 1;
                let raw = sbyte(data.get(i).copied().unwrap_or(0));
                let start_octant = ((raw as i32 & 112) >> 4) as f64;
                let mut count = (raw as i32 & 7) as f64;
                if count == 0.0 {
                    count = 8.0;
                }
                if end_off != 0.0 {
                    count -= 1.0;
                }
                let step = std::f64::consts::FRAC_PI_4;
                let mut signed_step = step;
                let mut sign = 1.0;
                let mut sweep = step * count;
                if raw < 0.0 {
                    signed_step = -signed_step;
                    sweep = -sweep;
                    sign = -1.0;
                }
                let mut start = step * start_octant;
                let mut end = start + sweep;
                start += step * start_off / 256.0 * sign;
                end += step * end_off / 256.0 * sign;
                let center = [
                    s.current[0] - radius * start.cos(),
                    s.current[1] - radius * start.sin(),
                ];
                s.current = [
                    center[0] + radius * end.cos(),
                    center[1] + radius * end.sin(),
                ];
                if s.pen {
                    let mut pts = Vec::new();
                    let mut a = start;
                    pts.push([center[0] + radius * a.cos(), center[1] + radius * a.sin()]);
                    if signed_step > 0.0 {
                        while a + signed_step < end {
                            a += signed_step;
                            pts.push([center[0] + radius * a.cos(), center[1] + radius * a.sin()]);
                        }
                    } else {
                        while a + signed_step > end {
                            a += signed_step;
                            pts.push([center[0] + radius * a.cos(), center[1] + radius * a.sin()]);
                        }
                    }
                    pts.push([
                        center[0] + radius * end.cos(),
                        center[1] + radius * end.sin(),
                    ]);
                    s.cur.extend_from_slice(&pts);
                }
            }
            12 => {
                i += 1;
                let dx = sbyte(data.get(i).copied().unwrap_or(0));
                i += 1;
                let dy = sbyte(data.get(i).copied().unwrap_or(0));
                i += 1;
                let bulge = sbyte(data.get(i).copied().unwrap_or(0));
                s.arc(dx, dy, bulge);
            }
            13 => {
                while i + 1 < data.len() {
                    i += 1;
                    let dx = sbyte(data.get(i).copied().unwrap_or(0));
                    i += 1;
                    let dy = sbyte(data.get(i).copied().unwrap_or(0));
                    if dx == 0.0 && dy == 0.0 || i + 1 >= data.len() {
                        break;
                    }
                    i += 1;
                    let bulge = sbyte(data.get(i).copied().unwrap_or(0));
                    s.arc(dx, dy, bulge);
                }
            }
            14 => {
                s.clear_pending();
                // Vertical-only flag: in horizontal layout skip the next command.
                if self.font_type != ShxType::Bigfont {
                    i = skip_code(data, i + 1);
                }
            }
            _ => {}
        }
        i
    }

    fn subshape(&self, data: &[u8], mut i: usize, s: &mut State) -> usize {
        let code = match self.font_type {
            ShxType::Unifont => {
                i += 1;
                let hi = data.get(i).copied().unwrap_or(0) as u32;
                i += 1;
                let lo = data.get(i).copied().unwrap_or(0) as u32;
                (hi << 8) | lo
            }
            _ => {
                i += 1;
                data.get(i).copied().unwrap_or(0) as u32
            }
        };
        if code == 0 {
            return i;
        }
        if let Some(child) = self.data.get(&code) {
            let child_shape = self.parse_shape(child, true, false);
            let factor = if self.font_type == ShxType::Shapes && !self.data.contains_key(&0) {
                s.scale
            } else if self.height > 0.0 {
                s.scale * self.height / self.height
            } else {
                s.scale
            };
            if s.cur.len() > 1 {
                s.polylines.push(std::mem::take(&mut s.cur));
            }
            let base = s.current;
            for poly in child_shape.polylines {
                let mapped: Vec<[f64; 2]> = poly
                    .iter()
                    .map(|p| [base[0] + p[0] * factor, base[1] + p[1] * factor])
                    .collect();
                s.polylines.push(mapped);
            }
            s.current = [
                base[0] + child_shape.last[0] * factor,
                base[1] + child_shape.last[1] * factor,
            ];
            s.cur.clear();
            if s.pen {
                s.cur.push(s.current);
            }
        }
        i
    }
}
/// Interpreter state.
pub(crate) struct State {
    pub(crate) current: [f64; 2],
    polylines: Vec<Vec<[f64; 2]>>,
    cur: Vec<[f64; 2]>,
    stack: Vec<[f64; 2]>,
    pen: bool,
    scale: f64,
    pub(crate) explicit: bool,
    pending: bool,
    flush_on_end: bool,
}
pub(crate) struct Shape {
    pub(crate) polylines: Vec<Vec<[f64; 2]>>,
    pub(crate) last: [f64; 2],
    pub(crate) explicit: bool,
}
impl State {
    pub(crate) fn new(initial_pen_down: bool, flush_on_end: bool) -> Self {
        let mut state = State {
            current: [0.0, 0.0],
            polylines: Vec::new(),
            cur: Vec::new(),
            stack: Vec::new(),
            pen: initial_pen_down,
            scale: 1.0,
            explicit: false,
            pending: false,
            flush_on_end,
        };
        if initial_pen_down {
            state.cur.push([0.0, 0.0]);
        }
        state
    }

    pub(crate) fn vector(&mut self, cmd: u8) {
        let len = (cmd >> 4) as f64;
        let dir = cmd & 15;
        let v = direction(dir);
        self.current[0] += v[0] * len * self.scale;
        self.current[1] += v[1] * len * self.scale;
        if self.pen {
            self.cur.push(self.current);
        }
    }

    fn arc(&mut self, dx: f64, dy: f64, bulge: f64) {
        let start = self.current;
        let end = [start[0] + dx * self.scale, start[1] + dy * self.scale];
        if self.pen {
            if bulge == 0.0 {
                self.cur.push(end);
            } else {
                let pts = tessellate_bulge(start, end, bulge / 127.0);
                self.cur.extend_from_slice(&pts[1..]);
            }
        }
        self.current = end;
    }

    pub(crate) fn clear_pending(&mut self) {
        self.pending = false;
    }

    pub(crate) fn finalize(&mut self) {
        if !self.pending {
            return;
        }
        let has_ink = self.cur.len() > 1 || self.polylines.iter().any(|p| p.len() >= 2);
        if self.current[0].abs() > 1e-6 || !has_ink {
            self.explicit = true;
        }
    }

    pub(crate) fn finish_polylines(&self) -> Vec<Vec<[f64; 2]>> {
        let mut out = self.polylines.clone();
        if self.cur.len() > 1 {
            out.push(self.cur.clone());
        }
        out
    }
}
pub(crate) fn direction(dir: u8) -> [f64; 2] {
    match dir {
        0 => [1.0, 0.0],
        1 => [1.0, 0.5],
        2 => [1.0, 1.0],
        3 => [0.5, 1.0],
        4 => [0.0, 1.0],
        5 => [-0.5, 1.0],
        6 => [-1.0, 1.0],
        7 => [-1.0, 0.5],
        8 => [-1.0, 0.0],
        9 => [-1.0, -0.5],
        10 => [-1.0, -1.0],
        11 => [-0.5, -1.0],
        12 => [0.0, -1.0],
        13 => [0.5, -1.0],
        14 => [1.0, -1.0],
        _ => [1.0, -0.5],
    }
}
pub(crate) fn resolve_advance(
    polylines: &[Vec<[f64; 2]>],
    last_x: f64,
    explicit: bool,
    cell_width: f64,
) -> f64 {
    let has_ink = polylines.iter().any(|p| p.len() >= 2);
    if explicit {
        return last_x;
    }
    if !has_ink {
        return cell_width * 0.2;
    }
    let max_x = polylines
        .iter()
        .flat_map(|p| p.iter().map(|q| q[0]))
        .fold(f64::NEG_INFINITY, f64::max);
    let min_x = polylines
        .iter()
        .flat_map(|p| p.iter().map(|q| q[0]))
        .fold(f64::INFINITY, f64::min);
    let padding = cell_width * 0.2;
    if min_x < -1e-6 {
        max_x.max(cell_width / 2.0) + padding
    } else {
        max_x + padding
    }
}
