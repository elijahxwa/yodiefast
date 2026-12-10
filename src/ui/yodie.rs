//! Yodie Land: the look that comes with the "Yodie Land" colour theme.
//!
//! The logo at the top of the sidebar, a faint web with a hanging spider and
//! twinkling stars behind the page, leafy transport buttons, and green dots
//! pulsing with the beat for the slider handles. Everything here is drawn
//! only while that theme is picked; with any other theme the app looks as
//! upstream.
//!
//! The icons are vector art in `assets/yodie/` (credited in its
//! `CREDITS.md`), drawn white and tinted here, so they stay sharp at every
//! size and display scale. The web, the stars, the skip arrows and the
//! play/pause morph are drawn with shapes.

use std::time::Duration;

use egui::emath::GuiRounding as _;
use egui::{
    Color32, Id, Pos2, Rect, Response, Sense, Shape, Stroke, TextureHandle, Ui, pos2, vec2,
};

use crate::app::{App, NowPlaying};
use crate::theme::Palette;

/// The theme's file in the themes folder, as `Settings::custom_theme` keeps it.
const THEME_FILE: &str = "Yodie Land.json";

/// The theme itself, shipped inside the app so a fresh copy can pick it.
const THEME_JSON: &str = include_str!("../../yodie/Yodie Land.json");

/// Puts the Yodie Land theme in `themes` (the themes folder) unless a file
/// of that name is already there, which is kept as it is, edits and all.
/// Runs once at start, before the folder is listed; a failure only leaves
/// the theme out of the list.
pub fn install_theme(themes: &std::path::Path) {
    let path = themes.join(THEME_FILE);
    if path.exists() {
        return;
    }
    let written = std::fs::create_dir_all(themes).and_then(|()| std::fs::write(&path, THEME_JSON));
    if let Err(error) = written {
        log::warn!("unable to add the Yodie Land theme: {error}");
    }
}

/// Whether the Yodie Land look is on: its colour theme is the one picked
/// and was read, so the art never shows over a palette it wasn't made for.
pub fn active(app: &App) -> bool {
    let settings = &app.settings;
    settings.custom_theme.as_deref() == Some(THEME_FILE)
        && settings
            .custom_theme_cache
            .as_ref()
            .is_some_and(|theme| theme.filename == THEME_FILE)
}

/// The vector icons, drawn white for tinting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    Leaf,
    Spider,
}

impl Glyph {
    #[cfg(test)]
    const ALL: [Glyph; 2] = [Glyph::Leaf, Glyph::Spider];

    fn source(self) -> (&'static str, &'static [u8]) {
        match self {
            Glyph::Leaf => (
                "bytes://yodie/leaf.svg",
                include_bytes!("../../assets/yodie/leaf.svg"),
            ),
            Glyph::Spider => (
                "bytes://yodie/spider.svg",
                include_bytes!("../../assets/yodie/spider.svg"),
            ),
        }
    }

    /// Width over height of the drawing, as its SVG's view box gives it.
    fn aspect(self) -> f32 {
        match self {
            Glyph::Leaf => 1.0,
            Glyph::Spider => 512.0 / 585.0,
        }
    }

    /// The glyph's size at `height` points tall.
    fn size(self, height: f32) -> egui::Vec2 {
        vec2(height * self.aspect(), height)
    }

    /// Paints the glyph filling `rect`, in `tint`. The SVG is drawn at the
    /// screen's own resolution for that size, so it is never scaled up.
    fn paint(self, ui: &Ui, rect: Rect, tint: Color32) {
        let (uri, bytes) = self.source();
        egui::Image::from_bytes(uri, bytes)
            .tint(tint)
            .paint_at(ui, rect);
    }
}

/// The logo's texture, decoded once and then kept for the session. It is a
/// few kilobytes, so decoding it on first use costs nothing noticeable.
fn logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let id = Id::unique("yodie-logo");
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return Some(texture);
    }
    let image = image::load_from_memory(LOGO).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let texture = ctx.load_texture("yodie-logo", pixels, egui::TextureOptions::LINEAR);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    Some(texture)
}

const LOGO: &[u8] = include_bytes!("../../assets/yodie/logo.png");
const FULL_UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// `color`, faded the way a disabled control is.
fn usable(color: Color32, enabled: bool) -> Color32 {
    if enabled {
        color
    } else {
        color.gamma_multiply(0.4)
    }
}

/// The four transport buttons the look draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transport {
    Previous,
    Play,
    Pause,
    Next,
}

