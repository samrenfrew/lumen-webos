macro_rules! look {
    ($($name:ident = $default:expr, $min:expr, $max:expr;)*) => {
        #[derive(Clone, PartialEq, Debug)]
        pub struct Look { $(pub $name: f32,)* }

        impl Look {
            pub fn defaults() -> Look {
                Look { $($name: $default,)* }
            }

            pub fn names() -> &'static [&'static str] {
                &[$(stringify!($name),)*]
            }

            pub fn get(&self, name: &str) -> Option<f32> {
                match name { $(stringify!($name) => Some(self.$name),)* _ => None }
            }

            pub fn set(&mut self, name: &str, value: f32) -> bool {
                match name {
                    $(stringify!($name) => {
                        let fits = value >= $min && value <= $max;
                        if fits { self.$name = value; }
                        fits
                    })*
                    _ => false,
                }
            }
        }
    };
}

look! {
    down_ms = 600.0, 1.0, 5000.0;
    up_ms = 600.0, 1.0, 5000.0;
    down_x1 = 0.65, 0.0, 1.0;
    down_y1 = 0.0, -2.0, 3.0;
    down_x2 = 0.25, 0.0, 1.0;
    down_y2 = 1.0, -2.0, 3.0;
    up_x1 = 0.65, 0.0, 1.0;
    up_y1 = 0.0, -2.0, 3.0;
    up_x2 = 0.25, 0.0, 1.0;
    up_y2 = 1.0, -2.0, 3.0;
    veil_down_ms = 600.0, 1.0, 5000.0;
    veil_up_ms = 800.0, 1.0, 5000.0;
    focus_ms = 160.0, 1.0, 2000.0;
    scroll_ms = 260.0, 1.0, 2000.0;
    fade_ms = 220.0, 1.0, 2000.0;
    hide_top_wait_ms = 260.0, 0.0, 2000.0;
    show_top_wait_ms = 200.0, 0.0, 2000.0;
    glass_halvings = 0.0, 0.0, 4.0;
    glass_passes = 1.0, 1.0, 8.0;
    liquid_blur = 0.1, 0.0, 4.0;
    veil_halvings = 2.0, 0.0, 4.0;
    veil_passes = 3.0, 1.0, 8.0;
    bezel = 27.0, 1.0, 110.0;
    bend = 36.0, -200.0, 200.0;
    fringe = 0.12, 0.0, 1.0;
    saturate = 1.5, 0.0, 3.0;
    brighten = 1.1, 0.0, 3.0;
    tint = 0.3, 0.0, 1.0;
    finish = 0.0, 0.0, 1.0;
    glass_shadow = 0.1, 0.0, 1.0;
    cc_drag_ms = 340.0, 50.0, 2000.0;
    cc_tail = 0.6, 0.0, 2.0;
    cc_point = 0.5, 0.0, 0.95;
    cc_reach = 0.4, 0.0, 2.0;
    cc_flare = 0.3, 0.0, 2.0;
    cc_wobble = 0.45, 0.0, 0.95;
    cc_bridge = 0.5, 0.0, 2.0;
    cc_merge = 12.0, 0.5, 60.0;
    cc_drip = 0.75, 0.0, 3.0;
    cc_drip_ms = 150.0, 1.0, 2000.0;
    cc_cell_wobble = 0.3, 0.0, 0.95;
    cc_menu_ms = 230.0, 1.0, 3000.0;
    cc_menu_bounce = 0.22, 0.0, 0.95;
    cc_menu_stagger = 25.0, 0.0, 500.0;
    cc_return_ms = 280.0, 1.0, 3000.0;
    cc_open_ms = 340.0, 1.0, 3000.0;
    cc_open_bounce = 0.28, 0.0, 0.95;
    cc_squash_ms = 60.0, 0.0, 1000.0;
    cc_row_stagger_ms = 45.0, 0.0, 500.0;
    cc_ink_wait_ms = 170.0, 0.0, 2000.0;
    cc_close_ms = 360.0, 1.0, 3000.0;
    cc_close_bounce = 0.0, 0.0, 0.95;
    cc_pinch_ms = 50.0, 0.0, 1000.0;
    cc_glass_depth = 0.8, 0.1, 1.0;
    cc_glass_bend = 1.4, 0.0, 4.0;
    cc_list_glass_depth = 0.55, 0.1, 1.0;
    cc_list_glass_bend = 1.1, 0.0, 4.0;
    row_lift_ms = 320.0, 1.0, 3000.0;
    row_lift_bounce = 0.35, 0.0, 0.95;
    row_stretch = 0.2, 0.0, 1.0;
    row_stretch_ms = 420.0, 1.0, 3000.0;
    row_end_pull = 10.0, 0.0, 200.0;
    row_end_bounce = 0.4, 0.0, 0.95;
    row_press_depth = 0.2, 0.0, 1.0;
    row_press_ms = 380.0, 1.0, 3000.0;
    row_press_bounce = 0.45, 0.0, 0.95;
    folder_open_ms = 540.0, 1.0, 3000.0;
    folder_open_bounce = 0.24, 0.0, 0.95;
    folder_squash_ms = 70.0, 0.0, 1000.0;
    folder_stagger_ms = 40.0, 0.0, 500.0;
    folder_ink_wait_ms = 150.0, 0.0, 2000.0;
    folder_close_ms = 380.0, 1.0, 3000.0;
    screen_in_ms = 200.0, 1.0, 3000.0;
    screen_out_ms = 200.0, 1.0, 3000.0;
    screen_drop = 16.0, 0.0, 200.0;
    arrive_ms = 340.0, 1.0, 3000.0;
    arrive_bounce = 0.3, 0.0, 0.95;
    arrive_stagger_ms = 30.0, 0.0, 500.0;
    arrive_spread_ms = 180.0, 0.0, 2000.0;
    arrive_rise = 28.0, 0.0, 300.0;
    arrive_stretch = 0.06, 0.0, 1.0;
    arrive_fade_ms = 140.0, 1.0, 2000.0;
    guide_wait_ms = 500.0, 0.0, 3000.0;
    msg_bead = 0.6, 0.1, 1.0;
    msg_fall_ms = 260.0, 1.0, 3000.0;
    msg_spread_ms = 460.0, 1.0, 3000.0;
    msg_spread_bounce = 0.38, 0.0, 0.95;
    msg_squash_ms = 60.0, 0.0, 1000.0;
    msg_splash = 0.1, 0.0, 2.0;
    msg_ink_wait_ms = 140.0, 0.0, 2000.0;
    msg_merge = 28.0, 0.5, 60.0;
    msg_hold_ms = 4000.0, 500.0, 20000.0;
    edge_shape = 2.0, 1.0, 8.0;
    magnify = 0.0, -0.5, 0.5;
    specular = 0.0, 0.0, 2.0;
    light_angle = -45.0, -180.0, 180.0;
    rim_light = 0.5, 0.0, 3.0;
    colour_rims = 0.35, 0.0, 3.0;
    button_colour_rims = 0.1, 0.0, 3.0;
    sheen = 1.0, 0.0, 3.0;
    frost = 0.0, 0.0, 1.0;
    glow = 0.5, 0.0, 8.0;
    dock_colour_rims = 0.4, 0.0, 3.0;
    dock_glow = 1.2, 0.0, 8.0;
    dock_glow_reach = 20.0, 4.0, 120.0;
    side_width = 1.0, 0.2, 2.0;
    side_bend = 1.0, 0.0, 1.0;
    peel_down_ms = 40.0, 0.0, 400.0;
    peel_up_ms = 35.0, 0.0, 400.0;
    peel_catch = 0.7, 0.0, 1.0;
    peel_down_x1 = 0.6, 0.0, 1.0;
    peel_down_y1 = 0.0, -2.0, 3.0;
    peel_down_x2 = 0.25, 0.0, 1.0;
    peel_down_y2 = 1.05, -2.0, 3.0;
    grid_shadow = 0.65, 0.0, 1.5;
    peel_up_x1 = 0.65, 0.0, 1.0;
    peel_up_y1 = 0.0, -2.0, 3.0;
    peel_up_x2 = 0.25, 0.0, 1.0;
    peel_up_y2 = 1.0, -2.0, 3.0;
}

