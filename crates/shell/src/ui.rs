//! The controls. A view is a function that draws itself and says what can be clicked;
//! anything that has to move is declared here and carried out by the compositor.
use crate::state::*;
use smooth_compose::{Align, Bitmap, Painter, TextStyle};
use smooth_core::color::{Color, Palette};
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub mod g {
    //! Glyphs of Segoe Fluent Icons.
    pub const SETTINGS: char = '\u{E713}';
    pub const SEARCH: char = '\u{E721}';
    pub const WIFI: [char; 5] = ['\u{EB5E}', '\u{E872}', '\u{E873}', '\u{E874}', '\u{E701}'];
    pub const ETHERNET: char = '\u{E839}';
    pub const OFFLINE: char = '\u{F384}';
    pub const BLUETOOTH: char = '\u{E702}';
    pub const VOLUME: [char; 4] = ['\u{E992}', '\u{E993}', '\u{E994}', '\u{E995}'];
    pub const MUTE: char = '\u{E74F}';
    pub const POWER: char = '\u{E7E8}';
    pub const LOCK: char = '\u{E72E}';
    pub const MOON: char = '\u{E708}';
    pub const RESTART: char = '\u{E777}';
    pub const SIGN_OUT: char = '\u{F3B1}';
    pub const PLAY: char = '\u{F5B0}';
    pub const PAUSE: char = '\u{F8AE}';
    pub const NEXT: char = '\u{F8AD}';
    pub const PREV: char = '\u{F8AC}';
    pub const BELL: char = '\u{EA8F}';
    pub const CALENDAR: char = '\u{E787}';
    pub const ADD: char = '\u{E710}';
    pub const DOWNLOAD: char = '\u{E896}';
    pub const DELETE: char = '\u{E74D}';
    pub const PIN: char = '\u{E718}';
    pub const UNPIN: char = '\u{E77A}';
    pub const CLOSE: char = '\u{E711}';
    pub const CHECK: char = '\u{E73E}';
    pub const RIGHT: char = '\u{E76C}';
    pub const LEFT: char = '\u{E76B}';
    pub const DOWN: char = '\u{E70D}';
    pub const UP: char = '\u{E70E}';
    pub const BACK: char = '\u{E72B}';
    pub const FOLDER: char = '\u{E8B7}';
    pub const FILE: char = '\u{E8A5}';
    pub const GLOBE: char = '\u{E774}';
    pub const CALC: char = '\u{E8EF}';
    pub const COPY: char = '\u{E8C8}';
    pub const PASTE: char = '\u{E77F}';
    pub const CAMERA: char = '\u{E722}';
    pub const MIC: char = '\u{E720}';
    pub const SUN: char = '\u{E706}';
    pub const NIGHT: char = '\u{F08C}';
    pub const TIMER: char = '\u{E916}';
    pub const CLOCK: char = '\u{E823}';
    pub const CPU: char = '\u{E950}';
    pub const MEMORY: char = '\u{EEA0}';
    pub const DISK: char = '\u{EDA2}';
    pub const NETWORK: char = '\u{E968}';
    pub const HEADPHONES: char = '\u{E7F6}';
    pub const SPEAKER: char = '\u{E7F5}';
    pub const KEYBOARD: char = '\u{E765}';
    pub const MOUSE: char = '\u{E962}';
    pub const GAMEPAD: char = '\u{E7FC}';
    pub const PHONE: char = '\u{E8EA}';
    pub const PERSON: char = '\u{E77B}';
    pub const BRUSH: char = '\u{E771}';
    pub const APPS: char = '\u{E71D}';
    pub const INFO: char = '\u{E946}';
    pub const LINK: char = '\u{E71B}';
    pub const SHIELD: char = '\u{EA18}';
    pub const PICTURE: char = '\u{E8B9}';
    pub const TEXT: char = '\u{E8D2}';
    pub const MORE: char = '\u{E712}';
    pub const LEAF: char = '\u{EC0A}';
    pub const SPEED: char = '\u{EC4A}';
    /// Two arrows in a circle: update.
    pub const UPDATE: char = '\u{EDAB}';
    /// A screen with a pulse line: Task Manager.
    pub const TASK_MANAGER: char = '\u{E9D9}';
    pub const CODE: char = '\u{E943}';
    pub const HOME: char = '\u{E80F}';
    pub const HIDE: char = '\u{ED1A}';
    pub const WINDOW: char = '\u{E8A7}';
    pub const FOCUS: char = '\u{F272}';
    pub const TODO: char = '\u{E9D5}';
    pub const STASH: char = '\u{F0E3}';
    pub const BOLT: char = '\u{E945}';
    pub const SCREEN: char = '\u{E7F4}';
    pub const PLACE: char = '\u{E707}';
    pub const CAST: char = '\u{EC15}';
    pub const PICKER: char = '\u{EF3C}';
    pub const ACCESS: char = '\u{E776}';
    pub const EDIT: char = '\u{E70F}';
    pub const KEY: char = '\u{E8D7}';
    pub const STOP: char = '\u{E71A}';
    pub const BATTERY: [char; 11] = ['\u{E850}', '\u{E851}', '\u{E852}', '\u{E853}', '\u{E854}', '\u{E855}', '\u{E856}', '\u{E857}', '\u{E858}', '\u{E859}', '\u{E83F}'];
    pub const CHARGING: [char; 11] = ['\u{E85A}', '\u{E85B}', '\u{E85C}', '\u{E85D}', '\u{E85E}', '\u{E85F}', '\u{E860}', '\u{E861}', '\u{E862}', '\u{E83E}', '\u{EA93}'];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Toggle(bool),
    Radio(bool),
    Slider,
    Field,
}

