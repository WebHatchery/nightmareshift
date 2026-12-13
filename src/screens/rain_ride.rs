//! Native-only test fare. This loop never constructs the campaign or its services.

use super::rain_ride_road;
use super::rain_ride_story::{Action, Ride};
use macroquad::prelude::*;
use macroquad_toolkit::{capture, ui::Pointer};

const INK: Color = Color::new(0.035, 0.055, 0.07, 1.0);
const BORDER: Color = Color::new(0.25, 0.34, 0.39, 1.0);
const TEXT: Color = Color::new(0.88, 0.91, 0.91, 1.0);
const MUTED: Color = Color::new(0.68, 0.77, 0.79, 1.0);
const AMBER: Color = Color::new(1.0, 0.74, 0.43, 1.0);
const KEYS: [KeyCode; 4] = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
const CAPTURE_SCENES: [&str; 2] = ["rain_ride", "rain_ride_mirror"];

pub async fn run_if_requested() -> bool {
    let reduced_motion = std::env::args_os().any(|arg| arg == "--reduced-motion");
    if let Some(configs) = capture::CaptureConfig::all_from_env("NIGHTMARE_SHIFT") {
        if !configs.is_empty()
            && configs
                .iter()
                .all(|config| CAPTURE_SCENES.contains(&config.scene.as_str()))
        {
            for config in configs {
                let mut ride = Ride::new();
                let mut time = 0.0;
                capture::run_capture_once(&config, |dt| {
                    if time == 0.0 {
                        replay(&mut ride, config.scene == "rain_ride_mirror");
                    }
                    time += dt;
                    draw(&ride, time, reduced_motion, Pointer::default());
                })
                .await;
            }
            return true;
        }
    }
    if !std::env::args_os().any(|arg| arg == "--rain-ride") {
        return false;
    }
    let mut ride = Ride::new();
    let mut road_time = 0.0;
    loop {
        let pointer = Pointer::read(|position| position);
        let (action, exit) = draw(&ride, road_time, reduced_motion, pointer);
        if exit || (is_key_pressed(KeyCode::Escape) && !ride.rules_open()) {
            return true;
        }
        if is_key_pressed(KeyCode::Escape) {
            ride.apply(Action::CloseRules);
        } else if let Some(action) = action {
            if action == Action::Restart {
                road_time = 0.0;
            }
            ride.apply(action);
        }
        if !ride.rules_open() && !ride.finished() && !ride.actions().contains(&Action::Start) {
            road_time += get_frame_time().min(0.1);
        }
        next_frame().await;
    }
}

fn replay(ride: &mut Ride, mirror: bool) {
    let mut actions = vec![Action::Start, Action::KeepWatchingRoad];
    if mirror {
        actions.extend([Action::Wipers, Action::Mirror]);
    }
    for action in actions {
        let index = ride
            .actions()
            .iter()
            .position(|&candidate| candidate == action);
        let target = FareLayout::new(screen_width(), screen_height(), ride).buttons
            [index.expect("capture action must be offered")];
        let pointer = Pointer {
            position: target.center(),
            released: true,
            ..Default::default()
        };
        let (selected, exit) = draw(ride, 0.0, true, pointer);
        assert_eq!(
            selected,
            Some(action),
            "capture button must select its action"
        );
        assert!(!exit, "capture button must not activate Exit");
        ride.apply(action);
    }
    assert_eq!(ride.mirror(), mirror);
    assert_eq!(ride.finished(), mirror);
}

struct FareLayout {
    exit: Rect,
    mirror: Rect,
    strip: Rect,
    buttons: Vec<Rect>,
    margin: f32,
    line_size: u16,
    hint_size: u16,
    button_size: u16,
}

impl FareLayout {
    fn new(width: f32, height: f32, ride: &Ride) -> Self {
        let margin = (width * 0.024).clamp(10.0, 38.0);
        let size = (height / 35.0).clamp(19.0, 30.0) as u16;
        let hint_size = (height / 54.0).clamp(14.0, 20.0) as u16;
        let button_size = (height / 48.0).clamp(14.0, 22.0) as u16;
        let max_width = (width - 2.0 * margin).min(1140.0);
        let inner_width = (max_width - 28.0).max(1.0);
        let left = (width - max_width) * 0.5;
        let button_height = 44.0_f32.max(height * 0.057);
        let gap = 7.0;
        let actions = ride.actions();
        let mut buttons = Vec::with_capacity(actions.len());
        let mut row = 0;
        let mut x = 0.0;
        for (index, action) in actions.iter().enumerate() {
            let label = format!("{}  {}", index + 1, action.label());
            let w = (measure_text(&label, None, button_size, 1.0).width + 29.0)
                .clamp(70.0_f32.min(inner_width), inner_width);
            if x > 0.0 && x + w > inner_width {
                row += 1;
                x = 0.0;
            }
            buttons.push(Rect::new(
                left + 14.0 + x,
                row as f32 * (button_height + gap),
                w,
                button_height,
            ));
            x += w + gap;
        }
        let (_, line_height) = lines(ride.line(), size, inner_width);
        let (_, hints) = lines(ride.hint(), hint_size, inner_width);
        let strip_height = 40.0 + line_height + hints + (row as f32 + 1.0) * (button_height + gap);
        let strip_y = if ride.rules_open() {
            (height - strip_height).max(0.0) * 0.5
        } else {
            (height - strip_height - margin).max(0.0)
        };
        for rect in &mut buttons {
            rect.y += strip_y + 30.0 + line_height + hints;
        }
        let mirror_width = (width * 0.23).clamp(105.0, 356.0);
        let mirror_height = (height * 0.11).clamp(38.0, 118.0);
        Self {
            exit: Rect::new(width - margin - 76.0, margin, 76.0, 44.0),
            mirror: Rect::new(
                width * 0.51 - mirror_width / 2.0,
                margin + 4.0,
                mirror_width,
                mirror_height,
            ),
            strip: Rect::new(left, strip_y, max_width, strip_height),
            buttons,
            margin,
            line_size: size,
            hint_size,
            button_size,
        }
    }
}

