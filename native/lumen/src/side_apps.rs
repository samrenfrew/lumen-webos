use crate::control_center::ControlCenter;
use crate::draw::Draw;
use crate::ffi::*;
use crate::gfx::{Tex, DESIGN_W};
use crate::settings::Settings;
use crate::{note, store, ticks, App, SETTINGS_FILE};
use serde_json::Value;

pub const OVERLAY_APP_ID: &str = "com.samrenfrew.lumen.native.overlay";
const OVERLAY_PROGRAM: &str = "lumen-overlay";
pub const IDLE_CLOSE_MS: u32 = 30_000;
pub const CLOSE_AFTER_MS: u32 = 400;
const QUICK_GLASS_RGB: [u8; 3] = [40, 44, 58];
const SHADE_W: f32 = 900.0;
const SHADE_H: f32 = 760.0;
const SHADE_STEPS: [(f32, f32); 3] = [(0.0, 0.6), (0.45, 0.32), (0.72, 0.0)];
const SHADE_RGB: [f32; 3] = [8.0 / 255.0, 10.0 / 255.0, 18.0 / 255.0];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Guide,
    Quick,
    Dock,
}

impl Side {
    pub fn name(self) -> &'static str {
        match self {
            Side::Guide => "overlay guide",
            Side::Quick => "overlay quick",
            Side::Dock => "overlay dock",
        }
    }

}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Guide,
    Quick,
    Saver,
    Dock,
}

pub fn mode_of(args: &[String]) -> Option<Mode> {
    let program = args.first().and_then(|a| a.rsplit('/').next()).unwrap_or("");
    let first = args.get(1).map_or("", String::as_str);
    let launch = serde_json::from_str::<Value>(first).unwrap_or(Value::Null);
    let launched_as = launch["appId"].as_str();
    if launched_as == Some(crate::APP_ID) {
        return None;
    }
    let asked = match launch["parameters"]["mode"].as_str() {
        Some("guide") => Some(Mode::Guide),
        Some("quick") => Some(Mode::Quick),
        Some("saver") => Some(Mode::Saver),
        Some("dock") => Some(Mode::Dock),
        _ => None,
    };
    asked.or(match (program, launched_as) {
        (OVERLAY_PROGRAM, _) | (_, Some(OVERLAY_APP_ID)) => Some(Mode::Saver),
        _ if first == "--saver" => Some(Mode::Saver),
        _ => None,
    })
}

pub fn bus_name(args: &[String]) -> String {
    if let Some(id) = args.get(1).and_then(|a| crate::launched_as(a)) {
        return id;
    }
    match mode_of(args) {
        Some(_) => OVERLAY_APP_ID,
        None => crate::APP_ID,
    }
    .to_string()
}

pub fn side_of(args: &[String]) -> Option<Side> {
    match mode_of(args)? {
        Mode::Guide => Some(Side::Guide),
        Mode::Quick => Some(Side::Quick),
        Mode::Dock => Some(Side::Dock),
        Mode::Saver => None,
    }
}

pub fn side_for(parameters: &Value) -> Option<Side> {
    match parameters["mode"].as_str()? {
        "guide" => Some(Side::Guide),
        "quick" => Some(Side::Quick),
        "dock" => Some(Side::Dock),
        _ => None,
    }
}

pub fn switches_to(now: Side, parameters: &Value) -> Option<Side> {
    side_for(parameters).filter(|&asked| asked != now)
}

pub fn is_home_press(parameters: &Value) -> bool {
    parameters["mode"].as_str() == Some("dock")
}

pub fn asked_to_stay_hidden(launch: &Value) -> bool {
    launch["hidden"].as_bool() == Some(true) || launch["parameters"]["hidden"].as_bool() == Some(true)
}

fn shade_alpha(x: f32, y: f32) -> f32 {
    let reach = (((SHADE_W - x) / SHADE_W).powi(2) + (y / SHADE_H).powi(2)).sqrt() / std::f32::consts::SQRT_2;
    let at = SHADE_STEPS.windows(2).find(|w| reach <= w[1].0);
    match at {
        Some(w) => w[0].1 + (w[1].1 - w[0].1) * (reach - w[0].0) / (w[1].0 - w[0].0),
        None => 0.0,
    }
}