#[derive(Clone)]
pub struct Spot {
    pub r: Rect,
    pub act: Act,
    /// Right click.
    pub alt: Act,
    /// For screen readers.
    pub label: String,
    /// What it shows at the moment, also for them; may change while the button is held.
    pub detail: String,
    pub role: Role,
    /// Corner radius of the hover highlight; `None`: no highlight.
    pub glow: Option<f32>,
    /// A slider's value.
    pub value: f32,
    /// Shown in a bubble while hovering.
    pub tip: Option<String>,
    /// Can be dragged along the bar.
    pub drag: Option<String>,
    /// Something of the stash that can be dragged into other programs.
    pub take: Option<u64>,
    /// The sprite that gives way when this is pressed.
    pub pic: Option<String>,
}

/// A picture that keeps its identity between redraws, so it can glide to its new place.
#[derive(Clone)]
pub struct Sprite {
    pub key: String,
    pub r: Rect,
    pub draw: Drawn,
    /// Grows when the pointer comes near.
    pub magnify: bool,
}
#[derive(Clone)]
pub enum Drawn {
    Icon(Rc<Bitmap>, f32),
    Badged(Rc<Bitmap>, String, Color, bool),
    Folder(Vec<Rc<Bitmap>>),
    /// Name to take a letter from while there is no icon.
    Letter(String),
    Dot(Color),
    /// High-visibility notification badge: `Some("3")` / `Some("99+")` for a count, `None` for an alert dot.
    Notice(Option<String>),
    Chevron(bool),
    /// The mark of Start.
    Mark,
    Glyph(char, f32, Color),
    Text(String, TextStyle),
    /// Painted together, but moved as one compositor visual (for clocks and status buttons).
    Group(Vec<(Rect, Drawn)>),
}
impl Drawn {
    pub fn group(r: Rect, parts: Vec<(Rect, Drawn)>) -> Self {
        Self::Group(parts.into_iter().map(|(at, part)| (at.offset(-r.x, -r.y), part)).collect())
    }
}
impl PartialEq for Drawn {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Drawn::Icon(a, x), Drawn::Icon(b, y)) => Rc::ptr_eq(a, b) && x == y,
            (Drawn::Letter(a), Drawn::Letter(b)) => a == b,
            (Drawn::Badged(a, x, c, i), Drawn::Badged(b, y, d, j)) => Rc::ptr_eq(a, b) && x == y && c == d && i == j,
            (Drawn::Folder(a), Drawn::Folder(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| Rc::ptr_eq(x, y)),
            (Drawn::Dot(a), Drawn::Dot(b)) => a == b,
            (Drawn::Notice(a), Drawn::Notice(b)) => a == b,
            (Drawn::Chevron(a), Drawn::Chevron(b)) => a == b,
            (Drawn::Mark, Drawn::Mark) => true,
            (Drawn::Glyph(a, s, c), Drawn::Glyph(b, t, d)) => a == b && s == t && c == d,
            (Drawn::Text(a, s), Drawn::Text(b, t)) => a == b && s == t,
            (Drawn::Group(a), Drawn::Group(b)) => a == b,
            _ => false,
        }
    }
}

