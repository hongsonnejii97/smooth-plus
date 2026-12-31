//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::Phase;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, Bar, Count, Detail, DiskShows, Gauge, GpuShows, HomeIdle, HomeMode, Indicator, Island, Rate, WidgetAction};
use smooth_core::date::{countdown, minutes, span, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{plural, tr};
use smooth_core::{rect, Rect};

#[cfg(test)]
pub const PILL_H: f32 = 46.0;
#[cfg(test)]
pub const SLOT: f32 = 42.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);
pub const MEDIA_DRAG: &str = "media-widget";

/// Lays things out from left to right. Without a painter it only measures.
pub(super) struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    pub(super) sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
    pub(super) vertical: bool,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    pub(super) fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = if self.vertical { rect(0.0, self.x, self.h, w) } else { rect(self.x, 0.0, w, self.h) };
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    pub(super) fn gap(&mut self, w: f32) {
        self.x += w;
    }
    pub(super) fn mark(&self) -> (usize, usize) {
        self.ui.as_ref().map_or((0, 0), |ui| (ui.out.spots.len(), ui.out.sprites.len()))
    }
    /// Status and native tray cells are painted as independent sprites. Move their hit areas
    /// and pictures together, while retaining stable spot IDs and the measured row width.
    pub(super) fn reorder_since(&mut self, (spots, sprites): (usize, usize), order: &[String]) {
        let Some(ui) = self.ui.as_mut().filter(|_| !order.is_empty()) else { return };
        let cells: Vec<_> = ui.out.spots.iter().skip(spots).enumerate().map(|(n, spot)| (spots + n, spot.r, smooth_core::tray::dock_rank(order, spot.drag.as_deref()))).collect();
        let mut sorted = cells.clone();
        sorted.sort_by_key(|(_, _, rank)| *rank);
        if self.vertical {
            let Some(mut y) = cells.iter().map(|(_, r, _)| r.y).min_by(f32::total_cmp) else { return };
            let mut shifts = vec![];
            for (index, r, _) in sorted {
                let dy = y - r.y;
                ui.out.spots[index].r.y = y;
                shifts.push((r, dy));
                y += r.h;
            }
            for sprite in ui.out.sprites.iter_mut().skip(sprites) {
                if let Some((_, dy)) = shifts.iter().find(|(r, _)| (r.y..r.bottom()).contains(&sprite.r.cy())) {
                    sprite.r.y += dy;
                }
            }
            return;
        }
        let Some(mut x) = cells.iter().map(|(_, r, _)| r.x).min_by(f32::total_cmp) else { return };
        let mut shifts = vec![];
        for (index, r, _) in sorted {
            let dx = x - r.x;
            ui.out.spots[index].r.x = x;
            shifts.push((r, dx));
            x += r.w;
        }
        for sprite in ui.out.sprites.iter_mut().skip(sprites) {
            if let Some((_, dx)) = shifts.iter().find(|(r, _)| (r.x..r.right()).contains(&sprite.r.cx())) {
                sprite.r.x += dx;
            }
        }
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let h = if i == Island::Pill { pill_height(st) } else { st.cfg.bar.height() };
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h, vertical: st.edge(ctx.monitor).vertical() };
    island(&mut f, st, ctx, i);
    (f.x.ceil(), h)
}
pub fn pill_height(st: &State) -> f32 {
    match st.pill() {
        Pill::Toast => st.cfg.bar.home_height().max(62.0),
        _ => st.cfg.bar.home_height(),
    }
}
pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c) = (ui.st, ui.ctx, ui.c);
    let vertical = st.edge(ctx.monitor).vertical();
    let h = if vertical { ui.p.area().w } else { ui.p.area().h };
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h.min(a.w) / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(Menu::Tile(i)));
        s.detail = detail(st, i);
        s.take = match st.pill() {
            Pill::Shot if i == Island::Pill => st.shot.map(|s| s.id),
            Pill::Toast if i == Island::Pill => offered(st),
            _ => None,
        };
        // Without words on it, it says them when pointed at.
        s.tip = (i == Island::Ai && st.cfg.ai.detail == Detail::Rings).then(|| s.detail.clone());
        if i == Island::Pill && a.w < size(st, sh, ctx, i).0 && (st.pill() != Pill::Toast || a.w < 160.0) {
            let label = match st.pill() {
                Pill::Idle => idle_text(st),
                Pill::Volume => percent(st.sound.volume),
                Pill::Timer => st.timer.as_ref().map(|t| countdown(t.left().as_secs_f32().ceil() as i64)).unwrap_or(whole.0),
                _ => whole.0,
            };
            s.tip = Some(label.clone());
            if a.w < 80.0 {
                ui.p.circle(a.cx(), a.cy(), 4.0, c.accent);
            } else {
                ui.center(&label, a.inset(12.0, 0.0), 13.0, 600, c.text);
            }
            return;
        }
    }
    let mut x = 0.0;
    if !i.fixed() && !i.system() && (st.cfg.bar.geometry.min_width.contains_key(&i) || st.cfg.bar.geometry.max_width.contains_key(&i) || st.cfg.bar.geometry.priority.contains_key(&i)) {
        let room = ui.p.area();
        let natural = size(st, sh, ctx, i).0;
        let room_len = if vertical { room.h } else { room.w };
        if natural > room_len + 0.5 {
            let glyph = match i {
                Island::Network => g::NETWORK,
                Island::Gpu => g::SPEED,
                Island::Memory => g::MEMORY,
                Island::Cpu => g::CPU,
                Island::Ai => g::BOLT,
                Island::Disk => g::DISK,
                Island::ScreenTime => g::TIMER,
                Island::Github => g::CODE,
                _ => g::PICTURE,
            };
            ui.p.icon(glyph, room, 16.0, c.accent);
            if let Some(s) = ui.out.spots.last_mut() {
                s.tip = Some(format!("{}  {}", s.label, s.detail));
            }
            return;
        }
        x = (room_len - natural) / 2.0;
    }
    island(&mut Flow { ui: Some(ui), sh, c, x, h, vertical }, st, ctx, i);
}

