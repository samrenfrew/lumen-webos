use crate::anim::Spring;
use crate::draw::{Drop, Shape};
use crate::look::Look;
use std::f32::consts::FRAC_PI_2;

pub const DOWN: f32 = FRAC_PI_2;
pub const UP: f32 = -FRAC_PI_2;

#[derive(Clone, Copy, Debug)]
pub struct Bead {
    pub lift: Spring,
    pub press: Spring,
    pub tail: Spring,
    pub tail_at: f32,
    pub swell: Spring,
    pub swell_at: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub cx: f32,
    pub cy: f32,
    pub hw: f32,
    pub hh: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    start: u32,
    ms: f32,
    from: (f32, f32),
    to: (f32, f32),
    size: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub start: u32,
    pub ms: f32,
    pub x: f32,
    pub from: f32,
    pub to: f32,
    pub size: f32,
    pub rising: bool,
}

fn since(now: u32, start: u32) -> f32 {
    now.wrapping_sub(start) as i32 as f32
}

fn bend(e: &[f32; 4], t: f32) -> f32 {
    crate::anim::eased(e, t)
}

impl Bead {
    pub fn still(lift: f32) -> Bead {
        Bead { lift: Spring::still(lift), press: Spring::still(0.0), tail: Spring::still(0.0), tail_at: 0.0, swell: Spring::still(0.0), swell_at: 0.0 }
    }

    pub fn busy(&self, now: u32) -> bool {
        self.lift.busy(now) || self.press.busy(now) || self.tail.busy(now) || self.swell.busy(now)
    }

    pub fn shape(&self, r: Rect, focus: f32, alpha: f32, now: u32) -> Shape {
        Shape {
            cx: r.cx,
            cy: r.cy,
            hw: r.hw,
            hh: r.hh,
            radius: 0.0,
            focus,
            alpha,
            list: false,
            tail: (self.tail_at, self.tail.at(now)),
            swell: (self.swell_at, self.swell.at(now)),
        }
    }

    pub fn ink_offset(&self, now: u32) -> (f32, f32) {
        let (t, s) = (self.tail.at(now), self.swell.at(now));
        (self.tail_at.cos() * t * 0.18 + self.swell_at.cos() * s * 0.3, self.tail_at.sin() * t * 0.18 + self.swell_at.sin() * s * 0.3)
    }

    pub fn press(&mut self, depth: f32, look: &Look, now: u32) {
        self.press.kick(depth, look.row_press_ms, look.row_press_bounce, now);
    }

    pub fn bump(&mut self, angle: f32, r: f32, look: &Look, now: u32) {
        self.swell_at = angle;
        self.swell.to(look.cc_flare * r * 0.8, 110.0, 0.0, now);
        self.swell.to_after(110.0, 0.0, look.cc_drag_ms * 1.6, look.cc_wobble, now);
    }

    pub fn drip(&mut self, r: f32, look: &Look, now: u32) -> f32 {
        let wait = look.cc_drip_ms;
        self.tail_at = DOWN;
        self.tail.to(look.cc_drip * r, wait, 0.0, now);
        self.tail.to_after(wait, 0.0, wait * 3.5, look.cc_wobble, now);
        self.swell_at = UP;
        self.swell.to_after(wait, look.cc_flare * r * 0.5, 110.0, 0.0, now);
        self.swell.to_after(wait + 110.0, 0.0, 520.0, look.cc_wobble, now);
        wait
    }

    pub fn take_back(&mut self, r: f32, wait: f32, look: &Look, now: u32) {
        self.tail_at = DOWN;
        self.tail.to_after(wait, look.cc_reach * r * 1.4, 130.0, 0.0, now);
        self.tail.to_after(wait + 140.0, 0.0, 420.0, look.cc_wobble, now);
        self.swell_at = UP;
        self.swell.to_after(wait + 140.0, look.cc_flare * r, 110.0, 0.0, now);
        self.swell.to_after(wait + 250.0, 0.0, 600.0, look.cc_wobble, now);
    }
}

fn edge(r: Rect, ex: f32, ey: f32) -> f32 {
    ex.abs() * r.hw + ey.abs() * r.hh
}

