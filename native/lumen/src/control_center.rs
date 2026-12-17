use crate::anim::Spring;
use crate::liquid::Bead;
use crate::look::Look;
use crate::draw::{decoded, Draw, Glass, Shape, Style};
use crate::gfx::{Tex, DESIGN_W};
use crate::home::{pill_left, Key};
use crate::inputs::{self, Input};
use crate::root::{PICTURE_MODES, SOUND_MODES};
use crate::text::Shadow;
use crate::tvcontrols::{self, Controls};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Controls,
    Inputs(Vec<String>),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Outcome {
    Stay,
    Close,
    CloseDown,
    Open(String),
    Action(&'static str),
    Setting(&'static str, Value),
    Toast(String, bool),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot {
    Cell(Cell),
    Option(usize),
    Input(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell {
    Sound,
    Picture,
    Clock,
    Sleep,
    Art,
    ScreenOff,
    Settings,
    Backlight,
    Eye,
    Restart,
}

type Grid = &'static [&'static [(Cell, usize)]];

const SMALL_ROW: &[(Cell, usize)] = &[(Cell::Art, 1), (Cell::Settings, 1), (Cell::ScreenOff, 1), (Cell::Restart, 1)];
const GRID: Grid = &[
    &[(Cell::Sound, 2), (Cell::Picture, 2)],
    &[(Cell::Clock, 2), (Cell::Sleep, 2)],
    SMALL_ROW,
    &[(Cell::Backlight, 3), (Cell::Eye, 1)],
];
const QUICK_GRID: Grid = &[
    &[(Cell::Sound, 2), (Cell::Picture, 2)],
    &[(Cell::Backlight, 3), (Cell::Eye, 1)],
    SMALL_ROW,
];
const COLUMNS: usize = 4;
const SLEEP_CHOICES: [&str; 7] = ["off", "10", "30", "60", "90", "120", "180"];

const UNIT: f32 = 90.0;
const GAP: f32 = 18.0;
const RIGHT_EDGE: f32 = 125.0;
const PANEL_TOP: f32 = 150.0;
const QUICK_RIGHT_EDGE: f32 = 64.0;
const QUICK_TOP: f32 = 64.0;
const CONTROLS_W: f32 = 4.0 * UNIT + 3.0 * GAP;
const INPUTS_W: f32 = 3.0 * UNIT + 2.0 * GAP;
const CAPTION_H: f32 = 30.0;
const OPT_H: f32 = 72.0;
const OPT_GAP: f32 = 12.0;
const FOCUS_LIFT: f32 = 1.1;
const PRESS_LIFT: f32 = 1.03;
const BUTTON: f32 = 58.0;
const CONTROLS_BUTTON: usize = 0;
const INPUTS_BUTTON: usize = 2;
const DOUBLE_DOWN_MS: u32 = 1000;
const BACKLIGHT_STEP: i32 = 5;
const BACKLIGHT_DELAY_MS: u64 = 300;
const MAX_ROWS: usize = 10;
const FILL_STOPS: [(f32, f32); 3] = [(0.0, 0.36), (0.45, 0.16), (1.0, 0.26)];
const FILL_UNFOCUSED: f32 = 0.6;
const FILL_RIM_LIGHT: f32 = 0.6;
const FILL_RIM_DARK_SIDE: f32 = 0.3;
const FILL_GLOW: (f32, f32) = (16.0, 0.1);
const FILL_SHADOW: (f32, f32, f32) = (4.0, 14.0, 0.18);

const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const GLYPH_INK: [f32; 3] = [1.0, 1.0, 1.0];
const GLYPH_ALPHA: f32 = 0.9;
const ACCENT_ON: [f32; 3] = [64.0 / 255.0, 196.0 / 255.0, 1.0];
const GLASS_INK_SHADOW: [Shadow; 1] = [Shadow { drop: 1, blur: 8, strength: 0.35 }];
const CAPTION_SHADOW: [Shadow; 1] = [Shadow { drop: 2, blur: 10, strength: 0.6 }];
const NAME: Style = Style { px: 22, weight: "600", spacing_em: 0.0, feature: "", ink: WHITE, shadows: &GLASS_INK_SHADOW };
const SUB: Style = Style { weight: "400", ..NAME };
const NUMBER: Style = Style { weight: "500", ..NAME };
const CAPTION: Style = Style { shadows: &CAPTION_SHADOW, ..NAME };

const SPEAKER: &str = "M4 9.5h3.5L12 6v12l-4.5-3.5H4zM15.5 9a4 4 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11";
const PICTURE: &str = "M3.5 5.5h17v11h-17zM8 20h8M12 16.5V20";
const MOON: &str = "M20 14.5A8.5 8.5 0 1 1 9.5 4a6.8 6.8 0 0 0 10.5 10.5z";
const TIMER: &str = "M12 8v4.5l3 1.8M12 4.5a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM9.5 2.5h5";
const GEAR: &str = "M19.14 12.94c.04-.3.06-.61.06-.94 0-.32-.02-.64-.07-.94l2.03-1.58c.18-.14.23-.41.12-.61l-1.92-3.32c-.12-.22-.37-.29-.59-.22l-2.39.96c-.5-.38-1.03-.7-1.62-.94l-.36-2.54c-.04-.24-.24-.41-.48-.41h-3.84c-.24 0-.43.17-.47.41l-.36 2.54c-.59.24-1.13.57-1.62.94l-2.39-.96c-.22-.08-.47 0-.59.22L2.74 8.87c-.12.21-.08.47.12.61l2.03 1.58c-.05.3-.09.63-.09.94s.02.64.07.94l-2.03 1.58c-.18.14-.23.41-.12.61l1.92 3.32c.12.22.37.29.59.22l2.39-.96c.5.38 1.03.7 1.62.94l.36 2.54c.05.24.24.41.48.41h3.84c.24 0 .44-.17.47-.41l.36-2.54c.59-.24 1.13-.56 1.62-.94l2.39.96c.22.08.47 0 .59-.22l1.92-3.32c.12-.22.07-.47-.12-.61l-2.01-1.58zM12 15.6c-1.98 0-3.6-1.62-3.6-3.6s1.62-3.6 3.6-3.6 3.6 1.62 3.6 3.6-1.62 3.6-3.6 3.6z";
const IMAGE: &str = "M3.5 5h17v14h-17zM3.5 15.5l5-5 4 4 3-3 5 5M15.5 9.3a.8.8 0 1 0 0-.1";
const POWER: &str = "M12 3.5v8M7 6.5a7.5 7.5 0 1 0 10 0";
const RESTART: &str = "M19 12a7 7 0 1 1-2.2-5.1M19 4.5V8h-3.5";
const SUN: &str = "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4";
const EYE: &str = "M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z";
const STAND_IN_ICON: &str = "hdmigeneric.png";

static BACKLIGHT_WAITING: Mutex<Option<(u64, i32)>> = Mutex::new(None);
static BACKLIGHT_TURN: AtomicU64 = AtomicU64::new(0);

fn toast_later(text: &'static str) {
    crate::post(move |app| {
        app.home.toast(text, true, crate::ticks());
        app.redraw = true;
    });
}

fn backlight_soon(level: i32) {
    let turn = BACKLIGHT_TURN.fetch_add(1, Ordering::SeqCst) + 1;
    if let Ok(mut waiting) = BACKLIGHT_WAITING.lock() {
        *waiting = Some((turn, level));
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(BACKLIGHT_DELAY_MS));
        send_waiting_backlight(Some(turn));
    });
}

fn send_waiting_backlight(only: Option<u64>) {
    let level = BACKLIGHT_WAITING.lock().ok().and_then(|mut waiting| {
        let taken = match *waiting {
            Some((turn, level)) if only.is_none_or(|o| o == turn) => Some(level),
            _ => None,
        };
        if taken.is_some() {
            *waiting = None;
        }
        taken
    });
    if let Some(level) = level {
        tvcontrols::set_backlight(level, |done| {
            if done.is_err() {
                toast_later("Couldn't change the backlight");
            }
        });
    }
}

fn cell_at(grid: Grid, row: usize, x: usize) -> (Cell, usize) {
    let mut start = 0;
    for &(cell, span) in grid[row] {
        if x < start + span {
            return (cell, start);
        }
        start += span;
    }
    let (last, span) = grid[row][grid[row].len() - 1];
    (last, COLUMNS - span)
}

fn start_of(grid: Grid, row: usize, i: usize) -> usize {
    grid[row][..i].iter().map(|c| c.1).sum()
}

fn cell_box(grid: Grid, cell: Cell) -> (f32, f32, f32, f32) {
    for (row, cells) in grid.iter().enumerate() {
        if let Some(i) = cells.iter().position(|c| c.0 == cell) {
            let span = cells[i].1 as f32;
            return (start_of(grid, row, i) as f32 * (UNIT + GAP), row as f32 * (UNIT + GAP), span * UNIT + (span - 1.0) * GAP, UNIT);
        }
    }
    (0.0, 0.0, UNIT, UNIT)
}

fn cell_index(grid: Grid, cell: Cell) -> usize {
    grid.iter().flat_map(|cells| cells.iter()).position(|c| c.0 == cell).unwrap_or(0)
}

fn cell_label(cell: Cell) -> &'static str {
    match cell {
        Cell::Sound => "Sound",
        Cell::Picture => "Picture",
        Cell::Clock => "Clock",
        Cell::Sleep => "Sleep",
        Cell::Art => "Screensaver",
        Cell::ScreenOff => "Screen off",
        Cell::Settings => "All settings",
        Cell::Backlight => "Backlight",
        Cell::Eye => "Eye Comfort",
        Cell::Restart => "Restart",
    }
}

fn circle_glyph(cell: Cell) -> &'static str {
    match cell {
        Cell::Settings => GEAR,
        Cell::Art => IMAGE,
        Cell::ScreenOff => POWER,
        Cell::Restart => RESTART,
        _ => EYE,
    }
}