/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Gpu => st.stats.gpus.iter().find(|g| g.name == st.cfg.bar.widgets.graphics_card).or_else(|| st.stats.gpus.first()).map_or_else(
            || tr("GPU").to_string(),
            |g| match st.cfg.bar.widgets.gpu {
                GpuShows::Load => format!("{} {}", percent(g.load), tr("GPU")),
                GpuShows::Memory => format!("{} / {}", bytes(g.used), bytes(g.total)),
                GpuShows::Temperature => g.celsius.map_or_else(|| format!("{} {}", percent(g.load), tr("GPU")), |t| format!("{t:.0}°C")),
            },
        ),
        Island::Disk => st.disk().map_or_else(
            || tr("Drive unavailable").into(),
            |d| match st.cfg.bar.disk {
                DiskShows::Free => format!("{}: {} {}", d.letter, bytes(d.free), tr("free")),
                DiskShows::Used => format!("{}: {} {}", d.letter, bytes(d.total.saturating_sub(d.free)), tr("used")),
                DiskShows::Activity => format!("{}: {} {}", d.letter, percent(d.busy), tr("active")),
            },
        ),
        Island::Network => {
            let (down, up) = st.network_rate();
            let u = st.cfg.bar.widgets.rate;
            format!("{} {}, {} {}", tr("Download"), rate(down, u), tr("Upload"), rate(up, u))
        }
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(p, w)| format!("{} {}", p.name, percent(st.cfg.ai.shown(w.used / 100.0)))).collect();
            let what = if st.cfg.ai.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
            what + &all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        _ => String::new(),
    }
}

/// The downloaded file the pill tells about, in the list of what was copied.
fn offered(st: &State) -> Option<u64> {
    let To::File(p) = &st.toast.as_ref()?.to else { return None };
    st.stash.items.iter().find(|i| matches!(&i.kind, smooth_core::stash::StashKind::Files(f) if f[..] == [p.clone()])).map(|i| i.id)
}
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| {
        let action = match st.cfg.bar.widgets.actions.get(&i).copied().unwrap_or_default() {
            WidgetAction::Panel => Act::Toggle(What::Widget(i)),
            WidgetAction::Settings => Act::Design(crate::editor::Command::Widget(i)),
            WidgetAction::TaskManager => Act::Url("taskmgr.exe".into()),
        };
        Some((tr(s).to_string(), action))
    };
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.app, t.note.title, t.note.body),
                    match &t.to {
                        To::Sender | To::Timer(_) => Act::NoteOpen(t.note.id),
                        To::Thread(id) => Act::Agent(id.clone()),
                        To::File(p) if smooth_core::downloads::starts_something(p) => Act::Reveal(p.clone()),
                        To::File(p) => Act::Url(p.clone()),
                        To::Update => Act::Open(What::Update),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Hint => (st.hint.as_ref().map(|h| format!("{} {}", h.what, h.how).trim().to_string())?, Act::Toggle(What::Home)),
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(What::Home)),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Media => w("Music"),
        Island::Timer => w("Timer"),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Gpu => w("GPU"),
        Island::Resources => w("Resources"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::Status | Island::Apps | Island::Tray => None,
    }
}

