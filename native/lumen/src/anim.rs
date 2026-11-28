pub type Curve = [f32; 4];
pub static EASE: Curve = [0.25, 0.1, 0.25, 1.0];
pub static EASE_VEIL: Curve = [0.45, 0.0, 0.55, 1.0];
pub static EASE_OUT: Curve = [0.0, 0.0, 0.58, 1.0];
pub static EASE_SCROLL: Curve = [0.2, 0.7, 0.2, 1.0];

#[derive(Clone, Copy)]
pub struct Anim {
    from: f32,
    to: f32,
    start: u32,
    dur: u32,
    ease: Curve,
}

fn bezier(a: f32, b: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
}

pub fn eased(e: &Curve, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let (mut lo, mut hi, mut t) = (0.0f32, 1.0f32, x);
    for _ in 0..20 {
        if bezier(e[0], e[2], t) < x {
            lo = t;
        } else {
            hi = t;
        }
        t = (lo + hi) / 2.0;
    }
    bezier(e[1], e[3], t)
}

impl Anim {
    pub fn still(value: f32) -> Anim {
        Anim { from: value, to: value, start: 0, dur: 0, ease: EASE }
    }

    fn since(&self, now: u32) -> i32 {
        now.wrapping_sub(self.start) as i32
    }

    pub fn at(&self, now: u32) -> f32 {
        let since = self.since(now);
        if self.dur == 0 || since >= self.dur as i32 {
            return self.to;
        }
        if since <= 0 {
            return self.from;
        }
        self.from + (self.to - self.from) * eased(&self.ease, since as f32 / self.dur as f32)
    }

    pub fn to_value(&self) -> f32 {
        self.to
    }

    pub fn busy(&self, now: u32) -> bool {
        self.dur != 0 && self.since(now) < self.dur as i32
    }

    pub fn go(&mut self, to: f32, ms: f32, ease: &Curve, now: u32) {
        self.go_after(0.0, to, ms, ease, now);
    }

    pub fn go_after(&mut self, wait_ms: f32, to: f32, ms: f32, ease: &Curve, now: u32) {
        if self.to == to {
            return;
        }
        self.from = self.at(now);
        self.to = to;
        self.start = now.wrapping_add(wait_ms as u32);
        self.dur = (ms as u32).max(1);
        self.ease = *ease;
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn set(&mut self, value: f32) {
        self.from = value;
        self.to = value;
        self.dur = 0;
    }
}

#[derive(Clone, Copy, Debug)]
struct Swing {
    start: u32,
    from: f32,
    speed: f32,
    to: f32,
    omega: f32,
    zeta: f32,
}

impl Swing {
    fn resting(value: f32) -> Swing {
        Swing { start: 0, from: value, speed: 0.0, to: value, omega: 0.0, zeta: 1.0 }
    }

    fn state(&self, now: u32) -> (f32, f32) {
        let t = (now.wrapping_sub(self.start) as i32).max(0) as f32 / 1000.0;
        if self.omega <= 0.0 {
            return (self.to, 0.0);
        }
        let (w, z, e0, v0) = (self.omega, self.zeta, self.from - self.to, self.speed);
        if z < 0.999 {
            let wd = w * (1.0 - z * z).sqrt();
            let (a, b) = (e0, (v0 + z * w * e0) / wd);
            let fade = (-z * w * t).exp();
            let (c, s) = ((wd * t).cos(), (wd * t).sin());
            let e = fade * (a * c + b * s);
            let v = fade * ((b * wd - z * w * a) * c - (a * wd + z * w * b) * s);
            (self.to + e, v)
        } else {
            let (a, b) = (e0, v0 + w * e0);
            let fade = (-w * t).exp();
            (self.to + (a + b * t) * fade, (b - w * (a + b * t)) * fade)
        }
    }

    fn after(&self, now: u32, to: f32, ms: f32, bounce: f32) -> Swing {
        let (from, speed) = self.state(now);
        Swing { start: now, from, speed, to, omega: std::f32::consts::TAU / (ms.max(1.0) / 1000.0), zeta: 1.0 - bounce.clamp(0.0, 0.95) }
    }

