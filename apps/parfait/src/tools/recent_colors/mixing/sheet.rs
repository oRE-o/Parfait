//! Session-local test paper. At most 12 previous/next sheets in total.
use super::Ink;
use std::collections::VecDeque;

pub(super) const W: usize = 288;
pub(super) const H: usize = 192;
const LIMIT: usize = 12;
const WHITE: Ink = [255; 3];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Tool {
    Paint,
    Blend,
    Erase,
    Pick,
}

#[derive(Clone)]
pub(crate) struct MixedSheet(Vec<Ink>);

impl Default for MixedSheet {
    fn default() -> Self {
        Self(vec![WHITE; W * H])
    }
}

struct Stroke {
    tool: Tool,
    radius: f32,
    ink: Ink,
    last: [f32; 2],
    remaining: f32,
    changed: bool,
}

#[derive(Default)]
pub(super) struct Paper {
    pub(super) sheet: MixedSheet,
    undo: VecDeque<MixedSheet>,
    redo: Vec<MixedSheet>,
    stroke: Option<Stroke>,
    dirty: Option<[usize; 4]>,
}

fn mix(a: Ink, b: Ink, t: f32) -> Ink {
    std::array::from_fn(|i| {
        (a[i] as f32 + t * (b[i] as f32 - a[i] as f32)).round() as u8
    })
}
fn bounds([x, y]: [f32; 2], r: f32) -> [usize; 4] {
    [
        (x - r).floor() as usize,
        (y - r).floor() as usize,
        ((x + r).ceil() as usize).min(W),
        ((y + r).ceil() as usize).min(H),
    ]
}

impl Paper {
    pub(super) fn from_sheet(sheet: MixedSheet) -> Self {
        Self {
            sheet,
            undo: VecDeque::new(),
            redo: Vec::new(),
            stroke: None,
            dirty: None,
        }
    }

    pub(super) fn active(&self) -> bool {
        self.stroke.is_some()
    }
    pub(super) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub(super) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn save(&mut self) {
        self.redo.clear();
        if self.undo.len() == LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(self.sheet.clone());
    }

    pub(super) fn clear(&mut self) {
        self.end();
        if self.sheet.0.iter().any(|&c| c != WHITE) {
            self.save();
            self.sheet.0.fill(WHITE);
            self.dirty = Some([0, 0, W, H]);
        }
    }

    pub(super) fn history(&mut self, forward: bool) {
        self.end();
        if forward {
            let Some(next) = self.redo.pop() else { return };
            self.undo.push_back(std::mem::replace(&mut self.sheet, next));
        } else {
            let Some(previous) = self.undo.pop_back() else { return };
            self.redo.push(std::mem::replace(&mut self.sheet, previous));
        }
        self.dirty = Some([0, 0, W, H]);
    }

    pub(super) fn sample(&self, [x, y]: [f32; 2]) -> Ink {
        self.sheet.0[(y as usize).min(H - 1) * W + (x as usize).min(W - 1)]
    }

    pub(super) fn begin(
        &mut self,
        tool: Tool,
        diameter: u8,
        ink: Ink,
        point: [f32; 2],
    ) {
        let radius = f32::from(diameter.clamp(4, 96)) * 0.5;
        let mut stroke = Stroke {
            tool,
            radius,
            ink,
            last: point,
            remaining: radius * 0.25,
            changed: false,
        };
        self.dab(&mut stroke, point, true);
        self.stroke = Some(stroke);
    }

    pub(super) fn end(&mut self) {
        self.stroke = None;
    }

    // Carry residual distance across events, so input sampling frequency
    // doesn't dictate how quickly the brush picks up the second color.
    pub(super) fn extend(&mut self, point: [f32; 2]) {
        let Some(mut s) = self.stroke.take() else { return };
        let [x, y] = s.last;
        let (dx, dy) = (point[0] - x, point[1] - y);
        let distance = dx.hypot(dy);
        while s.remaining <= distance {
            let f = s.remaining / distance;
            self.dab(&mut s, [x + dx * f, y + dy * f], false);
            s.remaining += s.radius * 0.25;
        }
        s.remaining -= distance;
        s.last = point;
        self.stroke = Some(s);
    }