fn list_glyph(cell: Cell) -> &'static str {
    match cell {
        Cell::Sound => SPEAKER,
        Cell::Picture => PICTURE,
        Cell::Sleep => MOON,
        _ => TIMER,
    }
}

fn clock_label(format: &str) -> &'static str {
    match format {
        "12h" => "12-hour",
        "24h" => "24-hour",
        _ => "Auto",
    }
}

fn options(cell: Cell) -> Vec<(String, String)> {
    match cell {
        Cell::Sound => SOUND_MODES.iter().map(|m| (m.to_string(), tvcontrols::sound_label(m).to_string())).collect(),
        Cell::Picture => PICTURE_MODES.iter().map(|m| (m.to_string(), tvcontrols::picture_label(m).to_string())).collect(),
        Cell::Sleep => SLEEP_CHOICES.iter().map(|m| (m.to_string(), tvcontrols::sleep_label(m))).collect(),
        _ => ["auto", "12h", "24h"].iter().map(|f| (f.to_string(), clock_label(f).to_string())).collect(),
    }
}

fn option_y(at: usize) -> f32 {
    at as f32 * (OPT_H + OPT_GAP) + OPT_H / 2.0
}

enum Mark {
    Glyph(&'static str, i32),
    Picture(Tex),
}

struct Row<'a> {
    width: f32,
    mark: Mark,
    mark_box: f32,
    name: &'a str,
    sub: Option<String>,
    ink: [f32; 3],
}

struct Menu {
    cell: Cell,
    index: usize,
    chosen: usize,
    beads: Vec<Bead>,
    arrive: Vec<Spring>,
    tile: [Spring; 4],
    home: [f32; 4],
    ink: Spring,
    tile_ink: Spring,
    recede: Vec<Spring>,
    ends_at: Option<u32>,
}

#[derive(Clone, Copy)]
struct Place {
    ox: f32,
    oy: f32,
    sx: f32,
    sy: f32,
}

impl Place {
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + (x - self.ox) * self.sx, self.oy + (y - self.oy) * self.sy)
    }

    fn ink(&self) -> f32 {
        (self.sx * self.sy).sqrt()
    }
}

pub struct ControlCenter {
    kind: Kind,
    grid: Grid,
    corner: (f32, f32),
    restart_asked: bool,
    clock_format: String,
    row: usize,
    x: usize,
    menu: Option<Menu>,
    beads: Vec<Bead>,
    origin: (f32, f32),
    open_x: Spring,
    open_y: Spring,
    shown: Spring,
    ink: Spring,
    rows_in: Vec<Spring>,
    look: Look,
    bottom_down: Option<u32>,
    inputs: Arc<Mutex<Option<Vec<Input>>>>,
    input_index: usize,
    input_beads: Vec<Bead>,
    drawn_at_rest: bool,
    closing: bool,
}

impl Drop for ControlCenter {
    fn drop(&mut self) {
        send_waiting_backlight(None);
    }
}

impl ControlCenter {
    pub fn new(kind: Kind, clock_format: &str, look: &Look, wait: f32, origin_x: f32, now: u32) -> ControlCenter {
        let mut panel = ControlCenter::fresh(kind, clock_format, look);
        panel.origin = (origin_x, crate::home::CC_LANDING_Y);
        panel.pour(wait, now);
        match &panel.kind {
            Kind::Controls => tvcontrols::read_all(),
            Kind::Inputs(ids) => {
                let (ids, shown) = (ids.clone(), panel.inputs.clone());
                inputs::read(move |read| match read {
                    Ok(all) => {
                        if let Ok(mut shown) = shown.lock() {
                            *shown = Some(inputs::chosen(&all, &ids));
                        }
                        crate::wake();
                    }
                    Err(_) => toast_later("Could not read the inputs"),
                });
            }
        }
        panel
    }

    fn fresh(kind: Kind, clock_format: &str, look: &Look) -> ControlCenter {
        let cells = GRID.iter().map(|r| r.len()).sum::<usize>().max(QUICK_GRID.iter().map(|r| r.len()).sum());
        let mut beads = vec![Bead::still(0.0); cells];
        beads[0] = Bead::still(1.0);
        let shown = match &kind {
            Kind::Inputs(ids) => inputs::last_read().map(|all| inputs::chosen(&all, ids)),
            Kind::Controls => None,
        };
        let button = if kind == Kind::Controls { CONTROLS_BUTTON } else { INPUTS_BUTTON };
        ControlCenter {
            kind,
            grid: GRID,
            corner: (RIGHT_EDGE, PANEL_TOP),
            restart_asked: false,
            clock_format: clock_format.to_string(),
            row: 0,
            x: 0,
            menu: None,
            beads,
            origin: (pill_left(button) + BUTTON / 2.0, crate::home::CC_LANDING_Y),
            open_x: Spring::still(1.0),
            open_y: Spring::still(1.0),
            shown: Spring::still(1.0),
            ink: Spring::still(1.0),
            rows_in: vec![Spring::still(1.0); MAX_ROWS],
            look: look.clone(),
            bottom_down: None,
            inputs: Arc::new(Mutex::new(shown)),
            input_index: 0,
            input_beads: Vec::new(),
            drawn_at_rest: false,
            closing: false,
        }
    }

    pub fn quick(look: &Look, now: u32) -> ControlCenter {
        let mut panel = ControlCenter::new(Kind::Controls, "auto", look, 0.0, DESIGN_W - QUICK_RIGHT_EDGE - BUTTON / 2.0, now);
        panel.grid = QUICK_GRID;
        panel.corner = (QUICK_RIGHT_EDGE, QUICK_TOP);
        panel.origin = (DESIGN_W - QUICK_RIGHT_EDGE - BUTTON / 2.0, QUICK_TOP);
        panel
    }

