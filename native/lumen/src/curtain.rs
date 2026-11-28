use crate::anim::{Anim, Curve, EASE_SCROLL};
use crate::ffi::*;
use crate::gfx::{Tex, DESIGN_H, DESIGN_W};
use crate::guide::Guide;
use crate::look::Look;
use crate::settings_screen::SettingsScreen;

const EASE_SCROLL_BACKWARDS: Curve = [1.0 - EASE_SCROLL[2], 1.0 - EASE_SCROLL[3], 1.0 - EASE_SCROLL[0], 1.0 - EASE_SCROLL[1]];

pub enum Leaving {
    Settings(Box<SettingsScreen>),
    Guide(Box<Guide>),
}

pub struct Curtain {
    shown: Anim,
    waiting_until: Option<u32>,
    pub leaving: Option<Leaving>,
    layer: Tex,
    drawn: bool,
}

pub fn placed(shown: f32, zoom: f32) -> (f32, [f32; 4]) {
    let scale = 1.0 + zoom * (1.0 - shown);
    let (w, h) = (DESIGN_W * scale, DESIGN_H * scale);
    (shown, [(DESIGN_W - w) / 2.0, (DESIGN_H - h) / 2.0, w, h])
}

impl Curtain {
    pub fn opening(from: Option<Curtain>, wait_ms: Option<f32>, look: &Look, now: u32) -> Curtain {
        let (shown, layer) = from.map(|c| (c.shown.at(now), c.layer)).unwrap_or_default();
        let mut c = Curtain { shown: Anim::still(shown), waiting_until: None, leaving: None, layer, drawn: false };
        match wait_ms {
            Some(ms) => c.waiting_until = Some(now.wrapping_add(ms as u32)),
            None => c.shown.go(1.0, look.screen_in_ms, &EASE_SCROLL, now),
        }
        c
    }

    pub fn closing(from: Option<Curtain>, leaving: Leaving, look: &Look, now: u32) -> Curtain {
        let (shown, layer) = from.map(|c| (if c.waiting_until.is_some() { 0.0 } else { c.shown.at(now) }, c.layer)).unwrap_or((1.0, Tex::default()));
        let mut c = Curtain { shown: Anim::still(shown), waiting_until: None, leaving: Some(leaving), layer, drawn: false };
        c.shown.go(0.0, look.screen_out_ms * shown, &EASE_SCROLL_BACKWARDS, now);
        c
    }

    pub fn ready(&mut self, look: &Look, now: u32) {
        if self.waiting_until.take().is_some() {
            self.shown.go(1.0, look.screen_in_ms, &EASE_SCROLL, now);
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

    pub fn done(&self, now: u32) -> bool {
        self.waiting_until.is_none() && !self.shown.busy(now)
    }

    pub fn shown(&self, now: u32) -> f32 {
        if self.waiting() { 0.0 } else { self.shown.at(now) }
    }

    pub fn layer(&mut self, d: &crate::draw::Draw) -> Tex {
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

    pub fn show(&self, d: &crate::draw::Draw, now: u32) {
        let (alpha, [x, y, w, h]) = placed(self.shown(now), d.look.screen_zoom);
        d.gfx.into_screen();
        unsafe {
            glEnable(GL_BLEND);
            glBlendFuncSeparate(GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ZERO, GL_ONE);
        }
        d.picture(self.layer, x, y, w, h, alpha);
    }

    pub fn free(mut self, d: &crate::draw::Draw) {
        d.gfx.free(&mut self.layer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_starts_a_little_larger_and_settles_to_fill_the_screen_exactly() {
        assert_eq!(placed(1.0, 0.04), (1.0, [0.0, 0.0, DESIGN_W, DESIGN_H]));
        let (alpha, [x, y, w, h]) = placed(0.0, 0.04);
        assert_eq!(alpha, 0.0);
        assert!(x < 0.0 && y < 0.0 && w > DESIGN_W && h > DESIGN_H);
        assert!((x + w / 2.0 - DESIGN_W / 2.0).abs() < 0.01);
    }

    #[test]
    fn the_guide_stays_hidden_until_its_channel_is_known_or_the_wait_runs_out() {
        let look = Look::defaults();
        let mut c = Curtain::opening(None, Some(look.guide_wait_ms), &look, 1000);
        c.tick(&look, 1200);
        assert_eq!(c.shown(1200), 0.0);
        assert!(!c.done(1200));
        c.ready(&look, 1250);
        assert!(c.shown(1300) > 0.0);
        assert!(c.done(1250 + look.screen_in_ms as u32));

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
        assert!(closing.done(half + (look.screen_out_ms * was) as u32 + 1));
    }
}