impl Look {
    pub fn apply(&mut self, text: &str) {
        for line in text.lines() {
            if let Some((name, value)) = line.split_once('=') {
                if let Ok(value) = value.trim().parse() {
                    self.set(name.trim(), value);
                }
            }
        }
    }

    pub fn changed_from_defaults(&self) -> String {
        let defaults = Look::defaults();
        Look::names().iter().filter(|name| self.get(name) != defaults.get(name)).map(|name| format!("{}={}\n", name, self.get(name).unwrap_or(0.0))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_in_range_is_taken_and_one_out_of_range_or_unknown_is_not() {
        let mut look = Look::defaults();
        assert!(look.set("down_ms", 450.0));
        assert!(!look.set("up_ms", 99999.0));
        assert!(!look.set("nonsense", 3.0));
        assert_eq!(look.down_ms, 450.0);
        assert_eq!(look.up_ms, Look::defaults().up_ms);
    }

    #[test]
    fn the_values_changed_live_come_back_after_a_restart() {
        let mut tried = Look::defaults();
        tried.set("down_ms", 450.0);
        tried.set("bend", -20.0);
        let kept = tried.changed_from_defaults();
        assert_eq!(kept, "down_ms=450\nbend=-20\n");
        let mut restarted = Look::defaults();
        restarted.apply(&kept);
        assert_eq!(restarted, tried);
    }

    #[test]
    fn a_kept_file_with_junk_in_it_changes_only_what_it_can() {
        let mut look = Look::defaults();
        look.apply("down_ms=450\r\nup_ms=fast\nnonsense=3\n\nfocus_ms = 200\n");
        assert_eq!((look.down_ms, look.up_ms, look.focus_ms), (450.0, 600.0, 200.0));
    }
}