    fn pour(&mut self, wait: f32, now: u32) {
        let l = &self.look;
        for s in [&mut self.open_x, &mut self.open_y, &mut self.shown, &mut self.ink] {
            s.set(0.0);
        }
        self.open_x.to_after(wait, 1.0, l.cc_open_ms, l.cc_open_bounce, now);
        self.open_y.to_after(wait + l.cc_squash_ms, 1.0, l.cc_open_ms, l.cc_open_bounce, now);
        self.shown.to_after(wait, 1.0, 140.0, 0.0, now);
        self.ink.to_after(wait + l.cc_ink_wait_ms, 1.0, 220.0, 0.0, now);
        for (r, s) in self.rows_in.iter_mut().enumerate() {
            s.set(0.0);
            s.to_after(wait + r as f32 * l.cc_row_stagger_ms, 1.0, l.cc_open_ms, l.cc_open_bounce, now);
        }
    }

    pub fn key(&mut self, d: &Draw, key: Key, now: u32) -> Outcome {
        if self.look != d.look {
            self.look = d.look.clone();
        }
        self.react(key, now)
    }

    fn react(&mut self, key: Key, now: u32) -> Outcome {
        self.settle(now);
        let before = self.focused_bead();
        let outcome = match self.kind {
            Kind::Controls => self.controls_key(key, now),
            Kind::Inputs(_) => self.inputs_key(key, now),
        };
        self.lift_focused(before, now);
        outcome
    }

    fn focused_bead(&self) -> (u8, usize) {
        match (&self.kind, &self.menu) {
            (Kind::Inputs(_), _) => (2, self.input_index),
            (_, Some(menu)) => (1, menu.index),
            _ => (0, cell_index(self.grid, cell_at(self.grid, self.row, self.x).0)),
        }
    }

    fn lift_focused(&mut self, before: (u8, usize), now: u32) {
        let (lift_ms, bounce) = (self.look.row_lift_ms, self.look.row_lift_bounce);
        let after = self.focused_bead();
        let count = self.inputs.lock().ok().and_then(|l| l.as_ref().map(Vec::len)).unwrap_or(0);
        if self.input_beads.len() != count {
            self.input_beads = (0..count).map(|i| Bead::still(if i == self.input_index { 1.0 } else { 0.0 })).collect();
        }
        let beads: &mut Vec<Bead> = match after.0 {
            2 => &mut self.input_beads,
            1 => match self.menu.as_mut() {
                Some(menu) if menu.ends_at.is_none() => &mut menu.beads,
                _ => return,
            },
            _ => &mut self.beads,
        };
        for (i, bead) in beads.iter_mut().enumerate() {
            let want = if i == after.1 { 1.0 } else { 0.0 };
            if bead.lift.target() != want {
                bead.lift.to(want, if want > 0.0 { lift_ms } else { lift_ms * 0.7 }, if want > 0.0 { bounce } else { 0.0 }, now);
            }
        }
        let _ = before;
    }

    fn settle(&mut self, now: u32) {
        if self.menu.as_ref().and_then(|m| m.ends_at).is_some_and(|end| (now.wrapping_sub(end) as i32) >= 0) {
            self.menu = None;
        }
    }

    fn double_down(&mut self, now: u32) -> Outcome {
        if self.bottom_down.is_some_and(|at| now.wrapping_sub(at) < DOUBLE_DOWN_MS) {
            self.bottom_down = None;
            return Outcome::CloseDown;
        }
        self.bottom_down = Some(now);
        Outcome::Stay
    }

    fn go_to(&mut self, row: usize, x: usize) {
        self.row = row;
        self.x = x;
        self.bottom_down = None;
        self.restart_asked = false;
    }

    fn controls_key(&mut self, key: Key, now: u32) -> Outcome {
        if self.menu.as_ref().is_some_and(|m| m.ends_at.is_some()) {
            return Outcome::Stay;
        }
        if let Some(menu) = self.menu.as_mut() {
            let count = options(menu.cell).len();
            return match key {
                Key::Back => self.close_menu(false, now),
                Key::Ok => self.close_menu(true, now),
                Key::Up => {
                    menu.index = menu.index.saturating_sub(1);
                    Outcome::Stay
                }
                Key::Down => {
                    menu.index = (menu.index + 1).min(count - 1);
                    Outcome::Stay
                }
                _ => Outcome::Stay,
            };
        }
        let (cell, start) = cell_at(self.grid, self.row, self.x);
        match key {
            Key::Back => Outcome::Close,
            Key::Ok => self.press(cell, now),
            Key::Left | Key::Right if cell == Cell::Backlight => {
                let by = if key == Key::Left { -BACKLIGHT_STEP } else { BACKLIGHT_STEP };
                let level = (tvcontrols::values().backlight + by).clamp(0, 100);
                tvcontrols::patch(|c| c.backlight = level);
                backlight_soon(level);
                Outcome::Stay
            }
            Key::Left | Key::Right => {
                let cells = self.grid[self.row];
                let i = cells.iter().position(|c| c.0 == cell).unwrap_or(0);
                let j = if key == Key::Left { i.saturating_sub(1) } else { (i + 1).min(cells.len() - 1) };
                if j != i {
                    self.go_to(self.row, start_of(self.grid, self.row, j));
                }
                Outcome::Stay
            }
            Key::Up if self.row == 0 => Outcome::Close,
            Key::Down if self.row == self.grid.len() - 1 && self.grid == GRID => self.double_down(now),
            Key::Down if self.row == self.grid.len() - 1 => Outcome::Stay,
            Key::Up => {
                self.go_to(self.row - 1, start);
                Outcome::Stay
            }
            Key::Down => {
                self.go_to(self.row + 1, start);
                Outcome::Stay
            }
            Key::Digit(_) => Outcome::Stay,
        }
    }

    fn press(&mut self, cell: Cell, now: u32) -> Outcome {
        match cell {
            Cell::Eye => {
                let on = !tvcontrols::values().eye_comfort;
                tvcontrols::patch(|c| c.eye_comfort = on);
                tvcontrols::set_eye_comfort(on, move |done| {
                    if done.is_err() {
                        tvcontrols::patch(|c| c.eye_comfort = !on);
                        toast_later("Couldn't change Eye Comfort");
                    }
                });
                Outcome::Stay
            }
            Cell::Sound | Cell::Picture | Cell::Clock | Cell::Sleep => {
                self.open_menu(cell, now);
                Outcome::Stay
            }
            Cell::Art => Outcome::Action("art"),
            Cell::Settings => Outcome::Action("settings"),
            Cell::ScreenOff => {
                tvcontrols::screen_off(|done| {
                    if done.is_err() {
                        toast_later("Couldn't turn the screen off (it needs the Homebrew Channel)");
                    }
                });
                Outcome::Close
            }
            Cell::Backlight => Outcome::Stay,
            Cell::Restart if !self.restart_asked => {
                self.restart_asked = true;
                Outcome::Stay
            }
            Cell::Restart => {
                crate::root::reboot(|done| {
                    if done.is_err() {
                        toast_later("Couldn't restart the TV (it needs the Homebrew Channel)");
                    }
                });
                Outcome::Close
            }
        }
    }

    fn chosen(&self, cell: Cell, values: &Controls) -> String {
        match cell {
            Cell::Sound => values.sound.clone(),
            Cell::Picture => values.picture.clone(),
            Cell::Sleep => values.sleep.clone(),
            _ => self.clock_format.clone(),
        }
    }

