use crate::compose::{self, Placed};
use crate::draw::{Decoded, Draw, Style};
use crate::ffi::*;
use crate::gfx::{Tex, DESIGN_H, DESIGN_W};
use crate::home::Key;
use crate::picker::{self, Picker, Wants};
use crate::settings::Forecast;
use crate::text::Shadow;
use crate::weather::{self, Weather};
use crate::note;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const FADE_IN_MS: u32 = 600;
const FADE_OUT_MS: u32 = 500;
const CROSSFADE_MS: u32 = 2400;
const STEP_MS: u32 = 600;
const SHOW_ANYWAY_MS: u32 = 8000;
const FETCH_LEAD_MS: u32 = 10_000;
const RETRY_MS: u32 = 5000;
const SERVER_COPY_WAITS: u32 = 15;
const ZOOM_PER_MINUTE: f32 = 0.04;
const ZOOM_MOST: f32 = 0.1;
const ZOOM_FRAME_MS: u32 = 100;
const SHADE_H: f32 = 520.0;
const SHADE_STOPS: [(f32, f32); 6] = [(0.0, 0.0), (0.25, 0.03), (0.45, 0.09), (0.65, 0.17), (0.82, 0.24), (1.0, 0.28)];
const LEFT: f32 = 125.0;
const RIGHT: f32 = DESIGN_W - 125.0;
const BOTTOM: f32 = DESIGN_H - 72.0;
const CLOCK_LEFT: f32 = LEFT - 6.0;
const CLOCK_BASELINE: f32 = 992.0;
pub const PERIOD_GAP: f32 = 10.0;
pub const PERIOD_RISE: f32 = CLOCK_BASELINE - PERIOD_BASELINE;
const PERIOD_BASELINE: f32 = 989.0;
const DATE_BASELINE: f32 = 988.0;
const WEATHER_BASELINE: f32 = 943.0;
const WEATHER_ICON: f32 = 36.0;
const WEATHER_ICON_TOP: f32 = 913.6;
const ROW_BOTTOM: f32 = BOTTOM - 12.0;
const CAST_COL: f32 = 72.0;
const CAST_GAP: f32 = 6.0;
const CAST_ICON: f32 = 30.0;
const CAST_HEIGHT: f32 = 103.8;
const CAST_HOURS: usize = 6;
const RAIN_LIKELY: i32 = 50;
const INK: [f32; 3] = [0.933, 0.933, 0.933];
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const RAIN_BLUE: [f32; 3] = [0.486, 0.769, 1.0];

const TIME_SHADOW: [Shadow; 1] = [Shadow { drop: 4, blur: 24, strength: 0.28 }];
const STATUS_SHADOW: [Shadow; 2] = [Shadow { drop: 1, blur: 16, strength: 0.5 }, Shadow { drop: 0, blur: 2, strength: 0.22 }];
pub const TIME: Style = Style { px: 120, weight: "600-clock", spacing_em: 0.0, feature: "case", ink: INK, shadows: &TIME_SHADOW };
pub const TIME_TNUM: Style = Style { feature: "tnum", ..TIME };
pub const PERIOD: Style = Style { px: 32, weight: "400", spacing_em: -0.012, feature: "", ink: INK, shadows: &TIME_SHADOW };
const LINE: Style = Style { px: 32, weight: "500", spacing_em: -0.012, feature: "", ink: INK, shadows: &STATUS_SHADOW };
const CAST_TEMP: Style = Style { px: 26, weight: "600", spacing_em: -0.011, feature: "", ink: WHITE, shadows: &STATUS_SHADOW };
const CAST_TIME: Style = Style { px: 18, weight: "400", spacing_em: -0.011, feature: "", ink: WHITE, shadows: &STATUS_SHADOW };
const CAST_BIG: Style = Style { px: 56, weight: "600", spacing_em: -0.011, feature: "", ink: WHITE, shadows: &STATUS_SHADOW };
const CAST_NOTE: Style = Style { px: 22, weight: "500", spacing_em: -0.011, feature: "", ink: WHITE, shadows: &STATUS_SHADOW };
const RAIN_NOTE: Style = Style { ink: RAIN_TEXT, ..CAST_NOTE };
const RAIN_PERCENT: Style = Style { ink: RAIN_TEXT, ..CAST_TIME };
const RAIN_TEXT: [f32; 3] = [0.659, 0.847, 1.0];
const LARGE_COL: f32 = 76.0;
pub const LARGE_HOURS: usize = 7;
const LARGE_HOURS_H: f32 = 18.0 * 1.2 + 2.0 + 3.0 + 32.0 + 3.0 + 26.0 * 1.2 + 8.0 + 46.0;
const DATE_LINE: f32 = 32.0 * 1.2;
const CLOCK_BELOW: f32 = BOTTOM - CLOCK_BASELINE;
const CLOCK_H: f32 = 130.0;