/// Everything a view declares besides what it paints.
#[derive(Default, Clone)]
pub struct Out {
    pub spots: Vec<Spot>,
    /// Where the scrolled part goes and how tall it is.
    pub body: Option<(Rect, f32)>,
    pub caret: Option<Rect>,
    /// The selection frame; it glides between places.
    pub ring: Option<(Rect, f32)>,
    pub sprites: Vec<Sprite>,
    pub wave: Option<(Rect, Color)>,
    pub thumbs: Vec<(isize, Rect)>,
    /// Text too long for its place: it scrolls by.
    pub marquee: Option<(Rect, String, TextStyle)>,
    /// Text fields: where the text starts, how wide it is, its size.
    pub edits: Vec<(Field, Rect, f32)>,
}

pub struct Ui<'a, 'p> {
    pub p: &'a mut Painter<'p>,
    pub st: &'a State,
    pub c: Palette,
    pub out: Out,
    pub ctx: Ctx,
    /// The chrome place the pointer is on while this page is painted.
    pub hovered: Option<usize>,
}

/// What depends on the screen the view is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ctx {
    /// Visible widgets on the second line of a narrow taskbar.
    pub wrapped: u32,
    /// Bit set for widgets sent to the overflow on this screen.
    pub extra: u32,
    /// How many app buttons fit in the bar.
    pub apps: usize,
    pub monitor: isize,
    pub w: f32,
    pub h: f32,
}

