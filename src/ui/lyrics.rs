//! The words of the playing track, in a side panel that follows the song.

use egui::{Align, Color32, Frame, Layout, Margin, Rect, Sense, UiBuilder, pos2, vec2};

use crate::app::App;
use crate::i18n::{gettext, pgettext};
use crate::model::{Action, Loadable};
use crate::theme::{self, Icon};

use super::widgets;

const LINE_SIZE: f32 = 19.0;
const LINE_GAP: f32 = 10.0;
/// The gap between lines in full screen, wider than the panel's.
const FULLSCREEN_LINE_GAP: f32 = 27.0;
/// Where the line being sung sits, as a fraction of the visible lyrics from
/// the top: high up, so the lines to come fill most of the view.
const SUNG_LINE_AT: f32 = 0.2;

/// How much bigger the line being sung is in full screen.
const SUNG_LINE_GROWTH: f32 = 1.15;

/// How far the top of a `line_height` row sits from the top of the view when
/// it is scrolled to where a sung line sits. A row too tall to rise that far
/// sits at the top instead.
fn above_sung_line(viewport: f32, line_height: f32) -> f32 {
    (viewport * SUNG_LINE_AT - line_height / 2.0).max(0.0)
}

/// Scrolls so the middle of `line` sits `SUNG_LINE_AT` of the way down the
/// visible lyrics.
fn show_sung_line(ui: &egui::Ui, line: Rect, animation: Option<egui::style::ScrollAnimation>) {
    let above = above_sung_line(ui.clip_rect().height(), line.height());
    let target = Rect::from_min_max(pos2(line.left(), line.top() - above), line.max);
    match animation {
        Some(animation) => ui.scroll_to_rect_animation(target, Some(Align::Min), animation),
        None => ui.scroll_to_rect(target, Some(Align::Min)),
    }
}

/// The empty room to leave past the last line so the line being sung can
/// rise to where a sung line sits. `content_below` runs from that line's
/// centre to the last line's bottom plus the gap after it: once it already
/// reaches that far, no room is needed, and none is needed when no line is
/// being sung. A row too tall to rise to that position uses the same clamped
/// target as `show_sung_line`.
fn room_after_sung_line(viewport: f32, line_height: f32, content_below: Option<f32>) -> f32 {
    content_below.map_or(0.0, |below| {
        (viewport - above_sung_line(viewport, line_height) - line_height / 2.0 - below).max(0.0)
    })
}

/// The room from the sung line's centre to the last line's bottom, plus the
/// gap the drawing loop leaves after the last line.
fn content_below_sung_line(
    sung_center: Option<f32>,
    last_bottom: f32,
    trailing_gap: f32,
) -> Option<f32> {
    sung_center.map(|center| (last_bottom - center).max(0.0) + trailing_gap)
}

/// The room to leave past the last lyric line. Timed words leave only what
/// the sung line still needs to rise; words without timing have no line to
/// raise, so they keep just this small floor.
const UNSYNCED_END_ROOM: f32 = 60.0;

fn end_room(viewport: f32, synced: bool, line_height: f32, content_below: Option<f32>) -> f32 {
    if synced {
        room_after_sung_line(viewport, line_height, content_below)
    } else {
        UNSYNCED_END_ROOM
    }
}

/// How long a line takes to light up or fade.
const LIGHT_UP_SECONDS: f32 = 0.22;

fn blend(from: egui::Color32, to: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    egui::Color32::from(egui::Rgba::from(from) * (1.0 - t) + egui::Rgba::from(to) * t)
}

/// Yodie Land: how often the sung line's fill moves on, while it fills.
const WORD_FILL_FRAME: std::time::Duration = std::time::Duration::from_millis(33);

/// Yodie Land: how far into line `index` the singing is, when it should be
/// drawn filling in: word-by-word lyrics on, a line still lit, and text
/// read left to right.
fn word_fill(
    app: &App,
    lyrics: &crate::lyrics::Lyrics,
    index: usize,
    position_ms: u32,
    lit: f32,
    text: &str,
) -> Option<f32> {
    if !fills(app, text) || lit <= 0.0 {
        return None;
    }
    lyrics
        .sung_letters(index, position_ms)
        .map(|(sung, _)| sung)
}

/// Yodie Land: whether a line of `text` can fill in: the switch is on and
/// nothing in it reads right to left, which only the plain layout orders.
fn fills(app: &App, text: &str) -> bool {
    app.settings.word_by_word_lyrics && !fastframe_ui::bidi::has_rtl(text)
}

/// Yodie Land: asks for frames while the line being sung is filling in.
fn keep_filling(
    app: &App,
    ui: &egui::Ui,
    lyrics: &crate::lyrics::Lyrics,
    active: Option<usize>,
    now: &crate::app::NowPlaying,
) {
    if now.playing
        && let Some(index) = active
        && lyrics
            .lines
            .get(index)
            .is_some_and(|line| fills(app, &line.text))
        && let Some((sung, count)) = lyrics.sung_letters(index, now.position_ms)
        && sung < count as f32
    {
        ui.ctx().request_repaint_after(WORD_FILL_FRAME);
    }
}

/// Yodie Land: how strong each copy of the sung line's halo is, at full
/// light. The copies overlap, so the glow is brightest at the letters.
const HALO_ALPHA: f32 = 0.06;
/// Yodie Land: copies of the line in each ring of its halo.
const HALO_STEPS: usize = 8;
/// Yodie Land: how far the halo reaches past the letters, as a share of the
/// letters' size.
const HALO_REACH: f32 = 0.12;

/// Yodie Land: whether line `text`, `lit` this much, wears a halo. Lines read
/// right to left are laid out apart and keep none.
fn has_halo(text: &str, lit: f32) -> bool {
    lit > 0.0 && !fastframe_ui::bidi::has_rtl(text)
}

/// Yodie Land: the sung line's halo: `text` laid out like the line, with the
/// letters sung so far (all of them without word-by-word filling) in `glow`
/// and the rest left clear.
fn halo_job(
    text: &str,
    font: egui::FontId,
    glow: Color32,
    sung: Option<f32>,
    wrap: f32,
) -> egui::text::LayoutJob {
    let sung = sung.unwrap_or(text.chars().count() as f32);
    filled_job(text, font, Color32::TRANSPARENT, glow, sung, wrap)
}

/// Yodie Land: paints `galley` into `slot`, behind the line at `at`, as two
/// rings of faint copies `reach` points out: a soft halo round the letters.
fn paint_halo(
    painter: &egui::Painter,
    slot: egui::layers::ShapeIdx,
    at: egui::Pos2,
    galley: std::sync::Arc<egui::Galley>,
    reach: f32,
) {
    let mut shapes = Vec::with_capacity(HALO_STEPS * 2);
    for ring in [0.5_f32, 1.0] {
        for step in 0..HALO_STEPS {
            let angle = std::f32::consts::TAU * (step as f32 + ring) / HALO_STEPS as f32;
            let offset = egui::vec2(angle.cos(), angle.sin()) * reach * ring;
            shapes.push(egui::Shape::galley(
                at + offset,
                galley.clone(),
                Color32::TRANSPARENT,
            ));
        }
    }
    painter.set(slot, egui::Shape::Vec(shapes));
}

/// Yodie Land: `text` laid out filling in as it is sung: the first `sung`
/// letters in `sung_colour`, the rest in `unsung`, and the letter being
/// sung part way between the two.
fn filled_job(
    text: &str,
    font: egui::FontId,
    unsung: Color32,
    sung_colour: Color32,
    sung: f32,
    wrap: f32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = wrap;
    job.wrap.break_anywhere = false;
    let format = |color| egui::TextFormat {
        font_id: font.clone(),
        color,
        ..Default::default()
    };
    let sung = sung.max(0.0);
    let whole = sung.floor() as usize;
    let at = |letters: usize| {
        text.char_indices()
            .nth(letters)
            .map_or(text.len(), |(byte, _)| byte)
    };
    let (done, part) = (at(whole), at(whole + 1));
    if done > 0 {
        job.append(&text[..done], 0.0, format(sung_colour));
    }
    if part > done {
        let colour = blend(unsung, sung_colour, sung - whole as f32);
        job.append(&text[done..part], 0.0, format(colour));
    }
    if part < text.len() {
        job.append(&text[part..], 0.0, format(unsung));
    }
    job
}

/// What a line `grown` times its quiet size is drawn from: the size its
/// letters are laid out at, as a multiple of the quiet size, and how far
/// that picture is then scaled. Letters are only ever drawn at the quiet
/// and the sung size. The font atlas keeps every letter at every size it
/// was asked for until it is full, so a line growing through a size of its
/// own each frame fills it with letters used once, up to a gigabyte (#954).
fn drawn_from(grown: f32) -> (f32, f32) {
    if grown < (1.0 + SUNG_LINE_GROWTH) / 2.0 {
        (1.0, grown)
    } else {
        (SUNG_LINE_GROWTH, grown / SUNG_LINE_GROWTH)
    }
}

/// `galley` drawn `scale` times as large, from the letters it already has
/// in the font atlas.
fn scaled(galley: std::sync::Arc<egui::Galley>, scale: f32) -> std::sync::Arc<egui::Galley> {
    if scale == 1.0 {
        return galley;
    }
    let mut shape = egui::epaint::TextShape::new(pos2(0.0, 0.0), galley, Color32::TRANSPARENT);
    shape.transform(egui::emath::TSTransform::from_scaling(scale));
    // That scales the rows and their letters, and leaves each glyph where
    // and as large as it was laid out. The emoji plugin paints its pictures
    // from the glyphs, so they go along.
    for placed in &mut std::sync::Arc::make_mut(&mut shape.galley).rows {
        for glyph in &mut std::sync::Arc::make_mut(&mut placed.row).glyphs {
            glyph.pos *= scale;
            glyph.advance_width *= scale;
            glyph.line_height *= scale;
            glyph.font_ascent *= scale;
            glyph.font_height *= scale;
            glyph.font_face_ascent *= scale;
            glyph.font_face_height *= scale;
            glyph.uv_rect.offset *= scale;
            glyph.uv_rect.size *= scale;
        }
    }
    shape.galley
}