/// A transport button drawn in the Yodie Land look: a leaf with the skip
/// arrow beside it, or a leaf and a play arrow that morphs into pause bars
/// while playing (instantly when less motion is asked for). On hover the
/// leaves and arrows brighten. `dim` fades it while nothing can be
/// controlled, as the plain buttons are. Clicks, keyboard focus, the tooltip
/// and the screen-reader name behave like the plain icon buttons it stands
/// in for.
#[allow(clippy::too_many_arguments)]
pub fn transport_button(
    ui: &Ui,
    palette: &Palette,
    id: Id,
    cell: Rect,
    button: Transport,
    dim: bool,
    hidden: bool,
    label: &str,
) -> Response {
    // The same hit area as the icon button it stands in for.
    let response = ui.interact(cell.round_ui(), id, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
    if !hidden {
        let enabled = ui.is_enabled() && !dim;
        let lit = enabled && (response.hovered() || response.has_focus());
        let pressed = if response.is_pointer_button_down_on() {
            1.0
        } else {
            0.0
        };
        let center = cell.center() + vec2(0.0, pressed);
        let leaf = usable(
            if lit {
                palette.accent_hover
            } else {
                palette.accent
            },
            enabled,
        );
        let arrow = usable(if lit { palette.text } else { palette.secondary }, enabled);
        let painter = ui.painter();
        match button {
            Transport::Previous | Transport::Next => {
                // Bar, arrow and a leaf, 28 points wide; Next is the mirror.
                let leaf_side = 16.0;
                let width = 2.0 + 1.0 + 6.0 + 3.0 + leaf_side;
                let left = center.x - width / 2.0;
                let flip = |x: f32| {
                    if button == Transport::Next {
                        2.0 * center.x - x
                    } else {
                        x
                    }
                };
                let bar = Rect::from_x_y_ranges(left..=left + 2.0, center.y - 5.0..=center.y + 5.0);
                let bar = Rect::from_x_y_ranges(
                    flip(bar.left()).min(flip(bar.right()))
                        ..=flip(bar.left()).max(flip(bar.right())),
                    bar.y_range(),
                );
                painter.rect_filled(bar, 0.5, arrow);
                let tip = flip(left + 3.0);
                let back = flip(left + 9.0);
                painter.add(Shape::convex_polygon(
                    vec![
                        pos2(tip, center.y),
                        pos2(back, center.y - 5.0),
                        pos2(back, center.y + 5.0),
                    ],
                    arrow,
                    Stroke::NONE,
                ));
                let leaf_left = left + 12.0;
                let leaf_center = pos2(flip(leaf_left + leaf_side / 2.0), center.y);
                Glyph::Leaf.paint(
                    ui,
                    Rect::from_center_size(leaf_center, Glyph::Leaf.size(leaf_side)),
                    leaf,
                );
            }
            Transport::Play | Transport::Pause => {
                // A leaf with the play arrow after it, which morphs into
                // pause bars while playing and back, 36 points wide.
                let leaf_side = 24.0;
                let left = center.x - (leaf_side + 3.0 + MORPH_WIDTH) / 2.0;
                let leaf_rect = Rect::from_min_size(
                    pos2(left, center.y - leaf_side / 2.0),
                    Glyph::Leaf.size(leaf_side),
                );
                Glyph::Leaf.paint(ui, leaf_rect, leaf);
                let seconds = crate::motion::seconds(ui.ctx(), MORPH_SECONDS);
                let paused = ui.ctx().animate_bool_with_time(
                    id.with("yodie-morph"),
                    button == Transport::Pause,
                    seconds,
                );
                let origin = pos2(leaf_rect.right() + 3.0, center.y - MORPH_HEIGHT / 2.0);
                for piece in play_pause_pieces(paused) {
                    painter.add(Shape::convex_polygon(
                        piece.iter().map(|&p| origin + p).collect(),
                        usable(palette.text, enabled),
                        Stroke::NONE,
                    ));
                }
            }
        }
    }
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    response.on_hover_text(label)
}

/// The play arrow and pause bars share a box this size, in points.
const MORPH_WIDTH: f32 = 9.0;
const MORPH_HEIGHT: f32 = 13.0;
/// How long the arrow takes to become bars, or bars the arrow.
const MORPH_SECONDS: f32 = 0.2;
/// Each pause bar's width; the gap between them is what is left.
const BAR_WIDTH: f32 = 3.2;

/// The two shapes of the play/pause glyph, `paused` of the way (0..=1) from
/// the play arrow to the pause bars, as offsets in its box. The arrow is cut
/// down its middle: the left half straightens into the left bar and the
/// right tip into the right bar, so every corner slides straight to its
/// place and both shapes stay convex the whole way.
fn play_pause_pieces(paused: f32) -> [[egui::Vec2; 4]; 2] {
    let (w, h, bar) = (MORPH_WIDTH, MORPH_HEIGHT, BAR_WIDTH);
    let play = [
        [
            vec2(0.0, 0.0),
            vec2(w / 2.0, h / 4.0),
            vec2(w / 2.0, h * 0.75),
            vec2(0.0, h),
        ],
        // The tip reaches half a point back over the cut, so no hairline
        // seam shows between the halves of the whole arrow.
        [
            vec2(w / 2.0 - 0.5, h / 4.0 - 0.25),
            vec2(w, h / 2.0),
            vec2(w, h / 2.0),
            vec2(w / 2.0 - 0.5, h * 0.75 + 0.25),
        ],
    ];
    let pause = [
        [vec2(0.0, 0.0), vec2(bar, 0.0), vec2(bar, h), vec2(0.0, h)],
        [
            vec2(w - bar, 0.0),
            vec2(w, 0.0),
            vec2(w, h),
            vec2(w - bar, h),
        ],
    ];
    let t = paused.clamp(0.0, 1.0);
    let mut pieces = play;
    for (piece, (from, to)) in pieces.iter_mut().zip(play.iter().zip(pause.iter())) {
        for (corner, (a, b)) in piece.iter_mut().zip(from.iter().zip(to.iter())) {
            *corner = *a + (*b - *a) * t;
        }
    }
    pieces
}

/// Paints a slider's handle over the slider in `rect`: a green dot centred
/// on where the bar's fill ends at `value` (0..=1), which is also where the
/// pointer is while dragging, kept inside the bar near the ends. A soft glow
/// around it swells with `beat` (0..=1, from [`beat`]). Lit, while hovered or
/// dragged, the dot grows and brightens. `id` keeps its growth smooth; with
/// `enabled` false, as with nothing to seek, it fades as the plain handle
/// would.
#[allow(clippy::too_many_arguments)]
pub fn dot_handle(
    ui: &Ui,
    palette: &Palette,
    id: Id,
    rect: Rect,
    value: f32,
    lit: bool,
    beat: f32,
    enabled: bool,
) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let ctx = ui.ctx();
    let grown = ctx.animate_bool_with_time(
        id.with("yodie-dot"),
        lit,
        crate::motion::seconds(ctx, DOT_GROW_SECONDS),
    );
    let radius = DOT_RADIUS.0 + (DOT_RADIUS.1 - DOT_RADIUS.0) * grown;
    let fill_end = rect.left() + rect.width() * value.clamp(0.0, 1.0);
    let x = fill_end.clamp(
        rect.left() + radius,
        (rect.right() - radius).max(rect.left() + radius),
    );
    let centre = pos2(x, rect.center().y);
    let enabled = enabled && ui.is_enabled();
    let green = usable(palette.accent, enabled);
    let beat = beat.clamp(0.0, 1.0);
    let painter = ui.painter();
    // The glow: one soft fade from the dot's edge outwards, reaching further
    // and showing more strongly on a beat, a little more while held.
    let spread = DOT_GLOW.0 + (DOT_GLOW.1 - DOT_GLOW.0) * beat;
    let strength =
        (DOT_GLOW_ALPHA.0 + (DOT_GLOW_ALPHA.1 - DOT_GLOW_ALPHA.0) * beat) * (1.0 + 0.3 * grown);
    let glow = green.gamma_multiply(strength.min(1.0));
    let mut mesh = egui::Mesh::default();
    halo(&mut mesh, centre, radius, spread, glow);
    painter.add(Shape::mesh(mesh));
    // A thin dark ring keeps the dot apart from the green fill while held.
    painter.circle_filled(centre, radius + 1.0, palette.window);
    let core = if lit {
        palette.accent_hover
    } else {
        palette.accent
    };
    painter.circle_filled(centre, radius, usable(core, enabled));
}