    fn open_menu(&mut self, cell: Cell, now: u32) {
        let l = self.look.clone();
        let list = options(cell);
        let n = list.len();
        let chosen_value = self.chosen(cell, &tvcontrols::values());
        let chosen = list.iter().position(|o| o.0 == chosen_value).unwrap_or(0);
        let (x, y, w, h) = cell_box(self.grid, cell);
        let home = [x + w / 2.0, y + h / 2.0, w / 2.0, h / 2.0];
        let mut tile = home.map(Spring::still);
        let at = cell_index(self.grid, cell);
        self.beads[at].press(l.row_press_depth, &l, now);
        let mut tile_ink = Spring::still(1.0);
        tile_ink.to(0.0, 120.0, 0.0, now);
        let cells: Vec<(usize, f32)> = self.grid.iter().flat_map(|r| r.iter().map(|c| c.0)).map(|c| {
            let (cx, cy, cw, ch) = cell_box(self.grid, c);
            (cell_index(self.grid, c), ((cx + cw / 2.0 - home[0]).powi(2) + (cy + ch / 2.0 - home[1]).powi(2)).sqrt())
        }).collect();
        let mut recede = vec![Spring::still(0.0); self.beads.len()];
        let mut near = cells.clone();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (rank, (i, _)) in near.iter().enumerate() {
            if *i != at {
                recede[*i].to_after(rank as f32 * 18.0, 1.0, 260.0, 0.0, now);
            }
        }
        let far = chosen.max(n - 1 - chosen).max(1) as f32;
        let list_ms = l.cc_menu_ms * (n as f32 / 4.0).sqrt();
        let target = [CONTROLS_W / 2.0, option_y(chosen), CONTROLS_W / 2.0, OPT_H / 2.0];
        for (s, to) in tile.iter_mut().zip(target) {
            s.to_after(60.0, to, l.cc_menu_ms, l.cc_menu_bounce, now);
        }
        let mut arrive = vec![Spring::still(0.0); n];
        for (j, s) in arrive.iter_mut().enumerate() {
            if j == chosen {
                s.set(1.0);
                continue;
            }
            let apart = (j as f32 - chosen as f32).abs();
            s.to_after(60.0 + apart * l.cc_menu_stagger, 1.0, list_ms * (0.65 + 0.35 * apart / far), l.cc_menu_bounce, now);
        }
        let mut ink = Spring::still(0.0);
        ink.to_after(140.0 + l.cc_menu_stagger * 2.0, 1.0, 220.0, 0.0, now);
        let beads = (0..n).map(|i| Bead::still(if i == chosen { 1.0 } else { 0.0 })).collect();
        self.menu = Some(Menu { cell, index: chosen, chosen, beads, arrive, tile, home, ink, tile_ink, recede, ends_at: None });
    }

    fn close_menu(&mut self, pick: bool, now: u32) -> Outcome {
        let Some((cell, index)) = self.menu.as_ref().filter(|m| m.ends_at.is_none()).map(|m| (m.cell, m.index)) else { return Outcome::Stay };
        let list = options(cell);
        let outcome = match list.get(index) {
            Some((value, _)) if pick => self.apply(cell, value),
            _ => Outcome::Stay,
        };
        let l = self.look.clone();
        let Some(menu) = self.menu.as_mut() else { return outcome };
        let wait = if pick {
            menu.beads[index].press(l.row_press_depth, &l, now);
            90.0
        } else {
            0.0
        };
        let n = menu.arrive.len();
        let far = menu.chosen.max(n - 1 - menu.chosen).max(1) as f32;
        menu.ink.to_after(wait, 0.0, 110.0, 0.0, now);
        let pour_ms = l.cc_menu_ms * (n as f32 / 4.0).sqrt() * 0.75;
        let mut rows_done: f32 = 0.0;
        for (j, s) in menu.arrive.iter_mut().enumerate() {
            if j == menu.chosen {
                continue;
            }
            let apart = (j as f32 - menu.chosen as f32).abs();
            let (start, ms) = (wait + (far - apart) * l.cc_menu_stagger * 0.6, pour_ms * (0.65 + 0.35 * apart / far));
            s.to_after(start, 0.0, ms, 0.0, now);
            rows_done = rows_done.max(start + ms);
        }
        for (s, to) in menu.tile.iter_mut().zip(menu.home) {
            s.to_after(wait, to, l.cc_return_ms, l.cc_menu_bounce, now);
        }
        menu.tile_ink.to_after(wait + 120.0, 1.0, 200.0, 0.0, now);
        for (i, s) in menu.recede.iter_mut().enumerate() {
            s.to_after(wait + 40.0 + i as f32 * 14.0, 0.0, 320.0, l.cc_cell_wobble, now);
        }
        menu.ends_at = Some(now.wrapping_add((wait + rows_done.max(l.cc_return_ms) + 200.0) as u32));
        outcome
    }

    fn apply(&mut self, cell: Cell, value: &str) -> Outcome {
        let values = tvcontrols::values();
        if value == self.chosen(cell, &values) {
            return Outcome::Stay;
        }
        let value = value.to_string();
        match cell {
            Cell::Sound => {
                let before = values.sound;
                tvcontrols::patch(|c| c.sound = value.clone());
                tvcontrols::set_sound_mode(&value, move |done| {
                    if done.is_err() {
                        tvcontrols::patch(|c| c.sound = before);
                        toast_later("This TV didn't accept that sound mode");
                    }
                });
                Outcome::Stay
            }
            Cell::Picture => {
                tvcontrols::patch(|c| c.picture = value.clone());
                tvcontrols::set_picture_mode(&value, |done| match done {
                    Ok(()) => tvcontrols::read_backlight(),
                    Err(_) => toast_later("Couldn't change the picture mode"),
                });
                Outcome::Stay
            }
            Cell::Sleep => {
                let before = values.sleep;
                tvcontrols::patch(|c| c.sleep = value.clone());
                tvcontrols::set_sleep_timer(&value, move |done| {
                    if done.is_err() {
                        tvcontrols::patch(|c| c.sleep = before);
                        toast_later("Couldn't set the sleep timer");
                    }
                });
                Outcome::Stay
            }
            _ => {
                self.clock_format = value.clone();
                Outcome::Setting("clockFormat", json!(value))
            }
        }
    }

    fn inputs_key(&mut self, key: Key, now: u32) -> Outcome {
        let shown = self.inputs.lock().ok().and_then(|l| l.clone()).unwrap_or_default();
        match key {
            Key::Up if self.input_index == 0 => Outcome::Close,
            Key::Up => {
                self.input_index -= 1;
                self.bottom_down = None;
                Outcome::Stay
            }
            Key::Down if self.input_index + 1 < shown.len() => {
                self.input_index += 1;
                self.bottom_down = None;
                Outcome::Stay
            }
            Key::Down => self.double_down(now),
            Key::Back => Outcome::Close,
            Key::Ok => shown.get(self.input_index).map_or(Outcome::Stay, |input| Outcome::Open(input.app_id.clone())),
            _ => Outcome::Stay,
        }
    }