fn draw(ride: &Ride, time: f32, reduced_motion: bool, pointer: Pointer) -> (Option<Action>, bool) {
    let (width, height) = (screen_width(), screen_height());
    rain_ride_road::draw(width, height, time, ride.wipers(), reduced_motion);
    let layout = FareLayout::new(width, height, ride);
    draw_mirror(layout.mirror, ride);
    draw_text(
        "THE RIVER ROAD",
        layout.margin,
        layout.margin + 17.0,
        17.0,
        AMBER,
    );
    let status = if ride.finished() {
        "FARE CLOSED"
    } else if ride.wipers() {
        "WIPERS ON"
    } else {
        "WIPERS OFF"
    };
    draw_text(status, layout.margin, layout.margin + 36.0, 14.0, MUTED);
    if ride.rules_open() {
        draw_rectangle(0.0, 0.0, width, height, Color::new(0.0, 0.0, 0.0, 0.58));
    }
    let exit = !ride.rules_open() && pill(layout.exit, "Exit", layout.button_size, pointer, false);
    draw_strip(&layout, ride, pointer, exit)
}

fn draw_mirror(rect: Rect, ride: &Ride) {
    draw_rectangle(
        rect.x + rect.w * 0.46,
        0.0,
        rect.w * 0.08,
        rect.y + 8.0,
        INK,
    );
    let glass = if ride.mirror() {
        Color::new(0.25, 0.34, 0.34, 1.0)
    } else {
        Color::new(0.085, 0.12, 0.14, 1.0)
    };
    draw_rectangle(rect.x - 4.0, rect.y - 4.0, rect.w + 8.0, rect.h + 8.0, INK);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, glass);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BORDER);
    let x = rect.x + rect.w * 0.57;
    let y = rect.y + rect.h * 0.42;
    // Simple silhouette, framed tightly within the glass, no character model.
    draw_ellipse(x, y, rect.h * 0.13, rect.h * 0.24, 0.0, INK);
    draw_ellipse(
        x,
        rect.y + rect.h * 0.81,
        rect.h * 0.31,
        rect.h * 0.18,
        0.0,
        INK,
    );
    if ride.mirror() {
        draw_circle(x - rect.h * 0.055, y, 2.0, AMBER);
        draw_circle(x + rect.h * 0.055, y, 2.0, AMBER);
    }
}

fn draw_strip(
    layout: &FareLayout,
    ride: &Ride,
    pointer: Pointer,
    exit: bool,
) -> (Option<Action>, bool) {
    let r = layout.strip;
    draw_rectangle(r.x, r.y, r.w, r.h, INK);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, BORDER);
    draw_rectangle(r.x, r.y, 3.0, r.h, AMBER);
    let (line, line_height) = lines(ride.line(), layout.line_size, r.w - 28.0);
    let (hint, _) = lines(ride.hint(), layout.hint_size, r.w - 28.0);
    paint_lines(&line, r.x + 14.0, r.y + 12.0, layout.line_size, TEXT);
    paint_lines(
        &hint,
        r.x + 14.0,
        r.y + 17.0 + line_height,
        layout.hint_size,
        MUTED,
    );
    let mut selected = None;
    for (index, (&action, &button)) in ride.actions().iter().zip(&layout.buttons).enumerate() {
        let label = format!("{}  {}", index + 1, action.label());
        let active = pill(
            button,
            &label,
            layout.button_size,
            pointer,
            action != Action::Rules,
        );
        if selected.is_none() && (active || is_key_pressed(KEYS[index])) {
            selected = Some(action);
        }
    }
    (selected, exit)
}

fn pill(rect: Rect, label: &str, font: u16, pointer: Pointer, primary: bool) -> bool {
    let color = if pointer.pressing(rect) {
        Color::new(0.29, 0.38, 0.4, 1.0)
    } else if pointer.hovering_over(rect) {
        Color::new(0.18, 0.26, 0.29, 1.0)
    } else {
        Color::new(0.085, 0.13, 0.16, 1.0)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, BORDER);
    let bounds = measure_text(label, None, font, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - bounds.width) * 0.5,
        rect.y + (rect.h + bounds.height) * 0.5,
        font as f32,
        if primary { TEXT } else { MUTED },
    );
    pointer.released_on(rect)
}

fn lines(text: &str, font: u16, max: f32) -> (Vec<String>, f32) {
    let mut all = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if !current.is_empty() && measure_text(&candidate, None, font, 1.0).width > max {
            all.push(current);
            current = word.to_owned();
        } else {
            current = candidate;
        }
    }
    all.push(current);
    let height = all.len() as f32 * (font as f32 + 3.0);
    (all, height)
}

fn paint_lines(lines: &[String], x: f32, y: f32, font: u16, color: Color) {
    for (i, line) in lines.iter().enumerate() {
        let baseline = y + font as f32 + i as f32 * (font as f32 + 3.0);
        draw_text(line, x, baseline, font as f32, color);
    }
}