pub fn side_panel(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let fit = super::yielding_panel(
        ui,
        "lyrics-panel",
        theme::SIDE_PANEL_MIN_WIDTH..=640.0,
        app.settings.lyrics_width,
        ui.available_width() - super::topbar::least_width(ui.ctx()),
    );
    let panel = egui::Panel::right("lyrics-panel")
        .resizable(true)
        .default_size(app.settings.lyrics_width)
        .size_range(fit.range.clone())
        .show_separator_line(false)
        .frame(
            Frame::new()
                .fill(palette.panel)
                .inner_margin(Margin::symmetric(12, 12)),
        );
    let response = panel.show(ui, |ui| {
        let window_controls = super::window_controls_reservation(
            ui.ctx(),
            app.show_queue_panel,
            app.show_lyrics_panel,
            ui.available_width(),
        );
        ui.add_space(window_controls.lyrics_top);
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            theme::text(
                ui,
                gettext(app.locale, "Lyrics"),
                theme::bold(18.0),
                palette.text,
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::icon_button(
                    ui,
                    Icon::X,
                    18.0,
                    palette.secondary,
                    palette.text,
                    &gettext(app.locale, "Close"),
                )
                .clicked()
                {
                    app.actions.push(Action::ToggleLyricsPanel);
                }
                if theme::icon_button(
                    ui,
                    Icon::Expand,
                    18.0,
                    palette.secondary,
                    palette.text,
                    &gettext(app.locale, "Full screen lyrics"),
                )
                .clicked()
                {
                    app.actions.push(Action::SetLyricsFullscreen(true));
                }
                let loaded = matches!(&app.lyrics, Loadable::Loaded(Some(_)));
                if loaded
                    && !app.lyrics_following
                    && theme::pill_button(
                        ui,
                        &palette,
                        &pgettext(app.locale, "lyrics", "Follow"),
                        false,
                    )
                    .clicked()
                {
                    app.lyrics_following = true;
                    app.lyrics_line_shown = None;
                }
            });
        });
        ui.add_space(8.0);
        contents(app, ui);
    });
    let current_width = response.response.rect.width();
    if (app.settings.lyrics_width - current_width).abs() > 1.0
        && super::panel_width_chosen(ui, "lyrics-panel", &fit)
    {
        app.settings.lyrics_width = current_width;
        app.actions.push(Action::SettingsChanged);
    }
}

fn contents(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let Some(now) = app.now_playing() else {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Mic,
            &gettext(app.locale, "Nothing playing"),
            &gettext(app.locale, "Play a song to see its lyrics."),
        );
        return;
    };
    let lyrics = match &app.lyrics {
        Loadable::NotLoaded | Loadable::Loading => {
            if !app.network_reachable {
                widgets::empty_state(
                    ui,
                    &palette,
                    Icon::WifiOff,
                    &gettext(app.locale, "You're offline"),
                    &gettext(
                        app.locale,
                        "Spotifast will reconnect automatically when your connection returns.",
                    ),
                );
            } else {
                widgets::loading_row(ui, &palette, app.locale);
            }
            return;
        }
        Loadable::Failed(error) => {
            if !app.network_reachable {
                widgets::empty_state(
                    ui,
                    &palette,
                    Icon::WifiOff,
                    &gettext(app.locale, "You're offline"),
                    &gettext(
                        app.locale,
                        "Spotifast will reconnect automatically when your connection returns.",
                    ),
                );
                return;
            }
            let message = gettext(
                app.locale,
                // Translators: Keep {error} unchanged. It is the original failure detail.
                "Couldn't fetch the lyrics: {error}",
            )
            .replace("{error}", error);
            ui.add_space(8.0);
            theme::text(ui, message, theme::regular(13.0), palette.secondary);
            ui.add_space(8.0);
            if theme::pill_button(ui, &palette, &gettext(app.locale, "Try again"), false).clicked()
            {
                app.request_lyrics();
            }
            return;
        }
        Loadable::Loaded(None) => {
            widgets::empty_state(
                ui,
                &palette,
                Icon::Mic,
                &gettext(app.locale, "No lyrics"),
                &gettext(app.locale, "No lyrics found for this track."),
            );
            return;
        }
        Loadable::Loaded(Some(lyrics)) if lyrics.instrumental => {
            widgets::empty_state(
                ui,
                &palette,
                Icon::Music,
                &gettext(app.locale, "Instrumental"),
                &gettext(app.locale, "No timed lyrics for this track."),
            );
            return;
        }
        Loadable::Loaded(Some(lyrics)) => lyrics.clone(),
    };

    let active = lyrics.active_line(now.position_ms);
    keep_filling(app, ui, &lyrics, active, &now);
    let follow = app.lyrics_following && app.lyrics_line_shown != Some(active);
    // The line being sung is bold and in the accent colour; every other
    // line is quiet, regular text, the same before and after it has been
    // sung. A line takes 220 ms to light up or fade, as in omarchy-lyrics.
    let quiet = palette.text.gamma_multiply(0.45);
    // Yodie Land: the sung line takes the song's colour.
    let sung_colour = super::yodie::song_colour(app, ui.ctx());
    let scroll = crate::autoscroll::show(
        ui,
        "lyrics-scroll",
        egui::ScrollArea::vertical().auto_shrink([false, false]),
        egui::Vec2b::new(false, true),
        |ui| {
            // Before the first line there is nothing to highlight, so the
            // panel sits at the top rather than wherever it was left.
            if follow && lyrics.synced && active.is_none() {
                let top = ui.cursor().min;
                ui.scroll_to_rect(
                    egui::Rect::from_min_size(top, egui::vec2(1.0, 1.0)),
                    Some(Align::Min),
                );
            }
            ui.add_space(12.0);
            // Where the line being sung and the last line end, for the room
            // the last line needs below it.
            let mut sung_center = None;
            let mut sung_height = 0.0;
            let mut last_bottom = 0.0;
            for (index, line) in lyrics.lines.iter().enumerate() {
                let is_active = active == Some(index);
                let lit = ui.ctx().animate_bool_with_time(
                    egui::Id::unique("lyric-line").with(index),
                    is_active,
                    crate::motion::seconds(ui.ctx(), LIGHT_UP_SECONDS),
                );
                let color = blend(quiet, sung_colour, lit);
                let font = if lit > 0.5 {
                    theme::bold(LINE_SIZE)
                } else {
                    theme::regular(LINE_SIZE)
                };
                // A timed line with no words is the band playing on.
                let text = if line.text.is_empty() && lyrics.synced {
                    "\u{266a}"
                } else {
                    line.text.as_str()
                };
                let sense = if lyrics.synced {
                    Sense::click()
                } else {
                    Sense::hover()
                };
                // Yodie Land: the sung line fills in with the accent as it
                // is sung, the words still to come bright but not yet lit.
                let fill = word_fill(app, &lyrics, index, now.position_ms, lit, text);
                // Yodie Land: room behind the line for its halo, drawn once
                // the line has its place.
                let halo = has_halo(text, lit)
                    .then(|| (ui.painter().add(egui::Shape::Noop), font.clone(), ui.available_width()));
                let response = if let Some(sung) = fill {
                    let unsung = blend(quiet, palette.text, lit);
                    let job = filled_job(text, font, unsung, color, sung, ui.available_width());
                    ui.add(egui::Label::new(ui.painter().layout_job(job)).sense(sense))
                } else if crate::bidi::is_rtl(text) {
                    let galley = crate::bidi::layout(
                        ui.painter(),
                        text,
                        font,
                        color,
                        ui.available_width(),
                        usize::MAX,
                        None,
                    );
                    ui.add(egui::Label::new(galley).sense(sense))
                } else {
                    ui.add(
                        egui::Label::new(egui::RichText::new(text).font(font).color(color))
                            .sense(sense),
                    )
                };
                crate::autoscroll::row(ui, &response);
                let rect = response.rect;
                if let Some((slot, font, wrap)) = halo {
                    let glow = sung_colour.gamma_multiply(HALO_ALPHA * lit);
                    let galley = ui.painter().layout_job(halo_job(text, font, glow, fill, wrap));
                    paint_halo(ui.painter(), slot, rect.min, galley, LINE_SIZE * HALO_REACH);
                }
                if is_active {
                    sung_center = Some(rect.center().y);
                    sung_height = rect.height();
                }
                last_bottom = rect.bottom();
                if lyrics.synced
                    && response.clicked()
                    && let Some(at_ms) = line.at_ms
                {
                    app.actions.push(Action::Seek(at_ms));
                    app.lyrics_following = true;
                }
                if is_active && follow {
                    show_sung_line(ui, rect, None);
                }
                ui.add_space(LINE_GAP);
            }
            // Words without timing can only be followed by the clock: sit
            // at the part of the text the song is probably at.
            if app.lyrics_following && !lyrics.synced && now.duration_ms > 0 {
                let fraction =
                    (f64::from(now.position_ms) / f64::from(now.duration_ms)).clamp(0.0, 1.0);
                let content = ui.min_rect();
                let y = content.top() + content.height() * fraction as f32;
                ui.scroll_to_rect(
                    egui::Rect::from_min_max(
                        egui::pos2(content.left(), y),
                        egui::pos2(content.right(), y + 1.0),
                    ),
                    Some(Align::Center),
                );
            }
            // Room for the last line to rise to where a sung line sits, only
            // as far as the line being sung still has to rise.
            ui.add_space(end_room(
                ui.clip_rect().height(),
                lyrics.synced,
                sung_height,
                content_below_sung_line(sung_center, last_bottom, LINE_GAP),
            ));
        },
    );
    crate::autoscroll::lyrics(ui, scroll.id);
    // Scrolling by hand means the reader wants to look elsewhere; the
    // Follow button in the header picks the song back up.
    if ui.rect_contains_pointer(scroll.inner_rect)
        && ui.input(|input| input.smooth_scroll_delta.y != 0.0)
    {
        app.lyrics_following = false;
    }
    app.lyrics_line_shown = Some(active);
}

pub fn fullscreen(app: &mut App, ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(theme::Palette::dark().window))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            background(app, ui, rect);
            // The empty space is the backdrop's switch, as the player bar's
            // is its visualizer's. Everything drawn after this takes its own
            // clicks, and a drag is no click.
            #[cfg(feature = "milkdrop")]
            if ui
                .interact(rect, ui.scope_id().with("lyrics-backdrop"), Sense::click())
                .clicked()
            {
                app.actions.push(Action::ToggleLyricsMilkdrop);
            }
            let top = theme::titlebar_inset(ui.ctx()) + 24.0;
            let dj = super::yodie::active(app) && app.dj_talking();
            if (app.now_playing().is_some() || dj) && rect.width() >= COVER_BESIDE_MIN_WIDTH {
                with_cover(app, ui, rect, top);
                return;
            }
            let width = fullscreen_content_width(rect.width());
            // Yodie Land: clear of the player's controls floating at the foot.
            let region = Rect::from_min_max(
                pos2(rect.center().x - width / 2.0, rect.top() + top),
                pos2(rect.center().x + width / 2.0, rect.bottom() - theme::PLAYER_BAR_HEIGHT),
            );
            let mut content = ui.new_child(UiBuilder::new().max_rect(region));
            fullscreen_header(app, &mut content);
            content.add_space(20.0);
            track_heading(app, &mut content);
            content.add_space(16.0);
            fullscreen_contents(app, &mut content);
        });
}