impl Ctx {
    pub fn second_row(self, item: smooth_core::config::Island) -> bool {
        self.wrapped & (1 << item as u32) != 0
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Normal,
    Quiet,
}

impl<'a, 'p> Ui<'a, 'p> {
    pub fn new(p: &'a mut Painter<'p>, st: &'a State, ctx: Ctx) -> Self {
        Ui { p, st, c: st.pal, out: Out::default(), ctx, hovered: None }
    }
    /// A button pointed at inside a shared box rides up a little; its hit area stays where it was.
    pub fn lifted(&self, index: usize, r: Rect) -> Rect {
        lifted_rect(r, self.st.edge(self.ctx.monitor), self.hovered == Some(index))
    }
    pub fn style(size: f32, weight: u16, color: Color, align: Align) -> TextStyle {
        TextStyle { size, weight, align, color, wrap: false }
    }
    pub fn text(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Left));
    }
    pub fn center(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Center));
    }
    pub fn right(&self, s: &str, r: Rect, size: f32, weight: u16, color: Color) {
        self.p.text(s, r, Self::style(size, weight, color, Align::Right));
    }
    /// Wrapped text. Returns its height.
    pub fn para(&self, s: &str, r: Rect, size: f32, color: Color) -> f32 {
        let h = self.p.shared().measure(s, size, 400, Some(r.w)).1;
        self.p.text(s, rect(r.x, r.y, r.w, h.min(r.h) + 1.0), TextStyle { size, weight: 400, align: Align::Left, color, wrap: true });
        h
    }
    pub fn card(&self, r: Rect) {
        self.p.fill(r, 16.0, self.c.card);
    }
    /// Make an area clickable.
    pub fn spot(&mut self, r: Rect, label: &str, glow: f32, act: Act) -> &mut Spot {
        self.out.spots.push(Spot {
            r,
            act,
            alt: Act::None,
            label: label.into(),
            detail: String::new(),
            role: Role::Button,
            glow: Some(glow),
            value: 0.0,
            tip: None,
            drag: None,
            take: None,
            pic: None,
        });
        self.out.spots.last_mut().unwrap()
    }
    pub fn icon_button(&mut self, r: Rect, glyph: char, label: &str, act: Act) -> &mut Spot {
        self.p.icon(glyph, r, 15.0, self.c.dim);
        self.spot(r, label, r.h / 2.0, act)
    }
    pub fn button(&mut self, r: Rect, glyph: Option<char>, label: &str, kind: Kind, act: Act) -> &mut Spot {
        let (bg, fg) = match kind {
            Kind::Primary => (self.c.accent, self.c.on_accent),
            Kind::Normal => (self.c.track, self.c.text),
            Kind::Quiet => (Color::BLACK.alpha(0.0), self.c.dim),
        };
        let q = (r.h / 2.0).min(14.0);
        self.p.fill(r, q, bg);
        match glyph {
            Some(gl) if label.is_empty() => self.p.icon(gl, r, 14.0, fg),
            Some(gl) => {
                let w = self.p.measure(label, 13.0, 600) + 22.0;
                let mut row = r.center(w.min(r.w - 12.0), r.h);
                self.p.icon(gl, row.cut_left(16.0), 14.0, fg);
                row.cut_left(6.0);
                self.text(label, row, 13.0, 600, fg);
            }
            None => self.center(label, r.inset(8.0, 0.0), 13.0, 600, fg),
        }
        self.spot(r, label, q, act)
    }
    /// The whole row is interactive. Padding positions only the switch itself.
    pub fn toggle(&mut self, r: Rect, pad: f32, radius: f32, on: bool, label: &str, act: Act) {
        self.draw_toggle(r, pad, on);
        self.spot(r, label, radius, act).role = Role::Toggle(on);
    }
    fn draw_toggle(&self, r: Rect, pad: f32, on: bool) {
        let t = rect(r.right() - pad - 42.0, r.cy() - 12.0, 42.0, 24.0);
        self.p.fill(t, 12.0, if on { self.c.accent } else { self.c.track });
        let x = if on { t.right() - 12.0 } else { t.x + 12.0 };
        self.p.circle(x, t.cy(), 8.5, if on { self.c.on_accent } else { self.c.dim });
    }
    /// A thick slider with an icon inside.
    pub fn slider(&mut self, r: Rect, value: f32, glyph: Option<char>, label: &str, slide: Slide) {
        let v = value.clamp(0.0, 1.0);
        let q = r.h / 2.0;
        self.p.fill(r, q, self.c.track);
        let fill = rect(r.x, r.y, (r.h + (r.w - r.h) * v).max(r.h), r.h);
        self.p.fill(fill, q, self.c.accent);
        if let Some(gl) = glyph {
            self.p.icon(gl, rect(r.x, r.y, r.h, r.h), (r.h * 0.44).min(17.0), self.c.on_accent);
        }
        let s = self.spot(r, label, q, Act::Slide(slide));
        s.role = Role::Slider;
        s.glow = None;
        s.value = v;
    }
    pub fn segments(&mut self, r: Rect, items: &[(String, bool, Act)]) {
        self.p.fill(r, 12.0, self.c.well);
        let cells = r.inset(3.0, 3.0).columns(items.len(), 3.0);
        for ((label, on, act), cell) in items.iter().zip(cells) {
            if *on {
                self.p.fill(cell, 9.5, self.c.raised);
            }
            self.center(label, cell.inset(4.0, 0.0), 12.5, if *on { 600 } else { 400 }, if *on { self.c.text } else { self.c.dim });
            let s = self.spot(cell, label, 9.5, act.clone());
            s.role = Role::Radio(*on);
        }
    }
    pub fn field(&mut self, r: Rect, f: Field, placeholder: &str, glyph: Option<char>, size: f32) {
        let on = self.st.field == Some(f);
        self.p.fill(r, (r.h / 2.0).min(14.0), if on { self.c.raised } else { self.c.well });
        let mut a = r.inset(14.0, 0.0);
        if let Some(gl) = glyph {
            self.p.icon(gl, a.cut_left(18.0), 15.0, self.c.dim);
            a.cut_left(8.0);
        }
        let s = self.spot(r, placeholder, 14.0, Act::Field(f));
        s.role = Role::Field;
        s.glow = None;
        self.edit(a, f, placeholder, size);
    }
    /// The text of a field, its selection, inline IME composition and caret.
    pub fn edit(&mut self, a: Rect, f: Field, placeholder: &str, size: f32) {
        let empty = Default::default();
        let t = self.st.drafts.get(&f).unwrap_or(&empty);
        let on = self.st.field == Some(f);
        let secret = f == Field::WifiPassword;
        let mask = |s: String| if secret { "•".repeat(s.chars().count()) } else { s };
        let shown = mask(if on { t.display_text() } else { t.text.clone() });
        if shown.is_empty() {
            self.text(placeholder, a, size, 400, self.c.faint);
        }
        let x = |at: usize| {
            let prefix: String = shown.chars().take(at).collect();
            self.p.measure(&prefix, size, 400)
        };
        let caret = x(if on { t.display_caret() } else { t.caret });
        let preedit = on.then(|| t.preedit_range()).flatten().map(|(l, r)| (x(l), x(r)));
        let marked = if preedit.is_some() {
            None
        } else {
            let m = t.selection();
            (m.0 != m.1).then(|| (x(m.0), x(m.1)))
        };
        // Keep the caret in view.
        let shift = (caret - a.w + 4.0).max(0.0);
        self.out.edits.push((f, rect(a.x - shift, a.y, a.w + shift, a.h), size));
        self.p.clip(a.inset(-1.0, 0.0));
        if let Some((l, r)) = marked.filter(|_| on) {
            self.p.fill(rect(a.x + l - shift, a.cy() - size * 0.75, r - l, size * 1.5), 4.0, self.c.accent.alpha(0.35));
        }
        if !shown.is_empty() {
            self.text(&shown, rect(a.x - shift, a.y, a.w + shift + 1000.0, a.h), size, 400, self.c.text);
        }
        if let Some((l, r)) = preedit {
            let y = a.cy() + size * 0.65;
            self.p.fill(rect(a.x + l - shift, y, (r - l).max(2.0), 1.5), 0.75, self.c.accent.alpha(0.85));
        }
        self.p.unclip();
        if on {
            self.out.caret = Some(rect(a.x + caret - shift, a.cy() - size * 0.7, 1.6, size * 1.4));
        }
    }
    /// Draw an app or file picture, or its first letter until it arrives.
    pub fn picture(&self, i: &IconRef, r: Rect) {
        // Out of sight there is no need to load anything either.
        if !self.p.sees(r) {
            return;
        }
        match i {
            IconRef::Glyph(gl) => self.p.icon(*gl, r, r.h * 0.56, self.c.text),
            IconRef::App(k) | IconRef::File(k) => match self.st.icon(k) {
                Some(b) => self.p.image_fit(&b, r, 1.0),
                None => letter(self.p, &self.c, &self.st.app_name(k), r),
            },
        }
    }
    /// Who a notification is from: their picture with the app in the corner, or just the app.
    pub fn sender(&self, n: &smooth_platform::notify::Note, r: Rect) {
        let app = if n.aumid.is_empty() { IconRef::Glyph(g::BELL) } else { IconRef::App(self.st.sender(n)) };
        match n.face.as_ref().filter(|_| self.p.sees(r)).and_then(|f| Some((self.st.icon(&format!("{}{}", crate::icons::FACE, f.path))?, f.round))) {
            Some((b, round)) => {
                self.p.image(&b, r, if round { r.h / 2.0 } else { r.h * 0.26 }, 1.0);
                if !n.aumid.is_empty() {
                    let s = (r.h * 0.5).round();
                    self.picture(&app, rect(r.right() - s + 3.0, r.bottom() - s + 3.0, s, s));
                }
            }
            None => self.picture(&app, r),
        }
    }
    pub fn empty(&self, r: Rect, glyph: char, title: &str, sub: &str) {
        let a = r.center(r.w - 40.0, 78.0);
        self.p.icon(glyph, rect(a.x, a.y, a.w, 26.0), 22.0, self.c.faint);
        self.center(title, rect(a.x, a.y + 32.0, a.w, 20.0), 13.0, 600, self.c.dim);
        self.center(sub, rect(a.x, a.y + 52.0, a.w, 18.0), 12.0, 400, self.c.faint);
    }
}