fn shade(d: &mut Draw) -> Tex {
    let key = "quick:shade";
    if let Some(picture) = d.pictures.find(key) {
        return picture;
    }
    let (w, h) = ((SHADE_W / 4.0) as usize, (SHADE_H / 4.0) as usize);
    let mut rgba = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let a = shade_alpha((x as f32 + 0.5) * 4.0, (y as f32 + 0.5) * 4.0);
            let px = [SHADE_RGB[0] * a, SHADE_RGB[1] * a, SHADE_RGB[2] * a, a].map(|c| (c * 255.0) as u8);
            rgba[(y * w + x) * 4..][..4].copy_from_slice(&px);
        }
    }
    let picture = d.gfx.upload_rgba(&rgba, w as i32, h as i32);
    d.keep(key, picture);
    picture
}

impl App {
    pub(crate) fn start_side(&mut self, side: Side, launch: &Value) {
        if let Some(text) = store::read(SETTINGS_FILE) {
            if let Some(kept) = Settings::parse(&text) {
                self.settings = kept;
                self.saved = serde_json::from_str(&text).unwrap_or(Value::Null);
            }
        }
        self.tick_clock();
        if asked_to_stay_hidden(launch) {
            note!("{}: asked to start hidden", side.name());
            self.side = Some(side);
            return self.end_or_park();
        }
        self.open_side(side, &launch["parameters"]);
    }

    fn open_side(&mut self, side: Side, parameters: &Value) {
        self.side = Some(side);
        self.over_live_tv = side == Side::Guide;
        self.draw.see_through = side == Side::Quick;
        match side {
            Side::Guide => {
                self.live.load_kept();
                self.open_guide(parameters["view"].as_str() == Some("full"));
            }
            Side::Quick => {
                let glass = QUICK_GLASS_RGB.iter().chain(&[255]).copied().cycle().take(4 * 4 * 4).collect::<Vec<u8>>();
                self.draw.glass_backdrop = self.draw.gfx.upload_rgba(&glass, 4, 4);
                self.panel = Some(ControlCenter::quick(&self.draw.look, ticks()));
            }
            Side::Dock => self.open_dock(parameters["app"].as_str()),
        }
        self.redraw = true;
    }

    fn switch_side(&mut self, to: Side, parameters: &Value) {
        note!("relaunch {}: switching from {} to {}", parameters, self.side.map_or("", Side::name), to.name());
        if self.guide.take().is_some() {
            self.live.guide_opened(false, &self.settings, crate::clock::unix_now());
        }
        self.panel = None;
        self.quit_at = None;
        self.open_side(to, parameters);
    }

    pub(crate) fn become_saver(&mut self, parameters: &Value) {
        note!("relaunch {}: switching from {} to the screensaver", parameters, self.side.map_or("", Side::name));
        if self.guide.take().is_some() {
            self.live.guide_opened(false, &self.settings, crate::clock::unix_now());
        }
        self.panel = None;
        self.quit_at = None;
        self.side = None;
        self.over_live_tv = false;
        self.alone = true;
        self.home = crate::home::Home::new();
        self.start_alone();
    }

    pub(crate) fn close_side(&mut self) {
        if self.quit_at.is_some() {
            return;
        }
        note!("{}: closing", self.side.map_or("", Side::name));
        if self.side == Some(Side::Dock) {
            self.home.drop_dock(ticks());
        }
        self.guide = None;
        if let Some(panel) = self.panel.as_mut() {
            panel.close(ticks(), &self.draw.look);
        }
        self.quit_at = Some(ticks().wrapping_add(CLOSE_AFTER_MS));
        self.redraw = true;
    }

    pub(crate) fn side_relaunched(&mut self, parameters: &Value) {
        if asked_to_stay_hidden(parameters) {
            if self.side == Some(Side::Guide) {
                note!("relaunch {}: Live TV left, so the Guide closes", parameters);
                return self.close_side();
            }
            return note!("relaunch {}: hidden start while up, left as it is", parameters);
        }
        if parameters["mode"].as_str() == Some("saver") {
            return self.become_saver(parameters);
        }
        if let Some(to) = self.side.and_then(|now| switches_to(now, parameters)) {
            return self.switch_side(to, parameters);
        }
        if self.side == Some(Side::Dock) && is_home_press(parameters) {
            note!("relaunch {}: Home pressed again over the Dock, so home opens", parameters);
            return self.leave_dock(crate::home::DockExit::Bar);
        }
        note!("relaunch {}: closing, as LIST or the gear pressed again does", parameters);
        self.close_side();
    }