/// A ring of light around a circle of `radius` at `centre`: `colour` at its
/// edge, fading steeply and then slowly to nothing `spread` further out.
fn halo(mesh: &mut egui::Mesh, centre: Pos2, radius: f32, spread: f32, colour: Color32) {
    const SIDES: u32 = 32;
    let base = mesh.vertices.len() as u32;
    let mid = colour.gamma_multiply(0.35);
    for side in 0..SIDES {
        let angle = side as f32 / SIDES as f32 * std::f32::consts::TAU;
        let along = vec2(angle.cos(), angle.sin());
        mesh.colored_vertex(centre + radius * along, colour);
        mesh.colored_vertex(centre + (radius + spread * 0.35) * along, mid);
        mesh.colored_vertex(centre + (radius + spread) * along, Color32::TRANSPARENT);
    }
    let at = |side: u32, ring: u32| base + 3 * (side % SIDES) + ring;
    for side in 0..SIDES {
        for ring in 0..2 {
            mesh.add_triangle(at(side, ring), at(side, ring + 1), at(side + 1, ring + 1));
            mesh.add_triangle(at(side, ring), at(side + 1, ring + 1), at(side + 1, ring));
        }
    }
}

/// The dot's radius at rest and while held, how long it takes to grow, and
/// how far its glow reaches and how strongly it shows, at rest and on the
/// loudest beat.
const DOT_RADIUS: (f32, f32) = (4.5, 6.0);
const DOT_GROW_SECONDS: f32 = 0.12;
/// How often the beat redraws while it breathes or settles without sound.
const BREATH_FRAME: Duration = Duration::from_millis(33);
const DOT_GLOW: (f32, f32) = (3.5, 9.0);
const DOT_GLOW_ALPHA: (f32, f32) = (0.3, 0.75);