fn line_of(px: i32) -> f32 {
    px as f32 * 1.2
}

fn baseline_in(px: i32, line_h: f32) -> f32 {
    (line_h - 1.19 * px as f32) / 2.0 + 0.95 * px as f32
}

static OPENED: AtomicU64 = AtomicU64::new(0);
static PICKER: Mutex<Option<Picker>> = Mutex::new(None);

pub type Deliver = Arc<dyn Fn(u64, Option<Decoded>) + Send + Sync>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Outcome {
    Stay,
    Close,
}

pub struct Setup {
    pub app_dir: String,
    pub wants: Wants,
    pub seconds: u32,
    pub night: bool,
    pub reduce_motion: bool,
    pub alone: bool,
    pub fetch: bool,
}

pub struct Saver {
    pub id: u64,
    setup: Setup,
    deliver: Deliver,
    photo_ms: u32,
    opened_at: u32,
    shown: Tex,
    shown_at: Option<u32>,
    shown_since: u32,
    zoom_frame_at: u32,
    incoming: Tex,
    previous: Tex,
    ahead: Tex,
    stepped_from: Option<(Tex, u32, u32, u32)>,
    swap_at: u32,
    leaving_at: Option<u32>,
    ask_at: Option<u32>,
    asking: bool,
    pub clock: (String, String, String),
    pub twenty_four_hour: bool,
    pub weather: Option<Weather>,
    pub weather_line: bool,
    pub forecast: Forecast,
    pub unix_now: u64,
}

pub fn zoom_after(ms: u32) -> f32 {
    (ms as f32 / 60_000.0 * ZOOM_PER_MINUTE).min(ZOOM_MOST)
}