    pub fn pill(&self) -> &'static str {
        if self.kind == Kind::Controls { "controls" } else { "inputs" }
    }

    pub fn close(&mut self, now: u32, look: &Look) {
        if self.closing {
            return;
        }
        self.look = look.clone();
        self.closing = true;
        let l = &self.look;
        self.ink.to(0.0, 110.0, 0.0, now);
        let n = self.rows_in.len();
        for (r, s) in self.rows_in.iter_mut().enumerate() {
            s.to_after((n - 1 - r) as f32 * l.cc_row_stagger_ms * 0.5 + 40.0, 0.0, l.cc_close_ms, l.cc_close_bounce, now);
        }
        self.open_y.to_after(60.0, 0.0, l.cc_close_ms, l.cc_close_bounce, now);
        self.open_x.to_after(60.0 + l.cc_pinch_ms, 0.0, l.cc_close_ms, l.cc_close_bounce, now);
        self.shown.to_after(l.cc_close_ms * 0.55, 0.0, 120.0, 0.0, now);
    }

    pub fn closing(&self) -> bool {
        self.closing
    }

    pub fn closed(&self, now: u32) -> bool {
        self.closing && !self.shown.busy(now)
    }

    fn corner_at(&self, width: f32) -> (f32, f32) {
        (DESIGN_W - self.corner.0 - width, self.corner.1)
    }

    pub fn hit(&self, x: f32, y: f32) -> Option<Spot> {
        if self.closing {
            return None;
        }
        let inside = |left: f32, top: f32, w: f32, h: f32| x >= left && x < left + w && y >= top && y < top + h;
        match (&self.kind, &self.menu) {
            (Kind::Inputs(_), _) => {
                let (left, top) = self.corner_at(INPUTS_W);
                let count = self.inputs.lock().ok().and_then(|l| l.as_ref().map(Vec::len)).unwrap_or(0);
                (0..count).find(|&i| inside(left, top + i as f32 * (OPT_H + OPT_GAP), INPUTS_W, OPT_H)).map(Spot::Input)
            }
            (_, Some(menu)) if menu.ends_at.is_some() => None,
            (_, Some(menu)) => {
                let (left, top) = self.corner_at(CONTROLS_W);
                (0..options(menu.cell).len()).find(|&j| inside(left, top + option_y(j) - OPT_H / 2.0, CONTROLS_W, OPT_H)).map(Spot::Option)
            }
            _ => {
                let (left, top) = self.corner_at(CONTROLS_W);
                self.grid.iter().flat_map(|cells| cells.iter()).map(|c| c.0).find(|&cell| {
                    let (cx, cy, w, h) = cell_box(self.grid, cell);
                    inside(left + cx, top + cy, w, h)
                }).map(Spot::Cell)
            }
        }
    }

    pub fn point(&mut self, x: f32, y: f32, now: u32) -> bool {
        let before = self.focused_bead();
        match self.hit(x, y) {
            Some(Spot::Input(i)) if i != self.input_index => {
                self.input_index = i;
                self.bottom_down = None;
            }
            Some(Spot::Option(j)) => {
                if let Some(menu) = self.menu.as_mut() {
                    menu.index = j;
                }
            }
            Some(Spot::Cell(cell)) if cell != cell_at(self.grid, self.row, self.x).0 => {
                if let Some((row, i)) = self.grid.iter().enumerate().find_map(|(row, cells)| cells.iter().position(|c| c.0 == cell).map(|i| (row, i))) {
                    self.go_to(row, start_of(self.grid, row, i));
                }
            }
            _ => {}
        }
        let changed = before != self.focused_bead();
        if changed {
            self.lift_focused(before, now);
        }
        changed
    }

    fn place(&self, now: u32) -> Place {
        let reach = |s: &Spring| 0.06 + 0.94 * s.at(now).max(0.0);
        Place { ox: self.origin.0, oy: self.origin.1, sx: reach(&self.open_x), sy: reach(&self.open_y) }
    }

    fn row_place(&self, r: usize, left: f32, top: f32, width: f32, step: f32, now: u32) -> (f32, f32, f32) {
        let v = self.rows_in.get(r).map_or(1.0, |s| s.at(now));
        let k = 0.9 + 0.1 * v.max(0.0);
        (left + width * 0.6, top + r as f32 * step + (1.0 - v) * -26.0 * (r as f32 + 1.0), k)
    }

    fn glass(d: &Draw, cx: f32, cy: f32, w: f32, h: f32, f: f32, alpha: f32) {
        d.glass_bent(&Glass { x: cx - w / 2.0, y: cy - h / 2.0, w, h, radius: h / 2.0, blur: f, sheen: 1.0 + 1.6 * f, rim: 1.0 + 0.6 * f, alpha }, d.look.cc_glass_depth, d.look.cc_glass_bend);
    }

    fn mark(d: &mut Draw, path: &'static str, size: i32, cx: f32, cy: f32, k: f32, ink: [f32; 3], alpha: f32) {
        let picture = d.glyph(path, size, 1.8);
        let s = size as f32 * k;
        d.inked_picture(picture, cx - s / 2.0, cy - s / 2.0, s, s, [ink[0], ink[1], ink[2], alpha]);
    }

    fn row_inside(d: &mut Draw, row: &Row, cx: f32, cy: f32, k: f32, alpha: f32) {
        let left = -row.width / 2.0 + 20.0;
        let (mx, glyph_alpha) = (cx + (left + row.mark_box / 2.0) * k, if row.ink == GLYPH_INK { GLYPH_ALPHA } else { 1.0 });
        match row.mark {
            Mark::Glyph(path, size) => Self::mark(d, path, size, mx, cy, k, row.ink, glyph_alpha * alpha),
            Mark::Picture(picture) => {
                let s = 50.0 * k;
                d.inked_picture(picture, mx - s / 2.0, cy - s / 2.0, s, s, [1.0, 1.0, 1.0, GLYPH_ALPHA * alpha]);
            }
        }
        let tx = cx + (left + row.mark_box + 14.0) * k;
        let name_baseline = if row.sub.is_some() { -5.2 } else { 8.0 };
        if let Some(text) = d.text(row.name, &NAME) {
            text.draw_scaled(d, tx, cy + name_baseline * k, k, alpha);
        }
        if let Some(text) = row.sub.as_deref().and_then(|sub| d.text(sub, &SUB)) {
            text.draw_scaled(d, tx, cy + 21.2 * k, k, 0.7 * alpha);
        }
    }

    fn tile_row<'a>(&'a self, cell: Cell, values: &'a Controls) -> Row<'a> {
        let (sub, on) = match cell {
            Cell::Sound => (tvcontrols::sound_label(&values.sound).to_string(), false),
            Cell::Picture => (tvcontrols::picture_label(&values.picture).to_string(), false),
            Cell::Sleep => (tvcontrols::sleep_label(&values.sleep), values.sleep != "off"),
            _ => (clock_label(&self.clock_format).to_string(), self.clock_format != "auto"),
        };
        Row {
            width: 2.0 * UNIT + GAP,
            mark: Mark::Glyph(list_glyph(cell), 40),
            mark_box: 40.0,
            name: cell_label(cell),
            sub: Some(sub),
            ink: if on { ACCENT_ON } else { GLYPH_INK },
        }
    }

    fn draw_cell(&self, d: &mut Draw, cell: Cell, cx: f32, cy: f32, w: f32, h: f32, k: f32, f: f32, alpha: f32, ink: f32, values: &Controls) {
        if alpha <= 0.004 {
            return;
        }
        Self::glass(d, cx, cy, w, h, f, alpha);
        let ink = ink * alpha;
        if ink <= 0.0 {
            return;
        }
        match cell {
            Cell::Sound | Cell::Picture | Cell::Clock | Cell::Sleep => Self::row_inside(d, &self.tile_row(cell, values), cx, cy, k, ink),
            Cell::Backlight => {
                let (_, _, bw, bh) = cell_box(self.grid, cell);
                let fill = backlight_fill(d, bw, bh, values.backlight);
                d.picture(fill, cx - w / 2.0, cy - h / 2.0, w, h, (FILL_UNFOCUSED + (1.0 - FILL_UNFOCUSED) * f) * ink);
                let left = -bw / 2.0 + 22.0;
                Self::mark(d, SUN, 34, cx + (left + 17.0) * k, cy, k, GLYPH_INK, GLYPH_ALPHA * ink);
                if let Some(text) = d.text(cell_label(cell), &NAME) {
                    text.draw_scaled(d, cx + (left + 34.0 + 12.0) * k, cy + 8.0 * k, k, ink);
                }
                if let Some(text) = d.text(&values.backlight.to_string(), &NUMBER) {
                    text.draw_scaled(d, cx + (bw / 2.0 - 26.0) * k - text.advance * k, cy + 8.0 * k, k, ink);
                }
            }
            _ => {
                let on = cell == Cell::Eye && values.eye_comfort;
                Self::mark(d, circle_glyph(cell), 44, cx, cy, k, if on { ACCENT_ON } else { GLYPH_INK }, if on { ink } else { GLYPH_ALPHA * ink });
            }
        }
    }

    fn caption(&self, values: &Controls) -> Option<String> {
        if self.menu.is_some() {
            return None;
        }
        match cell_at(self.grid, self.row, self.x).0 {
            Cell::Restart if self.restart_asked => Some("Press OK again".to_string()),
            Cell::Eye => Some(format!("Eye Comfort: {}", if values.eye_comfort { "On" } else { "Off" })),
            cell @ (Cell::Settings | Cell::Art | Cell::ScreenOff | Cell::Restart) => Some(cell_label(cell).to_string()),
            _ => None,
        }
    }

    fn draw_controls(&mut self, d: &mut Draw, now: u32) {
        let values = tvcontrols::values();
        let place = self.place(now);
        let (shown, ink) = (self.shown.at(now).clamp(0.0, 1.0), self.ink.at(now).clamp(0.0, 1.0));
        let (left, top) = self.corner_at(CONTROLS_W);
        let menu_cell = self.menu.as_ref().map(|m| m.cell);
        let step = UNIT + GAP;
        for (r, cells) in self.grid.iter().enumerate() {
            let (rx, ry, rk) = self.row_place(r, left, top, CONTROLS_W, step, now);
            for &(cell, _) in cells.iter() {
                if Some(cell) == menu_cell {
                    continue;
                }
                let (x, y, w, h) = cell_box(self.grid, cell);
                let at = cell_index(self.grid, cell);
                let bead = &self.beads[at];
                let f = bead.lift.at(now);
                let p = bead.press.at(now);
                let lift = 1.0 + (FOCUS_LIFT - 1.0) * f;
                let (mut sx, mut sy, mut alpha) = (lift * (1.0 + p * 0.45), lift * (1.0 - p), shown);
                if let Some(menu) = &self.menu {
                    let rc = menu.recede[at].at(now);
                    sx *= 1.0 - 0.18 * rc;
                    sy *= 1.0 - 0.18 * rc;
                    alpha *= (1.0 - rc).clamp(0.0, 1.0);
                }
                let (cx, cy) = (left + x + w / 2.0, top + y + h / 2.0);
                let (cx, cy) = (rx + (cx - rx) * rk, ry + (cy - (top + r as f32 * step)) * rk);
                let (cx, cy) = place.at(cx, cy);
                let k = rk * place.ink() * (sx * sy).sqrt();
                self.draw_cell(d, cell, cx, cy, w * sx * rk * place.sx, h * sy * rk * place.sy, k, f.clamp(0.0, 1.0), alpha, ink, &values);
            }
        }
        if self.menu.is_none() {
            if let Some(caption) = self.caption(&values) {
                if let Some(text) = d.text(&caption, &CAPTION) {
                    let (cx, cy) = place.at(left + CONTROLS_W / 2.0, top + self.grid.len() as f32 * step + CAPTION_H / 2.0);
                    let k = place.ink();
                    text.draw_scaled(d, cx - text.advance * k / 2.0, cy + 8.0 * k, k, shown * ink);
                }
            }
        }
        self.draw_list(d, left, top, &place, shown, &values, now);
    }

    fn draw_list(&mut self, d: &mut Draw, left: f32, top: f32, place: &Place, shown: f32, values: &Controls, now: u32) {
        let Some(menu) = self.menu.as_ref() else { return };
        let cell = menu.cell;
        let list = options(cell);
        let chosen_value = self.chosen(cell, values);
        let tile = menu.tile.map(|s| s.at(now));
        let rects: Vec<(f32, f32, f32, f32, f32)> = (0..list.len())
            .map(|j| {
                if j == menu.chosen {
                    return (tile[0], tile[1], tile[2].max(0.0), tile[3].max(0.0), 1.0);
                }
                let v = menu.arrive[j].at(now);
                let lerp = |a: f32, b: f32| a + (b - a) * v;
                (tile[0] + (CONTROLS_W / 2.0 - tile[0]) * v.clamp(0.0, 1.0), lerp(tile[1], option_y(j)), lerp(tile[2], CONTROLS_W / 2.0).max(0.0), lerp(tile[3], OPT_H / 2.0).max(0.0), (v * 6.0).clamp(0.0, 1.0))
            })
            .collect();
        let shapes: Vec<Shape> = rects
            .iter()
            .enumerate()
            .map(|(j, &(cx, cy, hw, hh, a))| {
                let bead = &menu.beads[j];
                let f = bead.lift.at(now);
                let p = bead.press.at(now);
                let lift = if j == menu.chosen && menu.tile_ink.at(now) > 0.5 { 1.0 + (FOCUS_LIFT - 1.0) * f } else { 1.0 + (PRESS_LIFT - 1.0) * f };
                let (x, y) = place.at(left + cx, top + cy);
                Shape { cx: x, cy: y, hw: hw * lift * (1.0 + p * 0.45) * place.sx, hh: hh * lift * (1.0 - p) * place.sy, radius: 0.0, focus: f.clamp(0.0, 1.0), alpha: a * shown, list: false, tail: (0.0, 0.0), swell: (0.0, 0.0) }
            })
            .collect();
        let mut order: Vec<usize> = (0..shapes.len()).filter(|&j| j != menu.chosen).collect();
        order.sort_by_key(|&j| std::cmp::Reverse((j as i32 - menu.chosen as i32).abs()));
        order.push(menu.chosen);
        for &j in &order {
            let s = shapes[j];
            if s.alpha > 0.004 && s.hw > 0.5 && s.hh > 0.5 {
                let f = s.focus;
                d.glass_bent(&Glass { x: s.cx - s.hw, y: s.cy - s.hh, w: 2.0 * s.hw, h: 2.0 * s.hh, radius: s.hh, blur: f, sheen: 1.0 + 1.6 * f, rim: 1.0 + 0.6 * f, alpha: s.alpha }, d.look.cc_list_glass_depth, d.look.cc_list_glass_bend);
            }
        }
        let (ink, tile_ink) = (menu.ink.at(now).clamp(0.0, 1.0), menu.tile_ink.at(now).clamp(0.0, 1.0));
        let tile_shape = shapes[menu.chosen];
        if tile_ink > 0.0 {
            let k = place.ink() * (tile_shape.hh / (UNIT / 2.0)).min(tile_shape.hw / (cell_box(self.grid, cell).2 / 2.0));
            Self::row_inside(d, &self.tile_row(cell, values), tile_shape.cx, tile_shape.cy, k, tile_ink * shown);
        }
        if ink <= 0.0 {
            return;
        }
        for (j, (value, label)) in list.iter().enumerate() {
            let s = shapes[j];
            let landed = if j == menu.chosen { 1.0 } else { ((menu.arrive[j].at(now) - 0.6) / 0.4).clamp(0.0, 1.0) };
            let a = ink * shown * landed;
            if a <= 0.0 {
                continue;
            }
            let k = (s.hh / (OPT_H / 2.0)).min(s.hw / (CONTROLS_W / 2.0));
            let row = Row { width: CONTROLS_W, mark: Mark::Glyph(list_glyph(cell), 34), mark_box: 34.0, name: label, sub: None, ink: if *value == chosen_value { ACCENT_ON } else { GLYPH_INK } };
            Self::row_inside(d, &row, s.cx, s.cy, k, a);
        }
    }

    fn input_icon(d: &mut Draw, name: &str) -> Tex {
        let key = format!("input:{name}");
        if let Some(picture) = d.pictures.find(&key) {
            return picture;
        }
        let loaded = decoded(&format!("{}/icons/inputs/{name}", d.app_dir)).or_else(|| decoded(&format!("{}/icons/inputs/{STAND_IN_ICON}", d.app_dir)));
        let Some(image) = loaded else { return Tex::default() };
        let picture = d.gfx.upload_rgba(&image.rgba, image.w, image.h);
        d.keep(&key, picture);
        picture
    }

    fn draw_inputs(&mut self, d: &mut Draw, now: u32) {
        let Some(shown) = self.inputs.lock().ok().and_then(|l| l.clone()) else { return };
        let place = self.place(now);
        let (seen, ink) = (self.shown.at(now).clamp(0.0, 1.0), self.ink.at(now).clamp(0.0, 1.0));
        let (left, top) = self.corner_at(INPUTS_W);
        if shown.is_empty() {
            if let Some(text) = d.text("No inputs selected: add some in Settings > Sources", &CAPTION) {
                let (cx, cy) = place.at(left + INPUTS_W / 2.0, top + CAPTION_H / 2.0);
                let k = place.ink();
                text.draw_scaled(d, cx - text.advance * k / 2.0, cy + 8.0 * k, k, seen * ink);
            }
            return;
        }
        let step = OPT_H + OPT_GAP;
        for (i, input) in shown.iter().enumerate() {
            let bead = self.input_beads.get(i).copied().unwrap_or(Bead::still(if i == self.input_index { 1.0 } else { 0.0 }));
            let f = bead.lift.at(now);
            let p = bead.press.at(now);
            let (rx, ry, rk) = self.row_place(i, left, top, INPUTS_W, step, now);
            let (cx, cy) = (left + INPUTS_W / 2.0, top + i as f32 * step + OPT_H / 2.0);
            let (cx, cy) = place.at(rx + (cx - rx) * rk, ry + (cy - (top + i as f32 * step)) * rk);
            let lift = 1.0 + (PRESS_LIFT - 1.0) * f;
            let (w, h) = (INPUTS_W * lift * (1.0 + p * 0.45) * rk * place.sx, OPT_H * lift * (1.0 - p) * rk * place.sy);
            let k = lift * rk * place.ink();
            Self::glass(d, cx, cy, w, h, f.clamp(0.0, 1.0), seen);
            let icon = Self::input_icon(d, &input.icon);
            let row = Row { width: INPUTS_W, mark: Mark::Picture(icon), mark_box: 40.0, name: &input.label, sub: None, ink: GLYPH_INK };
            Self::row_inside(d, &row, cx, cy, k, seen * ink);
        }
    }

    pub fn opened(&self, now: u32) -> f32 {
        self.shown.at(now).clamp(0.0, 1.0)
    }

    pub fn draw(&mut self, d: &mut Draw, now: u32) {
        if self.look != d.look {
            self.look = d.look.clone();
        }
        self.settle(now);
        match self.kind {
            Kind::Controls => self.draw_controls(d, now),
            Kind::Inputs(_) => self.draw_inputs(d, now),
        }
        self.drawn_at_rest = !self.busy(now);
    }

    fn busy(&self, now: u32) -> bool {
        [&self.open_x, &self.open_y, &self.shown, &self.ink].iter().any(|s| s.busy(now))
            || self.rows_in.iter().any(|s| s.busy(now))
            || self.beads.iter().any(|b| b.busy(now))
            || self.input_beads.iter().any(|b| b.busy(now))
            || self.menu.as_ref().is_some_and(|m| {
                m.ends_at.is_some()
                    || m.beads.iter().any(|b| b.busy(now))
                    || m.arrive.iter().chain(m.tile.iter()).chain(m.recede.iter()).any(|s| s.busy(now))
                    || [&m.ink, &m.tile_ink].iter().any(|s| s.busy(now))
            })
    }

    pub fn moving(&self, now: u32) -> bool {
        self.busy(now) || !self.drawn_at_rest
    }

    pub fn where_now(&self) -> Value {
        match &self.kind {
            Kind::Controls => {
                let focused = match &self.menu {
                    Some(menu) => {
                        let label = options(menu.cell).get(menu.index).map(|o| o.1.clone()).unwrap_or_default();
                        json!({"part": "option", "label": label, "index": menu.index, "in": cell_label(menu.cell)})
                    }
                    None => json!({"part": "control", "label": cell_label(cell_at(self.grid, self.row, self.x).0), "row": self.row}),
                };
                json!({"panel": "controls", "focused": [focused]})
            }
            Kind::Inputs(_) => {
                let shown = self.inputs.lock().ok().and_then(|l| l.clone()).unwrap_or_default();
                let focused: Vec<Value> = shown.get(self.input_index).map(|i| json!({"part": "input", "label": i.label, "id": i.app_id, "index": self.input_index})).into_iter().collect();
                json!({"panel": "inputs", "focused": focused})
            }
        }
    }
}