/// The widest the lyrics get beside the cover, so lines stay easy to read.
const LYRICS_BESIDE_WIDTH: f32 = 640.0;

/// The narrowest window that shows the cover beside the lyrics; narrower
/// ones keep a single column with a small cover in the heading.
const COVER_BESIDE_MIN_WIDTH: f32 = 900.0;

/// Yodie Land: where the cover's middle sits across the full-screen view
/// (without the queue), and where the lyrics begin, as fractions of its width.
const COVER_CENTRE_X: f32 = 0.25;
const LYRICS_START_X: f32 = 0.55;

/// Yodie Land: the height under the cover that its title and artist take,
/// so cover and words together sit in the middle of the view.
const COVER_BLOCK_BELOW: f32 = 70.0;

/// Yodie Land: the share of the cover's size added between it and its
/// title, clear of the ring that pulses out round it with the beat.
const TITLE_GAP_SHARE: f32 = 0.06;

/// Yodie Land: the room under a cover `side` points wide for its title.
fn below_cover(side: f32) -> f32 {
    COVER_BLOCK_BELOW + side * TITLE_GAP_SHARE
}

/// Yodie Land: how far the cover's smoke reaches from its middle, as a
/// fraction of the view's width: about halfway across the lyrics.
const SMOKE_REACH_X: f32 = 0.45;

/// Yodie Land: the biggest the cover grows alone in the middle.
const CENTRE_COVER_MAX: f32 = 640.0;
/// Yodie Land: how long the cover takes to slide to the middle, then to
/// grow there, in seconds; and to shrink and slide back to the lyrics, both
/// at once.
const COVER_SLIDE_SECONDS: f32 = 0.55;
const COVER_GROW_SECONDS: f32 = 0.4;
const COVER_RETURN_SECONDS: f32 = 0.9;
/// Yodie Land: one turn of the spinning cover, in seconds.
const COVER_TURN_SECONDS: f32 = 8.0;

/// Full screen with the cover large. Yodie Land: the cover stays on the left
/// while the lyrics load and beside them while they show. A song without
/// any slides it to the middle, where it grows and then spins like a record
/// while the song plays; the next song with words brings it back.
fn with_cover(app: &mut App, ui: &mut egui::Ui, rect: Rect, top: f32) {
    // Yodie Land: the cover's smoke goes under everything but the backdrop,
    // the header and the queue included, though it is worked out later.
    let smoke_slot = ui.painter().add(egui::Shape::Noop);
    // Yodie Land: clear of the player's controls floating at the foot.
    let outer = Rect::from_min_max(
        pos2(rect.left() + 48.0, rect.top() + top),
        pos2(rect.right() - 48.0, rect.bottom() - 40.0 - theme::PLAYER_BAR_HEIGHT),
    );
    let mut header = ui.new_child(UiBuilder::new().max_rect(outer));
    fullscreen_header(app, &mut header);
    let below = Rect::from_min_max(
        pos2(outer.left(), header.min_rect().bottom() + 24.0),
        outer.max,
    );
    let words = matches!(&app.lyrics, Loadable::Loaded(Some(lyrics)) if !lyrics.instrumental);
    let loading = matches!(app.lyrics, Loadable::NotLoaded | Loadable::Loading);
    // Yodie Land: a failed fetch is not a song without words: the cover
    // stays beside the error and its Try again.
    let failed = matches!(app.lyrics, Loadable::Failed(_));
    // The queue docks right while its flag is on, in both arrangements.
    // Yodie Land: it slides in from the right edge, fading in, while the
    // cover and lyrics glide over to make room; closing runs backwards.
    let gap = 64.0;
    // Shared with the side panel's persisted width; the column's drag
    // strip below writes the same field.
    let queue_width = app.settings.queue_width.clamp(
        super::queue::FULLSCREEN_COLUMN_MIN,
        super::queue::FULLSCREEN_COLUMN_MAX,
    );
    let open = queue_slide(ui.ctx(), app.show_queue_panel);
    let lyrics_end = below.right() - (queue_width + gap) * open;
    if open > 0.0 {
        // Starts just past the window's edge, beyond the page margin.
        let away = (1.0 - open) * (queue_width + gap + (rect.right() - below.right()));
        let queue_rect = Rect::from_min_max(
            pos2(below.right() - queue_width + away, below.top()),
            pos2(below.right() + away, below.bottom()),
        );
        let mut queue_ui = ui.new_child(UiBuilder::new().max_rect(queue_rect));
        queue_ui.set_clip_rect(queue_ui.clip_rect().intersect(rect));
        queue_ui.set_opacity(open);
        super::queue::fullscreen_column(app, &mut queue_ui);
    }

    // Where the cover sits beside the lyrics, and where they go: each
    // arrangement worked out whole, then blended while the queue moves.
    let docked = {
        // The cover docks left; the lyrics take the middle that remains.
        let lyrics_end = below.right() - queue_width - gap;
        let room = lyrics_end - below.left();
        let side = (room * 0.42)
            .clamp(160.0, 500.0)
            .min(below.height() - 150.0)
            .max(120.0);
        let cover_right = below.left() + side;
        let lyrics_avail = lyrics_end - cover_right - gap;
        let lyrics_width = lyrics_avail.clamp(80.0, LYRICS_BESIDE_WIDTH);
        // Centre the block between the cover and the queue when there is
        // room to spare; it hugs the cover on narrow windows.
        let lyrics_x = cover_right + gap + (lyrics_avail - lyrics_width).max(0.0) / 2.0;
        (side, below.left() + side / 2.0, lyrics_x, lyrics_x + lyrics_width)
    };
    let alone = {
        // The cover sits in the left quarter of the window and the lyrics
        // start a little past the middle, with open room between them.
        let side = (below.width() * 0.38)
            .clamp(200.0, 500.0)
            .min(below.height() - 150.0)
            .max(120.0);
        let left = (below.left() + below.width() * COVER_CENTRE_X - side / 2.0).max(below.left());
        let lyrics_x = (below.left() + below.width() * LYRICS_START_X).max(left + side + gap);
        let lyrics_width = (below.right() - lyrics_x).clamp(80.0, LYRICS_BESIDE_WIDTH);
        (side, left + side / 2.0, lyrics_x, lyrics_x + lyrics_width)
    };
    let blend = |a: f32, b: f32| a + (b - a) * open;
    let left_side = blend(alone.0, docked.0);
    let left_x = blend(alone.1, docked.1);
    let lyrics = blend(alone.2, docked.2)..blend(alone.3, docked.3);
    // Where it sits alone: the middle of the room left of the queue, larger.
    let centre_x = (below.left() + lyrics_end) / 2.0;
    // Room left under it for the title and the note.
    let centre_side = (below.height() - 190.0)
        .min((lyrics_end - below.left()) * 0.5)
        .clamp(left_side, CENTRE_COVER_MAX);

    // While the next song's lyrics load, the cover stays where it is: on
    // the left, or in the middle after a song without words.
    // Yodie Land: while the DJ talks, and a moment after, the cover waits
    // in the middle of the stars, see-through, showing the song it
    // introduces; then, the song begun, it fades in and goes back beside
    // its lyrics, if it has any.
    let talking = super::yodie::active(app) && app.dj_talking();
    let dj_held = dj_hold(ui.ctx(), talking);
    let gather = ease(super::yodie::dj_gather(ui.ctx(), talking));
    let next_id = egui::Id::unique("yodie-dj-next");
    if talking && let Some(item) = app.dj_up_next() {
        let next = CoverSong {
            uri: item.uri().to_owned(),
            art: item.image(640).map(str::to_owned),
            title: item.name().to_owned(),
            subtitle: item.subtitle(),
        };
        ui.ctx().data_mut(|data| data.insert_temp(next_id, next));
    }
    let up_next = if dj_held {
        ui.ctx().data(|data| data.get_temp::<CoverSong>(next_id))
    } else {
        ui.ctx().data_mut(|data| data.remove::<CoverSong>(next_id));
        None
    };
    let centred_id = egui::Id::unique("yodie-cover-centred");
    let centred = if dj_held {
        true
    } else if loading {
        ui.ctx()
            .data(|data| data.get_temp::<bool>(centred_id))
            .unwrap_or(false)
    } else {
        !words && !failed
    };
    ui.ctx().data_mut(|data| data.insert_temp(centred_id, centred));
    let (slide, grow) = cover_motion(ui.ctx(), centred);
    let playing = app.now_playing().is_some_and(|now| now.playing);
    let spin = cover_spin(ui.ctx(), centred, grow, slide, playing);
    let side = left_side + (centre_side - left_side) * grow;
    let column = Rect::from_center_size(
        pos2(
            left_x + (centre_x - left_x) * slide,
            below.center().y,
        ),
        vec2(side, side + below_cover(side)),
    );
    // The stars circle the cover, just outside its ring.
    let cover_side = side.min(CENTRE_COVER_MAX);
    super::yodie::place_star_circle(
        ui.ctx(),
        super::yodie::StarCircle {
            centre: pos2(column.center().x, column.top() + cover_side / 2.0),
            radius: cover_side / 2.0 + 70.0,
        },
    );
    let mut cover_ui = ui.new_child(UiBuilder::new().max_rect(ui.max_rect()));
    cover_ui.set_opacity(1.0 - DJ_SEE_THROUGH * gather);
    // Yodie Land: the song's name fades away while the DJ talks and comes
    // back once it stops.
    let name_shown = 1.0 - dj_name_fade(ui.ctx(), talking);
    let words_shown = big_cover(
        app,
        &mut cover_ui,
        column,
        smoke_slot,
        1.0 - slide,
        spin,
        up_next.as_ref(),
        name_shown,
    );

    // The lyrics, their loading row or the failure, fade out as the cover
    // leaves.
    if (words || loading || failed) && !centred && slide < 1.0 {
        let lyrics = Rect::from_min_max(
            pos2(lyrics.start, below.top()),
            pos2(lyrics.end, below.bottom()),
        );
        let mut content = ui.new_child(UiBuilder::new().max_rect(lyrics));
        content.set_opacity((1.0 - slide).min(words_shown));
        fullscreen_contents(app, &mut content);
    }
    if !centred || dj_held {
        return;
    }
    // Why there are no words, quietly, under the song once it has grown.
    let (heading, detail) = match &app.lyrics {
        Loadable::Loaded(Some(_)) => (
            gettext(app.locale, "Instrumental"),
            gettext(app.locale, "No timed lyrics for this track."),
        ),
        Loadable::Failed(error) => (
            gettext(
                app.locale,
                // Translators: Keep {error} unchanged. It is the original failure detail.
                "Couldn't fetch the lyrics: {error}",
            )
            .replace("{error}", error)
            .into(),
            Default::default(),
        ),
        Loadable::NotLoaded | Loadable::Loading => {
            (gettext(app.locale, "Loading…"), Default::default())
        }
        Loadable::Loaded(None) => (
            gettext(app.locale, "No lyrics"),
            gettext(app.locale, "No lyrics found for this track."),
        ),
    };
    let fade = |gray: u8| Color32::from_gray(gray).gamma_multiply(grow);
    let heading = ui.painter().text(
        pos2(column.center().x, column.bottom() + 12.0),
        egui::Align2::CENTER_TOP,
        heading,
        theme::semibold(13.0),
        fade(200),
    );
    ui.painter().text(
        pos2(column.center().x, heading.bottom() + 4.0),
        egui::Align2::CENTER_TOP,
        detail,
        theme::regular(13.0),
        fade(170),
    );
}

