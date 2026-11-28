use crate::anim::{Anim, Curve, Spring, EASE_SCROLL};
use crate::draw::Draw;
use crate::ffi::*;
use crate::gfx::{Tex, DESIGN_H, DESIGN_W};
use crate::guide::Guide;
use crate::look::Look;
use crate::settings_screen::SettingsScreen;

const EASE_SCROLL_BACKWARDS: Curve = [1.0 - EASE_SCROLL[2], 1.0 - EASE_SCROLL[3], 1.0 - EASE_SCROLL[0], 1.0 - EASE_SCROLL[1]];
const WHOLE: [f32; 4] = [0.0, 0.0, DESIGN_W, DESIGN_H];

pub enum Leaving {
    Settings(Box<SettingsScreen>),
    Guide(Box<Guide>),
}

pub struct Curtain {
    shown: Anim,
    waiting_until: Option<u32>,
    began: u32,
    bands: usize,
    pub leaving: Option<Leaving>,
    layer: Tex,
    drawn: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrive {
    pub dy: f32,
    pub alpha: f32,
    pub stretch: f32,
}

pub fn strips(x: f32, w: f32, top: f32, first_bottom: f32, step: f32) -> Vec<[f32; 4]> {
    let mut out = vec![[x, top, w, first_bottom - top]];
    let mut y = first_bottom;
    while y < DESIGN_H {
        out.push([x, y, w, step]);
        y += step;
    }
    if let Some(last) = out.last_mut() {
        last[3] = DESIGN_H - last[1];
    }
    out
}

fn gap_ms(look: &Look, count: usize) -> f32 {
    if count < 2 {
        return 0.0;
    }
    look.arrive_stagger_ms.min(look.arrive_spread_ms / (count - 1) as f32)
}

fn spring(look: &Look) -> Spring {
    let mut s = Spring::still(0.0);
    s.to(1.0, look.arrive_ms, look.arrive_bounce, 0);
    s
}

pub fn arrival(look: &Look, k: usize, count: usize, since_ms: f32) -> Arrive {
    let local = since_ms - k as f32 * gap_ms(look, count);
    if local < 0.0 {
        return Arrive { dy: look.arrive_rise, alpha: 0.0, stretch: 0.0 };
    }
    let s = spring(look);
    let (at, speed) = (s.at(local as u32), s.speed(local as u32));
    let omega = std::f32::consts::TAU / (look.arrive_ms.max(1.0) / 1000.0);
    Arrive {
        dy: look.arrive_rise * (1.0 - at),
        alpha: (local / look.arrive_fade_ms).min(1.0),
        stretch: look.arrive_stretch * (speed / (0.5 * omega)).clamp(-1.0, 1.2),
    }
}

pub fn arrived(look: &Look, count: usize, since_ms: f32) -> bool {
    let last = since_ms - count.saturating_sub(1) as f32 * gap_ms(look, count);
    last >= look.arrive_ms
}

pub fn placed([x, y, w, h]: [f32; 4], a: &Arrive) -> [f32; 4] {
    let nh = h * (1.0 + a.stretch);
    let top = if a.stretch >= 0.0 { y + a.dy } else { y + a.dy + h - nh };
    [x, top, w, nh]
}

impl Curtain {
    pub fn opening(from: Option<Curtain>, wait_ms: Option<f32>, look: &Look, now: u32) -> Curtain {
        let layer = from.map(|c| c.layer).unwrap_or_default();
        let mut c = Curtain { shown: Anim::still(0.0), waiting_until: None, began: now, bands: 1, leaving: None, layer, drawn: false };
        match wait_ms {
            Some(ms) => c.waiting_until = Some(now.wrapping_add(ms as u32)),
            None => c.start(look, now),
        }
        c
    }

    pub fn closing(from: Option<Curtain>, leaving: Leaving, look: &Look, now: u32) -> Curtain {
        let (shown, layer) = from.map(|c| (c.shown(now), c.layer)).unwrap_or((1.0, Tex::default()));
        let mut c = Curtain { shown: Anim::still(shown), waiting_until: None, began: now, bands: 1, leaving: Some(leaving), layer, drawn: false };
        c.shown.go(0.0, look.screen_out_ms * shown, &EASE_SCROLL_BACKWARDS, now);
        c
    }

    fn start(&mut self, look: &Look, now: u32) {
        self.began = now;
        self.shown.go(1.0, look.screen_in_ms, &EASE_SCROLL, now);
    }

    pub fn ready(&mut self, look: &Look, now: u32) {
        if self.waiting_until.take().is_some() {
            self.start(look, now);
        }
    }

    pub fn tick(&mut self, look: &Look, now: u32) {
        if self.waiting_until.is_some_and(|at| now.wrapping_sub(at) as i32 >= 0) {
            self.ready(look, now);
        }
    }

    pub fn waiting(&self) -> bool {
        self.waiting_until.is_some()
    }

    fn since(&self, now: u32) -> f32 {
        (now.wrapping_sub(self.began) as i32).max(0) as f32
    }

    pub fn done(&self, look: &Look, now: u32) -> bool {
        !self.waiting() && !self.shown.busy(now) && (self.leaving.is_some() || arrived(look, self.bands, self.since(now)))
    }