fn lifted_rect(r: Rect, edge: smooth_core::config::Edge, on: bool) -> Rect {
    if !on {
        return r;
    }
    match edge {
        smooth_core::config::Edge::Bottom => r.offset(0.0, -3.0),
        smooth_core::config::Edge::Top => r.offset(0.0, 3.0),
        smooth_core::config::Edge::Left => r.offset(3.0, 0.0),
        smooth_core::config::Edge::Right => r.offset(-3.0, 0.0),
    }
}

pub fn letter(p: &Painter, c: &Palette, name: &str, r: Rect) {
    p.fill(r, r.h * 0.26, c.track);
    let l: String = name.chars().next().unwrap_or('?').to_uppercase().collect();
    p.text(&l, r, Ui::style(r.h * 0.5, 600, c.dim, Align::Center));
}

/// Margin around a notification badge so its shadow and border are never clipped by its layer.
pub const NOTICE_PAD: f32 = 2.0;

/// Top-right notification badge bounds around `icon`, including `NOTICE_PAD` on every side.
pub fn notice_rect(icon: Rect, label: Option<&str>) -> Rect {
    let (w, h, over_x, over_y) = match label {
        Some(text) => {
            let h = (icon.h * 0.62).clamp(14.0, 18.0).round();
            let chars = text.chars().count();
            let w = match chars {
                0..=1 => h,
                2 => (h * 1.38).round(),
                _ => (h * 1.75).round(),
            };
            let over_x = if chars > 1 { (h * 0.30).round() } else { (h * 0.26).round() };
            let over_y = (h * 0.28).round();
            (w, h, over_x, over_y)
        }
        None => {
            let d = (icon.h * 0.44).clamp(11.0, 14.0).round();
            let over = (d * 0.26).round();
            (d, d, over, over)
        }
    };
    let pill_x = (icon.right() + over_x - w).round();
    let pill_y = (icon.y - over_y).round();
    rect(pill_x - NOTICE_PAD, pill_y - NOTICE_PAD, w + 2.0 * NOTICE_PAD, h + 2.0 * NOTICE_PAD)
}