/// How strongly the music punches now, from 0 to 1: quick to swell on a
/// beat and slow to settle, so it reads as a pulse, not a flicker. With the
/// sound to hand it follows the music; otherwise it breathes calmly while a
/// song plays, and rests at 0 when paused or when less motion is asked for.
/// Worked out once a frame, so the lyrics cover and the player bar's handles
/// all pulse together, and it keeps frames coming at the visualizer's rate
/// while it moves.
pub fn beat(app: &App, ctx: &egui::Context, now: Option<&NowPlaying>) -> f32 {
    // Per window, as the mini player keeps its own frame count.
    let id = Id::unique("yodie-beat").with(ctx.viewport_id());
    let pass = ctx.cumulative_pass_nr();
    let (prev, slow, seen) = ctx
        .data(|data| data.get_temp::<(f32, f32, u64)>(id))
        .unwrap_or((0.0, 0.0, u64::MAX));
    if seen == pass {
        return prev;
    }
    let mut slow = slow;
    let playing = now.is_some_and(|now| now.playing);
    let sounding = app.visualizer_sounding(now);
    let target = if crate::motion::reduced(ctx) {
        0.0
    } else if sounding {
        let samples = app.winamp.tap.window(1024, app.visualizer_lag());
        let energy = samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32;
        let rms = energy.sqrt();
        // After silence (a pause, a new song) start from what is heard now,
        // so the first beat doesn't look huge.
        if slow < 0.005 {
            slow = rms;
        }
        slow += (rms - slow) * 0.03;
        ((rms / slow.max(0.005) - 0.85) * 1.4).clamp(0.0, 1.0)
    } else if playing {
        let t = ctx.input(|input| input.time) as f32;
        0.35 * (0.5 + 0.5 * (t * std::f32::consts::TAU / 1.6).sin())
    } else {
        slow = 0.0;
        0.0
    };
    let rate = if target > prev { 0.45 } else { 0.08 };
    let mut level = prev + (target - prev) * rate;
    if level < 0.001 && target == 0.0 {
        level = 0.0;
    }
    ctx.data_mut(|data| data.insert_temp(id, (level, slow, pass)));
    // Following the music takes the visualizer's frame rate; the calm
    // breath and the settle after a pause are slow enough for thirty.
    if crate::motion::reduced(ctx) {
        if level > 0.0 {
            ctx.request_repaint_after(BREATH_FRAME);
        }
    } else if sounding {
        crate::theme::visualiser_frame(ctx, app.visualiser_fps());
    } else if playing || level > 0.0 {
        ctx.request_repaint_after(BREATH_FRAME);
    }
    level
}