/// Yodie Land: how see-through the cover is while the DJ talks.
const DJ_SEE_THROUGH: f32 = 0.65;
/// Yodie Land: how long the song's name takes to fade out as the DJ starts
/// talking, and back in once it stops.
const DJ_NAME_FADE_SECONDS: f32 = 0.8;
/// Yodie Land: how long the full-screen queue takes to slide in or out.
const QUEUE_SLIDE_SECONDS: f32 = 0.4;

/// Yodie Land: how far the song's name has faded for the DJ, 0 to 1,
/// eased. Instant when less motion is asked for.
fn dj_name_fade(ctx: &egui::Context, talking: bool) -> f32 {
    let time = if crate::motion::reduced(ctx) {
        0.0
    } else {
        DJ_NAME_FADE_SECONDS
    };
    ease(ctx.animate_bool_with_time(egui::Id::unique("yodie-dj-name"), talking, time))
}

/// Yodie Land: how far the full-screen queue has slid in, 0 to 1, eased.
/// Instant when less motion is asked for.
fn queue_slide(ctx: &egui::Context, shown: bool) -> f32 {
    let time = if crate::motion::reduced(ctx) {
        0.0
    } else {
        QUEUE_SLIDE_SECONDS
    };
    ease(ctx.animate_bool_with_time(egui::Id::unique("yodie-queue-slide"), shown, time))
}

/// Yodie Land: how long the cover stays in the middle once the DJ stops,
/// for it to fade in and the stars to scatter before it moves.
const DJ_HOLD_SECONDS: f64 = 1.6;

/// Yodie Land: whether the DJ is talking or stopped less than
/// [`DJ_HOLD_SECONDS`] ago.
fn dj_hold(ctx: &egui::Context, talking: bool) -> bool {
    let id = egui::Id::unique("yodie-dj-last");
    let time = ctx.input(|input| input.time);
    if talking {
        ctx.data_mut(|data| data.insert_temp(id, time));
        return true;
    }
    let Some(last) = ctx.data(|data| data.get_temp::<f64>(id)) else {
        return false;
    };
    let left = DJ_HOLD_SECONDS - (time - last);
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        true
    } else {
        ctx.data_mut(|data| data.remove::<f64>(id));
        false
    }
}

/// Yodie Land: how far the cover has slid towards the middle and how far it
/// has grown there, each from 0 to 1, eased. It slides first and then grows;
/// leaving, it shrinks first and then slides back. Instant when less motion
/// is asked for.
fn cover_motion(ctx: &egui::Context, centred: bool) -> (f32, f32) {
    let still = crate::motion::reduced(ctx);
    let seconds = |time: f32| if still { 0.0 } else { time };
    // Grows only once last frame's slide arrived; slides back only once
    // this frame's grow is gone. The first frame starts settled.
    let slid_id = egui::Id::unique("yodie-cover-slid");
    let was_slid = ctx
        .data(|data| data.get_temp::<f32>(slid_id))
        .unwrap_or(if centred { 1.0 } else { 0.0 });
    // Going to the middle it slides, then grows; going back it shrinks
    // and slides at once, in one longer, gentler move.
    let (grow_time, slide_time) = if centred {
        (COVER_GROW_SECONDS, COVER_SLIDE_SECONDS)
    } else {
        (COVER_RETURN_SECONDS, COVER_RETURN_SECONDS)
    };
    let grow = ctx.animate_bool_with_time(
        egui::Id::unique("yodie-cover-grow"),
        centred && was_slid >= 1.0,
        seconds(grow_time),
    );
    let slide = ctx.animate_bool_with_time(
        egui::Id::unique("yodie-cover-slide"),
        centred,
        seconds(slide_time),
    );
    ctx.data_mut(|data| data.insert_temp(slid_id, slide));
    // One stage hands over to the next a frame later: ask for that frame,
    // which an animation that just ended no longer does.
    let settled = if centred {
        slide >= 1.0 && grow >= 1.0
    } else {
        slide <= 0.0 && grow <= 0.0
    };
    if !settled {
        ctx.request_repaint();
    }
    (ease(slide), ease(grow))
}

/// Gentle at both ends.
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Yodie Land: the cover's turn as it heads back to the lyrics: the angle
/// it left the middle at (the short way from upright) and how far it has
/// turned on since.
#[derive(Clone, Copy, Debug)]
struct Return {
    from: f32,
    since: f32,
}

/// Yodie Land: the cover's turn in radians. It turns once every
/// `COVER_TURN_SECONDS` while it sits grown in the middle and the song
/// plays, and holds its angle while paused. Heading back to the lyrics it
/// keeps turning while it slides, easing upright as it arrives. Still
/// under less motion.
fn cover_spin(ctx: &egui::Context, centred: bool, grow: f32, slide: f32, playing: bool) -> f32 {
    use std::f32::consts::{PI, TAU};
    let id = egui::Id::unique("yodie-cover-turned");
    let return_id = egui::Id::unique("yodie-cover-return");
    let mut angle = ctx.data(|data| data.get_temp::<f32>(id)).unwrap_or(0.0);
    let mut back = ctx.data(|data| data.get_temp::<Return>(return_id));
    let still = crate::motion::reduced(ctx);
    let step = ctx.input(|input| input.stable_dt).min(0.1) * TAU / COVER_TURN_SECONDS;
    let turning = playing && !still;
    let shown = if still {
        angle = 0.0;
        back = None;
        0.0
    } else if centred {
        if let Some(Return { from, since }) = back.take() {
            // Sent back to the middle mid-way: carry on from where it is.
            angle = (from + since).rem_euclid(TAU);
        }
        if grow >= 1.0 && turning {
            angle = (angle + step).rem_euclid(TAU);
            ctx.request_repaint();
        }
        if grow >= 1.0 {
            angle
        } else {
            ((angle + PI).rem_euclid(TAU) - PI) * grow
        }
    } else if slide > 0.0 {
        let mut heading = back.unwrap_or(Return {
            from: (angle + PI).rem_euclid(TAU) - PI,
            since: 0.0,
        });
        if turning {
            heading.since += step;
            ctx.request_repaint();
        }
        back = Some(heading);
        // Still turning as it leaves, upright by the time it arrives.
        (heading.from + heading.since) * slide
    } else {
        angle = 0.0;
        back = None;
        0.0
    };
    ctx.data_mut(|data| {
        data.insert_temp(id, angle);
        match back {
            Some(heading) => {
                data.insert_temp(return_id, heading);
            }
            None => data.remove::<Return>(return_id),
        }
    });
    shown
}

/// Yodie Land: how long turning the cover over takes when the song
/// changes, and the longest it waits for the new song's picture first.
const FLIP_SECONDS: f64 = 0.6;
const FLIP_WAIT_SECONDS: f64 = 1.5;

/// Yodie Land: what the full-screen cover shows of a song.
#[derive(Clone, Debug, Default, PartialEq)]
struct CoverSong {
    uri: String,
    art: Option<String>,
    title: String,
    subtitle: String,
}

impl CoverSong {
    fn of(now: &crate::app::NowPlaying) -> Self {
        Self {
            uri: now.uri.clone(),
            art: now.art_url.clone().or_else(|| now.art_small.clone()),
            title: now.title.clone(),
            subtitle: now.subtitle.clone(),
        }
    }
}

/// Yodie Land: a song change under way. The song last shown stays until
/// the new one's picture is ready (or `FLIP_WAIT_SECONDS` pass), then the
/// cover turns over in `FLIP_SECONDS`.
#[derive(Clone, Debug, Default)]
struct FlipState {
    current: CoverSong,
    leaving: Option<CoverSong>,
    changed: f64,
    started: Option<f64>,
    /// When the full-screen cover was last drawn: back after a while
    /// away, it starts on the playing song with nothing to turn over.
    seen: f64,
    /// The song the cover showed last frame.
    shown: Option<CoverSong>,
}

/// Yodie Land: the cover as drawn this frame: which song it shows, how wide
/// it looks (1 face on, 0 edge on) and how strongly its title and the
/// lyrics show.
struct Flip {
    song: CoverSong,
    width: f32,
    words: f32,
}

/// Yodie Land: at `progress` (0 to 1) through turning over, how wide the
/// cover looks, whether the new song's face shows, and how strongly the
/// words show: out by the halfway point, back in by the end.
fn flip_at(progress: f32) -> (f32, bool, f32) {
    let progress = progress.clamp(0.0, 1.0);
    let width = (progress * std::f32::consts::PI).cos().abs();
    (width, progress >= 0.5, (1.0 - 2.0 * progress).abs())
}