    fn dab(&mut self, s: &mut Stroke, [x, y]: [f32; 2], first: bool) {
        let r = s.radius;
        let [l, t, right, bottom] = bounds([x, y], r + 0.5);
        if s.tool == Tool::Blend {
            // Sample unmodified paint under the inner tip before depositing.
            let mut sum = [0_u32; 3];
            let mut n = 0;
            let [x0, y0, x1, y1] = bounds([x, y], r * 0.5);
            for j in y0..y1 {
                for i in x0..x1 {
                    if (i as f32 + 0.5 - x).powi(2)
                        + (j as f32 + 0.5 - y).powi(2)
                        > r * r * 0.25
                    {
                        continue;
                    }
                    for (v, c) in sum.iter_mut().zip(self.sheet.0[j * W + i]) {
                        *v += u32::from(c);
                    }
                    n += 1;
                }
            }
            if n == 0 {
                return;
            }
            let sampled = sum.map(|v| ((v + n / 2) / n) as u8);
            s.ink = if first { sampled } else { mix(s.ink, sampled, 0.18) };
        }
        let ink = if s.tool == Tool::Erase { WHITE } else { s.ink };
        let mut changed = false;
        for j in t..bottom {
            for i in l..right {
                let k = j * W + i;
                let old = self.sheet.0[k];
                if old == ink {
                    continue;
                }
                let dist2 =
                    (i as f32 + 0.5 - x).powi(2) + (j as f32 + 0.5 - y).powi(2);
                if dist2 >= (r + 0.5).powi(2) {
                    continue;
                }
                let alpha = if s.tool == Tool::Blend {
                    (1. - dist2 / (r * r)).max(0.) * 0.43
                } else {
                    (r + 0.5 - dist2.sqrt()).clamp(0., 1.)
                };
                let new = mix(old, ink, alpha);
                if new == old {
                    continue;
                }
                if !s.changed {
                    self.save();
                    s.changed = true;
                }
                self.sheet.0[k] = new;
                changed = true;
            }
        }
        if changed {
            let [a, b, c, d] = self.dirty.unwrap_or([W, H, 0, 0]);
            self.dirty =
                Some([l.min(a), t.min(b), right.max(c), bottom.max(d)]);
        }
    }

    pub(super) fn pixels(
        &mut self,
        full: bool,
    ) -> Option<([usize; 2], [usize; 2], Vec<u8>)> {
        let dirty = self.dirty.take();
        let [l, t, right, bottom] = if full { [0, 0, W, H] } else { dirty? };
        let size = [right - l, bottom - t];
        let mut rgb = Vec::with_capacity(size[0] * size[1] * 3);
        for row in t..bottom {
            rgb.extend_from_slice(
                self.sheet.0[row * W + l..row * W + right].as_flattened(),
            );
        }
        Some(([l, t], size, rgb))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RED: Ink = [255, 0, 0];
    const BLUE: Ink = [0, 0, 255];

    #[test]
    fn continuous_mixing_matches_split_events_and_partial_upload() {
        let mut paper = Paper::default();
        assert!(paper.pixels(false).is_none());
        paper.begin(Tool::Paint, 40, RED, [0., 80.]);
        paper.extend([144., 80.]);
        paper.begin(Tool::Paint, 40, BLUE, [144., 80.]);
        paper.extend([288., 80.]);
        let (_, _, mut prior) = paper.pixels(true).unwrap();
        let mut second = Paper::from_sheet(paper.sheet.clone());
        for p in [&mut paper, &mut second] {
            p.begin(Tool::Blend, 32, WHITE, [70., 80.]);
        }
        paper.extend([230., 80.]);
        for i in 71..=230 {
            second.extend([i as f32, 80.]);
        }
        assert_eq!(paper.sheet.0, second.sheet.0);
        let [red, green, blue] = paper.sample([142., 80.]);
        assert!(red > 0 && blue > 0 && green == 0);
        let ([x, y], [w, h], delta) = paper.pixels(false).unwrap();
        assert!(w < W && h < H);
        for (j, row) in delta.chunks_exact(w * 3).enumerate() {
            let start = ((j + y) * W + x) * 3;
            prior[start..start + w * 3].copy_from_slice(row);
        }
        assert_eq!(prior, paper.pixels(true).unwrap().2);
        assert!(paper.pixels(false).is_none());
    }

    #[test]
    fn undo_redo_limit_clear_and_noop_preserve_the_right_snapshot() {
        let mut p = Paper::default();
        p.begin(Tool::Erase, 20, RED, [0., 0.]);
        assert!(!p.can_undo());
        for i in 0..20 {
            p.begin(Tool::Paint, 20, [i; 3], [288., 192.]);
        }
        for _ in 0..20 {
            p.history(false);
        }
        assert_eq!(p.redo.len(), LIMIT);
        assert_eq!(p.sample([288., 192.]), [7; 3]);
        p.begin(Tool::Paint, 10, [7; 3], [288., 192.]);
        assert!(p.can_redo());
        p.history(true);
        p.clear();
        assert!(!p.can_redo());
        assert_eq!(p.sample([288., 192.]), WHITE);
        p.history(false);
        assert_eq!(p.sample([288., 192.]), [8; 3]);
    }
}