    pub(crate) fn side_wait_ms(&mut self) -> Option<u32> {
        self.side?;
        if self.parked {
            return None;
        }
        let now = ticks();
        if let Some(at) = self.quit_at {
            let left = at.wrapping_sub(now) as i32;
            if left <= 0 {
                self.end_or_park();
                return None;
            }
            return Some(left as u32);
        }
        let idle = now.wrapping_sub(self.touched_at);
        let idle_close_ms = match self.side? {
            Side::Dock if self.settings.dock_hide_seconds == 0 => return None,
            Side::Dock => self.settings.dock_hide_seconds * 1000,
            _ => IDLE_CLOSE_MS,
        };
        if idle >= idle_close_ms {
            note!("closing after {} s without a key", idle_close_ms / 1000);
            self.close_side();
            return Some(CLOSE_AFTER_MS);
        }
        Some(idle_close_ms - idle)
    }

    pub(crate) fn end_or_park(&mut self) {
        if !self.parkable {
            self.running = false;
            return;
        }
        #[cfg(feature = "webos")]
        unsafe {
            lumen_unmap_window();
        }
        self.parked = true;
        self.hidden = true;
        self.quit_at = None;
        self.dock_exit_waiting = None;
        self.guide = None;
        self.panel = None;
        self.home.hidden(&mut self.draw);
        note!("parked: out of sight and still running, so the next open is quick; RSS {} kB", crate::util::status_kb("VmRSS"));
    }

    pub(crate) fn unpark(&mut self, parameters: &Value) {
        if asked_to_stay_hidden(parameters) {
            return note!("relaunch {}: parked, and asked to stay out of sight", parameters);
        }
        note!("relaunch {}: back from parked", parameters);
        self.parked = false;
        self.hidden = false;
        self.home = crate::home::Home::new();
        match side_for(parameters) {
            Some(side) => {
                self.alone = false;
                self.start_side(side, &serde_json::json!({"parameters": parameters}));
            }
            None => {
                self.side = None;
                self.over_live_tv = false;
                self.alone = true;
                self.start_alone();
            }
        }
        self.redraw = true;
    }