pub fn clock_spot(d: &mut Draw, weather: Option<&Weather>, forecast: Forecast, unix_now: u64, twenty_four_hour: bool) -> (f32, f32) {
    let Some(w) = weather.filter(|_| forecast == Forecast::Large) else { return (CLOCK_LEFT, CLOCK_BASELINE) };
    let hours = weather::hours_ahead(w, unix_now, LARGE_HOURS);
    let need = if hours.is_empty() { 0.0 } else { Large::lay_out(d, w, &hours, twenty_four_hour).height + 8.0 };
    let row2 = 14.0 + DATE_LINE;
    let extra = ((need - CLOCK_H - row2) / 2.0).max(0.0);
    (CLOCK_LEFT, BOTTOM - row2 - extra - CLOCK_BELOW)
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn showing_flag() -> String {
    format!("{}/showing", picker::state_dir())
}

fn hour_text(t: &str, twenty_four_hour: bool) -> String {
    let hour: u32 = t.get(11..13).and_then(|h| h.parse().ok()).unwrap_or(0);
    if twenty_four_hour {
        format!("{hour:02}:00")
    } else {
        format!("{} {}", if hour % 12 == 0 { 12 } else { hour % 12 }, if hour < 12 { "AM" } else { "PM" })
    }
}

pub fn shade_alpha(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    SHADE_STOPS.windows(2).find(|w| t <= w[1].0).map_or(SHADE_STOPS[5].1, |w| w[0].1 + (w[1].1 - w[0].1) * (t - w[0].0) / (w[1].0 - w[0].0))
}

fn fetch(setup: &Setup, w: i32, h: i32, then: impl FnOnce(Option<Decoded>) + Send + 'static) {
    let (app_dir, wants, night) = (setup.app_dir.clone(), setup.wants.clone(), setup.night);
    std::thread::spawn(move || {
        for _ in 0..SERVER_COPY_WAITS {
            if !wants.immich || std::path::Path::new(&picker::own_server_copy()).exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let Ok(mut held) = PICKER.lock() else { return then(None) };
        let picker = held.get_or_insert_with(|| Picker::for_screensaver(&app_dir, wants.clone()));
        picker.set_wants(wants);
        let Some(pic) = picker.next() else { return then(None) };
        drop(held);
        let began = std::time::Instant::now();
        let placed: Vec<Placed> = pic.photos.iter().map(|p| Placed { picture: &p.picture, x: p.x, y: p.y }).collect();
        let frame = compose::frame(&placed, w, h, night);
        note!("saver: {} composed in {} ms", pic.id, began.elapsed().as_millis());
        then(frame);
    });
}

impl Saver {
    pub fn new(setup: Setup, deliver: Deliver, now: u32) -> Saver {
        let photo_ms = setup.seconds.max(5) * 1000;
        let fetching = setup.fetch;
        Saver {
            id: OPENED.fetch_add(1, Ordering::Relaxed) + 1,
            setup,
            deliver,
            photo_ms,
            opened_at: now,
            shown: Tex::default(),
            shown_at: None,
            shown_since: now,
            zoom_frame_at: now,
            incoming: Tex::default(),
            previous: Tex::default(),
            ahead: Tex::default(),
            stepped_from: None,
            swap_at: 0,
            leaving_at: None,
            ask_at: fetching.then_some(now),
            asking: false,
            clock: (String::new(), String::new(), String::new()),
            twenty_four_hour: true,
            weather: None,
            weather_line: true,
            forecast: Forecast::Off,
            unix_now: 0,
        }
    }

    fn fade_ms(&self, ms: u32) -> u32 {
        if self.setup.reduce_motion { 1 } else { ms }
    }

    fn ask(&mut self, w: i32, h: i32) {
        self.asking = true;
        self.ask_at = None;
        let (id, deliver) = (self.id, self.deliver.clone());
        fetch(&self.setup, w, h, move |frame| deliver(id, frame));
    }

    pub fn arrived(&mut self, d: &mut Draw, frame: Option<Decoded>, now: u32) {
        self.asking = false;
        let Some(frame) = frame.filter(|_| self.leaving_at.is_none()) else {
            self.ask_at = Some(now + RETRY_MS);
            return;
        };
        let began = std::time::Instant::now();
        let picture = d.gfx.upload_rgba(&frame.rgba, frame.w, frame.h);
        note!("saver: upload {} ms", began.elapsed().as_millis());
        if self.shown.tex == 0 {
            self.shown = picture;
            self.shown_since = now;
            if self.shown_at.is_none() {
                self.show(now);
            }
            self.swap_at = now + self.photo_ms;
            self.ask_at = Some(self.next_ask());
        } else {
            d.gfx.free(&mut self.incoming);
            self.incoming = picture;
            self.swap_at = self.swap_at.max(now);
            self.ask_at = None;
        }
    }

    fn next_ask(&self) -> u32 {
        self.swap_at.saturating_sub(FETCH_LEAD_MS.min(self.photo_ms))
    }

    fn show(&mut self, now: u32) {
        self.shown_at = Some(now);
        let _ = std::fs::write(showing_flag(), format!("{}\n", std::process::id()));
        note!("saver: first picture {} ms after it opened", now.wrapping_sub(self.opened_at));
    }

    pub fn tick(&mut self, d: &mut Draw, now: u32) -> Option<u32> {
        if self.shown_at.is_none() && now.wrapping_sub(self.opened_at) >= SHOW_ANYWAY_MS {
            self.show(now);
            self.swap_at = now + self.photo_ms;
        }
        let crossfade = self.fade_ms(CROSSFADE_MS);
        if self.gone_back() && now >= self.swap_at {
            self.step_forward(now, CROSSFADE_MS);
        }
        if !self.gone_back() && self.incoming.tex != 0 && now >= self.swap_at + crossfade {
            self.take_incoming(d, now);
        }
        if self.stepped_from.is_some_and(|(_, _, at, ms)| now >= at + ms) {
            self.stepped_from = None;
        }
        if self.leaving_at.is_none() && !self.asking && self.incoming.tex == 0 && self.ask_at.is_some_and(|at| now >= at) {
            self.ask(DESIGN_W as i32, DESIGN_H as i32);
        }
        let zoom_frame = self.zooms().then_some(self.zoom_frame_at.max(now + 1));
        let step_end = self.stepped_from.map(|(_, _, at, ms)| at + ms);
        let mut next = [self.ask_at, (self.shown_at.is_none()).then_some(self.opened_at + SHOW_ANYWAY_MS), (self.incoming.tex != 0 || self.gone_back()).then_some(self.swap_at), zoom_frame, step_end];
        next.sort();
        next.into_iter().flatten().find(|&at| at > now).map(|at| at - now)
    }

    fn take_incoming(&mut self, d: &mut Draw, now: u32) {
        d.gfx.free(&mut self.previous);
        self.previous = std::mem::take(&mut self.shown);
        self.shown = std::mem::take(&mut self.incoming);
        self.shown_since = self.swap_at;
        self.swap_at = now + self.photo_ms;
        self.ask_at = Some(self.next_ask());
    }

    fn gone_back(&self) -> bool {
        self.ahead.tex != 0
    }

    fn step_back(&mut self, d: &mut Draw, now: u32) {
        if !self.gone_back() && self.incoming.tex != 0 && now >= self.swap_at {
            self.take_incoming(d, now);
        }
        if self.gone_back() || self.previous.tex == 0 {
            return;
        }
        self.stepped_from = Some((self.shown, self.shown_since, now, self.fade_ms(STEP_MS)));
        self.ahead = std::mem::replace(&mut self.shown, std::mem::take(&mut self.previous));
        self.shown_since = now;
        self.swap_at = now + self.photo_ms;
        note!("saver: back to the last photo");
    }

    fn step_forward(&mut self, now: u32, ms: u32) {
        if !self.gone_back() {
            return;
        }
        self.stepped_from = Some((self.shown, self.shown_since, now, self.fade_ms(ms)));
        self.previous = std::mem::replace(&mut self.shown, std::mem::take(&mut self.ahead));
        self.shown_since = now;
        self.swap_at = now + self.photo_ms;
        if self.incoming.tex == 0 && !self.asking {
            self.ask_at = Some(self.next_ask().max(now));
        }
        note!("saver: forward to the photo it came back from");
    }

    fn zooms(&self) -> bool {
        !self.setup.reduce_motion && self.shown.tex != 0
    }

    pub fn zoom_frame_due(&mut self, now: u32) -> bool {
        if !self.zooms() || now < self.zoom_frame_at {
            return false;
        }
        self.zoom_frame_at = now + ZOOM_FRAME_MS;
        true
    }

    fn zoomed(&self, picture: Tex, since: u32, now: u32, alpha: f32, d: &Draw) {
        let grown = if self.setup.reduce_motion { 0.0 } else { zoom_after(now.saturating_sub(since)) };
        let (w, h) = (DESIGN_W * (1.0 + grown), DESIGN_H * (1.0 + grown));
        d.picture(picture, (DESIGN_W - w) / 2.0, (DESIGN_H - h) / 2.0, w, h, alpha);
    }

    pub fn let_go(&mut self, d: &mut Draw) {
        d.gfx.free(&mut self.shown);
        d.gfx.free(&mut self.incoming);
        d.gfx.free(&mut self.previous);
        d.gfx.free(&mut self.ahead);
        self.stepped_from = None;
        let _ = std::fs::remove_file(showing_flag());
    }

    pub fn key(&mut self, d: &mut Draw, key: Key, now: u32) -> Outcome {
        if self.shown.tex != 0 && self.leaving_at.is_none() {
            match key {
                Key::Left => self.step_back(d, now),
                Key::Right => self.step_forward(now, STEP_MS),
                _ => return self.close_on_key(now),
            }
            return Outcome::Stay;
        }
        self.close_on_key(now)
    }

    fn close_on_key(&mut self, now: u32) -> Outcome {
        if self.shown_at.is_none() || self.setup.reduce_motion {
            return Outcome::Close;
        }
        if self.leaving_at.is_none() {
            self.leaving_at = Some(now);
            let _ = std::fs::remove_file(showing_flag());
            note!("saver: a key, leaving");
        }
        Outcome::Stay
    }

    pub fn done(&self, now: u32) -> bool {
        self.leaving_at.is_some_and(|at| now.wrapping_sub(at) >= FADE_OUT_MS)
    }

    fn scene(&self, now: u32) -> f32 {
        let Some(shown_at) = self.shown_at else { return 0.0 };
        let mut scene = ease(now.wrapping_sub(shown_at) as f32 / self.fade_ms(FADE_IN_MS) as f32);
        if let Some(at) = self.leaving_at {
            scene *= 1.0 - ease(now.wrapping_sub(at) as f32 / FADE_OUT_MS as f32);
        }
        scene
    }

    pub fn covers(&self, now: u32) -> bool {
        self.scene(now) >= 1.0
    }

    pub fn moving(&self, now: u32) -> bool {
        let fading_in = self.shown_at.is_some_and(|at| now.wrapping_sub(at) < self.fade_ms(FADE_IN_MS) + 50);
        let crossfading = !self.gone_back() && self.incoming.tex != 0 && now >= self.swap_at;
        fading_in || crossfading || self.stepped_from.is_some() || self.leaving_at.is_some()
    }

    #[cfg(feature = "dev")]
    pub fn where_now(&self, now: u32) -> serde_json::Value {
        serde_json::json!({"screen": "saver", "focused": [], "alone": self.setup.alone, "showing": self.shown_at.is_some(), "leaving": self.leaving_at.is_some(), "next_in_ms": self.swap_at.saturating_sub(now), "photos_held": [self.shown.tex != 0, self.incoming.tex != 0], "gone_back": self.gone_back(), "can_go_back": self.previous.tex != 0})
    }

    pub fn draw(&mut self, d: &mut Draw, now: u32, over_home: bool) {
        d.pictures.next_frame();
        d.gfx.into_screen();
        unsafe {
            if !over_home {
                glClearColor(0.0, 0.0, 0.0, if self.setup.alone { 0.0 } else { 1.0 });
                glClear(GL_COLOR_BUFFER_BIT);
            }
            glEnable(GL_BLEND);
            glBlendFuncSeparate(GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
        }
        let scene = self.scene(now);
        if scene <= 0.0 {
            return;
        }
        d.p.dim.activate();
        d.p.dim.set1(c"u_alpha", scene);
        d.gfx.quad(&d.p.dim, 0.0, 0.0, DESIGN_W, DESIGN_H);
        if self.shown.tex != 0 {
            self.zoomed(self.shown, self.shown_since, now, scene, d);
        }
        if let Some((from, since, at, ms)) = self.stepped_from {
            let left = 1.0 - ease(now.saturating_sub(at) as f32 / ms as f32);
            if left > 0.0 {
                self.zoomed(from, since, now, scene * left, d);
            }
        }
        if !self.gone_back() && self.incoming.tex != 0 && now >= self.swap_at {
            let cross = ease(now.saturating_sub(self.swap_at) as f32 / self.fade_ms(CROSSFADE_MS) as f32);
            self.zoomed(self.incoming, self.swap_at, now, scene * cross, d);
        }
        let shade = Self::shade(d);
        d.picture(shade, 0.0, DESIGN_H - SHADE_H, DESIGN_W, SHADE_H, scene);
        self.draw_status(d, scene);
    }

    fn shade(d: &mut Draw) -> Tex {
        if let Some(p) = d.pictures.find("saver:shade") {
            return p;
        }
        let h = SHADE_H as usize;
        let rgba: Vec<u8> = (0..h).flat_map(|y| {
            let a = (shade_alpha((y as f32 + 0.5) / h as f32) * 255.0 + 0.5) as u8;
            [0, 0, 0, a].repeat(4)
        }).collect();
        let picture = d.gfx.upload_rgba(&rgba, 4, h as i32);
        d.keep("saver:shade", picture);
        picture
    }

    fn draw_status(&mut self, d: &mut Draw, alpha: f32) {
        let (time, period, date) = self.clock.clone();
        let time_style = if d.fonts.is_sf("600-clock") { TIME } else { TIME_TNUM };
        if self.forecast == Forecast::Large {
            if let Some(w) = self.weather.clone() {
                let hours = weather::hours_ahead(&w, self.unix_now, LARGE_HOURS);
                let large = (!hours.is_empty()).then(|| Large::lay_out(d, &w, &hours, self.twenty_four_hour));
                let clock_baseline = clock_spot(d, Some(&w), self.forecast, self.unix_now, self.twenty_four_hour).1;
                if let Some(t) = d.text(&time, &time_style) {
                    t.draw(d, CLOCK_LEFT, clock_baseline, alpha);
                    if let Some(p) = d.text(&period, &PERIOD) {
                        p.draw(d, CLOCK_LEFT + t.advance + PERIOD_GAP, clock_baseline - 3.0, alpha);
                    }
                }
                if let Some(t) = d.text(&date, &LINE) {
                    t.draw(d, LEFT + 2.0, BOTTOM - DATE_LINE + baseline_in(32, DATE_LINE), alpha);
                }
                if let Some(l) = large {
                    l.draw(d, &w, &hours, self.twenty_four_hour, RIGHT, BOTTOM - 8.0, alpha);
                }
                return;
            }
        }
        let mut clock_w = 0.0;
        if let Some(t) = d.text(&time, &time_style) {
            t.draw(d, CLOCK_LEFT, CLOCK_BASELINE, alpha);
            clock_w = t.advance;
            if let Some(p) = d.text(&period, &PERIOD) {
                p.draw(d, CLOCK_LEFT + t.advance + PERIOD_GAP, PERIOD_BASELINE, alpha);
                clock_w += PERIOD_GAP + p.advance;
            }
        }
        let mut row_w = 0.0f32;
        if let Some(t) = d.text(&date, &LINE) {
            t.draw(d, RIGHT - t.advance, DATE_BASELINE, alpha);
            row_w = t.advance;
        }
        let large = self.forecast == Forecast::Large;
        if let Some(w) = self.weather.clone().filter(|_| self.weather_line && !large) {
            let temp = d.text(&format!("{}°", w.temp), &LINE);
            let cond = d.text(&w.label, &LINE);
            let width = WEATHER_ICON + 10.0 + temp.map_or(0.0, |t| t.advance) + cond.map_or(0.0, |c| 12.0 + c.advance);
            let x = RIGHT - width;
            let icon = d.glyph(weather::icon(w.kind, w.day), WEATHER_ICON as i32, 1.8);
            d.inked_picture(icon, x, WEATHER_ICON_TOP + 2.0, WEATHER_ICON, WEATHER_ICON, [0.0, 0.0, 0.0, 0.6 * alpha]);
            d.inked_picture(icon, x, WEATHER_ICON_TOP, WEATHER_ICON, WEATHER_ICON, [INK[0], INK[1], INK[2], alpha]);
            let mut at = x + WEATHER_ICON + 10.0;
            if let Some(t) = temp {
                t.draw(d, at, WEATHER_BASELINE, alpha);
                at += t.advance + 12.0;
            }
            if let Some(c) = cond {
                c.draw(d, at, WEATHER_BASELINE, alpha);
            }
            row_w = row_w.max(width);
        }
        let Some(w) = self.weather.clone().filter(|_| self.forecast != Forecast::Off) else { return };
        let hours = weather::hours_ahead(&w, self.unix_now, CAST_HOURS);
        if hours.is_empty() {
            return;
        }
        let cast_w = hours.len() as f32 * (CAST_COL + CAST_GAP) - CAST_GAP;
        let free = (RIGHT - LEFT) - (clock_w - 6.0) - (cast_w + 48.0) - row_w;
        let left = LEFT + (clock_w - 6.0) + free / 2.0 + 24.0;
        let top = ROW_BOTTOM - CAST_HEIGHT;
        for (i, hour) in hours.iter().enumerate() {
            let centre = left + i as f32 * (CAST_COL + CAST_GAP) + CAST_COL / 2.0;
            let icon = d.glyph(weather::icon(hour.kind, hour.day), CAST_ICON as i32, 1.8);
            d.inked_picture(icon, centre - CAST_ICON / 2.0, top + 1.0, CAST_ICON, CAST_ICON, [0.0, 0.0, 0.0, 0.35 * alpha]);
            d.inked_picture(icon, centre - CAST_ICON / 2.0, top, CAST_ICON, CAST_ICON, [1.0, 1.0, 1.0, alpha]);
            if let Some(t) = d.text(&format!("{}°", hour.temp), &CAST_TEMP) {
                t.draw(d, centre - t.advance / 2.0, top + 57.4, alpha);
            }
            if let Some(t) = d.text(&hour_text(&hour.t, self.twenty_four_hour), &CAST_TIME) {
                t.draw(d, centre - t.advance / 2.0, top + 85.8, alpha * 0.6);
            }
            let pill_y = ROW_BOTTOM - 5.0;
            Self::pill(d, centre - 22.0, pill_y, 44.0, [1.0, 1.0, 1.0], 0.24 * alpha);
            if hour.rain > 0 {
                let strength = if hour.rain >= RAIN_LIKELY { 1.0 } else { 0.6 };
                Self::pill(d, centre - 22.0, pill_y, (44.0 * hour.rain.min(100) as f32 / 100.0).max(5.0), RAIN_BLUE, strength * alpha);
            }
        }
    }

    fn rect(d: &Draw, (x, y, w, h): (f32, f32, f32, f32), radius: f32, ink: [f32; 3], alpha: f32) {
        d.p.fill.activate();
        d.p.fill.set4(c"u_box", x, y, w, h);
        d.p.fill.set1(c"u_radius", radius);
        d.p.fill.set4(c"u_ink", ink[0], ink[1], ink[2], alpha);
        d.gfx.quad(&d.p.fill, x, y, w, h);
    }

    fn pill(d: &Draw, x: f32, y: f32, w: f32, ink: [f32; 3], alpha: f32) {
        d.p.fill.activate();
        d.p.fill.set4(c"u_box", x, y, w, 5.0);
        d.p.fill.set1(c"u_radius", 2.5);
        d.p.fill.set4(c"u_ink", ink[0], ink[1], ink[2], alpha);
        d.gfx.quad(&d.p.fill, x, y, w, 5.0);
    }
}

pub struct Large {
    big: String,
    meta: Option<String>,
    note: Option<String>,
    now_w: f32,
    now_h: f32,
    pub height: f32,
    pub width: f32,
}

pub fn rain_note(hours: &[weather::Hour], twenty_four_hour: bool) -> Option<String> {
    hours.iter().find(|h| h.rain >= RAIN_LIKELY).map(|h| format!("Rain from {}", hour_text(&h.t, twenty_four_hour)))
}

pub fn high_low(w: &Weather) -> Option<String> {
    Some(format!("High {}°\u{2002}Low {}°", w.high?, w.low?))
}

impl Large {
    pub fn lay_out(d: &mut Draw, w: &Weather, hours: &[weather::Hour], twenty_four_hour: bool) -> Large {
        let big = format!("{}°", w.temp);
        let (meta, note) = (high_low(w), rain_note(hours, twenty_four_hour));
        let width_of = |d: &mut Draw, text: &str, style: &Style| d.text(text, style).map_or(0.0, |t| t.advance);
        let mut now_w = 60.0 + width_of(d, &big, &CAST_BIG);
        let mut now_h = 56.0;
        if !w.label.is_empty() {
            now_w = now_w.max(width_of(d, &w.label, &CAST_TEMP));
            now_h += 10.0 + line_of(26);
        }
        for text in [&meta, &note].into_iter().flatten() {
            now_w = now_w.max(width_of(d, text, &CAST_NOTE));
            now_h += 2.0 + line_of(22);
        }
        let height = now_h.max(LARGE_HOURS_H);
        Large { big, meta, note, now_w, now_h, height, width: now_w + 57.0 + hours.len() as f32 * LARGE_COL }
    }

    pub fn draw(&self, d: &mut Draw, w: &Weather, hours: &[weather::Hour], twenty_four_hour: bool, right: f32, bottom: f32, alpha: f32) {
        let (left, top) = (right - self.width, bottom - self.height);
        let now_top = top + (self.height - self.now_h) / 2.0;
        let hours_top = top + (self.height - LARGE_HOURS_H) / 2.0;
        let cols = left + self.now_w + 57.0;
        let icon = d.glyph(weather::icon(w.kind, w.day), 50, 1.8);
        d.inked_picture(icon, left, now_top + 4.0, 50.0, 50.0, [0.0, 0.0, 0.0, 0.35 * alpha]);
        d.inked_picture(icon, left, now_top + 3.0, 50.0, 50.0, [1.0, 1.0, 1.0, alpha]);
        if let Some(t) = d.text(&self.big, &CAST_BIG) {
            t.draw(d, left + 60.0, now_top + baseline_in(56, 56.0), alpha);
        }
        let mut y = now_top + 56.0;
        if let Some(t) = d.text(&w.label, &CAST_TEMP) {
            t.draw(d, left, y + 10.0 + baseline_in(26, line_of(26)), alpha);
            y += 10.0 + line_of(26);
        }
        if let Some(t) = self.meta.as_deref().and_then(|m| d.text(m, &CAST_NOTE)) {
            t.draw(d, left, y + 2.0 + baseline_in(22, line_of(22)), 0.82 * alpha);
            y += 2.0 + line_of(22);
        }
        if let Some(t) = self.note.as_deref().and_then(|n| d.text(n, &RAIN_NOTE)) {
            t.draw(d, left, y + 2.0 + baseline_in(22, line_of(22)), alpha);
        }
        Saver::rect(d, (left + self.now_w + 28.0, top, 1.0, self.height), 0.0, WHITE, 0.28 * alpha);
        let bars_bottom = hours_top + LARGE_HOURS_H - 2.0;
        for (i, hour) in hours.iter().enumerate() {
            let x = cols + i as f32 * LARGE_COL;
            if let Some(t) = d.text(&hour_text(&hour.t, twenty_four_hour), &CAST_TIME) {
                t.draw(d, x + (LARGE_COL - t.advance) / 2.0, hours_top + baseline_in(18, line_of(18)), 0.6 * alpha);
            }
            let icon_top = hours_top + line_of(18) + 5.0;
            let icon = d.glyph(weather::icon(hour.kind, hour.day), 32, 1.8);
            d.inked_picture(icon, x + (LARGE_COL - 32.0) / 2.0, icon_top + 1.0, 32.0, 32.0, [0.0, 0.0, 0.0, 0.35 * alpha]);
            d.inked_picture(icon, x + (LARGE_COL - 32.0) / 2.0, icon_top, 32.0, 32.0, [1.0, 1.0, 1.0, alpha]);
            if let Some(t) = d.text(&format!("{}°", hour.temp), &CAST_TEMP) {
                t.draw(d, x + (LARGE_COL - t.advance) / 2.0, icon_top + 35.0 + baseline_in(26, line_of(26)), alpha);
            }
            let bar_h = ((hour.rain.max(0) as f32) * 0.26).round().max(3.0);
            let wet = hour.rain >= RAIN_LIKELY;
            Saver::rect(d, (x + 4.0, bars_bottom - bar_h, LARGE_COL - 8.0, bar_h), 3.0, RAIN_BLUE, if wet { 0.9 } else { 0.5 } * alpha);
            if hour.rain >= 20 {
                if let Some(t) = d.text(&format!("{}%", hour.rain), &RAIN_PERCENT) {
                    let span_bottom = bars_bottom - bar_h - 3.0;
                    t.draw(d, x + (LARGE_COL - t.advance) / 2.0, span_bottom - 18.0 + baseline_in(18, 18.0), if hour.rain < 30 { 0.55 } else { 1.0 } * alpha);
                }
            }
        }
        Saver::rect(d, (cols, bars_bottom, hours.len() as f32 * LARGE_COL, 2.0), 0.0, WHITE, 0.3 * alpha);
    }
}

pub fn fetch_immich_wallpaper(app_dir: &str, wants: Wants, as_next: bool, then: impl FnOnce(Result<(), String>) + Send + 'static) {
    static WALLPAPER_PICKER: Mutex<Option<Picker>> = Mutex::new(None);
    let app_dir = app_dir.to_string();
    std::thread::spawn(move || {
        let Ok(mut held) = WALLPAPER_PICKER.lock() else { return then(Err("busy".into())) };
        let picker = held.get_or_insert_with(|| Picker::for_wallpaper(&app_dir, wants.clone()));
        picker.set_wants(wants);
        let Some((pick, bytes)) = picker.next_wallpaper() else { return then(Err("no Immich photo".into())) };
        let (picture, key) = if as_next { (crate::wallpaper::NEXT, crate::wallpaper::NEXT_PICK) } else { (crate::wallpaper::SHOWN, crate::wallpaper::SHOWN_PICK) };
        let kept = crate::store::write(picture, &bytes) && crate::store::write(key, pick.as_bytes());
        then(if kept { Ok(()) } else { Err(format!("{pick}: not kept")) });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_grows_by_a_few_percent_a_minute_and_stops_at_a_tenth() {
        assert_eq!(zoom_after(0), 0.0);
        assert!((zoom_after(30_000) - 0.02).abs() < 1e-6);
        assert_eq!(zoom_after(60 * 60_000), 0.1);
    }

    #[test]
    fn the_large_forecast_names_the_first_likely_rain_and_the_days_range() {
        let hour = |t: &str, rain| weather::Hour { t: t.into(), temp: 10, kind: weather::Kind::Rain, day: true, rain };
        let hours = [hour("2026-11-24T22:00", 30), hour("2026-11-24T23:00", 60), hour("2026-11-25T00:00", 90)];
        assert_eq!(rain_note(&hours, true).as_deref(), Some("Rain from 23:00"));
        assert_eq!(rain_note(&hours[..1], true), None);
        let mut w = Weather { temp: 16, label: "Clear".into(), kind: weather::Kind::Clear, day: false, high: Some(16), low: Some(8), hours: vec![], offset: 0, taken: 0 };
        assert_eq!(high_low(&w).as_deref(), Some("High 16°\u{2002}Low 8°"));
        w.low = None;
        assert_eq!(high_low(&w), None);
    }

    #[test]
    fn the_shade_behind_the_clock_has_no_top_edge_and_darkens_towards_the_bottom() {
        assert_eq!(shade_alpha(0.0), 0.0);
        assert!((shade_alpha(0.25) - 0.03).abs() < 1e-6);
        assert!((shade_alpha(1.0) - 0.28).abs() < 1e-6);
        let steps: Vec<f32> = (0..=20).map(|i| shade_alpha(i as f32 / 20.0)).collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0]));
    }
}