/// The AI accounts on the bar, each with the limit that stands for it.
pub(crate) fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

pub fn percent(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}/s", bytes(v as u64))
}

fn rate(bytes: f64, unit: Rate) -> String {
    match unit {
        Rate::Auto => speed(bytes),
        Rate::Kilobytes => format!("{:.0} KB/s", bytes / 1024.0),
        Rate::Megabits => format!("{:.2} Mbps", bytes / 125_000.0),
    }
}

fn traffic(f: &mut Flow, st: &State) {
    let w = &st.cfg.bar.widgets;
    let (down, up) = st.network_rate();
    let c = f.c;
    let lines = [("↓", rate(down, w.rate), Color::parse(&w.down).unwrap_or(c.accent)), ("↑", rate(up, w.rate), Color::parse(&w.up).unwrap_or(c.accent))];
    let width = if w.fixed_width { f.sh.measure("8888.88 Mbps", 12.5, 400, None).0.ceil() + 2.0 } else { 0.0 };
    if w.stacked {
        let width = lines.iter().map(|(_, s, _)| f.sh.measure(s, 11.5, 400, None).0.ceil() + 2.0).fold(width, f32::max);
        f.add(width + 14.0, |ui, r| {
            for (idx, (arrow, s, color)) in lines.iter().enumerate() {
                let y = r.cy() - 15.0 + idx as f32 * 15.0;
                ui.text(arrow, rect(r.x, y, 14.0, 15.0), 12.0, 600, *color);
                ui.text(s, rect(r.x + 14.0, y, width, 15.0), 11.5, 400, c.text);
            }
        });
    } else {
        for (arrow, s, col) in lines {
            if arrow == "↑" {
                f.gap(8.0);
            }
            f.text(arrow, 13.0, 600, col);
            f.gap(4.0);
            if w.fixed_width {
                f.add(width, |ui, r| ui.text(&s, r, 12.5, 400, c.text));
            } else {
                f.sized(&s, "88.8 MB/s", 12.5, 400, c.text);
            }
        }
    }
}

fn gauge(f: &mut Flow, v: f32, glyph: char, color: Color) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, color, c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

fn gpu(f: &mut Flow, st: &State) {
    let c = f.c;
    let Some(g) = st.stats.gpus.iter().find(|g| g.name == st.cfg.bar.widgets.graphics_card).or_else(|| st.stats.gpus.first()) else {
        f.icon(g::SPEED, 15.0, c.dim);
        f.sized(tr("GPU"), "GPU", 12.5, 500, c.dim);
        return;
    };
    let load = match st.cfg.bar.widgets.gpu {
        GpuShows::Load => format!("{}%", (g.load * 100.0).round() as u32),
        GpuShows::Memory => format!("{}%", (g.used as f64 * 100.0 / g.total.max(1) as f64).round() as u32),
        GpuShows::Temperature => g.celsius.map_or_else(|| format!("{}%", (g.load * 100.0).round() as u32), |t| format!("{t:.0}°C")),
    };
    gauge(f, g.load, g::SPEED, c.accent);
    f.gap(7.0);
    f.sized(&load, "100%", 13.0, 600, c.text);
}