    pub(crate) fn draw_quick(&mut self, now: u32) {
        self.draw.pictures.next_frame();
        self.draw.gfx.into_screen();
        unsafe {
            glClearColor(0.0, 0.0, 0.0, 0.0);
            glClear(GL_COLOR_BUFFER_BIT);
            glEnable(GL_BLEND);
            glBlendFuncSeparate(GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
        }
        let Some(panel) = self.panel.as_mut() else { return };
        let grown = panel.opened(now);
        let shade = shade(&mut self.draw);
        self.draw.picture(shade, DESIGN_W - SHADE_W, 0.0, SHADE_W, SHADE_H, grown);
        panel.draw(&mut self.draw, now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(program: &str, launch: &str) -> Vec<String> {
        vec![program.to_string(), launch.to_string()]
    }

    #[test]
    fn a_relaunch_in_the_other_mode_switches_and_the_same_mode_or_none_closes() {
        let params = |text: &str| serde_json::from_str::<Value>(text).unwrap();
        assert_eq!(switches_to(Side::Guide, &params(r#"{"mode":"quick"}"#)), Some(Side::Quick));
        assert_eq!(switches_to(Side::Quick, &params(r#"{"mode":"guide","view":"full"}"#)), Some(Side::Guide));
        assert_eq!(switches_to(Side::Guide, &params(r#"{"mode":"guide"}"#)), None);
        assert_eq!(switches_to(Side::Quick, &params("{}")), None);
        assert_eq!(switches_to(Side::Guide, &params(r#"{"mode":"saver"}"#)), None);
        assert_eq!(switches_to(Side::Guide, &params(r#"{"mode":"dock","app":"com.webos.app.livetv"}"#)), Some(Side::Dock));
        assert_eq!(switches_to(Side::Dock, &params(r#"{"mode":"quick"}"#)), Some(Side::Quick));
        assert_eq!(switches_to(Side::Dock, &params(r#"{"mode":"dock"}"#)), None);
    }

    #[test]
    fn a_parked_overlay_comes_back_in_the_mode_it_is_asked_for_and_with_none_as_the_screensaver() {
        assert_eq!(side_for(&serde_json::json!({"mode": "dock", "app": "com.webos.app.livetv"})), Some(Side::Dock));
        assert_eq!(side_for(&serde_json::json!({"mode": "guide", "view": "full"})), Some(Side::Guide));
        assert_eq!(side_for(&serde_json::json!({"mode": "quick"})), Some(Side::Quick));
        assert_eq!(side_for(&serde_json::json!({"mode": "saver"})), None);
        assert_eq!(side_for(&serde_json::json!({})), None);
    }

    #[test]
    fn only_a_launch_in_dock_mode_is_a_home_press() {
        assert!(is_home_press(&serde_json::json!({"mode": "dock", "app": "youtube.leanback.v4"})));
        assert!(!is_home_press(&serde_json::json!({"mode": "guide"})));
        assert!(!is_home_press(&serde_json::json!({})));
    }

    #[test]
    fn the_overlay_is_known_by_its_program_or_the_app_id_it_was_launched_as_and_the_old_side_apps_are_not() {
        assert_eq!(mode_of(&args("/apps/x/lumen-overlay", "{}")), Some(Mode::Saver));
        assert_eq!(side_of(&args("lumen", r#"{"appId":"com.samrenfrew.lumen.native.overlay","parameters":{"mode":"guide","view":"full"}}"#)), Some(Side::Guide));
        assert_eq!(mode_of(&args("/apps/x/lumen-guide", "{}")), None);
        assert_eq!(mode_of(&args("lumen", r#"{"appId":"com.samrenfrew.lumen.native.quick"}"#)), None);
        assert_eq!(side_of(&args("lumen", r#"{"appId":"com.samrenfrew.lumen.native"}"#)), None);
    }

    #[test]
    fn the_mode_in_the_launch_parameters_wins_over_the_program_and_app_id() {
        let overlay = |mode: &str| args("lumen-overlay", &format!(r#"{{"appId":"com.samrenfrew.lumen.native.overlay","parameters":{{"mode":"{mode}"}}}}"#));
        assert_eq!(mode_of(&overlay("guide")), Some(Mode::Guide));
        assert_eq!(mode_of(&overlay("quick")), Some(Mode::Quick));
        assert_eq!(mode_of(&overlay("saver")), Some(Mode::Saver));
        assert_eq!(mode_of(&overlay("dock")), Some(Mode::Dock));
        assert_eq!(mode_of(&args("lumen-overlay", r#"{"parameters":{"mode":"quick"}}"#)), Some(Mode::Quick));
        assert_eq!(mode_of(&args("lumen-overlay", r#"{"parameters":{"mode":"nonsense"}}"#)), Some(Mode::Saver));
    }

    #[test]
    fn it_joins_the_bus_as_the_app_the_tv_launched_whatever_its_mode() {
        assert_eq!(bus_name(&args("lumen-overlay", r#"{"appId":"com.webos.app.screensaver","parameters":{}}"#)), "com.webos.app.screensaver");
        assert_eq!(bus_name(&args("lumen-overlay", r#"{"parameters":{"mode":"quick"}}"#)), OVERLAY_APP_ID);
        assert_eq!(bus_name(&args("lumen", "--saver")), OVERLAY_APP_ID);
        assert_eq!(bus_name(&args("lumen", "--shot")), crate::APP_ID);
    }

    #[test]
    fn the_overlay_app_with_no_mode_is_the_screensaver() {
        assert_eq!(mode_of(&args("lumen-overlay", "{}")), Some(Mode::Saver));
        assert_eq!(mode_of(&args("lumen", r#"{"appId":"com.samrenfrew.lumen.native.overlay","parameters":{}}"#)), Some(Mode::Saver));
    }

    #[test]
    fn home_stays_home_whatever_mode_it_is_asked_for() {
        assert_eq!(mode_of(&args("lumen", r#"{"appId":"com.samrenfrew.lumen.native","parameters":{"mode":"quick"}}"#)), None);
        assert_eq!(mode_of(&args("lumen", "--shot")), None);
    }

    #[test]
    fn a_hidden_start_is_seen_in_the_launch_or_its_parameters() {
        assert!(asked_to_stay_hidden(&serde_json::json!({"parameters": {"hidden": true}})));
        assert!(asked_to_stay_hidden(&serde_json::json!({"hidden": true})));
        assert!(!asked_to_stay_hidden(&serde_json::json!({"parameters": {"view": "full"}})));
    }

    #[test]
    fn the_dark_corner_is_darkest_at_the_top_right_and_gone_towards_the_far_corner() {
        assert!((shade_alpha(SHADE_W, 0.0) - 0.6).abs() < 0.01);
        assert!(shade_alpha(SHADE_W - 200.0, 100.0) > 0.3);
        assert_eq!(shade_alpha(0.0, SHADE_H), 0.0);
    }
}