/// The logo at the top of the sidebar, the full width of the column at most
/// 96 points tall. A click on it goes Home; `label` names it for screen
/// readers.
pub fn sidebar_logo(ui: &mut Ui, label: &str) -> Response {
    let width = ui.available_width();
    let Some(texture) = logo_texture(ui.ctx()) else {
        return ui.allocate_response(vec2(width, 0.0), Sense::hover());
    };
    let [w, h] = texture.resolution();
    let aspect = w as f32 / h.max(1) as f32;
    let height = (width / aspect).min(96.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let size = vec2(height * aspect, height);
    let alpha = if response.hovered() { 255 } else { 225 };
    ui.painter().image(
        texture.id(),
        Rect::from_center_size(rect.center(), size),
        FULL_UV,
        Color32::from_white_alpha(alpha),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, ui.is_enabled(), label));
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ---------- the page's backdrop: web, spider and stars ----------

/// How bright the web and the resting stars are: barely there.
const WEB_ALPHA: u8 = 26;
const STAR_ALPHA: f32 = 34.0;
/// The brightest a twinkle gets, so it is noticed.
const TWINKLE_ALPHA: f32 = 220.0;
const STARS: u32 = 28;
/// One star in this many twinkles; the rest stay still. Few twinklers, each
/// waiting 9 to 18 seconds between twinkles, leave most moments with none,
/// and then the page needs no fast frames.
const TWINKLERS_EVERY: u32 = 4;
const TWINKLE_SECONDS: f64 = 1.1;

/// A small, stable pseudo-random number in 0..1 for `seed`, so every star
/// keeps its place and rhythm from frame to frame.
fn noise(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0x00FF_FFFF) as f32 / 0x0100_0000 as f32
}

/// Where star `i` sits, as a fraction of the page, its size, and for a
/// twinkler its period and phase in seconds.
fn star(i: u32) -> (egui::Vec2, f32, Option<(f64, f64)>) {
    let at = vec2(noise(i * 4 + 1), noise(i * 4 + 2));
    let radius = 2.0 + 2.5 * noise(i * 4 + 3);
    let twinkle = (i % TWINKLERS_EVERY == 0).then(|| {
        let period = 9.0 + 9.0 * f64::from(noise(i * 4 + 4));
        (period, period * f64::from(noise(i * 7 + 5)))
    });
    (at, radius, twinkle)
}

/// How far into its twinkle a star is now, 0 at rest to 1 at the peak, and
/// how long until its next twinkle starts.
fn twinkle(time: f64, period: f64, phase: f64) -> (f32, f64) {
    let into = (time + phase).rem_euclid(period);
    if into < TWINKLE_SECONDS {
        let u = into / TWINKLE_SECONDS;
        ((std::f64::consts::PI * u).sin().powi(2) as f32, 0.0)
    } else {
        (0.0, period - into)
    }
}

/// A four-pointed sparkle: two thin crossed diamonds.
fn sparkle(painter: &egui::Painter, at: Pos2, radius: f32, color: Color32) {
    let thin = radius * 0.28;
    for (long, short) in [
        (vec2(0.0, radius), vec2(thin, 0.0)),
        (vec2(radius, 0.0), vec2(0.0, thin)),
    ] {
        painter.add(Shape::convex_polygon(
            vec![at - long, at + short, at + long, at - short],
            color,
            Stroke::NONE,
        ));
    }
}

/// The faint web in the page's top-right corner, as `art.py` draws the
/// skin's: spokes fanning down and to the left, joined by sagging threads.
fn web(painter: &egui::Painter, corner: Pos2, radius: f32) -> Vec<Pos2> {
    let stroke = Stroke::new(1.0, Color32::from_white_alpha(WEB_ALPHA));
    const SPOKES: usize = 6;
    const RINGS: usize = 5;
    let angles: Vec<f32> = (0..SPOKES)
        .map(|i| (90.0 + 90.0 * i as f32 / (SPOKES - 1) as f32).to_radians())
        .collect();
    let dir = |a: f32| vec2(a.cos(), a.sin());
    for &a in &angles {
        painter.line_segment([corner, corner + dir(a) * radius], stroke);
    }
    let mut knots = Vec::new();
    for k in 1..=RINGS {
        let r = radius * (k as f32 / (RINGS as f32 + 0.4)).powf(1.1);
        let points: Vec<Pos2> = angles.iter().map(|&a| corner + dir(a) * r).collect();
        for pair in points.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let mid = p + (q - p) / 2.0;
            let towards = (corner - mid).normalized();
            let control = mid + towards * r * 0.12;
            painter.add(egui::epaint::QuadraticBezierShape::from_points_stroke(
                [p, control, q],
                false,
                Color32::TRANSPARENT,
                stroke,
            ));
        }
        knots.push(points[SPOKES / 2]);
    }
    knots
}