    pub fn shown(&self, now: u32) -> f32 {
        if self.waiting() { 0.0 } else { self.shown.at(now) }
    }

    pub fn layer(&mut self, d: &Draw) -> Tex {
        if self.layer.tex == 0 {
            self.layer = d.gfx.blank(DESIGN_W as i32, DESIGN_H as i32);
        }
        self.layer
    }

    pub fn needs_drawing(&mut self) -> bool {
        let first = !self.drawn;
        self.drawn = true;
        self.leaving.is_none() || first
    }

    pub fn show(&mut self, d: &Draw, bands: &[[f32; 4]], now: u32) {
        let shown = self.shown(now);
        d.gfx.into_screen();
        unsafe {
            glEnable(GL_BLEND);
            glBlendFuncSeparate(GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ZERO, GL_ONE);
        }
        d.picture(d.veil_backdrop, 0.0, 0.0, DESIGN_W, DESIGN_H, shown);
        if self.leaving.is_some() {
            return d.picture_part(self.layer, WHOLE, [0.0, d.look.screen_drop * (1.0 - shown), DESIGN_W, DESIGN_H], shown);
        }
        self.bands = bands.len().max(1);
        let since = self.since(now);
        for (k, band) in bands.iter().enumerate() {
            let a = arrival(&d.look, k, bands.len(), since);
            if a.alpha > 0.0 {
                d.picture_part(self.layer, *band, placed(*band, &a), a.alpha);
            }
        }
    }

    pub fn free(mut self, d: &Draw) {
        d.gfx.free(&mut self.layer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_cover_the_screen_from_their_top_to_the_bottom_edge_without_gaps() {
        let s = strips(100.0, 500.0, 170.0, 261.0, 84.0);
        assert_eq!(s[0], [100.0, 170.0, 500.0, 91.0]);
        for pair in s.windows(2) {
            assert_eq!(pair[0][1] + pair[0][3], pair[1][1]);
        }
        let last = s.last().unwrap();
        assert_eq!(last[1] + last[3], DESIGN_H);
    }

    #[test]
    fn rows_arrive_one_after_another_and_all_have_landed_within_about_half_a_second() {
        let look = Look::defaults();
        let first = arrival(&look, 0, 12, 60.0);
        let fifth = arrival(&look, 4, 12, 60.0);
        assert!(first.alpha > 0.0 && first.dy < look.arrive_rise);
        assert_eq!(fifth.alpha, 0.0);
        assert!(!arrived(&look, 12, 300.0));
        assert!(arrived(&look, 12, 540.0));
        let landed = arrival(&look, 11, 12, 540.0);
        assert!(landed.dy.abs() < 0.5 && landed.stretch.abs() < 0.002 && landed.alpha == 1.0, "{landed:?}");
    }

    #[test]
    fn a_row_overshoots_its_place_then_settles_back() {
        let look = Look::defaults();
        let lowest = (0..600).map(|ms| arrival(&look, 0, 1, ms as f32).dy).fold(f32::MAX, f32::min);
        assert!(lowest < -0.5, "it rises past its place");
    }

    #[test]
    fn a_row_is_stretched_tall_while_it_rises_and_squashed_as_it_comes_back() {
        let look = Look::defaults();
        let rising = arrival(&look, 0, 1, 40.0);
        assert!(rising.stretch > 0.0);
        let band = [0.0, 100.0, 50.0, 80.0];
        let p = placed(band, &rising);
        assert!(p[3] > 80.0 && (p[1] - (100.0 + rising.dy)).abs() < 0.01, "stretching keeps its top edge leading");
        let squash = (0..600).map(|ms| arrival(&look, 0, 1, ms as f32).stretch).fold(f32::MAX, f32::min);
        assert!(squash < 0.0);
    }

    #[test]
    fn the_guide_stays_hidden_until_its_channel_is_known_or_the_wait_runs_out() {
        let look = Look::defaults();
        let mut c = Curtain::opening(None, Some(look.guide_wait_ms), &look, 1000);
        c.tick(&look, 1200);
        assert_eq!(c.shown(1200), 0.0);
        assert!(!c.done(&look, 1200));
        c.ready(&look, 1250);
        assert!(c.shown(1300) > 0.0);
        assert!(c.done(&look, 1250 + 2000));

        let mut slow = Curtain::opening(None, Some(look.guide_wait_ms), &look, 1000);
        slow.tick(&look, 1000 + look.guide_wait_ms as u32);
        assert!(!slow.waiting());
    }

    #[test]
    fn closing_part_way_through_opening_goes_back_from_where_it_was() {
        let look = Look::defaults();
        let half = (look.screen_in_ms / 2.0) as u32;
        let open = Curtain::opening(None, None, &look, 0);
        let was = open.shown(half);
        let leaving = Leaving::Guide(Box::new(Guide::new(false, false, 0)));
        let closing = Curtain::closing(Some(open), leaving, &look, half);
        assert!((closing.shown(half) - was).abs() < 0.001);
        assert!(closing.done(&look, half + (look.screen_out_ms * was) as u32 + 1));
    }
}