    fn still_at(&self, now: u32) -> bool {
        let (x, v) = self.state(now);
        let reach = (self.from - self.to).abs().max(self.speed.abs() / self.omega.max(1.0)).max(1e-3);
        (x - self.to).abs() < reach * 2e-3 && v.abs() < reach * self.omega.max(1.0) * 2e-3
    }
}

#[derive(Clone, Copy, Debug)]
struct Step {
    at: u32,
    to: f32,
    ms: f32,
    bounce: f32,
    kick: bool,
}

const STEPS: usize = 4;

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    now: Swing,
    next: [Option<Step>; STEPS],
}

impl Spring {
    pub fn still(value: f32) -> Spring {
        Spring { now: Swing::resting(value), next: [None; STEPS] }
    }

    fn swing_at(&self, now: u32) -> Swing {
        let mut swing = self.now;
        for step in self.next.iter().flatten() {
            if (now.wrapping_sub(step.at) as i32) < 0 {
                break;
            }
            swing = Self::apply(&swing, step);
        }
        swing
    }

    fn apply(swing: &Swing, step: &Step) -> Swing {
        if step.kick {
            let mut next = swing.after(step.at, swing.to, step.ms, step.bounce);
            next.speed += step.to * next.omega * 1.6;
            next
        } else {
            swing.after(step.at, step.to, step.ms, step.bounce)
        }
    }

    fn tidy(&mut self, now: u32) {
        self.now = self.swing_at(now);
        let left: Vec<Step> = self.next.iter().flatten().filter(|s| (now.wrapping_sub(s.at) as i32) < 0).copied().collect();
        self.next = [None; STEPS];
        for (slot, step) in self.next.iter_mut().zip(left) {
            *slot = Some(step);
        }
    }

    fn queue(&mut self, step: Step) {
        let mut steps: Vec<Step> = self.next.iter().flatten().copied().collect();
        steps.push(step);
        steps.sort_by_key(|s| s.at.wrapping_sub(self.now.start) as i32);
        if steps.len() > STEPS {
            steps.remove(0);
        }
        self.next = [None; STEPS];
        for (slot, step) in self.next.iter_mut().zip(steps) {
            *slot = Some(step);
        }
    }

    pub fn at(&self, now: u32) -> f32 {
        self.swing_at(now).state(now).0
    }

    pub fn speed(&self, now: u32) -> f32 {
        self.swing_at(now).state(now).1
    }

    pub fn target(&self) -> f32 {
        self.next.iter().flatten().filter(|s| !s.kick).last().map_or(self.now.to, |s| s.to)
    }

    pub fn busy(&self, now: u32) -> bool {
        self.next.iter().flatten().any(|s| (now.wrapping_sub(s.at) as i32) < 0) || !self.swing_at(now).still_at(now)
    }

    pub fn to(&mut self, to: f32, ms: f32, bounce: f32, now: u32) {
        self.tidy(now);
        self.next = [None; STEPS];
        self.now = self.now.after(now, to, ms, bounce);
    }

    pub fn to_after(&mut self, wait: f32, to: f32, ms: f32, bounce: f32, now: u32) {
        if wait <= 0.0 {
            return self.to(to, ms, bounce, now);
        }
        self.tidy(now);
        self.queue(Step { at: now.wrapping_add(wait as u32), to, ms, bounce, kick: false });
    }

    pub fn kick(&mut self, amount: f32, ms: f32, bounce: f32, now: u32) {
        self.kick_after(0.0, amount, ms, bounce, now);
    }

    pub fn kick_after(&mut self, wait: f32, amount: f32, ms: f32, bounce: f32, now: u32) {
        self.tidy(now);
        let step = Step { at: now.wrapping_add(wait.max(0.0) as u32), to: amount, ms, bounce, kick: true };
        if wait <= 0.0 {
            self.now = Self::apply(&self.now, &step);
        } else {
            self.queue(step);
        }
    }