fn usage(f: &mut Flow, st: &State, cpu: bool) {
    let c = f.c;
    let w = &st.cfg.bar.widgets;
    let s = &st.stats;
    let (mode, icon, v, hot, history) = if cpu { (w.cpu, g::CPU, s.cpu, st.cpu_hot, &st.cpu) } else { (w.memory, g::MEMORY, s.mem_used as f32 / s.mem_total.max(1) as f32, st.ram_hot, &st.ram) };
    let color = if hot {
        if v > 0.92 {
            c.bad
        } else {
            c.warn
        }
    } else {
        c.accent
    };
    let auto = mode == Gauge::Auto;
    if mode == Gauge::Ring || mode == Gauge::Combined || auto && !cpu {
        gauge(f, v, icon, color);
    } else {
        f.icon(icon, 15.0, c.dim);
    }
    f.gap(7.0);
    if mode != Gauge::Chart {
        f.sized(&percent(v), "88%", 13.0, 600, if hot { color } else { c.text });
    }
    if mode == Gauge::Chart || mode == Gauge::Combined || auto && cpu && !st.cfg.bar.compact_widgets {
        if mode != Gauge::Chart {
            f.gap(8.0);
        }
        f.add(52.0, |ui, r| {
            let mut data = [0.0; 30];
            for (slot, &value) in data.iter_mut().rev().zip(history.iter().rev()) {
                *slot = value;
            }
            ui.p.chart(rect(r.x, r.cy() - 10.0, r.w, 20.0), &data, 1.6, color, true);
        });
    } else if auto && !cpu && !st.cfg.bar.compact_widgets {
        f.gap(6.0);
        f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
    }
}

/// Width of the compact music player contents (without the gaps around its island).
pub fn media_content_width(st: &State, sh: &Shared, ctx: Ctx) -> f32 {
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h: st.cfg.bar.height(), vertical: false };
    let _ = ctx;
    player(&mut f, st);
    f.x.ceil()
}

fn player(f: &mut Flow, st: &State) {
    let w = &st.cfg.bar.widgets;
    let Some(t) = &st.track else {
        return;
    };
    let c = f.c;
    if w.cover {
        f.add(27.0, |ui, r| {
            let r = r.center(26.0, 26.0);
            if let Some((_, image, _)) = &st.cover {
                ui.p.image(image, r, 7.0, 1.0);
            } else {
                ui.picture(&IconRef::App(t.app.clone()), r);
            }
        });
        f.gap(7.0);
    }
    f.add(128.0, |ui, r| {
        let progress = w.progress && t.duration > 0.0;
        ui.text(&t.title, r.offset(0.0, if progress { -3.0 } else { 0.0 }), 12.0, 600, c.text);
        if progress {
            let y = r.cy() + 9.0;
            ui.p.fill(rect(r.x, y, r.w, 2.5), 1.25, c.track);
            ui.p.fill(rect(r.x, y, r.w * (t.now() / t.duration) as f32, 2.5), 1.25, c.accent);
        }
    });
    if w.remaining && t.duration > 0.0 {
        f.gap(6.0);
        f.sized(&countdown((t.duration - t.now()).ceil() as i64), "88:88", 12.0, 500, c.dim);
    }
    if w.transport {
        f.gap(4.0);
        f.add(28.0, |ui, r| {
            let (icon, label) = if t.playing { (g::PAUSE, tr("Pause")) } else { (g::PLAY, tr("Play")) };
            ui.icon_button(r.center(28.0, 28.0), icon, label, Act::Media(smooth_platform::media::Cmd::Toggle));
        });
    }
}

fn timer_tile(f: &mut Flow, st: &State) {
    let c = f.c;
    let Some(t) = &st.timer else {
        f.icon(g::TIMER, 15.0, c.accent);
        f.gap(6.0);
        f.text(tr("Timer"), 13.0, 500, c.text);
        return;
    };
    let left = t.left().as_secs_f32();
    gauge(f, left / t.total.max(1) as f32, g::TIMER, c.accent);
    f.gap(6.0);
    f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 13.5, 600, c.text);
    f.gap(4.0);
    f.add(28.0, |ui, r| {
        let (icon, label) = if t.paused.is_none() { (g::PAUSE, tr("Pause")) } else { (g::PLAY, tr("Resume")) };
        ui.icon_button(r.center(28.0, 28.0), icon, label, Act::TimerPause);
    });
}