pub fn draw_sprite(p: &Painter, c: &Palette, d: &Drawn, r: Rect) {
    match d {
        Drawn::Icon(b, o) => p.image_fit(b, r, *o),
        Drawn::Folder(icons) => {
            p.fill(r, r.h * 0.26, c.accent.alpha(0.26));
            if icons.is_empty() {
                p.icon(g::FOLDER, r, r.h * 0.65, c.accent);
            }
            let cell = r.h * 0.42;
            for (n, icon) in icons.iter().enumerate() {
                let x = r.cx() + if n % 2 == 0 { -cell } else { 0.0 };
                let y = r.cy() + if n < 2 { -cell } else { 0.0 };
                p.image_fit(icon, rect(x, y, cell, cell).inset(0.5, 0.5), 1.0);
            }
        }
        Drawn::Badged(b, label, color, left) => {
            p.image_fit(b, r, 1.0);
            let side = (r.h * 0.53).clamp(11.0, 18.0).min(r.w);
            let x = if *left { r.x } else { r.right() - side };
            let badge = rect(x, r.y, side, side);
            p.fill(badge, side / 2.0, *color);
            p.stroke(badge.inset(0.5, 0.5), side / 2.0, 1.0, c.solid);
            let fg = if color.contrast(Color::WHITE) > color.contrast(Color::BLACK) { Color::WHITE } else { Color::BLACK };
            p.text(label, badge, Ui::style(if label.len() > 1 { side * 0.54 } else { side * 0.66 }, 700, fg, Align::Center));
        }
        Drawn::Letter(n) => letter(p, c, n, r),
        Drawn::Dot(col) => p.fill(r, r.h / 2.0, *col),
        Drawn::Notice(label) => {
            let pill = r.inset(NOTICE_PAD, NOTICE_PAD);
            if pill.w <= 0.0 || pill.h <= 0.0 {
                return;
            }
            let radius = pill.h / 2.0;
            // Soft shadow lifts the badge off both bright and dark app icons.
            p.fill(pill.offset(0.0, 1.0).inset(-0.5, -0.5), radius + 0.5, Color::BLACK.alpha(0.38));
            // Vivid notification red vertical gradient keeps contrast high on dark and light glass.
            let top = smooth_core::color::rgb(0xff3b30);
            let bottom = smooth_core::color::rgb(0xd91924);
            p.fill_gradient(pill.inset(0.5, 0.5), (radius - 0.5).max(0.0), &[(0.0, top), (1.0, bottom)], false);
            // Crisp outer ring separates the badge from red/dark icons and glass.
            let ring = if c.dark { Color::WHITE.alpha(0.94) } else { Color::WHITE };
            p.stroke(pill, radius, 1.25, ring);
            if let Some(text) = label {
                let size = match text.chars().count() {
                    0..=1 => pill.h * 0.64,
                    2 => pill.h * 0.58,
                    _ => pill.h * 0.52,
                };
                p.text(text, pill.inset(1.0, 0.0), Ui::style(size, 700, Color::WHITE, Align::Center));
            }
        }
        Drawn::Chevron(up) => p.icon(if *up { g::UP } else { g::DOWN }, r, 12.0, c.text),
        Drawn::Glyph(glyph, size, color) => p.icon(*glyph, r, *size, *color),
        Drawn::Text(text, style) => p.text(text, r, *style),
        Drawn::Group(parts) => {
            for (at, part) in parts {
                draw_sprite(p, c, part, at.offset(r.x, r.y));
            }
        }
        // Four drops around a point.
        Drawn::Mark => {
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let s = r.h * 0.285;
                let q = rect(r.cx() + if dx < 0.0 { -s - 1.0 } else { 1.0 }, r.cy() + if dy < 0.0 { -s - 1.0 } else { 1.0 }, s, s);
                p.fill(q, s * 0.38, if dx * dy > 0.0 { c.accent } else { c.accent.mix(c.text, 0.55) });
            }
        }
    }
}