/// Yodie Land: follows the playing song and turns the cover over, like a
/// record, when it changes. Less motion asked for, it just switches.
fn cover_flip(app: &App, ctx: &egui::Context, now: &crate::app::NowPlaying) -> Flip {
    let id = egui::Id::unique("yodie-cover-flip");
    let time = ctx.input(|input| input.time);
    let song = CoverSong::of(now);
    let fresh = || FlipState {
        current: song.clone(),
        ..Default::default()
    };
    let mut state = ctx
        .data(|data| data.get_temp::<FlipState>(id))
        .filter(|state| time - state.seen < 0.25)
        .unwrap_or_else(fresh);
    state.seen = time;
    if state.current.uri != song.uri {
        // Turns away from what was really on screen, even mid-flip.
        let shown = state.shown.take().unwrap_or_else(|| state.current.clone());
        state.leaving = Some(shown);
        state.current = song.clone();
        state.changed = time;
        state.started = None;
    } else {
        // Its picture or words can arrive after it starts.
        state.current = song;
    }
    if crate::motion::reduced(ctx) {
        state.leaving = None;
        state.started = None;
    }
    if state.leaving.is_some() && state.started.is_none() {
        let art = app.backend.art();
        let ready = state.current.art.as_deref().is_none_or(|url| {
            // Nothing else may be drawing it yet: start it loading.
            art.prefetch(ctx, url);
            art.is_ready(url) || art.has_copy(url) || art.is_coverless(url)
        });
        if ready || time - state.changed >= FLIP_WAIT_SECONDS {
            state.started = Some(time);
        }
    }
    let progress = state
        .started
        .map(|started| ((time - started) / FLIP_SECONDS) as f32);
    if progress.is_some_and(|progress| progress >= 1.0) {
        state.leaving = None;
        state.started = None;
    }
    let flip = match (&state.leaving, progress) {
        (Some(leaving), Some(progress)) => {
            let (width, arrived, words) = flip_at(progress);
            let song = if arrived { &state.current } else { leaving };
            Flip {
                song: song.clone(),
                width,
                words,
            }
        }
        // Waiting for the new picture: the last song stays as it was.
        (Some(leaving), None) => Flip {
            song: leaving.clone(),
            width: 1.0,
            words: 1.0,
        },
        _ => Flip {
            song: state.current.clone(),
            width: 1.0,
            words: 1.0,
        },
    };
    state.shown = Some(flip.song.clone());
    if state.leaving.is_some() {
        ctx.request_repaint();
    }
    ctx.data_mut(|data| data.insert_temp(id, state));
    flip
}

/// Yodie Land: the playing song's cover as a circle that pulses gently with
/// the music, a soft ring around it, and the title and artists centred
/// beneath. Its smoke goes in `smoke_slot`, leaning towards the lyrics by
/// `lean`; the picture is turned by `spin` radians. The title and artists
/// are drawn at `name_shown` opacity, 0 to 1.
#[allow(clippy::too_many_arguments)]
fn big_cover(
    app: &mut App,
    ui: &mut egui::Ui,
    column: Rect,
    smoke_slot: egui::layers::ShapeIdx,
    lean: f32,
    spin: f32,
    up_next: Option<&CoverSong>,
    name_shown: f32,
) -> f32 {
    let Some(mut now) = app.now_playing().or_else(|| {
        up_next.map(|next| {
            crate::app::NowPlaying::upcoming(&next.uri, &next.title, &next.subtitle, next.art.clone())
        })
    }) else {
        return 1.0;
    };
    // Yodie Land: while the DJ talks, the song it introduces.
    if let Some(next) = up_next {
        now.uri.clone_from(&next.uri);
        now.title.clone_from(&next.title);
        now.subtitle.clone_from(&next.subtitle);
        now.art_url.clone_from(&next.art);
        now.art_small = None;
    }
    // Yodie Land: turned over like a record when the song changes.
    let flip = cover_flip(app, ui.ctx(), &now);
    // Keep the cover a comfortable size, centred in its column.
    let side = column.width().min(CENTRE_COVER_MAX);
    let left = column.center().x - side / 2.0;
    let base = Rect::from_min_size(pos2(left, column.top()), vec2(side, side));
    // Yodie Land: the beat the player bar's handles pulse with too.
    let pulse = super::yodie::beat(app, ui.ctx(), Some(&now));
    let cover = Rect::from_center_size(base.center(), base.size() * (1.0 + 0.025 * pulse));
    // Yodie Land: the full half-width, uncapped, so `playing_cover` always
    // draws a true circle. A cap at 255 let a loud beat grow the cover past
    // 510 points and briefly fall back to a rounded square.
    let radius = cover.width() / 2.0;
    // Yodie Land: behind the cover, its shadow and every word.
    // Yodie Land: no smoke while the DJ talks, over the circle of stars.
    if up_next.is_none() {
        cover_smoke(app, ui, &now, smoke_slot, base.center(), side / 2.0, lean);
    }
    // Edge-on mid-flip, the shadow and ring narrow with the cover.
    let narrow = |rect: Rect| {
        Rect::from_center_size(rect.center(), vec2(rect.width() * flip.width, rect.height()))
    };
    // Yodie Land: no shadow nearly edge-on, where it would only pop.
    if flip.width >= 0.15 {
        ui.painter().add(
        egui::epaint::Shadow {
            offset: [0, 18],
            blur: 48,
            spread: 0,
            color: Color32::from_black_alpha(140),
        }
        .as_shape(narrow(cover), radius * flip.width),
        );
    }
    let ring = side / 2.0 * (1.04 + 0.05 * pulse);
    let ring_stroke = egui::Stroke::new(
        2.0,
        Color32::from_white_alpha((50.0 + 160.0 * pulse).min(255.0) as u8),
    );
    if flip.width >= 1.0 {
        ui.painter().circle_stroke(base.center(), ring, ring_stroke);
    } else {
        ui.painter().add(egui::Shape::ellipse_stroke(
            base.center(),
            vec2(ring * flip.width, ring),
            ring_stroke,
        ));
    }
    widgets::set_cover_spin(ui.ctx(), (spin != 0.0).then_some(spin));
    widgets::set_cover_flip(ui.ctx(), (flip.width < 1.0).then_some(flip.width));
    widgets::playing_cover(
        ui,
        &theme::Palette::dark(),
        app.backend.art(),
        "fullscreen-lyrics",
        flip.song.art.as_deref(),
        cover,
        radius,
    );
    widgets::set_cover_flip(ui.ctx(), None);
    widgets::set_cover_spin(ui.ctx(), None);
    let art = now.art_url.is_some() || now.art_small.is_some();
    cover_opens_immersive(app, ui, base, art);
    let words = Rect::from_min_max(
        pos2(column.left(), base.bottom() + 22.0 + side * TITLE_GAP_SHARE),
        pos2(column.right(), column.bottom() + 40.0),
    );
    let mut text = ui.new_child(
        UiBuilder::new()
            .max_rect(words)
            .layout(Layout::top_down(Align::Center)),
    );
    text.spacing_mut().item_spacing.y = 4.0;
    // Yodie Land: on top of the cover's own fade, not in place of it.
    text.multiply_opacity(flip.words * name_shown);
    text.add(
        egui::Label::new(
            egui::RichText::new(&flip.song.title)
                .font(theme::semibold(22.0))
                .color(Color32::WHITE),
        )
        .truncate(),
    );
    text.add(
        egui::Label::new(
            egui::RichText::new(&flip.song.subtitle)
                .font(theme::regular(14.0))
                .color(Color32::from_gray(225)),
        )
        .truncate(),
    );
    flip.words
}

/// Yodie Land: green smoke streaming out all round the cover with the
/// music playing on this computer, reaching about halfway across the
/// lyrics. Only under the Yodie Land theme; it thins away when the music
/// stops.
fn cover_smoke(
    app: &mut App,
    ui: &egui::Ui,
    now: &crate::app::NowPlaying,
    slot: egui::layers::ShapeIdx,
    centre: egui::Pos2,
    radius: f32,
    lean: f32,
) {
    if !super::yodie::active(app) {
        return;
    }
    let sounding = app.visualizer_sounding(Some(now));
    if !sounding && app.lyrics_smoke_analyser.settled() {
        return;
    }
    let samples = if sounding {
        app.winamp
            .tap
            .window(crate::vis::WIDE_SAMPLES, app.visualizer_lag())
    } else {
        Vec::new()
    };
    let levels = app
        .lyrics_smoke_analyser
        .step(&samples, std::time::Instant::now());
    let time = if crate::motion::reduced(ui.ctx()) {
        0.0
    } else {
        ui.input(|input| input.time)
    };
    // From the cover's edge to about halfway across the lyrics.
    let reach = (ui.max_rect().width() * SMOKE_REACH_X - radius).max(radius);
    let smoke = super::yodie::smoke_ring(
        centre,
        radius,
        reach,
        lean,
        &levels,
        time,
        // Yodie Land: the song's colour.
        super::yodie::song_colour(app, ui.ctx()),
    );
    ui.painter().set(slot, smoke);
    // Next frame, for the drift and the fade once the music stops.
    ui.ctx().request_repaint_after(WORD_FILL_FRAME);
}

/// Yodie Land: a slowly drifting gradient of the playing cover's colours,
/// darker towards the bottom so the words always read. `false` when the
/// cover's colours aren't known yet.
fn gradient_backdrop(app: &mut App, ui: &mut egui::Ui, rect: Rect) -> bool {
    let ctx = ui.ctx().clone();
    // Yodie Land: while the next cover's colours are read, the last ones
    // stay, and the spots fade across once they come: swapping to the
    // blurred cover for that moment flashed.
    let last = egui::Id::unique("yodie-gradient-last");
    let colours = match app
        .lyrics_gradient_palette()
        .filter(|colours| !colours.is_empty())
    {
        Some(colours) => {
            ctx.data_mut(|data| data.insert_temp(last, colours.clone()));
            colours
        }
        None => match ctx.data(|data| data.get_temp::<Vec<[u8; 3]>>(last)) {
            Some(colours) => colours,
            None => return false,
        },
    };
    let fade = crate::motion::seconds(&ctx, 1.2);
    // Four soft spots of colour; a cover with fewer colours repeats them.
    // Every colour at the same felt brightness: dark covers still glow, and
    // light ones stay deep enough for white words.
    let even = |[r, g, b]: [u8; 3]| -> [u8; 3] {
        const FELT: f32 = 72.0;
        let channels = [r, g, b].map(f32::from);
        let felt = 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
        if felt > FELT {
            // Too light: darken, keeping the hue.
            channels.map(|channel| (channel * FELT / felt) as u8)
        } else {
            // Too dark: lift towards white just enough, with no clipping.
            let lift = (FELT - felt) / (255.0 - felt);
            channels.map(|channel| (channel + (255.0 - channel) * lift) as u8)
        }
    };
    let mut spots = [[0.0f32; 3]; 4];
    for (i, spot) in spots.iter_mut().enumerate() {
        let colour = even(colours[i % colours.len()]);
        for (k, channel) in spot.iter_mut().enumerate() {
            *channel = ctx.animate_value_with_time(
                egui::Id::unique(("yodie-gradient", i, k)),
                f32::from(colour[k]),
                fade,
            );
        }
    }
    let t = ctx.input(|input| input.time) as f32;
    let centres = [
        (
            0.22 + 0.10 * (t * 0.07).sin(),
            0.28 + 0.08 * (t * 0.05).cos(),
        ),
        (
            0.78 + 0.08 * (t * 0.06).cos(),
            0.25 + 0.10 * (t * 0.04).sin(),
        ),
        (
            0.72 + 0.10 * (t * 0.05).sin(),
            0.78 + 0.07 * (t * 0.06).cos(),
        ),
        (
            0.25 + 0.09 * (t * 0.04).cos(),
            0.75 + 0.09 * (t * 0.07).sin(),
        ),
    ];
    const COLS: u32 = 32;
    const ROWS: u32 = 18;
    let mut mesh = egui::Mesh::default();
    for row in 0..=ROWS {
        for col in 0..=COLS {
            let u = col as f32 / COLS as f32;
            let v = row as f32 / ROWS as f32;
            let mut sum = [0.0f32; 3];
            let mut weights = 0.0;
            for (spot, (cx, cy)) in spots.iter().zip(centres) {
                let distance = (u - cx).powi(2) * 1.4 + (v - cy).powi(2);
                let weight = (-distance * 5.0).exp() + 0.02;
                for k in 0..3 {
                    sum[k] += spot[k] * weight;
                }
                weights += weight;
            }
            let shade = 1.0 - 0.35 * v;
            let channel = |k: usize| (sum[k] / weights * shade).clamp(0.0, 255.0) as u8;
            mesh.colored_vertex(
                pos2(
                    rect.left() + u * rect.width(),
                    rect.top() + v * rect.height(),
                ),
                Color32::from_rgb(channel(0), channel(1), channel(2)),
            );
        }
    }
    for row in 0..ROWS {
        for col in 0..COLS {
            let i = row * (COLS + 1) + col;
            mesh.add_triangle(i, i + 1, i + COLS + 1);
            mesh.add_triangle(i + 1, i + COLS + 2, i + COLS + 1);
        }
    }
    ui.painter()
        .with_clip_rect(rect)
        .add(egui::Shape::mesh(mesh));
    // Drift only while music plays; a paused view stays still and costs nothing.
    if app.now_playing().is_some_and(|now| now.playing) {
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    }
    true
}

