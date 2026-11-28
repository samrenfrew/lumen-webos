use crate::anim::Spring;
use crate::look::Look;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Box2 {
    pub cx: f32,
    pub cy: f32,
    pub w: f32,
    pub h: f32,
}

pub struct FolderMotion {
    x: Spring,
    y: Spring,
    ink: Spring,
    apps: Vec<Spring>,
    pub from: (f32, f32),
    pub open: bool,
}

impl FolderMotion {
    pub fn shut() -> FolderMotion {
        FolderMotion { x: Spring::still(0.0), y: Spring::still(0.0), ink: Spring::still(0.0), apps: Vec::new(), from: (0.0, 0.0), open: false }
    }

    pub fn open(&mut self, from: (f32, f32), count: usize, look: &Look, quick: bool, now: u32) {
        let (ms, wait) = if quick { (1.0, 0.0) } else { (look.folder_open_ms, 1.0) };
        self.open = true;
        self.from = from;
        self.x.to(1.0, ms, look.folder_open_bounce, now);
        self.y.to_after(look.folder_squash_ms * wait, 1.0, ms, look.folder_open_bounce, now);
        self.ink.to_after(look.folder_ink_wait_ms * wait, 1.0, if quick { 1.0 } else { 200.0 }, 0.0, now);
        self.apps = (0..count).map(|_| Spring::still(0.0)).collect();
        for (i, app) in self.apps.iter_mut().enumerate() {
            app.to_after((look.folder_ink_wait_ms + i as f32 * look.folder_stagger_ms) * wait, 1.0, ms * 0.8, look.folder_open_bounce, now);
        }
    }

    pub fn close(&mut self, to: (f32, f32), look: &Look, quick: bool, now: u32) {
        let (ms, wait) = if quick { (1.0, 0.0) } else { (look.folder_close_ms, 1.0) };
        self.open = false;
        self.from = to;
        self.ink.to(0.0, if quick { 1.0 } else { 110.0 }, 0.0, now);
        for app in self.apps.iter_mut() {
            app.to(0.0, if quick { 1.0 } else { 160.0 }, 0.0, now);
        }
        self.y.to_after(70.0 * wait, 0.0, ms, 0.0, now);
        self.x.to_after((70.0 + look.folder_squash_ms) * wait, 0.0, ms, 0.0, now);
    }

    pub fn grown(&self, now: u32) -> (f32, f32) {
        (self.x.at(now).max(0.0), self.y.at(now).max(0.0))
    }

    pub fn shown(&self, now: u32) -> f32 {
        let (fx, fy) = self.grown(now);
        (fx + fy) / 2.0
    }

    pub fn ink(&self, now: u32) -> f32 {
        self.ink.at(now).clamp(0.0, 1.0)
    }

    pub fn app(&self, at: usize, now: u32) -> f32 {
        self.apps.get(at).map_or(1.0, |s| s.at(now))
    }

    pub fn busy(&self, now: u32) -> bool {
        self.x.busy(now) || self.y.busy(now) || self.ink.busy(now) || self.apps.iter().any(|s| s.busy(now))
    }

    pub fn place(&self, panel: Box2, tile: Box2, now: u32) -> Box2 {
        let (fx, fy) = self.grown(now);
        between(panel, tile, fx, fy)
    }
}

pub fn between(panel: Box2, tile: Box2, fx: f32, fy: f32) -> Box2 {
    Box2 {
        cx: tile.cx + (panel.cx - tile.cx) * fx,
        cy: tile.cy + (panel.cy - tile.cy) * fy,
        w: tile.w + (panel.w - tile.w) * fx,
        h: tile.h + (panel.h - tile.h) * fy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANEL: Box2 = Box2 { cx: 960.0, cy: 400.0, w: 760.0, h: 300.0 };
    const TILE: Box2 = Box2 { cx: 300.0, cy: 900.0, w: 240.0, h: 144.0 };

    #[test]
    fn the_folder_starts_as_its_tile_and_lands_as_the_panel() {
        assert_eq!(between(PANEL, TILE, 0.0, 0.0), TILE);
        assert_eq!(between(PANEL, TILE, 1.0, 1.0), PANEL);
    }

    #[test]
    fn opening_widens_before_it_grows_tall_and_the_apps_arrive_one_after_another() {
        let look = Look::defaults();
        let mut m = FolderMotion::shut();
        m.open((300.0, 900.0), 3, &look, false, 1000);
        let (fx, fy) = m.grown(1000 + look.folder_squash_ms as u32);
        assert!(fx > fy + 0.01);
        let early = 1000 + (look.folder_ink_wait_ms + look.folder_stagger_ms * 0.5) as u32;
        assert!(m.app(0, early) > m.app(1, early) && m.app(1, early) >= m.app(2, early));
        assert!(m.ink(1000) < 0.01);
        let settled = 1000 + 6000;
        assert!((m.shown(settled) - 1.0).abs() < 0.01 && (m.app(2, settled) - 1.0).abs() < 0.01);
    }

    #[test]
    fn closing_shrinks_back_into_the_tile_and_stops_drawing() {
        let look = Look::defaults();
        let mut m = FolderMotion::shut();
        m.open((300.0, 900.0), 2, &look, false, 0);
        m.close((300.0, 900.0), &look, false, 3000);
        let (fx, fy) = m.grown(3000 + 70 + look.folder_squash_ms as u32);
        assert!(fy < fx, "height goes first, so it pinches shut");
        assert!(m.shown(9000) < 0.002 && !m.busy(9000));
    }

    #[test]
    fn with_reduced_motion_the_folder_opens_and_closes_at_once() {
        let look = Look::defaults();
        let mut m = FolderMotion::shut();
        m.open((0.0, 0.0), 4, &look, true, 0);
        assert!(m.shown(20) > 0.99 && m.app(3, 20) > 0.99 && m.ink(20) > 0.99);
        m.close((0.0, 0.0), &look, true, 100);
        assert!(m.shown(120) < 0.01);
    }
}
