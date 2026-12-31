//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, HomeMode, Island, Popups};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Notification badge state shown on a taskbar app icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AppNotice {
    #[default]
    None,
    /// Attention or alert without an exact unread count (e.g. flashing window or glyph badge).
    Dot,
    /// Exact unread or waiting count (> 0).
    Count(usize),
}
impl AppNotice {
    pub fn from_parts(count: usize, dot: bool) -> Self {
        if count > 0 {
            Self::Count(count)
        } else if dot {
            Self::Dot
        } else {
            Self::None
        }
    }
    pub fn is_some(self) -> bool {
        matches!(self, Self::Dot) || self.count() > 0
    }
    pub fn count(self) -> usize {
        match self {
            Self::Count(n) => n,
            Self::None | Self::Dot => 0,
        }
    }
    pub fn label(self) -> Option<String> {
        match self {
            Self::Count(n @ 1..=99) => Some(n.to_string()),
            Self::Count(100..) => Some("99+".into()),
            _ => None,
        }
    }
    pub fn combine(self, other: Self) -> Self {
        match (self, other) {
            (Self::Count(a), Self::Count(b)) => Self::Count(a.saturating_add(b)),
            (Self::Count(n), _) | (_, Self::Count(n)) if n > 0 => Self::Count(n),
            (Self::Dot, _) | (_, Self::Dot) => Self::Dot,
            _ => Self::None,
        }
    }
}

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Overflow,
    Keyboard,
    Calendar,
    Notifications,
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
    Vpn,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    Group(String),
    Folder(String),
    PutInFolder(String),
    StartApp(String),
    StartSort,
    StartPins,
    StartFolder(u32),
    /// The tools of Windows, from Win+X.
    WinX,
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    Tile(Island),
    Network,
    ForgetWifi(String),
    Volume,
    Battery,
    Clock,
    Power,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
    /// The question before a page of the settings starts over, or with About all of them.
    Reset(Page),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Appearance,
    Taskbar,
    Displays,
    AppsWidgets,
    HomeStart,
    TrayAlerts,
    Shortcuts,
    DataAccounts,
    System,
}
impl Page {
    pub const ALL: [Page; 10] =
        [Page::Overview, Page::Appearance, Page::Taskbar, Page::Displays, Page::AppsWidgets, Page::HomeStart, Page::TrayAlerts, Page::Shortcuts, Page::DataAccounts, Page::System];
    /// Old saved positions and command-line names still open the right page.
    pub fn from_name(name: &str) -> Option<Page> {
        match name.to_ascii_lowercase().as_str() {
            "overview" => Some(Page::Overview),
            "appearance" | "look" => Some(Page::Appearance),
            "taskbar" | "bar" => Some(Page::Taskbar),
            "displays" | "context" => Some(Page::Displays),
            "appswidgets" | "apps" | "widgets" => Some(Page::AppsWidgets),
            "homestart" | "home" | "search" => Some(Page::HomeStart),
            "trayalerts" | "systemtray" | "quick" | "alerts" => Some(Page::TrayAlerts),
            "shortcuts" | "keys" => Some(Page::Shortcuts),
            "dataaccounts" | "ai" | "feeds" | "privacy" => Some(Page::DataAccounts),
            "system" | "general" | "about" | "diagnostics" => Some(Page::System),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Hex(crate::editor::Swatch),
    Number(crate::editor::Control),
    PresetName,
    FindSetting,
    FindApp,
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    BluetoothLabel,
    Name,
    HomeText,
    Alias,
    BadgeColor,
    FolderName,
    DisplayColor(isize),
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Adjust(crate::editor::Control),
    HoverDelay,
    IndicatorWidth,
    IndicatorHeight,
    Thumbnail,
    IconSize,
    Spacing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    Design(crate::editor::Command),
    None,
    Open(What),
    /// Open a settings page on one of its tabs.
    Goto(Page, usize),
    /// Switch to a tab of the page that is already open.
    Section(usize),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    StartSwap(String, String),
    StartMove(String, i32),
    StartSortPins,
    StartOpen(u32),
    StartBack,
    StartUngroup(u32),
    StartRename(u32),
    StartRemoveFromFolder(u32, String),
    WinX,
    Eject(char),
    Airplane(bool),
    Hotspot(bool),
    Vpn(String, bool),
    AllDark(bool),
    Quiet(bool),
    Forget(String),
    AskForget(Option<String>),
    /// Copy the pinned apps of the Windows Start menu here, once.
    TakeStartPins,
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    EditButton(String),
    BluetoothEdit(String),
    RefreshAntigravity,
    Antigravity(bool),
    LinkProfile(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    CloseWindow(isize),
    CloseAllWindows,
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    /// Go on for five more minutes with what is over.
    Snooze,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    /// Copy the words in a picture.
    Words(String),
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    /// Type into the search box on the bar.
    SearchBar,
    Submit(Field),
    Slide(Slide),
    Result(usize),
    SearchFiles(bool),
    IndexFiles,
    SearchPage(isize),
    Session(Session),
    Wifi(bool),
    WifiScan,
    Bluetooth(bool),
    BluetoothDevice(String, bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Keyboard(os::keyboard::Profile),
    TouchKeyboard,
    Desktop,
    /// Press Caps Lock + Ctrl + Alt + S for the screenshot tool.
    Screenshot,
    WindowsNotifications,
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    /// Pick up a row in the taskbar settings or choose its destination.
    Arrange(Island),
    BalanceApps,
    Set(Change),
    Autostart(bool),
    ClaudeSetup,
    /// Ask the update server for a new version now.
    LookForUpdate,
    /// Download and install the new version now.
    Update,
    ColorPicker,
    NightLight,
    Quit,
    UninstallSelf,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn new(secs: i64, focus: bool) -> Timer {
        Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus }
    }
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    /// A file that was downloaded.
    File(String),
    Update,
    /// A timer that is over; whether it was one to focus.
    Timer(bool),
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// Something small that has just changed: a sign, what it is, and how it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Hint {
    pub glyph: char,
    pub what: String,
    pub how: &'static str,
    pub until: Instant,
}
/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    /// Something small that has just changed.
    Hint,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    Next(usize),
    Idle,
}

pub struct State {
    pub editor: crate::editor::Editor,
    pub displays: Vec<crate::context::DisplayInfo>,
    pub maximized: HashSet<isize>,
    pub pending_max: HashSet<isize>,
    pub scheduled: Option<bool>,
    pub missed_keys: Vec<u8>,
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    /// The fixed order of each app's window previews, so switching between them does not move them under the pointer.
    pub preview_order: HashMap<String, Vec<isize>>,
    /// The last picture of each window while it was visible, shown when it is minimized.
    pub snapshots: RefCell<HashMap<isize, Rc<Bitmap>>>,
    pub groups: smooth_core::groups::Groups,
    pub editing_button: Option<String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,
    pub keyboards: os::keyboard::Keyboards,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub ram: VecDeque<f32>,
    pub cpu_hot: bool,
    pub ram_hot: bool,
    pub adapters: Vec<(u32, String)>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    /// Active taskbar badge values reported through Windows' notification store.
    pub app_badges: Vec<os::notify::AppBadge>,
    /// Start pin being dragged and the candidate swap target; never written until drop.
    pub start_drag: Option<(String, Option<String>)>,
    /// Which Start folder is open, when one is.
    pub open_folder: Option<u32>,
    /// The Start folder whose name is being typed, if any.
    pub start_rename: Option<u32>,
    /// Removable drives shown in Quick settings.
    pub drives: Vec<os::drives::Drive>,
    /// Dark mode of Windows as the user asked for it.
    pub all_dark: bool,
    /// Wi-Fi network that was asked about forgetting.
    pub wifi_forget: Option<String>,
    /// Tray balloons are not necessarily recorded in Windows' notification database.
    pub balloon_notes: Vec<(os::notify::Note, os::tray::Icon)>,
    balloon_latest: HashMap<(isize, u32), u32>,
    next_balloon_id: u32,
    /// Notifications acknowledged by focusing their app, even if Windows keeps them in its history.
    pub seen_notes: HashSet<u32>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub hint: Option<Hint>,
    pub tray: Vec<os::tray::Icon>,
    pub tray_alerts: HashMap<String, Instant>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub editing_bluetooth: Option<String>,
    pub antigravity_error: Option<String>,
    pub antigravity_busy: bool,
    pub antigravity_plan: Option<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    /// Apps opened through Smooth, newest first: app id and time in seconds since 1970.
    pub recent_apps: Vec<(String, i64)>,
    /// What Windows remembers opening (UserAssist), read when Start opens.
    pub opened_apps: Vec<(String, i64)>,
    /// The search box on the bar has the keyboard.
    pub bar_search: bool,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub calendar_month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    /// The source and current destination of a move in Settings. Only a drop changes the file.
    pub arranging: Option<(Island, Island)>,
    pub results: Vec<Hit>,
    pub search_files: bool,
    pub search_page: usize,
    pub file_turn: u64,
    pub file_searching: bool,
    pub file_indexing: bool,
    pub file_indexed: bool,
    pub files: os::files::Update,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub claude_ready: bool,
    pub autostart: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            editor: Default::default(),
            displays: vec![],
            maximized: HashSet::new(),
            pending_max: HashSet::new(),
            scheduled: None,
            missed_keys: vec![],
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            preview_order: Default::default(),
            snapshots: Default::default(),
            groups: Default::default(),
            editing_button: None,
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            keyboards: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            ram: Default::default(),
            cpu_hot: false,
            ram_hot: false,
            adapters: vec![],
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            app_badges: vec![],
            start_drag: None,
            open_folder: None,
            start_rename: None,
            drives: Vec::new(),
            all_dark: false,
            wifi_forget: None,
            balloon_notes: vec![],
            balloon_latest: HashMap::new(),
            next_balloon_id: u32::MAX,
            seen_notes: HashSet::new(),
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            hint: None,
            tray: vec![],
            tray_alerts: HashMap::new(),
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            editing_bluetooth: None,
            antigravity_error: None,
            antigravity_busy: false,
            antigravity_plan: None,
            found: Default::default(),
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            recent_apps: vec![],
            opened_apps: vec![],
            bar_search: false,
            timer: None,
            tab: Tab::Stash,
            day: Date::of(now),
            month: false,
            calendar_month: true,
            drafts: Default::default(),
            field: None,
            arranging: None,
            results: vec![],
            search_files: false,
            search_page: 0,
            file_turn: 0,
            file_searching: false,
            file_indexing: false,
            file_indexed: os::files::index_ready(),
            files: Default::default(),
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            claude_ready: false,
            autostart: false,
        }
    }
    pub fn tray_icons(&self, width: f32) -> smooth_core::tray::Icons {
        // The arrow always has its own slot. A narrower screen must still reach every pin.
        let cell = self.cfg.tray.cell();
        let limit = self.cfg.tray.max_pins;
        let capacity = ((width * 0.18 / cell) as usize).saturating_sub(1).min(((width - 620.0) / cell) as usize);
        let capacity = if limit > 0 { capacity.min(limit as usize) } else { capacity };
        let live = self.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(n, i)| (n, i.pin_key.as_str()));
        let now = Instant::now();
        smooth_core::tray::Icons::with_attention(&self.cfg, live, capacity, |k| self.tray_alerts.get(k).is_some_and(|&t| t > now))
    }
    pub fn quiet(&self) -> bool {
        self.cfg.alerts.do_not_disturb || self.timer.as_ref().is_some_and(|t| t.focus && t.paused.is_none())
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    /// Remember that an app from the list of all apps was opened just now.
    pub fn touch_app(&mut self, id: &str) {
        if id.is_empty() || !self.apps.iter().any(|a| a.id == id) {
            return;
        }
        let now = os::util::now();
        self.recent_apps.retain(|(k, _)| k != id);
        self.recent_apps.insert(0, (id.to_string(), now));
        self.recent_apps.truncate(32);
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// The text a field shows, including what an input method is still composing.
    pub fn shown_draft(&self, f: Field) -> String {
        self.drafts.get(&f).map_or(String::new(), |t| t.display_text())
    }
    /// One query for instant apps, delayed file scans and returned snapshots. Reading only
    /// committed text here would leave IME users waiting for Enter before files are searched.
    pub fn search_query(&self) -> String {
        self.shown_draft(Field::Search).trim().to_string()
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let key = self.groups.buttons.get(key).map_or(key, |button| {
            if self.cfg.context.presentation {
                if let Some(browser) = button.browser {
                    // Keep profile avatars out of the taskbar and the window switcher.
                    return match browser {
                        smooth_core::groups::Browser::Chrome => "Chrome",
                        smooth_core::groups::Browser::Edge => "MSEdge",
                        smooth_core::groups::Browser::Brave => "Brave",
                    };
                }
            }
            self.cfg.bar.icons.get(&button.key).unwrap_or(&button.icon)
        });
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        self.sender_id(&n.aumid, &n.app)
    }
    fn sender_id(&self, id: &str, name: &str) -> String {
        if !id.is_empty() {
            let mut matches = self.wins.iter().filter(|w| w.aumid.eq_ignore_ascii_case(id)).filter_map(|w| self.owner.get(&w.hwnd));
            if let Some(first) = matches.next() {
                if matches.all(|other| other == first) {
                    return first.clone();
                }
            }
        }
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id.eq_ignore_ascii_case(id)).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name.eq_ignore_ascii_case(name))).map_or(id, |a| a.id.as_str()).to_owned()
    }
    pub fn button_key<'a>(&'a self, id: &'a str) -> &'a str {
        self.groups.buttons.get(id).map_or(id, |b| &b.key)
    }
    pub fn can_end(&self, id: &str, monitor: isize) -> bool {
        let local = self.own_only(monitor);
        let owns = |w: &os::wins::Win| (!local || w.monitor == monitor) && self.owner.get(&w.hwnd).is_some_and(|o| o == id);
        !self.wins.iter().filter(|w| owns(w)).any(|w| self.wins.iter().any(|other| other.pid == w.pid && !owns(other)))
            && !self.groups.buttons.get(id).is_some_and(|b| b.browser.is_some() || b.profile)
    }
    pub fn target(&self, id: &str) -> Option<String> {
        if let Some(b) = self.groups.buttons.get(id) {
            return b.launch.clone();
        }
        if ["window:", "hosted:", "unknown:", "browser:", "profile:", "folder:"].iter().any(|p| id.starts_with(p)) {
            return None;
        }
        Some(id.to_string())
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(name) = id.strip_prefix("folder:") {
            return if self.cfg.context.presentation { smooth_core::i18n::tr("Icon folder").into() } else { name.into() };
        }
        let key = self.button_key(id);
        if self.cfg.context.presentation {
            if let Some(browser) = self.groups.buttons.get(id).and_then(|b| b.browser) {
                return browser.name().into();
            }
        } else if let Some(name) = self.cfg.bar.grouping.aliases.get(key) {
            return name.clone();
        }
        let mut id = id;
        if let Some(button) = self.groups.buttons.get(id) {
            if let Some(browser) = button.browser {
                if !button.badge.is_empty() {
                    return format!("{} · {} {}", browser.name(), smooth_core::i18n::tr("Profile"), button.badge);
                }
                if button.key.starts_with("browser:") {
                    return browser.name().into();
                }
            }
            id = &button.icon;
        }
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && self.display(monitor).and_then(|d| d.local_apps).unwrap_or(b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen, before collapsing user-created folders.
    pub fn members_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    pub fn folder_on(&self, name: &str, monitor: isize) -> Vec<Task> {
        let folders = &self.cfg.bar.grouping.folders;
        self.members_on(monitor).into_iter().filter(|t| folders.get(self.button_key(&t.id)).is_some_and(|v| v == name)).collect()
    }
    /// A folder occupies the first member's position without changing the pin order.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        let tasks = self.members_on(monitor);
        let folders = &self.cfg.bar.grouping.folders;
        if folders.is_empty() {
            return tasks;
        }
        let mut result: Vec<Task> = Vec::with_capacity(tasks.len());
        for mut task in tasks {
            if let Some(name) = folders.get(self.button_key(&task.id)) {
                task.id = format!("folder:{name}");
                if let Some(folder) = result.iter_mut().find(|b| b.id == task.id) {
                    folder.windows.append(&mut task.windows);
                    folder.pinned |= task.pinned;
                    continue;
                }
            }
            result.push(task);
        }
        result
    }
    /// The same membership as members_on, in front-to-back order. A local pin with no
    /// windows must never close or minimize an instance on another monitor.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let local = self.own_only(monitor);
        self.wins.iter().filter(|w| (!local || w.monitor == monitor) && self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect()
    }
    /// The windows of an app in the fixed order its previews keep while the pointer switches between them.
    pub fn preview_windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let mut list = self.windows_on(id, monitor);
        if let Some(order) = self.preview_order.get(id) {
            let rank = |h: isize| order.iter().position(|x| *x == h).unwrap_or(usize::MAX);
            list.sort_by_key(|w| rank(w.hwnd));
        }
        list
    }
    pub fn disk(&self) -> Option<&os::stats::Disk> {
        match self.cfg.bar.widgets.drive.chars().next() {
            None => self.stats.disks.first(),
            Some(letter) => self.stats.disks.iter().find(|d| d.letter == letter),
        }
    }

    pub fn network_rate(&self) -> (f64, f64) {
        let samples = (self.cfg.bar.widgets.average as usize).min(self.traffic.len());
        if samples < 2 {
            return (self.stats.down, self.stats.up);
        }
        let down = self.traffic.iter().rev().take(samples).map(|v| v.0 as f64).sum::<f64>();
        let up = self.traffic.iter().rev().take(samples).map(|v| v.1 as f64).sum::<f64>();
        (down / samples as f64, up / samples as f64)
    }

    /// The media player is sitting immediately right of the Dock's search box.
    pub fn media_docked(&self, monitor: isize, width: f32) -> bool {
        let bar = &self.cfg.bar;
        bar.media_after_search && !self.edge(monitor).vertical() && bar.search_shown(width) && self.shows_on(monitor, Island::Media) && self.widget_ready(Island::Media)
    }
    pub fn widget_ready(&self, i: Island) -> bool {
        let prefs = &self.cfg.bar.widgets;
        match i {
            Island::Media => !self.cfg.context.presentation && self.track.as_ref().is_some_and(|t| t.playing || prefs.keep_paused),
            Island::Timer => self.timer.is_some() || prefs.keep_timer,
            Island::Disk => !prefs.hide_absent || self.disk().is_some(),
            Island::Ai => !prefs.hide_ai || crate::views::bar::on_bar(self).next().is_some(),
            Island::Network if prefs.quiet_kb > 0 => self.traffic.len() < 3 || self.traffic.iter().rev().take(3).any(|(a, b)| a + b >= prefs.quiet_kb as f32 * 1024.0),
            _ => true,
        }
    }
    pub fn home_in_row(&self) -> bool {
        match self.cfg.bar.home_tile.mode {
            HomeMode::Greeting | HomeMode::Icon => true,
            HomeMode::Activity => !matches!(self.pill(), Pill::Idle | Pill::Toast | Pill::Volume | Pill::Shot | Pill::Code),
            HomeMode::Hidden => false,
        }
    }
    pub fn home_popup(&self) -> bool {
        !self.home_in_row() && self.cfg.bar.home_tile.transient != Popups::Off && matches!(self.pill(), Pill::Toast | Pill::Volume | Pill::Shot | Pill::Code)
    }
    pub fn pill(&self) -> Pill {
        let tile = &self.cfg.bar.home_tile;
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if self.cfg.context.presentation {
            if tile.timer && !self.cfg.bar.shows(Island::Timer) && self.timer.is_some() {
                Pill::Timer
            } else {
                Pill::Idle
            }
        } else if self.hint.as_ref().is_some_and(|h| h.until > now) {
            Pill::Hint
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if tile.timer && !self.cfg.bar.shows(Island::Timer) && self.timer.is_some() {
            Pill::Timer
        } else if tile.player && !self.cfg.bar.shows(Island::Media) && self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some(i) = self.next_event().filter(|_| tile.events) {
            Pill::Next(i)
        } else if tile.agents && !self.busy_agents().is_empty() {
            Pill::Agents
        } else if tile.player && !self.cfg.bar.shows(Island::Media) && tile.paused && self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    fn is_muted(&self, aumid: &str) -> bool {
        !aumid.is_empty() && self.cfg.alerts.muted.iter().any(|m| m.eq_ignore_ascii_case(aumid))
    }
    fn identity_exe<'a>(&'a self, id: &'a str) -> Option<&'a str> {
        if id.is_empty() {
            return None;
        }
        if let Some(app) = self.apps.iter().find(|a| a.id.eq_ignore_ascii_case(id) && !a.target.is_empty()) {
            return Some(&app.target);
        }
        std::path::Path::new(id).extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")).then_some(id)
    }
    fn identity_matches_task(&self, aumid: &str, app_name: &str, sender: &str, t: &Task) -> bool {
        if t.id.starts_with("folder:") {
            return false;
        }
        if !sender.is_empty() && t.id.eq_ignore_ascii_case(sender) || !aumid.is_empty() && t.id.eq_ignore_ascii_case(aumid) {
            return true;
        }
        if t.id.starts_with("window:") {
            return false;
        }
        let button = self.groups.buttons.get(&t.id);
        let matches_ref = |r: &str| !r.is_empty() && (!sender.is_empty() && r.eq_ignore_ascii_case(sender) || !aumid.is_empty() && r.eq_ignore_ascii_case(aumid));
        if let Some(b) = button.filter(|b| b.profile) {
            return b.pins.iter().any(|p| matches_ref(p))
                || !aumid.is_empty() && t.windows.iter().any(|h| self.wins.iter().find(|w| w.hwnd == *h).is_some_and(|w| w.aumid.eq_ignore_ascii_case(aumid)));
        }
        if let Some(b) = button {
            if matches_ref(&b.key) || matches_ref(&b.icon) || b.launch.as_deref().is_some_and(matches_ref) || b.pins.iter().any(|p| matches_ref(p)) {
                return true;
            }
        }
        let note_exe = self.identity_exe(sender).or_else(|| self.identity_exe(aumid));
        let win_matches = |w: &os::wins::Win| {
            !aumid.is_empty() && (w.aumid.eq_ignore_ascii_case(aumid) || w.exe.eq_ignore_ascii_case(aumid)) || note_exe.is_some_and(|exe| !w.exe.is_empty() && w.exe.eq_ignore_ascii_case(exe))
        };
        if t.windows.iter().any(|h| self.wins.iter().find(|w| w.hwnd == *h).is_some_and(win_matches)) {
            return true;
        }
        if let Some(note_exe) = note_exe {
            if self.identity_exe(&t.id).is_some_and(|exe| exe.eq_ignore_ascii_case(note_exe))
                || button.and_then(|b| b.launch.as_deref()).and_then(|l| self.identity_exe(l)).is_some_and(|exe| exe.eq_ignore_ascii_case(note_exe))
            {
                return true;
            }
        }
        !app_name.is_empty() && self.apps.iter().find(|a| a.id.eq_ignore_ascii_case(&t.id)).is_some_and(|a| a.name.eq_ignore_ascii_case(app_name))
    }
    pub fn note_matches_task(&self, n: &os::notify::Note, t: &Task) -> bool {
        if self.is_zalo_task(t) && self.is_zalo_note(n) {
            return true;
        }
        let sender = self.sender(n);
        self.identity_matches_task(&n.aumid, &n.app, &sender, t)
    }
    fn badge_matches_task(&self, b: &os::notify::AppBadge, t: &Task) -> bool {
        if self.is_zalo_task(t) && self.is_zalo_name(&b.aumid) {
            return true;
        }
        let sender = self.sender_id(&b.aumid, "");
        self.identity_matches_task(&b.aumid, "", &sender, t)
    }
    fn task_active(&self, t: &Task) -> bool {
        t.windows.contains(&self.active) || self.is_zalo_task(t) && self.zalo_active()
    }
    /// Unread notifications, Windows badges, waiting agents, or window-flash attention for one task.
    pub fn task_notice(&self, t: &Task) -> AppNotice {
        let mut count = 0usize;
        let mut dot = t.windows.iter().any(|w| self.attention.contains(w));
        if !self.task_active(t) {
            count = self.notes.iter().filter(|n| !self.seen_notes.contains(&n.id) && !self.is_muted(&n.aumid) && self.note_matches_task(n, t)).count();
        }
        let mut badge_count = 0usize;
        for b in &self.app_badges {
            if self.is_muted(&b.aumid) || !self.badge_matches_task(b, t) {
                continue;
            }
            match b.value {
                smooth_core::toast::BadgeValue::Count(n) => badge_count = badge_count.max(n as usize),
                smooth_core::toast::BadgeValue::Alert => dot = true,
            }
        }
        count = count.max(badge_count);
        if !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) {
            count = count.saturating_add(self.agents.iter().flatten().filter(|a| a.phase.waits()).count());
        }
        AppNotice::from_parts(count, dot)
    }
    /// Same as `task_notice`, expanding icon folders across their members on `monitor`.
    pub fn task_notice_on(&self, t: &Task, monitor: isize) -> AppNotice {
        let Some(folder) = t.id.strip_prefix("folder:") else {
            return self.task_notice(t);
        };
        let mut notice = AppNotice::from_parts(0, t.windows.iter().any(|w| self.attention.contains(w)));
        for member in self.folder_on(folder, monitor) {
            notice = notice.combine(self.task_notice(&member));
        }
        notice
    }
    /// Does a program want the user?
    #[cfg(test)]
    pub fn alert(&self, t: &Task) -> bool {
        self.task_notice(t).is_some()
    }
    fn zalo_active(&self) -> bool {
        self.wins.iter().any(|w| w.hwnd == self.active && self.is_zalo_window(w))
    }
    fn note_matches_active(&self, n: &os::notify::Note) -> bool {
        if self.active == 0 {
            return false;
        }
        let Some(win) = self.wins.iter().find(|w| w.hwnd == self.active) else {
            return false;
        };
        if self.is_zalo_window(win) && self.is_zalo_note(n) {
            return true;
        }
        if let Some(owner) = self.owner.get(&self.active) {
            if let Some(task) = self.tasks.iter().find(|t| t.id == *owner) {
                return self.note_matches_task(n, task);
            }
            let sender = self.sender(n);
            if owner.eq_ignore_ascii_case(&sender) || !n.aumid.is_empty() && owner.eq_ignore_ascii_case(&n.aumid) {
                return true;
            }
        }
        if !n.aumid.is_empty() && (win.aumid.eq_ignore_ascii_case(&n.aumid) || win.exe.eq_ignore_ascii_case(&n.aumid)) {
            return true;
        }
        let sender = self.sender(n);
        !win.exe.is_empty() && self.identity_exe(&sender).or_else(|| self.identity_exe(&n.aumid)).is_some_and(|exe| win.exe.eq_ignore_ascii_case(exe))
    }
    pub fn acknowledge_active_notes(&mut self) {
        self.seen_notes.retain(|id| self.notes.iter().any(|n| n.id == *id));
        let ids: Vec<_> = self.notes.iter().filter(|n| self.note_matches_active(n)).map(|n| n.id).collect();
        self.seen_notes.extend(ids);
    }
    pub fn remember_balloon(&mut self, mut note: os::notify::Note, icon: os::tray::Icon) -> os::notify::Note {
        while self.notes.iter().any(|n| n.id == self.next_balloon_id) {
            self.next_balloon_id = self.next_balloon_id.saturating_sub(1).max(1);
        }
        note.id = self.next_balloon_id;
        self.next_balloon_id = self.next_balloon_id.saturating_sub(1).max(1);
        self.balloon_latest.insert((icon.hwnd, icon.uid), note.id);
        self.balloon_notes.insert(0, (note.clone(), icon));
        if self.balloon_notes.len() > 100 {
            if let Some((old, _)) = self.balloon_notes.pop() {
                self.notes.retain(|n| n.id != old.id);
            }
        }
        self.notes.insert(0, note.clone());
        self.acknowledge_active_notes();
        note
    }
    pub fn balloon_target(&self, id: u32) -> Option<os::tray::Icon> {
        let (_, icon) = self.balloon_notes.iter().find(|(n, _)| n.id == id)?;
        (self.balloon_latest.get(&(icon.hwnd, icon.uid)) == Some(&id) && self.tray.iter().any(|i| i.hwnd == icon.hwnd && i.uid == icon.uid && i.pin_key == icon.pin_key)).then(|| icon.clone())
    }
    pub fn with_balloon_notes(&self, mut windows: Vec<os::notify::Note>) -> Vec<os::notify::Note> {
        windows.extend(self.balloon_notes.iter().map(|(n, _)| n.clone()));
        windows
    }
    /// Whether a window or text belongs to Zalo.
    pub fn is_zalo_name(&self, s: &str) -> bool {
        s.to_lowercase().contains("zalo")
    }
    pub fn is_zalo_window(&self, w: &os::wins::Win) -> bool {
        self.is_zalo_name(&w.aumid) || self.is_zalo_name(&w.exe) || self.is_zalo_name(&w.title) && w.exe.is_empty()
    }
    pub fn is_zalo_task(&self, t: &Task) -> bool {
        self.is_zalo_name(&t.id)
            || self.is_zalo_name(&self.app_name(&t.id))
            || self.app(&t.id).is_some_and(|a| self.is_zalo_name(&a.target) || self.is_zalo_name(&a.name))
            || t.windows.iter().any(|h| self.wins.iter().find(|w| w.hwnd == *h).is_some_and(|w| self.is_zalo_window(w)))
            || t.windows.iter().any(|h| self.owner.get(h).is_some_and(|id| self.is_zalo_name(id) || self.is_zalo_name(&self.app_name(id))))
    }
    pub fn is_zalo_note(&self, n: &os::notify::Note) -> bool {
        let sender = self.sender(n);
        self.is_zalo_name(&n.app) || self.is_zalo_name(&n.aumid) || self.is_zalo_name(&sender) || self.app(&sender).is_some_and(|a| self.is_zalo_name(&a.target) || self.is_zalo_name(&a.name))
    }
    /// An event starting within the hour.
    fn next_event(&self) -> Option<usize> {
        self.events.iter().position(|e| !e.all_day && e.start >= self.now - 300 && e.start <= self.now + 3600)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, URL, own-event index.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), e.url.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_previews_keep_their_order_when_switching_between_them() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        for hwnd in [30, 10, 20, 99] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: "chrome".into(), exe: String::new(), pid: 1, minimized: false, monitor: 1 });
            st.owner.insert(hwnd, "chrome".into());
        }
        st.preview_order.insert("chrome".into(), vec![10, 20, 30]);
        let order = |st: &State| st.preview_windows_on("chrome", 1).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!(order(&st), [10, 20, 30, 99]);
        // Activating another window brings it to the front of z-order; the previews stay put.
        st.wins.reverse();
        assert_eq!(order(&st), [10, 20, 30, 99]);
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert!(windows(&st, "b", 2).is_empty(), "a screen-local action cannot affect a different monitor");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        st.cfg.bar.grouping.folders.insert("a".into(), "Desk".into());
        st.cfg.bar.grouping.folders.insert("b".into(), "Desk".into());
        assert_eq!(shown(&st, 1), "pin0 folder:Desk2");
        assert_eq!(shown(&st, 2), "folder:Desk1");
        assert_eq!(st.folder_on("Desk", 1).len(), 2);
        assert_eq!(st.folder_on("Desk", 2)[0].windows, [11]);
        assert!(st.target("folder:Desk").is_none());
        assert_eq!(windows(&st, "a", 1), [10]);
        st.cfg.bar.grouping.folders.clear();
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), url: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn zalo_notification_targets_zalo_windows_only() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        st.wins.push(os::wins::Win { hwnd: 7, title: "Zalo".into(), aumid: String::new(), exe: r"C:\Users\PC\AppData\Local\Programs\Zalo\Zalo.exe".into(), pid: 1, minimized: false, monitor: 1 });
        st.wins.push(os::wins::Win { hwnd: 8, title: "Chrome".into(), aumid: "Chrome".into(), exe: r"C:\Chrome\chrome.exe".into(), pid: 1, minimized: false, monitor: 1 });
        st.owner.insert(7, "Zalo.exe".into());
        assert!(st.is_zalo_window(&st.wins[0]));
        assert!(!st.is_zalo_window(&st.wins[1]));
        let task = |id: &str, windows: &[isize]| Task { id: id.into(), windows: windows.to_vec(), pinned: false };
        assert!(st.is_zalo_task(&task("Zalo.exe", &[7])));
        assert!(!st.is_zalo_task(&task("chrome", &[8])));
        let note = |app: &str, aumid: &str| os::notify::Note { id: 1, app: app.into(), aumid: aumid.into(), title: "New message".into(), body: "hello".into(), at: 0, face: None, link: None };
        assert!(st.is_zalo_note(&note("Zalo", "Zalo")));
        assert!(st.is_zalo_note(&note("", "com.vng.zalo")));
        assert!(!st.is_zalo_note(&note("Chrome", "Chrome")));
        let pinned = task("Zalo.exe", &[]);
        st.notes = vec![note("Zalo", "com.vng.zalo")];
        // The initial Windows snapshot has no "new" IDs and Zalo may have no visible window.
        assert!(st.alert(&pinned));
        assert!(!st.alert(&task("chrome", &[8])));
        st.active = 7;
        st.acknowledge_active_notes();
        assert!(!st.alert(&pinned));
        st.active = 8;
        assert!(!st.alert(&pinned));
        let mut next = note("Zalo", "com.vng.zalo");
        next.id = 2;
        st.notes.push(next);
        assert!(st.alert(&pinned));
        assert_eq!(st.task_notice(&pinned), AppNotice::Count(1));
        st.cfg.alerts.muted.push("com.vng.zalo".into());
        assert!(!st.alert(&pinned));
        st.cfg.alerts.muted.clear();
        st.notes.clear();
        st.acknowledge_active_notes();
        assert!(!st.alert(&pinned));
        assert!(st.seen_notes.is_empty());
    }

    #[test]
    fn app_notices_count_unread_notes_windows_badges_and_folders() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        let win = |hwnd, title: &str, aumid: &str, exe: &str| os::wins::Win { hwnd, title: title.into(), aumid: aumid.into(), exe: exe.into(), pid: 1, minimized: false, monitor: 1 };
        st.wins.push(win(10, "Telegram", "Telegram.Desktop", r"C:\Apps\Telegram\Telegram.exe"));
        st.wins.push(win(20, "Discord", "com.squirrel.Discord.Discord", r"C:\Apps\Discord\Discord.exe"));
        st.owner.insert(10, "Telegram.Desktop".into());
        st.owner.insert(20, "com.squirrel.Discord.Discord".into());
        let tg = Task { id: "Telegram.Desktop".into(), windows: vec![10], pinned: true };
        let dc = Task { id: "com.squirrel.Discord.Discord".into(), windows: vec![20], pinned: true };
        st.tasks = vec![tg.clone(), dc.clone()];
        let note = |id, app: &str, aumid: &str| os::notify::Note { id, app: app.into(), aumid: aumid.into(), title: "Ping".into(), body: "Hi".into(), at: id as i64, face: None, link: None };
        st.notes = vec![note(1, "Telegram", "Telegram.Desktop"), note(2, "Telegram", r"C:\Apps\Telegram\Telegram.exe"), note(3, "Discord", "com.squirrel.Discord.Discord")];
        assert_eq!(st.task_notice(&tg), AppNotice::Count(2));
        assert_eq!(st.task_notice(&dc), AppNotice::Count(1));
        assert_eq!(AppNotice::Count(105).label().as_deref(), Some("99+"));
        // Focusing Telegram clears Telegram's toast count without clearing Discord's.
        st.active = 10;
        st.acknowledge_active_notes();
        assert_eq!(st.task_notice(&tg), AppNotice::None);
        assert_eq!(st.task_notice(&dc), AppNotice::Count(1));
        // Windows native numeric badge overrides a smaller toast count and survives focus.
        st.app_badges = vec![os::notify::AppBadge { aumid: "com.squirrel.Discord.Discord".into(), value: smooth_core::toast::BadgeValue::Count(5) }];
        assert_eq!(st.task_notice(&dc), AppNotice::Count(5));
        // A flashing window without counts falls back to a dot alert.
        st.attention.insert(10);
        assert_eq!(st.task_notice(&tg), AppNotice::Dot);
        // Folders combine member counts across the monitor.
        st.cfg.bar.grouping.folders.insert(tg.id.clone(), "Chat".into());
        st.cfg.bar.grouping.folders.insert(dc.id.clone(), "Chat".into());
        let folder = Task { id: "folder:Chat".into(), windows: vec![10, 20], pinned: true };
        assert_eq!(st.task_notice_on(&folder, 1), AppNotice::Count(5));
    }

    #[test]
    fn tray_balloon_history_survives_windows_snapshots_and_targets_only_the_latest() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: smooth_core::config::Lang::En, accent: None });
        let note = |id| os::notify::Note { id, app: "Zalo".into(), aumid: "com.vng.zalo".into(), title: "Message".into(), body: "Test".into(), at: 1, face: None, link: None };
        let mut icon = os::tray::Icon::default();
        icon.hwnd = 7;
        icon.uid = 2;
        icon.pin_key = "app:zalo:2".into();
        st.tray.push(icon.clone());
        // Even an unlikely high Windows ID must not collide with local IDs.
        st.notes.push(note(u32::MAX));
        let first = st.remember_balloon(note(0), icon.clone());
        assert_ne!(first.id, u32::MAX);
        assert!(st.balloon_target(first.id).is_some());
        assert_eq!(st.with_balloon_notes(vec![]).len(), 1);
        let latest = st.remember_balloon(note(0), icon.clone());
        assert_ne!(first.id, latest.id);
        assert!(st.balloon_target(first.id).is_none());
        assert!(st.balloon_target(latest.id).is_some());
        st.balloon_notes.retain(|(n, _)| n.id != latest.id);
        // Dismissing the newest record must not make an older callback appear current.
        assert!(st.balloon_target(first.id).is_none());
        for _ in 0..110 {
            st.remember_balloon(note(0), icon.clone());
        }
        assert_eq!(st.balloon_notes.len(), 100);
        st.tray.clear();
        let newest = st.balloon_notes[0].0.id;
        assert!(st.balloon_target(newest).is_none());
    }
}