pub fn hand_over(a: &mut Bead, b: &mut Bead, ra: Rect, rb: Rect, look: &Look, now: u32) -> Option<Bridge> {
    let d = look.cc_drag_ms;
    let (dx, dy) = (rb.cx - ra.cx, rb.cy - ra.cy);
    let length = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ex, ey) = (dx / length, dy / length);
    let (r_a, r_b) = (ra.hw.min(ra.hh), rb.hw.min(rb.hh));
    let ahead = ey.atan2(ex);
    a.tail_at = ahead;
    a.tail.to(look.cc_tail * r_a, d * 0.5, 0.0, now);
    a.tail.to_after(d * 0.45, 0.0, d * 1.6, look.cc_wobble, now);
    a.lift.to(0.0, d * 1.2, 0.0, now);
    b.tail_at = (-ey).atan2(-ex);
    b.tail.to_after(d * 0.2, look.cc_reach * r_b, d * 0.35, 0.0, now);
    b.tail.to_after(d * 0.62, 0.0, d * 0.9, look.cc_wobble, now);
    b.swell_at = ahead;
    b.swell.to_after(d * 0.62, look.cc_flare * r_b, d * 0.3, 0.0, now);
    b.swell.to_after(d * 0.95, 0.0, d * 2.0, look.cc_wobble, now);
    b.lift.to_after(d * 0.62, 1.0, look.row_lift_ms, look.row_lift_bounce, now);
    (look.cc_bridge > 0.01).then(|| Bridge {
        start: now.wrapping_add((d * 0.1) as u32),
        ms: d * 0.7,
        from: (ra.cx + ex * (edge(ra, ex, ey) - 8.0), ra.cy + ey * (edge(ra, ex, ey) - 8.0)),
        to: (rb.cx - ex * (edge(rb, ex, ey) - 8.0), rb.cy - ey * (edge(rb, ex, ey) - 8.0)),
        size: look.cc_bridge * r_a.min(r_b).min(34.0),
    })
}

impl Bridge {
    pub fn drop_at(&self, now: u32) -> Drop {
        let t = since(now, self.start) / self.ms;
        if !(0.0..=1.0).contains(&t) {
            return Drop::default();
        }
        let e = bend(&[0.45, 0.0, 0.55, 1.0], t);
        Drop {
            x: self.from.0 + (self.to.0 - self.from.0) * e,
            y: self.from.1 + (self.to.1 - self.from.1) * e,
            r: self.size * (std::f32::consts::PI * t).sin().powf(0.8),
        }
    }

    pub fn busy(&self, now: u32) -> bool {
        since(now, self.start) <= self.ms
    }
}

impl Fall {
    pub fn drop_at(&self, now: u32) -> Drop {
        let u = since(now, self.start) / self.ms;
        if !(0.0..=2.2).contains(&u) {
            return Drop::default();
        }
        let k = u.clamp(0.0, 1.0);
        let y = self.from + (self.to - self.from) * if self.rising { bend(&[0.3, 0.0, 0.6, 1.0], k) } else { bend(&[0.5, 0.0, 0.9, 0.6], k) };
        let mut r = if self.rising { self.size * (k * 3.0).min(1.0) } else { self.size * (1.0 - 0.25 * k) };
        if u > 1.0 {
            r *= 1.0 - ((u - 1.0) / 0.9).clamp(0.0, 1.0);
        }
        Drop { x: self.x, y, r: r.max(0.0) }
    }

    pub fn busy(&self, now: u32) -> bool {
        since(now, self.start) <= self.ms * 2.2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(cx: f32) -> Rect {
        Rect { cx, cy: 93.0, hw: 29.0, hh: 29.0 }
    }

    #[test]
    fn the_button_you_leave_points_at_the_next_and_the_next_reaches_back_then_takes_focus() {
        let look = Look::defaults();
        let (mut a, mut b) = (Bead::still(1.0), Bead::still(0.0));
        let bridge = hand_over(&mut a, &mut b, rect(100.0), rect(174.0), &look, 1000);
        assert!(a.tail_at.abs() < 1e-3, "the left button points right");
        assert!((b.tail_at.abs() - std::f32::consts::PI).abs() < 1e-3, "the right button reaches back left");
        let d = look.cc_drag_ms;
        assert!(a.tail.at(1000 + (d * 0.4) as u32) > 5.0);
        assert!(b.tail.at(1000 + (d * 0.45) as u32) > 2.0);
        assert!(b.lift.at(1000 + (d * 0.5) as u32) < 0.05, "focus lands only when the drop arrives");
        assert!(b.lift.at(1000 + (d * 0.62 + look.row_lift_ms) as u32) > 0.8);
        assert!(!a.busy(1000 + 6000) && !b.busy(1000 + 6000));
        let bridge = bridge.expect("a bead runs between the buttons");
        let mid = bridge.drop_at(1000 + (d * 0.45) as u32);
        assert!(mid.r > 3.0 && mid.x > 100.0 && mid.x < 174.0);
        assert_eq!(bridge.drop_at(1000 + (d * 2.0) as u32).r, 0.0);
    }

    #[test]
    fn a_drip_falls_from_the_button_to_where_the_panel_lands() {
        let fall = Fall { start: 0, ms: 120.0, x: 10.0, from: 140.0, to: 160.0, size: 12.0, rising: false };
        assert!(fall.drop_at(0).y <= 140.5);
        assert!((fall.drop_at(120).y - 160.0).abs() < 0.5);
        assert_eq!(fall.drop_at(400).r, 0.0);
        assert!(!fall.busy(400));
    }
}