fn fullscreen_content_width(viewport_width: f32) -> f32 {
    let available = (viewport_width - 48.0).max(0.0);
    (viewport_width * 0.72).clamp(400.0, 960.0).min(available)
}

fn preferred_backdrop_art(small: Option<String>, large: Option<String>) -> Option<String> {
    small.or(large)
}

/// How bright the brightest of the picture may stay behind the words, so a
/// white preset reads like the dimmed art does.
const BACKDROP_GLOW: f32 = 0.2;
/// The dimming's limits: even a dark preset's sparks stay this far under the
/// white of the words, and a bright one is never lost altogether.
const BACKDROP_DIM: std::ops::RangeInclusive<f32> = 0.2..=0.32;

/// How much of the picture's brightness to keep, for one this bright.
fn backdrop_dim(glow: f32) -> f32 {
    (BACKDROP_GLOW / glow.max(0.01)).clamp(*BACKDROP_DIM.start(), *BACKDROP_DIM.end())
}

/// MilkDrop filling `rect`, dimmed so the words stay clear whatever it draws.
/// `false` leaves the art: there is no picture yet, or none to be had.
#[cfg(feature = "milkdrop")]
fn milkdrop_backdrop(app: &mut App, ui: &mut egui::Ui, rect: Rect) -> bool {
    use crate::milkdrop::pane::{Picture, UV};
    if !app.milkdrop_behind_lyrics() {
        return false;
    }
    let ctx = ui.ctx().clone();
    let pixels = rect.size() * ctx.pixels_per_point();
    let picture = app.milkdrop_picture(&ctx, [pixels.x, pixels.y]);
    let Picture::Frame(texture) = picture else {
        if picture == Picture::Waiting {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        } else {
            // No MilkDrop to be had: as if the art was never clicked.
            app.actions.push(Action::LeaveImmersive);
        }
        return false;
    };
    app.immersive_arrived();
    let dim = ctx.animate_value_with_time(
        egui::Id::unique("lyrics-backdrop-dim"),
        backdrop_dim(app.milkdrop_glow()),
        crate::motion::seconds(&ctx, 0.5),
    );
    let tint = Color32::from_gray((dim * 255.0).round() as u8);
    ui.painter()
        .with_clip_rect(rect)
        .image(texture, rect, UV, tint);
    if app.now_playing().is_some_and(|now| now.playing) {
        theme::visualiser_frame(&ctx, Some(app.milkdrop_pane_fps()));
    }
    true
}

/// MilkDrop alone, edge to edge and at full brightness, under the root of the
/// window so that the player bar comes and goes over it without resizing it.
/// Returns whether the controls show.
#[cfg(feature = "milkdrop")]
pub fn immersive(app: &mut App, ui: &mut egui::Ui) -> bool {
    use crate::milkdrop::pane::{Picture, UV};
    let ctx = ui.ctx().clone();
    let rect = ctx.viewport_rect();
    ui.painter().rect_filled(rect, 0.0, Color32::BLACK);
    let pixels = rect.size() * ctx.pixels_per_point();
    match app.milkdrop_picture(&ctx, [pixels.x, pixels.y]) {
        Picture::Frame(texture) => {
            ui.painter().image(texture, rect, UV, Color32::WHITE);
        }
        Picture::Waiting => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
        Picture::None => app.actions.push(Action::LeaveImmersive),
    }
    if app.now_playing().is_some_and(|now| now.playing) {
        theme::visualiser_frame(&ctx, Some(app.milkdrop_pane_fps()));
    }
    let moved = ctx.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
    let now = ctx.input(|input| input.time);
    let left = app.immersive_controls(moved, now);
    match left {
        Some(left) => ctx.request_repaint_after(std::time::Duration::from_secs_f64(left)),
        None => ctx.set_cursor_icon(egui::CursorIcon::None),
    }
    left.is_some()
}

/// Everything in immersive mode that is not a control: any click there brings
/// the view back.
#[cfg(feature = "milkdrop")]
pub fn immersive_click(app: &mut App, ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(Frame::new())
        .show(ui, |ui| {
            let rect = ui.max_rect();
            if ui
                .interact(rect, ui.scope_id().with("immersive"), Sense::click())
                .clicked()
            {
                app.actions.push(Action::LeaveImmersive);
            }
        });
}

/// The cover is the way into immersive mode, if there is MilkDrop to go to.
fn cover_opens_immersive(app: &mut App, ui: &egui::Ui, cover: Rect, art: bool) {
    #[cfg(feature = "milkdrop")]
    if art
        && ui
            .interact(cover, ui.scope_id().with("lyrics-cover"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    {
        app.actions.push(Action::EnterImmersive);
    }
    #[cfg(not(feature = "milkdrop"))]
    let _ = (app, ui, cover, art);
}

fn background(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    theme::apply_local(ui, &theme::Palette::dark());
    #[cfg(feature = "milkdrop")]
    if milkdrop_backdrop(app, ui, rect) {
        return;
    }
    if !gradient_backdrop(app, ui, rect) {
        art_backdrop(app, ui, rect);
    }
    // Yodie Land: the theme's twinkling stars over the colours, as behind
    // its other pages; MilkDrop above keeps the screen to itself.
    // While the DJ talks they gather into a circle round the cover.
    if super::yodie::active(app) {
        let gather = super::yodie::dj_gather(ui.ctx(), app.dj_talking());
        let pulse = if gather > 0.0 {
            super::yodie::voice_pulse(app, ui.ctx())
        } else {
            0.0
        };
        super::yodie::starfield(ui, rect, gather, pulse);
    }
}

/// The blurred cover behind the lyrics, for when its colours aren't known.
fn art_backdrop(app: &mut App, ui: &mut egui::Ui, rect: Rect) {
    let art = app
        .now_playing()
        .and_then(|now| preferred_backdrop_art(now.art_small, now.art_url));
    let painter = ui.painter().with_clip_rect(rect);
    let image = app
        .lyrics_backdrop
        .texture(ui.ctx(), app.backend.art(), art.as_deref())
        .map(|texture| (texture.id(), texture.resolution_vec2()));
    // Art that fills its picture is one layer the size of the window, already
    // as dark as it ends up. The art, a veil and a gradient were three, and
    // every frame draws them all again, whatever small thing moved.
    let (tint, veil) = backdrop_layers(image.map(|_| app.lyrics_backdrop.is_opaque()));
    if let (Some((texture, size)), Some(tint)) = (image, tint) {
        let uv = cover_uv(rect.size(), size);
        let tint = tint.map(Color32::from_gray);
        painter.add(shaded_image(texture, rect, uv, tint));
    }
    if let Some(veil) = veil {
        let [top, bottom] = veil.map(Color32::from_black_alpha);
        painter.add(widgets::vertical_gradient(rect, top, bottom));
    }
}

/// How much of its light the backdrop keeps at the top of the view and at
/// the bottom. It darkens downwards, so the words and the player bar read
/// over any cover.
const BACKDROP_LIGHT: [f32; 2] = [135.0 / 255.0, 135.0 / 255.0 * 160.0 / 255.0];

/// The tint of the blurred art before anything darkens it.
const BACKDROP_ART: u8 = 180;

/// What the backdrop paints, each as its shade at the top and at the bottom
/// of the view: the tint of the blurred art, and black over the whole view.
///
/// `art` is whether the art fills its whole picture, `None` while there is
/// no art. Art that does is tinted as dark as the black would make it and
/// needs no black: one layer the size of the window instead of two. A cover
/// with see-through parts shows the window through them, which only the
/// black darkens, so it keeps its own tint and the black over it. Without
/// art the black lies over the bare window.
fn backdrop_layers(art: Option<bool>) -> (Option<[u8; 2]>, Option<[u8; 2]>) {
    let black = BACKDROP_LIGHT.map(|light| (255.0 * (1.0 - light)).round() as u8);
    match art {
        Some(true) => {
            let tint = |light: f32| (f32::from(BACKDROP_ART) * light).round() as u8;
            (Some(BACKDROP_LIGHT.map(tint)), None)
        }
        Some(false) => (Some([BACKDROP_ART; 2]), Some(black)),
        None => (None, Some(black)),
    }
}

/// `texture` over `rect`, cut to `uv` and tinted from `top` down to `bottom`.
fn shaded_image(
    texture: egui::TextureId,
    rect: Rect,
    uv: Rect,
    [top, bottom]: [Color32; 2],
) -> egui::Shape {
    let mut mesh = egui::Mesh::with_texture(texture);
    for (pos, uv, color) in [
        (rect.left_top(), uv.left_top(), top),
        (rect.right_top(), uv.right_top(), top),
        (rect.right_bottom(), uv.right_bottom(), bottom),
        (rect.left_bottom(), uv.left_bottom(), bottom),
    ] {
        mesh.vertices.push(egui::epaint::Vertex { pos, uv, color });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    egui::Shape::mesh(mesh)
}

fn cover_uv(view: egui::Vec2, image: egui::Vec2) -> Rect {
    let ratio = (view.x / view.y.max(1.0)) / (image.x / image.y.max(1.0));
    let size = if ratio > 1.0 {
        vec2(1.0, 1.0 / ratio)
    } else {
        vec2(ratio, 1.0)
    };
    Rect::from_center_size(pos2(0.5, 0.5), size)
}

fn fullscreen_header(app: &mut App, ui: &mut egui::Ui) {
    let palette = theme::Palette::dark();
    ui.horizontal(|ui| {
        theme::text(
            ui,
            gettext(app.locale, "Lyrics"),
            theme::bold(18.0),
            palette.text,
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::icon_button(
                ui,
                Icon::Shrink,
                18.0,
                palette.text,
                palette.text,
                &gettext(app.locale, "Leave full screen (Esc)"),
            )
            .clicked()
            {
                app.actions.push(Action::SetLyricsFullscreen(false));
            }
            let loaded = matches!(&app.lyrics, Loadable::Loaded(Some(_)));
            if loaded
                && !app.lyrics_following
                && theme::pill_button(
                    ui,
                    &palette,
                    &pgettext(app.locale, "lyrics", "Follow"),
                    false,
                )
                .clicked()
            {
                app.actions.push(Action::FollowLyrics);
            }
        });
    });
}

fn track_heading(app: &mut App, ui: &mut egui::Ui) {
    if let Some(now) = app.now_playing() {
        ui.horizontal(|ui| {
            let size = 52.0;
            let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
            widgets::playing_cover(
                ui,
                &theme::Palette::dark(),
                app.backend.art(),
                "lyrics-heading",
                app.small_art(&now, size),
                rect,
                4.0,
            );
            let art = now.art_url.is_some() || now.art_small.is_some();
            cover_opens_immersive(app, ui, rect, art);
            ui.vertical(|ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&now.title)
                            .font(theme::semibold(22.0))
                            .color(Color32::WHITE),
                    )
                    .truncate(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&now.subtitle)
                            .font(theme::regular(13.0))
                            .color(Color32::from_gray(235)),
                    )
                    .truncate(),
                );
            });
        });
    }
}