/// Paints the stars over `rect` and returns how long until the next twinkle
/// starts: 0 while one is under way, infinite when none will.
fn paint_stars(painter: &egui::Painter, rect: Rect, time: f64, still: bool) -> f64 {
    let mut next_twinkle = f64::INFINITY;
    for i in 0..STARS {
        let (at, radius, rhythm) = star(i);
        let at = rect.min + at * rect.size();
        let (glow, wait) = match rhythm {
            Some((period, phase)) if !still => twinkle(time, period, phase),
            _ => (0.0, f64::INFINITY),
        };
        next_twinkle = next_twinkle.min(wait);
        let alpha = STAR_ALPHA + (TWINKLE_ALPHA - STAR_ALPHA) * glow;
        sparkle(
            painter,
            at,
            radius * (1.0 + 0.7 * glow),
            Color32::from_white_alpha(alpha as u8),
        );
    }
    next_twinkle
}

/// Frames for the twinkles alone: 20 a second during one, and otherwise
/// none until the next starts.
fn twinkle_repaint(next_twinkle: f64) -> Duration {
    if next_twinkle == 0.0 {
        Duration::from_millis(50)
    } else {
        // Capped: with no twinkler the wait is infinite, which a Duration
        // can't hold.
        Duration::from_secs_f64(next_twinkle.min(60.0))
    }
}

/// Yodie Land: just the twinkling stars over `rect`, for the full-screen
/// lyrics, where the web and spider would crowd the words.
pub fn starfield(ui: &Ui, rect: Rect) {
    let ctx = ui.ctx();
    let still = crate::motion::reduced(ctx);
    let time = ctx.input(|input| input.time);
    let next_twinkle = paint_stars(&ui.painter().with_clip_rect(rect), rect, time, still);
    if !still {
        ctx.request_repaint_after(twinkle_repaint(next_twinkle));
    }
}

/// Paints the web, the spider and the stars behind the page in `rect`, and
/// asks for the next frame only as often as they move.
pub fn backdrop(ui: &Ui, rect: Rect) {
    let ctx = ui.ctx();
    let painter = ui.painter().with_clip_rect(rect);
    let time = ctx.input(|input| input.time);
    // Asked for less motion, everything holds still and asks for no frames.
    let still = crate::motion::reduced(ctx);
    // Behind another window, the spider rests; the twinkles go on.
    let focused = ctx.input(|input| input.viewport().focused).unwrap_or(true);

    let next_twinkle = paint_stars(&painter, rect, time, still);

    let radius = (rect.width().min(rect.height()) * 0.42).clamp(120.0, 300.0);
    let knots = web(&painter, rect.right_top(), radius);

    // The spider hangs from the web's third ring on a thread, swaying slowly.
    let swaying = focused && !still;
    if let Some(&from) = knots.get(2) {
        let t = if swaying { time } else { 0.0 };
        let sway = (t * 0.7).sin() as f32 * 5.0;
        let drop = radius * 0.55 + (t * 0.45).sin() as f32 * 4.0;
        let spider_at = pos2(from.x + sway, from.y + drop);
        painter.line_segment(
            [from, spider_at],
            Stroke::new(1.0, Color32::from_white_alpha(WEB_ALPHA + 10)),
        );
        // Hung by the top of its body, which the drawing has at its top edge.
        let size = Glyph::Spider.size(16.0);
        let body = Rect::from_min_size(spider_at - vec2(size.x / 2.0, 1.0), size);
        if rect.intersects(body) {
            Glyph::Spider.paint(ui, body, Color32::from_white_alpha(90));
        }
    }

    // Frames only as often as something moves: 20 a second during a
    // twinkle, 10 for the spider's slow sway, and otherwise none until the
    // next twinkle starts.
    if still {
        return;
    }
    let until_twinkle = twinkle_repaint(next_twinkle);
    let next = if swaying {
        Duration::from_millis(100).min(until_twinkle)
    } else {
        until_twinkle
    };
    ctx.request_repaint_after(next);
}

// Yodie Land: the smoke the player bar's spectrum becomes, rising with the
// music.

/// Roughly how far apart puffs are born along the player bar, and the
/// fewest and most there are at once.
const PUFF_SPACING: f32 = 14.0;
const PUFF_COUNT: (f32, f32) = (40.0, 160.0);
/// The shortest and longest time a puff takes to rise and fade.
const PUFF_SECONDS: (f32, f32) = (2.6, 4.6);
/// How strongly a puff's middle shows at its densest: faint, as the bars are.
const PUFF_ALPHA: f32 = 0.32;
/// How strongly the haze along the foot swells with the bass.
const SWELL_ALPHA: f32 = 0.3;