    pub fn set(&mut self, value: f32) {
        *self = Spring::still(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_starts_at_zero_ends_at_one_and_never_goes_back() {
        for curve in [&EASE_VEIL, &EASE_OUT, &EASE_SCROLL, &EASE] {
            assert_eq!(eased(curve, 0.0), 0.0);
            assert_eq!(eased(curve, 1.0), 1.0);
            let mut last = 0.0;
            for step in 1..=100 {
                let at = eased(curve, step as f32 / 100.0);
                assert!(at >= last - 1e-4, "{curve:?} goes back at {step}");
                last = at;
            }
        }
    }

    #[test]
    fn an_animation_turned_round_mid_way_carries_on_from_where_it_was() {
        let mut slide = Anim::still(0.0);
        slide.go(1.0, 600.0, &EASE_SCROLL, 1000);
        let mid_way = slide.at(1300);
        assert!(mid_way > 0.0 && mid_way < 1.0);
        slide.go(0.0, 600.0, &EASE_SCROLL, 1300);
        assert_eq!(slide.at(1300), mid_way);
        assert!(slide.busy(1899));
        assert!(!slide.busy(1900));
        assert_eq!(slide.at(1900), 0.0);
    }

    #[test]
    fn a_delayed_animation_holds_its_value_and_counts_as_moving_until_it_starts() {
        let mut fade = Anim::still(1.0);
        fade.go_after(150.0, 0.0, 220.0, &EASE, 1000);
        assert_eq!(fade.at(1100), 1.0);
        assert!(fade.busy(1100));
        assert!(fade.at(1260) < 1.0);
        assert_eq!(fade.at(1370), 0.0);
        assert!(!fade.busy(1370));
    }

    #[test]
    fn an_animation_still_works_when_the_millisecond_clock_wraps_round() {
        let mut slide = Anim::still(0.0);
        slide.go(1.0, 600.0, &EASE, u32::MAX - 100);
        assert!(slide.busy(200));
        assert_eq!(slide.at(500), 1.0);
    }

    #[test]
    fn a_spring_with_no_bounce_settles_on_its_target_without_passing_it() {
        let mut s = Spring::still(0.0);
        s.to(1.0, 300.0, 0.0, 1000);
        let mut last = 0.0;
        for t in (1000..2000).step_by(10) {
            let x = s.at(t);
            assert!(x <= 1.0 + 1e-4 && x >= last - 1e-4);
            last = x;
        }
        assert!((s.at(2000) - 1.0).abs() < 1e-3);
        assert!(!s.busy(2500));
    }

    #[test]
    fn a_bouncy_spring_overshoots_then_settles() {
        let mut s = Spring::still(0.0);
        s.to(1.0, 300.0, 0.4, 0);
        let peak = (0..600).map(|t| s.at(t)).fold(0.0f32, f32::max);
        assert!(peak > 1.05, "peak {peak}");
        assert!((s.at(3000) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_spring_turned_round_keeps_its_place_and_its_speed() {
        let mut s = Spring::still(0.0);
        s.to(1.0, 400.0, 0.0, 0);
        let (here, just_before) = (s.at(100), s.at(99));
        s.to(0.0, 400.0, 0.0, 100);
        assert!((s.at(100) - here).abs() < 1e-4);
        assert!(s.at(101) > here.min(just_before) - 1e-3, "keeps moving forward for a moment");
    }

    #[test]
    fn a_spring_holds_until_its_wait_is_over_then_runs_each_step_in_turn() {
        let mut s = Spring::still(0.0);
        s.to_after(100.0, 1.0, 200.0, 0.0, 1000);
        s.to_after(600.0, 0.0, 200.0, 0.0, 1000);
        assert_eq!(s.at(1050), 0.0);
        assert!(s.busy(1050));
        assert!(s.at(1500) > 0.9);
        assert!(s.at(2600).abs() < 1e-2);
        assert_eq!(s.target(), 0.0);
    }

    #[test]
    fn a_kick_moves_a_spring_away_and_lets_it_come_back() {
        let mut s = Spring::still(0.0);
        s.kick(1.0, 300.0, 0.3, 0);
        let peak = (0..400).map(|t| s.at(t)).fold(0.0f32, f32::max);
        assert!(peak > 0.3, "peak {peak}");
        assert!(s.at(4000).abs() < 1e-3);
        assert!(!s.busy(4000));
    }

    #[test]
    fn a_spring_set_to_a_value_rests_there() {
        let mut s = Spring::still(0.0);
        s.to(5.0, 200.0, 0.3, 0);
        s.set(2.0);
        assert_eq!(s.at(10), 2.0);
        assert!(!s.busy(10));
    }
}