fn fullscreen_contents(app: &mut App, ui: &mut egui::Ui) {
    let palette = theme::Palette::dark();
    let Some(now) = app.now_playing() else {
        widgets::empty_state(
            ui,
            &palette,
            Icon::Mic,
            &gettext(app.locale, "Nothing playing"),
            &gettext(app.locale, "Play a song to see its lyrics."),
        );
        return;
    };
    let lyrics = match &app.lyrics {
        Loadable::NotLoaded | Loadable::Loading => {
            widgets::loading_row(ui, &palette, app.locale);
            return;
        }
        Loadable::Failed(error) => {
            let message = gettext(
                app.locale,
                // Translators: Keep {error} unchanged. It is the original failure detail.
                "Couldn't fetch the lyrics: {error}",
            )
            .replace("{error}", error);
            ui.add_space(8.0);
            theme::text(ui, message, theme::regular(13.0), palette.text);
            ui.add_space(8.0);
            if theme::pill_button(ui, &palette, &gettext(app.locale, "Try again"), false).clicked()
            {
                app.actions.push(Action::RetryLyrics);
            }
            return;
        }
        Loadable::Loaded(None) => {
            widgets::empty_state(
                ui,
                &palette,
                Icon::Mic,
                &gettext(app.locale, "No lyrics"),
                &gettext(app.locale, "No lyrics found for this track."),
            );
            return;
        }
        Loadable::Loaded(Some(lyrics)) if lyrics.instrumental => {
            widgets::empty_state(
                ui,
                &palette,
                Icon::Music,
                &gettext(app.locale, "Instrumental"),
                &gettext(app.locale, "No timed lyrics for this track."),
            );
            return;
        }
        Loadable::Loaded(Some(lyrics)) => lyrics.clone(),
    };

    let active = lyrics.active_line(now.position_ms);
    // A Follow click resets the remembered line after drawing. Other frames
    // record the shown line before any line-click action restores following.
    if !app
        .actions
        .iter()
        .any(|action| matches!(action, Action::FollowLyrics))
    {
        app.actions.push(Action::LyricsLineShown(active));
    }
    let viewport = ui.available_rect_before_wrap();
    let manual_scroll = ui.rect_contains_pointer(viewport)
        && ui.input(|input| {
            input.smooth_scroll_delta.y != 0.0
                || (input.pointer.primary_down() && input.pointer.delta().y != 0.0)
        });
    let following = app.lyrics_following && !manual_scroll;
    keep_filling(app, ui, &lyrics, active, &now);
    let follow = following && app.lyrics_line_shown != Some(active);
    let animation = crate::motion::scroll(ui.ctx(), 0.45);
    let size = (ui.available_width() * 0.046).clamp(28.0, 42.0);
    // Yodie Land: the sung line takes the song's colour.
    let sung_colour = super::yodie::song_colour(app, ui.ctx());
    // The line being sung takes the theme's accent, though the view is
    // always dark, and grows; each line wraps
    // for its full size all along, so growing can't rewrap its words.
    // A line takes 300 ms to light up or fade.
    // A moving picture asks more of the quiet lines than a still one.
    let quiet = palette
        .text
        .gamma_multiply(if app.milkdrop_behind_lyrics() {
            0.62
        } else {
            0.42
        });
    ui.spacing_mut().scroll.fade.strength = 0.0;
    egui::ScrollArea::vertical()
        .id_salt(("fullscreen-lyrics-scroll", &now.uri))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Before the first line there is nothing to highlight, so the
            // panel sits at the top rather than wherever it was left.
            if follow && lyrics.synced && active.is_none() {
                let top = ui.cursor().min;
                ui.scroll_to_rect_animation(
                    egui::Rect::from_min_size(top, egui::vec2(1.0, 1.0)),
                    Some(Align::Min),
                    animation,
                );
            }
            // Room for the first line to sit where a sung line sits.
            let padding = if lyrics.synced {
                (viewport.height() * SUNG_LINE_AT - size).max(12.0)
            } else {
                12.0
            };
            ui.add_space(padding);
            // Where the line being sung and the last line end, for the room
            // the last line needs below it.
            let mut sung_center = None;
            let mut sung_height = 0.0;
            let mut last_bottom = 0.0;
            for (index, line) in lyrics.lines.iter().enumerate() {
                let is_active = active == Some(index);
                let lit = ui.ctx().animate_bool_with_time(
                    egui::Id::unique("lyric-line").with(("fullscreen", &now.uri, index)),
                    is_active,
                    crate::motion::seconds(ui.ctx(), 0.3),
                );
                let color = if lyrics.synced {
                    blend(quiet, sung_colour, lit)
                } else {
                    palette.text
                };
                let grown = if lyrics.synced {
                    1.0 + (SUNG_LINE_GROWTH - 1.0) * lit
                } else {
                    1.0
                };
                // On its way between quiet and sung, a line is the nearer
                // size's letters scaled, never a size of its own.
                let (drawn, scale) = drawn_from(grown);
                let wrap = ui.available_width() / SUNG_LINE_GROWTH * drawn;
                let font = theme::bold(size * drawn);
                // A timed line with no words is the band playing on.
                let text = if line.text.is_empty() && lyrics.synced {
                    "\u{266a}"
                } else {
                    line.text.as_str()
                };
                // Untimed words have nowhere to jump to, but a click on them
                // is still on a line, so it must not reach the backdrop.
                let sense = Sense::click();
                // Yodie Land: the sung line fills in with the accent as it
                // is sung, the words still to come bright but not yet lit.
                let fill = word_fill(app, &lyrics, index, now.position_ms, lit, text);
                // Yodie Land: room behind the sung line for its halo.
                let halo = (lyrics.synced && has_halo(text, lit))
                    .then(|| (ui.painter().add(egui::Shape::Noop), font.clone()));
                let galley = if let Some(sung) = fill {
                    let unsung = blend(quiet, palette.text, lit);
                    ui.painter()
                        .layout_job(filled_job(text, font, unsung, color, sung, wrap))
                } else {
                    crate::bidi::layout(ui.painter(), text, font, color, wrap, usize::MAX, None)
                };
                let galley = scaled(galley, scale);
                let center = ui.cursor().top() + galley.size().y * 0.5;
                let edge = ((center - viewport.top()).min(viewport.bottom() - center)
                    / (size * 2.0))
                    .clamp(0.0, 1.0);
                let response = ui
                    .scope(|ui| {
                        ui.multiply_opacity(edge * edge * (3.0 - 2.0 * edge));
                        ui.add(egui::Label::new(galley).sense(sense))
                    })
                    .inner;
                let rect = response.rect;
                if let Some((slot, font)) = halo {
                    // Fades at the edges as the letters do.
                    let faded = edge * edge * (3.0 - 2.0 * edge);
                    let glow = sung_colour.gamma_multiply(HALO_ALPHA * lit * faded);
                    let galley = ui.painter().layout_job(halo_job(text, font, glow, fill, wrap));
                    let reach = size * drawn * scale * HALO_REACH;
                    paint_halo(ui.painter(), slot, rect.min, scaled(galley, scale), reach);
                }
                if is_active {
                    sung_center = Some(rect.center().y);
                    sung_height = rect.height();
                }
                last_bottom = rect.bottom();
                if lyrics.synced
                    && response.clicked()
                    && let Some(at_ms) = line.at_ms
                {
                    app.actions.push(Action::Seek(at_ms));
                    app.actions.push(Action::FollowLyrics);
                }
                if is_active && follow {
                    show_sung_line(ui, rect, Some(animation));
                }
                ui.add_space(FULLSCREEN_LINE_GAP);
            }
            // Words without timing can only be followed by the clock: sit
            // at the part of the text the song is probably at.
            if following && !lyrics.synced && now.duration_ms > 0 {
                let fraction =
                    (f64::from(now.position_ms) / f64::from(now.duration_ms)).clamp(0.0, 1.0);
                let content = ui.min_rect();
                let y = content.top() + content.height() * fraction as f32;
                ui.scroll_to_rect_animation(
                    egui::Rect::from_min_max(
                        egui::pos2(content.left(), y),
                        egui::pos2(content.right(), y + 1.0),
                    ),
                    Some(Align::Center),
                    animation,
                );
            }
            // Room for the last line to rise to where a sung line sits, only
            // as far as the line being sung still has to rise.
            ui.add_space(end_room(
                viewport.height(),
                lyrics.synced,
                sung_height,
                content_below_sung_line(sung_center, last_bottom, FULLSCREEN_LINE_GAP),
            ));
        });
    // Scrolling by hand means the reader wants to look elsewhere; the
    // Follow button in the header picks the song back up.
    if manual_scroll && app.lyrics_following {
        app.actions.push(Action::PauseLyricsFollow);
    }
    if now.playing
        && lyrics.synced
        && let Some(next) = lyrics
            .lines
            .iter()
            .filter_map(|line| line.at_ms)
            .find(|at| *at > now.position_ms)
    {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(u64::from(
                next - now.position_ms,
            )));
    }
}