/// How many puffs drift up a player bar `width` points wide.
fn puff_count(width: f32) -> u32 {
    (width / PUFF_SPACING).clamp(PUFF_COUNT.0, PUFF_COUNT.1) as u32
}

/// Where puff `index` is at `time` (seconds) over `rect`, as its middle, its
/// radius and its strength from 0 to 1. Each puff is born at the foot in a
/// place of its own, then grows, sways and thins out as it rises; the next is
/// born somewhere new. Its path never depends on the music, so it drifts
/// smoothly; the loudness of the band under its birthplace makes it thicker
/// and a little fuller, and wakes more puffs the louder that band is.
fn puff(index: u32, time: f64, levels: &[f32], rect: Rect) -> (Pos2, f32, f32) {
    let seconds = PUFF_SECONDS.0 + (PUFF_SECONDS.1 - PUFF_SECONDS.0) * noise(index * 5);
    let phase = noise(index * 5 + 1);
    let age = (time / f64::from(seconds) + f64::from(phase)).max(0.0);
    let life = age.fract() as f32;
    let born = age.floor() as u32;
    let seed = index
        .wrapping_mul(977)
        .wrapping_add(born.wrapping_mul(7919));
    let across = noise(seed);
    let band = ((across * levels.len() as f32) as usize).min(levels.len().saturating_sub(1));
    let level = levels.get(band).copied().unwrap_or(0.0).clamp(0.0, 1.0);

    let rise = life * rect.height() * 0.9;
    let sway = (time as f32 * 0.8 + phase * std::f32::consts::TAU).sin() * 7.0 * life;
    let drift = (noise(seed.wrapping_add(1)) - 0.5) * 24.0 * life;
    let size = 7.0 + 14.0 * life;
    let radius = size * (0.85 + 0.3 * level);
    let centre = pos2(
        rect.left() + across * rect.width() + sway + drift,
        rect.bottom() + size * 0.4 - rise,
    );
    // In quickly at the foot, then thinning out all the way up. Some puffs
    // only wake when their band is loud, fading in as it gets there.
    let fade_in = (life / 0.15).min(1.0);
    let awake = ((0.35 + 1.3 * level - noise(index * 5 + 2)) / 0.2).clamp(0.0, 1.0);
    let strength = fade_in * (1.0 - life).powf(1.5) * level.sqrt() * awake;
    (centre, radius, strength)
}

/// A soft round blob: `colour` in the middle, falling away steeply through
/// half the radius and then slowly to nothing at the edge.
fn blob(mesh: &mut egui::Mesh, centre: Pos2, radius: f32, colour: Color32) {
    const SIDES: u32 = 16;
    let base = mesh.vertices.len() as u32;
    let mid = colour.gamma_multiply(0.45);
    mesh.colored_vertex(centre, colour);
    for side in 0..SIDES {
        let angle = side as f32 / SIDES as f32 * std::f32::consts::TAU;
        let along = vec2(angle.cos(), angle.sin());
        mesh.colored_vertex(centre + radius * 0.5 * along, mid);
        mesh.colored_vertex(centre + radius * along, Color32::TRANSPARENT);
    }
    let inner = |side: u32| base + 1 + 2 * (side % SIDES);
    let outer = |side: u32| base + 2 + 2 * (side % SIDES);
    for side in 0..SIDES {
        mesh.add_triangle(base, inner(side), inner(side + 1));
        mesh.add_triangle(inner(side), outer(side), outer(side + 1));
        mesh.add_triangle(inner(side), outer(side + 1), inner(side + 1));
    }
}