fn backlight_fill(d: &mut Draw, w: f32, h: f32, percent: i32) -> Tex {
    let key = format!("shape:backlight:{percent}");
    if let Some(picture) = d.pictures.find(&key) {
        return picture;
    }
    let (pw, ph) = ((w * FOCUS_LIFT).round() as usize, (h * FOCUS_LIFT).round() as usize);
    let rgba = backlight_fill_pixels(pw, ph, percent.clamp(0, 100) as f32 / 100.0, FOCUS_LIFT);
    let picture = d.gfx.upload_rgba(&rgba, pw as i32, ph as i32);
    d.keep(&key, picture);
    picture
}

fn backlight_fill_pixels(pw: usize, ph: usize, part: f32, px: f32) -> Vec<u8> {
    let (w, h) = (pw as f32, ph as f32);
    let r = h / 2.0;
    let filled = (w * part).round();
    let stop = |t: f32| {
        let i = FILL_STOPS.windows(2).position(|s| t <= s[1].0).unwrap_or(FILL_STOPS.len() - 2);
        let (a, b) = (FILL_STOPS[i], FILL_STOPS[i + 1]);
        a.1 + (b.1 - a.1) * ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)
    };
    let mut rgba = vec![0u8; pw * ph * 4];
    for y in 0..ph {
        for x in 0..pw {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let dx = (fx - w / 2.0).abs() - (w / 2.0 - r);
            let dist = (dx.max(0.0).powi(2) + (fy - h / 2.0).powi(2)).sqrt() - r;
            let inside = (0.5 - dist).clamp(0.0, 1.0);
            if inside <= 0.0 {
                continue;
            }
            let (white, black) = if fx < filled {
                let t = ((fx / filled.max(1.0)) + fy / h) / 2.0;
                let edge = |d: f32| (1.0 - d / (1.5 * px)).clamp(0.0, 1.0);
                let light = FILL_RIM_LIGHT * edge(fy).max(edge(fx)) + FILL_RIM_DARK_SIDE * edge(h - fy).max(edge(filled - fx));
                let near = fx.min(fy).min(h - fy).min(filled - fx);
                let glow = FILL_GLOW.1 * (1.0 - near / (FILL_GLOW.0 * px)).clamp(0.0, 1.0);
                ((stop(t) + light + glow).min(1.0), 0.0)
            } else {
                let past = fx - filled - FILL_SHADOW.0 * px;
                let spread = FILL_SHADOW.1 * px;
                let shadow = if filled <= 0.0 { 0.0 } else { FILL_SHADOW.2 * (1.0 - ((past + spread / 2.0) / spread).clamp(0.0, 1.0)) };
                (0.0, shadow)
            };
            let a = (white + black * (1.0 - white)) * inside;
            let v = (white * inside * 255.0).round() as u8;
            rgba[(y * pw + x) * 4..][..4].copy_from_slice(&[v, v, v, (a * 255.0).round() as u8]);
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_pinches_back_toward_its_button_and_is_gone_once_it_has_faded() {
        let look = Look::defaults();
        let mut panel = ControlCenter::fresh(Kind::Controls, "auto", &look);
        panel.close(1000, &look);
        assert!(panel.opened(1000) > 0.99);
        let half = 1000 + (look.cc_close_ms * 0.5) as u32;
        let place = panel.place(half);
        assert!(place.sy < place.sx, "it pinches top to bottom first");
        assert!(!panel.closed(half));
        assert!(panel.closed(1000 + (look.cc_close_ms * 0.55 + 1500.0) as u32));
    }

    #[test]
    fn a_new_panel_waits_for_the_drip_then_pours_out_row_by_row() {
        let look = Look::defaults();
        let panel = ControlCenter::new(Kind::Controls, "auto", &look, 200.0, 1602.0, 1000);
        assert_eq!(panel.opened(1100), 0.0);
        let early = 1000 + 200 + (look.cc_open_ms * 0.4) as u32;
        assert!(panel.rows_in[0].at(early) > panel.rows_in[3].at(early));
        assert!(panel.opened(3000) > 0.99);
    }

    #[test]
    fn the_backlight_fill_ends_at_its_value_and_stays_inside_the_bar() {
        let (w, h) = (300, 90);
        let pixels = backlight_fill_pixels(w, h, 0.5, 1.0);
        let white = |x: usize, y: usize| pixels[(y * w + x) * 4];
        let cover = |x: usize, y: usize| pixels[(y * w + x) * 4 + 3];
        assert!(white(140, 45) > 0);
        assert_eq!(white(160, 45), 0);
        assert!(cover(155, 45) > 0, "the fill throws a shadow past its end");
        assert_eq!(cover(250, 45), 0);
        assert_eq!(cover(0, 0), 0, "the bar's round end is left clear");
    }

    fn panel() -> ControlCenter {
        ControlCenter::fresh(Kind::Controls, "auto", &Look::defaults())
    }

    fn press(panel: &mut ControlCenter, keys: &[Key], now: u32) -> Outcome {
        keys.iter().fold(Outcome::Stay, |_, key| panel.react(*key, now))
    }

    #[test]
    fn every_sleep_time_offered_is_one_the_tv_takes_and_the_list_is_no_longer_than_picture_modes() {
        assert!(SLEEP_CHOICES.iter().all(|m| crate::root::SLEEP_MINUTES.contains(m)));
        assert!(options(Cell::Sleep).len() <= options(Cell::Picture).len());
    }

    #[test]
    fn down_keeps_the_column_so_restart_leads_to_eye_comfort_and_screen_off_to_the_backlight() {
        let mut p = panel();
        press(&mut p, &[Key::Down, Key::Down, Key::Right, Key::Right, Key::Right, Key::Right], 0);
        assert_eq!(cell_at(p.grid, p.row, p.x).0, Cell::Restart);
        press(&mut p, &[Key::Down], 0);
        assert_eq!(cell_at(p.grid, p.row, p.x).0, Cell::Eye);
        press(&mut p, &[Key::Up, Key::Left], 0);
        assert_eq!(cell_at(p.grid, p.row, p.x).0, Cell::ScreenOff);
        press(&mut p, &[Key::Down], 0);
        assert_eq!(cell_at(p.grid, p.row, p.x).0, Cell::Backlight);
    }

    #[test]
    fn restart_restarts_only_on_a_second_ok() {
        let mut p = panel();
        p.grid = QUICK_GRID;
        press(&mut p, &[Key::Down, Key::Down, Key::Right, Key::Right, Key::Right], 0);
        assert_eq!(cell_at(p.grid, p.row, p.x).0, Cell::Restart);
        assert_eq!(press(&mut p, &[Key::Ok], 0), Outcome::Stay);
        assert_eq!(p.caption(&tvcontrols::values()).as_deref(), Some("Press OK again"));
        press(&mut p, &[Key::Left, Key::Right], 0);
        assert_eq!(p.caption(&tvcontrols::values()).as_deref(), Some("Restart"));
        press(&mut p, &[Key::Up], 0);
        assert_eq!(cell_at(p.grid, p.row, p.x).0, Cell::Eye);
    }

    #[test]
    fn control_center_and_quick_settings_have_the_same_small_buttons_in_the_same_order_under_the_big_ones() {
        let small = |grid: Grid| grid.iter().find(|r| r.len() == COLUMNS).map(|r| r.iter().map(|c| c.0).collect::<Vec<_>>());
        let order = Some(vec![Cell::Art, Cell::Settings, Cell::ScreenOff, Cell::Restart]);
        assert_eq!(small(GRID), order);
        assert_eq!(small(QUICK_GRID), order);
        assert_eq!(QUICK_GRID.last().map(|r| r.len()), Some(COLUMNS));
        assert!(!QUICK_GRID.iter().flat_map(|r| r.iter()).any(|c| matches!(c.0, Cell::Clock | Cell::Sleep)));
    }

    #[test]
    fn quick_settings_sits_closer_to_the_corner_than_control_center() {
        let (quick, home) = (ControlCenter::quick(&Look::defaults(), 0), panel());
        assert!(quick.corner.0 < home.corner.0 && quick.corner.1 < home.corner.1);
    }

    #[test]
    fn up_past_the_top_closes_and_down_twice_at_the_bottom_goes_to_the_glass_bar() {
        assert_eq!(press(&mut panel(), &[Key::Up], 0), Outcome::Close);
        let mut p = panel();
        assert_eq!(press(&mut p, &[Key::Down, Key::Down, Key::Down, Key::Down], 5000), Outcome::Stay);
        assert_eq!(press(&mut p, &[Key::Down], 7000), Outcome::Stay);
        assert_eq!(press(&mut p, &[Key::Down], 7400), Outcome::CloseDown);
    }

    #[test]
    fn a_list_moves_as_soon_as_it_opens_and_a_clock_format_picked_comes_back_as_the_setting() {
        let mut p = panel();
        press(&mut p, &[Key::Down, Key::Ok], 0);
        assert_eq!(press(&mut p, &[Key::Down], 10), Outcome::Stay);
        assert_eq!(p.menu.as_ref().map(|m| m.index), Some(1));
        assert_eq!(press(&mut p, &[Key::Ok], 1000), Outcome::Setting("clockFormat", json!("12h")));
        assert_eq!(p.clock_format, "12h");
        press(&mut p, &[Key::Back], 2000);
        assert!(p.menu.is_none());
    }

    #[test]
    fn inputs_open_the_one_chosen_and_up_past_the_first_closes() {
        let mut p = ControlCenter::fresh(Kind::Inputs(Vec::new()), "auto", &Look::defaults());
        *p.inputs.lock().unwrap() = Some(vec![
            Input { app_id: "com.webos.app.livetv".into(), label: "Live TV".into(), icon: "tv.png".into() },
            Input { app_id: "com.webos.app.hdmi1".into(), label: "Chromecast".into(), icon: "HDMI_1.png".into() },
        ]);
        assert_eq!(press(&mut p, &[Key::Down, Key::Ok], 0), Outcome::Open("com.webos.app.hdmi1".into()));
        assert_eq!(press(&mut p, &[Key::Down], 5000), Outcome::Stay);
        assert_eq!(press(&mut p, &[Key::Down], 5100), Outcome::CloseDown);
        assert_eq!(press(&mut p, &[Key::Up, Key::Up], 9000), Outcome::Close);
    }

    #[test]
    fn the_pointer_finds_the_control_under_it_and_nothing_between_and_ok_presses_what_it_found() {
        let mut p = panel();
        assert_eq!(p.hit(1381.0 + 300.0, 195.0), Some(Spot::Cell(Cell::Picture)));
        assert_eq!(p.hit(1381.0 + 207.0, 195.0), None);
        assert_eq!(p.hit(1500.0, 1000.0), None);
        assert!(p.point(1534.0, 411.0, 0));
        assert_eq!(press(&mut p, &[Key::Ok], 0), Outcome::Action("settings"));
    }

    #[test]
    fn the_pointer_finds_the_input_under_it_and_nothing_between_and_ok_opens_what_it_found() {
        let mut p = ControlCenter::fresh(Kind::Inputs(Vec::new()), "auto", &Look::defaults());
        *p.inputs.lock().unwrap() = Some(vec![
            Input { app_id: "com.webos.app.livetv".into(), label: "Live TV".into(), icon: "tv.png".into() },
            Input { app_id: "com.webos.app.hdmi1".into(), label: "Chromecast".into(), icon: "HDMI_1.png".into() },
        ]);
        assert_eq!(p.hit(1600.0, 186.0), Some(Spot::Input(0)));
        assert_eq!(p.hit(1600.0, 228.0), None);
        assert!(p.point(1600.0, 270.0, 0));
        assert_eq!(press(&mut p, &[Key::Ok], 0), Outcome::Open("com.webos.app.hdmi1".into()));
    }
}