#[cfg(test)]
mod tests {
    use super::{flip_at, fullscreen_content_width, preferred_backdrop_art};

    #[test]
    fn the_cover_turns_over_halfway_and_the_words_follow() {
        assert_eq!(flip_at(0.0), (1.0, false, 1.0));
        let (width, arrived, words) = flip_at(0.5);
        assert!(width < 1e-6 && arrived && words < 1e-6);
        let (width, arrived, _) = flip_at(0.25);
        assert!(width > 0.5 && width < 0.8 && !arrived);
        let (width, arrived, words) = flip_at(1.0);
        assert!((width - 1.0).abs() < 1e-6 && arrived && (words - 1.0).abs() < 1e-6);
    }

    /// The room past the last line is only what the centre of the line being
    /// sung still needs to reach its place: none when the lines below already
    /// fill the view, and more as they run out.
    #[test]
    fn room_after_the_sung_line_is_only_what_it_still_needs() {
        let h = 1000.0;
        assert_eq!(super::room_after_sung_line(h, 100.0, None), 0.0);
        assert_eq!(super::room_after_sung_line(h, 100.0, Some(5000.0)), 0.0);
        // From a centre 400 to a last bottom 900, plus the 27 gap, the
        // room left under a 100-tall row is 273.
        let below = super::content_below_sung_line(Some(400.0), 900.0, 27.0);
        assert_eq!(below, Some(527.0));
        assert_eq!(super::room_after_sung_line(h, 100.0, below), 273.0);
    }

    /// A row too tall for the follow position to let it rise is clamped to
    /// the top, so its room is measured from there rather than 20% down.
    #[test]
    fn a_tall_sung_row_does_not_need_room_above_its_clamped_follow() {
        let h = 1000.0;
        // A 600-tall final row: above clamps to zero, so only the 300 below
        // its centre and the 27 gap need room.
        let below = super::content_below_sung_line(Some(300.0), 600.0, 27.0);
        assert_eq!(super::above_sung_line(h, 600.0), 0.0);
        assert_eq!(below, Some(327.0));
        assert_eq!(super::room_after_sung_line(h, 600.0, below), 373.0);
        // A short row still rises to SUNG_LINE_AT.
        assert_eq!(super::above_sung_line(h, 100.0), 150.0);
    }

    /// Words without timing have no sung line to raise, so both views keep a
    /// small floor at the end instead of 80% of the view.
    #[test]
    fn untimed_lyrics_leave_only_the_small_end_floor() {
        let h = 1000.0;
        assert_eq!(super::end_room(h, false, 0.0, None), 60.0);
        assert_eq!(super::end_room(h, false, 0.0, Some(900.0)), 60.0);
        assert_ne!(
            super::end_room(h, false, 0.0, None),
            h * (1.0 - super::SUNG_LINE_AT)
        );
        // The timed path still returns what the sung line needs.
        assert_eq!(super::end_room(h, true, 100.0, Some(527.0)), 273.0);
    }

    /// A line growing into the sung line is laid out at one of two sizes all
    /// the way, and scaled to the rest, so the font atlas is asked for two
    /// sizes however long the songs go on.
    #[test]
    fn a_growing_line_is_drawn_from_the_quiet_or_the_sung_letters() {
        let sung = super::SUNG_LINE_GROWTH;
        for step in 0..=300 {
            let grown = 1.0 + (sung - 1.0) * step as f32 / 300.0;
            let (drawn, scale) = super::drawn_from(grown);
            assert!(drawn == 1.0 || drawn == sung, "step {step}");
            assert!((drawn * scale - grown).abs() < 1e-6, "step {step}");
        }
        // At rest a line is its letters as they were drawn.
        assert_eq!(super::drawn_from(1.0), (1.0, 1.0));
        assert_eq!(super::drawn_from(sung), (sung, 1.0));
    }

    /// A lyric line laid out at `size` points.
    fn line(ui: &egui::Ui, size: f32) -> std::sync::Arc<egui::Galley> {
        line_of(ui, "Words of a song", size)
    }

    /// `text` as a lyric line laid out at `size` points.
    fn line_of(ui: &egui::Ui, text: &str, size: f32) -> std::sync::Arc<egui::Galley> {
        crate::bidi::layout(
            ui.painter(),
            text,
            crate::theme::bold(size),
            egui::Color32::WHITE,
            f32::INFINITY,
            usize::MAX,
            None,
        )
    }

    /// What the font atlas holds after a pass that draws `pass`.
    fn atlas_after(ctx: &egui::Context, pass: impl Fn(&egui::Ui)) -> egui::ColorImage {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| pass(ui));
        output.textures_delta.clear();
        ctx.fonts(|fonts| fonts.image())
    }

    /// A scaled line takes the room of its size and is made of the letters
    /// already in the font atlas, where a line laid out at a size of its own
    /// adds its letters to it.
    #[test]
    fn a_scaled_line_adds_no_letters_to_the_font_atlas() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        // Fonts set on a context take effect from its next pass.
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let before = atlas_after(&ctx, |ui| {
            let _galley = line(ui, 30.0);
        });
        let after = atlas_after(&ctx, |ui| {
            let size = line(ui, 30.0).size();
            for step in 1..=20 {
                let scale = 1.0 + 0.15 * step as f32 / 20.0;
                let grown = super::scaled(line(ui, 30.0), scale).size();
                assert!((grown.x - size.x * scale).abs() < 0.01, "step {step}");
                assert!((grown.y - size.y * scale).abs() < 0.01, "step {step}");
            }
        });
        assert!(before == after, "a scaled line added letters");
        let resized = atlas_after(&ctx, |ui| {
            let _galley = line(ui, 31.5);
        });
        assert!(after != resized, "a size of its own adds its letters");
    }

    /// Whether every letter `galley` draws has its middle inside the span
    /// its glyph says it takes.
    fn letters_in_place(galley: &egui::Galley) -> bool {
        galley.rows.iter().all(|placed| {
            let row = &placed.row;
            row.glyphs.iter().all(|glyph| {
                if glyph.uv_rect.is_nothing() {
                    return true;
                }
                let first = glyph.first_vertex as usize;
                let quad = &row.visuals.mesh.vertices[first..first + 4];
                let middle = quad.iter().map(|vertex| vertex.pos.x).sum::<f32>() / 4.0;
                (glyph.pos.x..=glyph.max_x()).contains(&middle)
            })
        })
    }

    /// A scaled line's glyphs say where its letters now are. An emoji's
    /// picture is painted from its glyph, so on a growing line it would
    /// otherwise stay where the emoji was laid out, off its place by more
    /// the further along the line it is.
    #[test]
    fn a_scaled_line_keeps_each_glyph_under_its_letter() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        // Fonts set on a context take effect from its next pass.
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let text = "Words of a song that goes on \u{1F600} and on";
            let laid_out = line_of(ui, text, 30.0);
            assert!(letters_in_place(&laid_out), "as laid out");
            for scale in [0.935, 1.05, 1.075] {
                let scaled = super::scaled(laid_out.clone(), scale);
                assert!(letters_in_place(&scaled), "scaled by {scale}");
            }
        });
        output.textures_delta.clear();
    }

    /// The backdrop is one layer as dark as the three it was: the art at 180
    /// of 255, under black at 120, under a gradient to black that reached 95
    /// at the bottom. Without art the same black lies over the bare window.
    #[test]
    fn the_backdrop_is_one_layer_as_dark_as_the_three_it_was() {
        let veiled = 1.0 - 120.0 / 255.0;
        let shaded = veiled * (1.0 - 95.0 / 255.0);
        let (tint, veil) = super::backdrop_layers(Some(true));
        let art = |light: f32| (180.0 * light).round() as u8;
        assert_eq!(tint, Some([art(veiled), art(shaded)]));
        assert_eq!(tint, Some([95, 60]));
        assert_eq!(veil, None, "art that fills its picture needs no black");
        assert_eq!(super::backdrop_layers(None), (None, Some([120, 170])));
    }

    /// A cover with see-through parts shows the window through them, and
    /// only black over the whole view darkens that. So it is the art at 180
    /// under the two blacks as one, which leaves the art as dark as before.
    #[test]
    fn a_see_through_cover_keeps_the_black_over_it() {
        let (tint, veil) = super::backdrop_layers(Some(false));
        assert_eq!(tint, Some([180, 180]));
        assert_eq!(veil, Some([120, 170]));
        let under = |veil: u8| (180.0 * (1.0 - f32::from(veil) / 255.0)).round() as u8;
        let (whole, _) = super::backdrop_layers(Some(true));
        assert_eq!(whole, Some([under(120), under(170)]));
    }

    #[test]
    fn fullscreen_backdrop_prefers_small_art_with_large_art_as_fallback() {
        let small = "small".to_string();
        let large = "large".to_string();
        assert_eq!(
            preferred_backdrop_art(Some(small.clone()), Some(large.clone())),
            Some(small)
        );
        assert_eq!(
            preferred_backdrop_art(None, Some(large.clone())),
            Some(large)
        );
        assert_eq!(preferred_backdrop_art(None, None), None);
    }

    #[test]
    fn fullscreen_content_width_never_inverts_a_narrow_viewport() {
        for viewport_width in [0.0, 24.0, 47.0, 48.0, 64.0, 760.0, 2_000.0] {
            let width = fullscreen_content_width(viewport_width);
            assert!(width >= 0.0);
            assert!(width <= (viewport_width - 48.0).max(0.0));
        }
        assert_eq!(fullscreen_content_width(47.0), 0.0);
        assert_eq!(fullscreen_content_width(2_000.0), 960.0);
    }

    /// A white picture ends up as dark as the dimmed art, and full white
    /// words on it above WCAG's 7:1.
    #[test]
    fn white_is_dimmed_until_the_words_read_on_it() {
        let dim = super::backdrop_dim(1.0);
        let linear = |value: f32| ((value + 0.055) / 1.055).powf(2.4);
        let contrast = 1.05 / (linear(dim) + 0.05);
        assert!(contrast >= 7.0, "{contrast}");
    }

    #[test]
    fn a_dark_picture_is_dimmed_less_but_never_left_alone() {
        assert!(super::backdrop_dim(0.1) > super::backdrop_dim(1.0));
        assert!(super::backdrop_dim(0.0) <= 0.32);
    }
}