/// Smoke rising from the foot of the player bar in `colour`, thicker and
/// fuller where the music is loud, over a haze that swells with the bass.
/// `time` stands still when less motion is asked for, so the puffs hold
/// their places and only thicken and thin with the music.
pub fn smoke(
    painter: &egui::Painter,
    rect: Rect,
    levels: &[f32],
    time: f64,
    colour: Color32,
    strength: f32,
) {
    let mut mesh = egui::Mesh::default();
    let low = (levels.len() / 8).max(1);
    let bass = levels.iter().take(low).sum::<f32>() / low as f32;
    let foot = Rect::from_min_max(pos2(rect.left(), rect.center().y), rect.right_bottom());
    let swell = colour.gamma_multiply((SWELL_ALPHA * strength * bass * bass).min(1.0));
    mesh.colored_vertex(foot.left_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(foot.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(foot.right_bottom(), swell);
    mesh.colored_vertex(foot.left_bottom(), swell);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);

    for index in 0..puff_count(rect.width()) {
        let (centre, radius, thickness) = puff(index, time, levels, rect);
        if thickness > 0.01 {
            let alpha = (PUFF_ALPHA * strength * thickness).min(1.0);
            blob(&mut mesh, centre, radius, colour.gamma_multiply(alpha));
        }
    }
    painter.add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_theme_is_added_once_and_never_overwritten() {
        let themes = std::env::temp_dir().join(format!(
            "yodie-theme-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&themes);
        install_theme(&themes);
        let path = themes.join(THEME_FILE);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), THEME_JSON);
        // The shipped file is a palette the app can read.
        let palette: Palette = fastframe_theme::parse_palette(THEME_JSON).unwrap();
        assert_eq!(palette.accent, egui::Color32::from_rgb(0x78, 0xDE, 0x4A));
        std::fs::write(&path, "edited").unwrap();
        install_theme(&themes);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "edited");
        let _ = std::fs::remove_dir_all(&themes);
    }

    #[test]
    fn smoke_thins_away_in_silence_and_rises_with_the_music() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 88.0));
        let quiet = [0.0; 75];
        let loud = [0.8; 75];
        let some = [0.3; 75];
        for index in 0..puff_count(rect.width()) {
            for step in 0..40 {
                let time = f64::from(step) * 0.37;
                assert_eq!(puff(index, time, &quiet, rect).2, 0.0);
                let (centre, radius, thickness) = puff(index, time, &loud, rect);
                assert!((0.0..=1.0).contains(&thickness));
                assert!(radius > 0.0 && radius < rect.height());
                assert!(centre.y <= rect.bottom() + radius);
                assert!(centre.y >= rect.top() - radius);
                // The music thickens a puff but never jolts it along its path.
                assert_eq!(centre, puff(index, time, &some, rect).0);
            }
        }
    }

    #[test]
    fn every_glyph_is_a_white_svg_framed_to_its_aspect() {
        for glyph in Glyph::ALL {
            let (uri, bytes) = glyph.source();
            let svg = std::str::from_utf8(bytes).expect("an SVG is text");
            assert!(
                uri.ends_with(".svg"),
                "{uri} must end in .svg for the SVG loader"
            );
            assert!(
                svg.contains("fill=\"#ffffff\""),
                "{uri} must be drawn white to tint"
            );
            let view_box = svg
                .split("viewBox=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .expect("a view box");
            let numbers: Vec<f32> = view_box.split(' ').map(|n| n.parse().unwrap()).collect();
            let aspect = numbers[2] / numbers[3];
            assert!(
                (aspect - glyph.aspect()).abs() < 1e-3,
                "{uri}: aspect {aspect}"
            );
        }
    }

    #[test]
    fn play_pause_morphs_from_the_arrow_to_the_bars() {
        let play = play_pause_pieces(0.0);
        let pause = play_pause_pieces(1.0);
        // The arrow's tip and the bars' far edges.
        assert_eq!(play[1][1], vec2(MORPH_WIDTH, MORPH_HEIGHT / 2.0));
        assert_eq!(pause[1][2], vec2(MORPH_WIDTH, MORPH_HEIGHT));
        assert_eq!(pause[0][1], vec2(BAR_WIDTH, 0.0));
        // Halfway, every corner is halfway.
        let half = play_pause_pieces(0.5);
        for piece in 0..2 {
            for corner in 0..4 {
                let mid = play[piece][corner] + (pause[piece][corner] - play[piece][corner]) * 0.5;
                assert!((half[piece][corner] - mid).length() < 1e-5);
            }
        }
    }

    #[test]
    fn the_logo_decodes() {
        assert!(image::load_from_memory(LOGO).is_ok());
    }

    #[test]
    fn a_twinkle_rises_and_falls_within_its_window() {
        let (start, _) = twinkle(0.0, 5.0, 0.0);
        let (peak, _) = twinkle(TWINKLE_SECONDS / 2.0, 5.0, 0.0);
        let (rest, wait) = twinkle(2.0, 5.0, 0.0);
        assert!(start < 0.01);
        assert!(peak > 0.99);
        assert_eq!(rest, 0.0);
        assert!((wait - 3.0).abs() < 1e-9);
    }

    #[test]
    fn stars_stay_on_the_page() {
        for i in 0..STARS {
            let (at, radius, _) = star(i);
            assert!((0.0..1.0).contains(&at.x) && (0.0..1.0).contains(&at.y));
            assert!(radius > 0.0);
        }
    }
}