fn storage(f: &mut Flow, st: &State) {
    let c = f.c;
    let w = &st.cfg.bar.widgets;
    let Some(d) = st.disk() else {
        f.icon(g::DISK, 15.0, c.dim);
        f.gap(6.0);
        f.text("—", 13.0, 600, c.text);
        return;
    };
    let used = d.total.saturating_sub(d.free);
    let fraction = used as f32 / d.total.max(1) as f32;
    let low = w.low_space > 0 && if w.space_gb { d.free <= (w.low_space as u64) << 30 } else { d.free as f64 * 100.0 <= d.total as f64 * w.low_space as f64 };
    let (v, amount, label) = match st.cfg.bar.disk {
        DiskShows::Free => (fraction, bytes(d.free), tr("free")),
        DiskShows::Used => (fraction, bytes(used), tr("used")),
        DiskShows::Activity => (d.busy, percent(d.busy), ""),
    };
    gauge(
        f,
        v,
        g::DISK,
        if low {
            c.bad
        } else if st.cfg.bar.disk == DiskShows::Activity {
            load_color(&c, v)
        } else {
            c.accent
        },
    );
    f.gap(7.0);
    if w.drive_letter {
        f.text(&format!("{}:", d.letter), 12.5, 600, c.dim);
        f.gap(5.0);
    }
    f.sized(&amount, "88%", 13.0, 600, if low { c.bad } else { c.text });
    if !label.is_empty() && !st.cfg.bar.compact_widgets {
        f.gap(5.0);
        f.text(label, 12.5, 400, c.dim);
    }
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    if st.sound.muted {
        g::MUTE
    } else {
        loud(st.sound.volume)
    }
}
pub fn loud(v: f32) -> char {
    match (v * 100.0) as u32 {
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Tray => return super::tray::bar(f, st, ctx),
        Island::Status => return super::system_tray::bar(f, st, ctx),
        _ => {}
    }
    if f.vertical {
        let glyph = match i {
            Island::Memory => g::MEMORY,
            Island::Cpu => g::CPU,
            Island::Disk => g::DISK,
            Island::Network => g::NETWORK,
            Island::Gpu => g::SPEED,
            Island::Media => g::HEADPHONES,
            Island::Timer => g::TIMER,
            Island::Ai => g::BOLT,
            Island::Github => g::CODE,
            Island::ScreenTime => g::TIMER,
            _ => g::PICTURE,
        };
        f.add(f.h, |ui, r| {
            ui.p.icon(glyph, r, 16.0, c.dim);
        });
        return;
    }
    f.gap(10.0);
    match i {
        Island::Memory | Island::Cpu => usage(f, st, i == Island::Cpu),
        Island::Gpu => gpu(f, st),
        Island::Media => player(f, st),
        Island::Timer => timer_tile(f, st),
        Island::Disk => storage(f, st),
        Island::Network => traffic(f, st),
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            if cfg.detail == Detail::Rings && on_bar(st).next().is_some() {
                // One small thing, quiet until a limit is nearly used up. The rest is a click away.
                f.x = (f.h - 24.0) / 2.0;
                f.add(24.0, |ui, r| {
                    for (i, (_, w)) in on_bar(st).take(3).enumerate() {
                        let v = w.used / 100.0;
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
                    }
                });
                f.x += (f.h - 24.0) / 2.0;
                return;
            }
            for (p, w) in on_bar(st) {
                let v = w.used / 100.0;
                let shown = cfg.shown(v);
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, load_color(&c, v), load_track(&c, v)));
                f.gap(7.0);
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), "88%", 13.0, 600, c.text);
                if st.cfg.bar.widgets.reset_time && w.resets_at > utc(st) {
                    f.gap(5.0);
                    f.text(&format!("↻ {}", span(w.resets_at - utc(st))), 11.5, 400, c.dim);
                }
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today.to_string(), 13.0, 600, c.text);
            f.gap(5.0);
            f.text(tr("today"), 12.5, 400, c.dim);
            f.gap(9.0);
            for i in (0..7).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, 3) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(14.0);
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let bar = &st.cfg.bar;
    let icon = bar.icon_size;
    let padding = bar.geometry.padding as f32;
    f.gap(padding);
    f.add(bar.start_slot(), |ui, r| {
        let icon = bar.geometry.start_size as f32;
        let a = r.center((r.w - 2.0).min(42.0), r.h - 4.0);
        ui.out.sprites.push(Sprite { key: START.into(), r: a.center(icon, icon), draw: Drawn::Mark, magnify: true });
        let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Power));
        s.pic = Some(START.into());
    });
    // The search box on the bar is typed into directly; its results appear above the bar.
    if !f.vertical && bar.search_shown(ctx.w) {
        f.add(Bar::SEARCH_SLOT, |ui, r| {
            let active = ui.st.bar_search;
            let q = r.center((Bar::SEARCH_SLOT - 8.0).min(150.0), (r.h - 8.0).min(30.0));
            ui.p.fill(q, q.h / 2.0, if active { c.raised } else { c.well });
            let mut a = q.inset(8.0, 0.0);
            ui.p.icon(g::SEARCH, a.cut_left(13.0), 13.0, if active { c.accent } else { c.dim });
            a.cut_left(4.0);
            ui.edit(a, Field::Search, tr("Search apps, files and the web"), 10.5);
            let s = ui.spot(q, tr("Search"), q.h / 2.0, if active { Act::Field(Field::Search) } else { Act::SearchBar });
            s.role = Role::Field;
            s.detail = tr("Search apps, files and the web").into();
        });
        if st.media_docked(ctx.monitor, ctx.w) {
            let start = f.x;
            let before = f.ui.as_ref().map_or(0, |ui| ui.out.spots.len());
            f.gap(4.0);
            player(f, st);
            f.gap(4.0);
            let (end, h) = (f.x, f.h);
            if let Some(ui) = f.ui.as_mut() {
                let len = ui.out.spots.len();
                let s = ui.spot(rect(start, 0.0, end - start, h), tr("Music"), 0.0, Act::None);
                s.drag = Some(MEDIA_DRAG.into());
                s.tip = Some(tr("Music").into());
                let spot = ui.out.spots.remove(len);
                ui.out.spots.insert(before, spot);
            }
        }
    }
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(bar.app_slot(), |ui, r| {
            let name = st.app_name(&t.id);
            let on = t.windows.contains(&st.active);
            let raw_notice = st.task_notice_on(t, ctx.monitor);
            let notice = if st.cfg.context.presentation { AppNotice::None } else { raw_notice };
            let alert = raw_notice.is_some();
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows", ["okno", "okna", "okien"])) };
            let folder = t.id.strip_prefix("folder:");
            let s = ui.spot(r.center(r.w - 2.0, r.h - 4.0), &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            if let Some(label) = notice.label() {
                s.detail = label;
            }
            s.tip = Some(name.clone());
            if let Some(folder) = folder {
                s.alt = Act::Open(What::Menu(Menu::Folder(folder.into())));
            } else {
                s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
                s.drag = Some(t.id.clone());
                s.pic = s.drag.clone();
            }
            let icon = rect(r.cx() - icon / 2.0, r.cy() - icon / 2.0 - 1.0, icon, icon);
            let cfg = &st.cfg.bar.buttons;
            let info = st.groups.buttons.get(&t.id);
            let key = st.button_key(&t.id);
            // A resolved profile button already shows the browser's profile avatar, so the letter
            // badge next to it would only cover or clutter the icon. Keep "?" for unknown profiles.
            let badge = info
                .filter(|b| !st.cfg.context.presentation && cfg.badges && !b.badge.is_empty() && !(b.profile && b.badge != "?"))
                .map(|b| b.badge.clone())
                .or_else(|| (notice == AppNotice::None && cfg.counts && t.windows.len() > 1).then(|| t.windows.len().min(99).to_string()));
            let draw = if let Some(folder) = folder {
                let icons = st.folder_on(folder, ctx.monitor).iter().take(4).filter_map(|m| st.icon(&m.id)).collect();
                Drawn::Folder(icons)
            } else {
                match ui.st.icon(&t.id) {
                    Some(b) => match badge {
                        Some(label) => {
                            let color = st.cfg.bar.grouping.colors.get(key).and_then(|v| Color::parse(v)).unwrap_or_else(|| {
                                let colors = [0x8ebaff, 0xf8b06c, 0x88e4c0, 0xd0a2ff, 0xf698b9, 0x8ad7f8];
                                let i = label.bytes().map(|b| b as usize).sum::<usize>() % colors.len();
                                smooth_core::color::rgb(colors[i])
                            });
                            let left = info.is_some_and(|b| b.icon.starts_with("profile:") || b.icon.to_ascii_lowercase().ends_with(".lnk"));
                            Drawn::Badged(b, label, color, left)
                        }
                        None => Drawn::Icon(b, 1.0),
                    },
                    None => Drawn::Letter(name),
                }
            };
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if notice.is_some() {
                let label = notice.label();
                let badge_rect = notice_rect(icon, label.as_deref());
                ui.out.sprites.push(Sprite { key: format!("notice:{}", t.id), r: badge_rect, draw: Drawn::Notice(label), magnify: false });
            }
            if t.windows.is_empty() || cfg.indicator == Indicator::Off {
                return;
            }
            let minimized = t.windows.iter().all(|h| st.wins.iter().any(|w| w.hwnd == *h && w.minimized));
            let (custom, fallback) = if alert {
                (&cfg.alert_color, c.warn)
            } else if on {
                (&cfg.active_color, c.accent)
            } else if minimized {
                (&cfg.minimized_color, c.faint)
            } else {
                (&cfg.open_color, c.faint)
            };
            let col = Color::parse(custom).unwrap_or(fallback);
            if on || alert {
                match cfg.indicator {
                    Indicator::Highlight => ui.p.fill(r.inset(2.0, 2.0), 10.0, col.alpha(0.26)),
                    Indicator::Outline => ui.p.stroke(r.inset(2.0, 2.0), 10.0, 1.5, col),
                    _ => {}
                }
            }
            if !on || matches!(cfg.indicator, Indicator::Line | Indicator::Dot) {
                let width = if cfg.indicator == Indicator::Dot {
                    if on {
                        6.0
                    } else {
                        4.0
                    }
                } else if on {
                    cfg.indicator_width as f32
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let height = if cfg.indicator == Indicator::Dot { width } else { cfg.indicator_height as f32 };
                let dot = rect(r.cx() - width / 2.0, r.bottom() - height - cfg.indicator_gap as f32, width, height);
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: dot, draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() || ctx.extra != 0 {
        f.add(bar.app_slot(), |ui, r| {
            let notice = if st.cfg.context.presentation { AppNotice::None } else { tasks[n..].iter().fold(AppNotice::None, |acc, t| acc.combine(st.task_notice_on(t, ctx.monitor))) };
            ui.p.icon(g::MORE, r, 16.0, if notice.is_some() { c.warn } else { c.dim });
            if notice.is_some() {
                let label = notice.label();
                let mut badge_rect = notice_rect(r.center(icon, icon), label.as_deref());
                badge_rect.y = badge_rect.y.max(0.0);
                draw_sprite(ui.p, &c, &Drawn::Notice(label), badge_rect);
            }
            let s = ui.spot(r.center(r.w - 2.0, r.h - 4.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
            if let Some(label) = notice.label() {
                s.detail = label;
            }
        });
    }
    f.gap(padding);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
fn idle_text(st: &State) -> String {
    let tile = &st.cfg.bar.home_tile;
    if st.cfg.context.presentation {
        return greeting(st, false);
    }
    match tile.idle {
        HomeIdle::Date => smooth_core::i18n::long_date(st.today()),
        HomeIdle::Clock => st.clock(minutes(st.now)),
        HomeIdle::Custom if !tile.text.is_empty() => tile.text.clone(),
        _ => greeting(st, tile.show_name),
    }
}

pub fn greeting(st: &State, show_name: bool) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if st.cfg.context.presentation || !show_name || name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let w = (SHOT_H * p.w as f32 / p.h.max(1) as f32).clamp(SHOT_H, 64.0).round();
    Some(rect(SHOT_GAP, (st.cfg.bar.home_height() - SHOT_H) / 2.0, w, SHOT_H))
}

fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    if f.vertical {
        f.add(f.h, |ui, r| {
            ui.p.icon(g::HOME, r, 19.0, c.text);
            if st.pill() != Pill::Idle {
                ui.p.circle(r.cx() + 9.0, r.cy() - 9.0, 3.0, c.accent);
            }
        });
        return;
    }
    if st.cfg.bar.home_tile.mode == HomeMode::Icon && !matches!(st.pill(), Pill::Shot | Pill::Toast | Pill::Volume | Pill::Code) {
        f.add(st.cfg.bar.home_height(), |ui, r| {
            ui.p.icon(g::HOME, r, 19.0, c.text);
            if st.pill() != Pill::Idle {
                ui.p.circle(r.right() - 11.0, r.y + 11.0, 3.0, c.accent);
            }
        });
        return;
    }
    match st.pill() {
        Pill::Idle => {
            f.gap(18.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(9.0);
            f.text(&idle_text(st), 13.5, 600, c.text);
            f.gap(20.0);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you", ["agent czeka na Ciebie", "agenci czekają na Ciebie", "agentów czeka na Ciebie"]),
                _ => plural(n, "agent at work", "agents at work", ["agent pracuje", "agenci pracują", "agentów pracuje"]),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                ui.text(&title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(doing(a.phase), rect(r.x, 23.0, r.w, 16.0), 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(10.0);
            let w = f.sh.measure(&t.title, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 210.0);
            f.add(shown, |ui, r| {
                let full = ui.p.measure(&t.title, 13.0, 600);
                let (title, artist) = if t.artist.is_empty() { (r, None) } else { (rect(r.x, 6.0, r.w, 18.0), Some(rect(r.x, 23.0, r.w, 16.0))) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && st.look.animations {
                    ui.out.marquee = Some((title, t.title.clone(), style));
                } else {
                    ui.p.text(&t.title, title, style);
                }
                if let Some(a) = artist {
                    ui.text(&t.artist, a, 11.5, 400, c.dim);
                }
            });
            f.gap(14.0);
            f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
            f.gap(16.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, to, .. }) = &st.toast else { return };
            let file = if let To::File(p) = to { Some(p) } else { None };
            f.gap(16.0);
            f.add(32.0, |ui, r| match (file, smooth_core::color::Color::parse(&n.body)) {
                (Some(p), _) => ui.picture(&IconRef::File(p.clone()), r.center(32.0, 32.0)),
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
                (_, Some(picked)) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
                _ if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
                _ => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(13.0);
            let body = n.body.replace('\n', " · ");
            let w = f.sh.measure(&n.title, 13.5, 600, None).0.max(f.sh.measure(&body, 12.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            let w = f.ui.as_ref().map_or(w, |ui| w.min(ui.p.area().w - f.x - 50.0));
            f.add(w, |ui, r| {
                ui.text(if n.title.is_empty() { &n.app } else { &n.title }, rect(r.x, 11.0, r.w, 20.0), 13.5, 600, c.text);
                ui.text(if body.is_empty() { &n.app } else { &body }, rect(r.x, 31.0, r.w, 18.0), 12.5, 400, c.dim);
            });
            if let Some(p) = file {
                f.gap(8.0);
                f.add(30.0, |ui, r| {
                    ui.icon_button(r.center(28.0, 28.0), g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()));
                });
            }
            if matches!(to, To::Timer(_)) {
                let label = format!("+5 {}", tr("min"));
                let w = f.sh.measure(&label, 13.0, 600, None).0.ceil() + 24.0;
                f.add(w, |ui, r| {
                    ui.button(r.center(w, 28.0), None, &label, Kind::Normal, Act::Snooze).label = tr("Five more minutes").into();
                });
                f.gap(6.0);
            }
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Hint => {
            let Some(Hint { glyph, what, how, .. }) = &st.hint else { return };
            f.gap(16.0);
            f.icon(*glyph, 16.0, c.dim);
            f.gap(11.0);
            let w = f.sh.measure(what, 13.5, 600, None).0.min(230.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(what, r, 13.5, 600, c.text));
            if !how.is_empty() {
                f.gap(8.0);
                f.text(how, 12.5, 400, c.dim);
            }
            f.gap(18.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(sub, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Next(i) => {
            let e = &st.events[i];
            let min = (e.start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&e.title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&e.title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { format!("{} {min} min", tr("in")) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&format!("{} {}", tr("Code from"), k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn greeting_does_not_leak_the_system_name_when_turned_off() {
        use super::*;
        let mut st = State::new(Default::default(), smooth_platform::util::system_look());
        st.user = "Example User".into();
        for hour in [2, 5, 11, 12, 17, 18, 22, 23] {
            st.now = hour * 3600;
            let plain = greeting(&st, false);
            assert!(!plain.contains(','));
            assert_eq!(greeting(&st, true), format!("{plain}, Example"));
            st.cfg.context.presentation = true;
            assert_eq!(greeting(&st, true), plain);
            st.cfg.context.presentation = false;
        }
        st.cfg.general.name = "Desk".into();
        st.cfg.bar.home_tile.show_name = false;
        assert!(!idle_text(&st).contains("Desk"));
        assert!(greeting(&st, st.cfg.bar.home_tile.panel_name).ends_with(", Desk"));
    }
    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