/// `1,5 GB` style, short.
pub fn bytes(n: u64) -> String {
    let n = n as f64;
    let (v, u) = match n {
        n if n >= 1e12 => (n / 1099511627776.0, "TB"),
        n if n >= 1e9 => (n / 1073741824.0, "GB"),
        n if n >= 1e6 => (n / 1048576.0, "MB"),
        _ => (n / 1024.0, "KB"),
    };
    let s = if v >= 100.0 || u == "KB" { format!("{v:.0}") } else { format!("{v:.1}") };
    format!("{} {u}", if smooth_core::i18n::decimal_comma() { s.replace('.', ",") } else { s })
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    use smooth_core::config::Edge;

    #[test]
    fn hovering_moves_only_the_picture_not_its_hit_area() {
        let hit = rect(40.0, 8.0, 30.0, 34.0);
        assert_eq!(lifted_rect(hit, Edge::Bottom, false), hit);
        assert_eq!(lifted_rect(hit, Edge::Bottom, true), hit.offset(0.0, -3.0));
        assert_eq!(lifted_rect(hit, Edge::Top, true), hit.offset(0.0, 3.0));
        assert_eq!(lifted_rect(hit, Edge::Left, true), hit.offset(3.0, 0.0));
        assert_eq!(lifted_rect(hit, Edge::Right, true), hit.offset(-3.0, 0.0));
        assert_eq!(hit, rect(40.0, 8.0, 30.0, 34.0));
    }

    #[test]
    fn moving_a_status_button_keeps_the_same_cached_artwork() {
        let r = rect(100.0, 10.0, 90.0, 34.0);
        let artwork = |r: Rect| {
            Drawn::group(
                r,
                vec![
                    (rect(r.x, r.y, r.w, 16.0), Drawn::Text("16:29:00".into(), Ui::style(12.0, 600, Color::WHITE, Align::Center))),
                    (rect(r.x, r.y + 16.0, r.w, 18.0), Drawn::Text("14/05/2026".into(), Ui::style(11.5, 400, Color::WHITE, Align::Center))),
                ],
            )
        };
        assert!(artwork(r) == artwork(r.offset(0.0, -3.0)));
        let Drawn::Group(parts) = artwork(r) else { unreachable!() };
        assert_eq!(parts[0].0, rect(0.0, 0.0, 90.0, 16.0));
        assert_eq!(parts[1].0, rect(0.0, 16.0, 90.0, 18.0));
    }

    #[test]
    fn notice_badge_grows_with_digits_and_keeps_padding() {
        let icon = rect(8.0, 6.0, 26.0, 26.0);
        let dot = notice_rect(icon, None).inset(NOTICE_PAD, NOTICE_PAD);
        let one = notice_rect(icon, Some("3")).inset(NOTICE_PAD, NOTICE_PAD);
        let two = notice_rect(icon, Some("12")).inset(NOTICE_PAD, NOTICE_PAD);
        let many = notice_rect(icon, Some("99+")).inset(NOTICE_PAD, NOTICE_PAD);
        assert_eq!(dot.w, dot.h);
        assert_eq!(one.w, one.h);
        assert!(dot.h < one.h);
        assert!(two.w > one.w && many.w > two.w);
        assert_eq!(one.h, two.h);
        assert_eq!(two.h, many.h);
        assert!(one.right() > icon.right() && one.y < icon.y);
    }
}
