use super::anim;
use super::dialogs::{
    file_error_text, AddDialog, AddRequest, AddResult, ChecksumDialog, CloseChoice, MediaPick, CloseDialog, DeleteDialog, QueueDialog, RefreshDialog, RenameDialog,
    RefreshOutcome, SettingsDialog,
};
use super::tray::Tray;
use super::theme::{self, Palette};
use super::toasts::{ToastAction, ToastKind, Toasts};
use crate::engine::{AddOptions, Engine, Event, StateTrouble};
use crate::i18n::{self, tr, trf, Language};
use crate::model::*;
use crate::sound::Tone;
use crate::util;
use egui::{pos2, vec2, Color32, Context, Frame, Id, Key, LayerId, Margin, Order, Rect, Stroke, ViewportCommand};
use std::collections::{HashMap, HashSet};

pub(crate) const SIDEBAR_W: f32 = 228.0;
/// Sidebar width in narrow windows: icons only.
pub(crate) const SIDEBAR_NARROW_W: f32 = 64.0;
/// Below this window width the sidebar folds to icons.
const NARROW_WINDOW: f32 = 900.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Filter {
    All,
    Active,
    Completed,
    Unfinished,
    Category(Category),
    Queue(u64),
    /// Downloads with this tag (`model::tag_id`).
    Tag(u64),
    /// A saved view (its index in Settings' views); the list uses the view's own choice.
    View(u16),
}

impl Filter {
    /// How a view saves its sidebar choice.
    pub(crate) fn key(self) -> String {
        match self {
            Filter::All | Filter::View(_) => "all".into(),
            Filter::Active => "active".into(),
            Filter::Completed => "completed".into(),
            Filter::Unfinished => "unfinished".into(),
            Filter::Category(c) => format!("cat:{c:?}"),
            Filter::Queue(q) => format!("queue:{q}"),
            Filter::Tag(t) => format!("tag:{t}"),
        }
    }

    pub(crate) fn from_key(k: &str) -> Filter {
        match k {
            "active" => Filter::Active,
            "completed" => Filter::Completed,
            "unfinished" => Filter::Unfinished,
            _ => {
                if let Some(c) = k.strip_prefix("cat:") {
                    // "cat:Custom(3)" for the user's own (gone since: all downloads).
                    Category::all().into_iter().find(|x| format!("{x:?}") == c).map_or(Filter::All, Filter::Category)
                } else if let Some(q) = k.strip_prefix("queue:").and_then(|q| q.parse().ok()) {
                    Filter::Queue(q)
                } else if let Some(t) = k.strip_prefix("tag:").and_then(|t| t.parse().ok()) {
                    Filter::Tag(t)
                } else {
                    Filter::All
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SortKey {
    Name,
    Size,
    Progress,
    Speed,
    Status,
    Added,
}

impl SortKey {
    /// The column the number in `Settings::sort_column` stands for.
    fn from_number(n: u8) -> Self {
        [Self::Name, Self::Size, Self::Progress, Self::Speed, Self::Status].get(n as usize).copied().unwrap_or(Self::Added)
    }
}

pub(crate) use super::rows::{status_color, RowCache, RowData};

/// A file's folder and name ("Films\holiday.mp4"), for a toast: a full path would lose its
/// end, which is the part that matters.
fn short_path(p: &std::path::Path) -> String {
    let name = p.file_name().unwrap_or_default();
    match p.parent().and_then(|d| d.file_name()) {
        Some(folder) => std::path::Path::new(folder).join(name).display().to_string(),
        None => p.display().to_string(),
    }
}

pub(crate) enum Action {
    /// The keyboard shortcuts list (Ctrl+/).
    ShowShortcuts,
    /// Settings, opened on a tab.
    OpenSettingsTab(usize),
    /// Settings → General at the imports from other programs and browsers.
    OpenImport,
    /// Settings → About with the release notes unfolded (the toast after an update).
    OpenWhatsNew,
    Start(Vec<u64>),
    Pause(Vec<u64>),
    Restart(Vec<u64>),
    /// Remove from the list right away (files kept), with Undo on a toast.
    Remove(Vec<u64>),
    /// The confirmation dialog, for deleting the files too (true pre-ticks that).
    AskDelete(Vec<u64>, bool),
    /// Give a stopped or failed download a new link.
    RefreshLink(u64),
    Mirrors(u64),
    /// Drop a waiting download just before (false) or after the other in its queue.
    PlaceInQueue(u64, u64, bool),
    ConfirmDelete(Vec<u64>, bool),
    OpenFile(u64),
    OpenFolder(u64),
    /// Windows' "Open with" chooser for a finished download's file.
    OpenWith(u64),
    /// The dialog that renames or moves a finished download's file.
    RenameFile(u64),
    /// Point at the file of a finished download that was moved or renamed elsewhere.
    LocateFile(u64),
    /// Pick a folder and move the finished files among these into it.
    MoveFiles(Vec<u64>),
    /// Put the finished files among these on the clipboard, as Explorer's Copy does.
    CopyFiles(Vec<u64>),
    /// Copy where these downloads' files are (one path per line).
    CopyPath(Vec<u64>),
    CopyLink(Vec<u64>),
    MoveToQueue(Vec<u64>, u64),
    MoveInQueue(u64, crate::model::QueueMove),
    Add(AddRequest),
    OpenAdd,
    OpenSettings,
    OpenQueues,
    OpenTidy,
    StartQueue(u64),
    StopQueue(u64),
    /// Stop the queue once what it is downloading has finished.
    DrainQueue(u64),
    /// Pause everything until then (Unix seconds).
    PauseFor(i64),
    EndPause,
    /// "Download in order" on or off.
    InOrder(Vec<u64>, bool),
    /// Open a media file that is still downloading in order.
    PlayNow(u64),
    /// Lets a group's downloads go their own ways again.
    Ungroup(Vec<u64>),
    ToggleDetails,
    /// Select it and open the details panel on its Log tab.
    ShowLog(u64),
    /// Hash a finished download again against its checksum.
    CheckAgain(u64),
    /// Copy its expected checksum.
    CopyChecksum(u64),
    /// Ask for the checksum a finished file should have, then check it.
    AskChecksum(u64),
    /// Copy what is worth pasting into an issue about a failed download.
    CopyReport(u64),
    /// "Watch for new versions" on or off.
    Watch(Vec<u64>, bool),
    /// Download the newer version found for a watched download.
    GetNewer(u64),
    /// Ask GitHub about a watched download without waiting for the daily check.
    CheckNewer(Vec<u64>),
}

pub struct App {
    pub(crate) engine: Engine,
    pub(crate) settings: Settings,
    pub(crate) queues: Vec<Queue>,
    pub(crate) filter: Filter,
    pub(crate) search: String,
    pub(crate) sort: (SortKey, bool),
    pub(crate) selected: HashSet<u64>,
    pub(crate) anchor: Option<u64>,
    /// Keyboard cursor in the list (arrow keys move it; Shift extends from `anchor`).
    pub(crate) cursor: Option<u64>,
    /// A row the list should scroll into view on the next frame.
    pub(crate) scroll_to: Option<u64>,
    /// A row to keep above the bottom of the list while its view changes height (the details
    /// panel sliding open or being resized); applied in the same frame, without a scroll animation.
    pub(crate) keep_in_view: Option<u64>,
    /// The list's scroll position, view height, content height and the screen top of its
    /// content, as of the last frame.
    pub(crate) list_scroll: Option<[f32; 4]>,
    pub(crate) cache: RowCache,
    pub(crate) seen: HashMap<u64, f64>,
    pub(crate) removing: HashMap<u64, (f64, bool)>,
    /// Removed downloads that Undo can still bring back: (batch id, records), newest last.
    undo_batches: Vec<(u64, Vec<(DownloadRecord, bool)>)>,
    next_undo: u64,
    /// The clipboard's number when "Copy SHA-256" was asked for, and a hash that is ready but
    /// waits on its toast button because something else has been copied since.
    hash_clip: u32,
    hash_held: String,
    pub(crate) actions: Vec<Action>,
    pub(crate) add_dialog: Option<AddDialog>,
    pub(crate) settings_dialog: Option<SettingsDialog>,
    pub(crate) queue_dialog: Option<QueueDialog>,
    pub(crate) delete_dialog: Option<DeleteDialog>,
    refresh_dialog: Option<RefreshDialog>,
    rename_dialog: Option<RenameDialog>,
    checksum_dialog: Option<ChecksumDialog>,
    mirrors_dialog: Option<super::dialogs::MirrorsDialog>,
    /// Files being moved together ("Move to folder…"): progress, the folder, when it started,
    /// and whether "Moving…" has been shown.
    move_batch: Option<(std::sync::Arc<parking_lot::Mutex<crate::engine::MoveBatch>>, std::path::PathBuf, std::time::Instant, bool)>,
    /// The window had focus last frame (files are looked for again when it gets it back).
    was_focused: bool,
    /// Column layout while a header is being dragged (saved on release).
    pub(crate) col_override: Option<Vec<ColumnPref>>,
    /// A finished row being dragged out of the window (handled after the list is drawn).
    pub(crate) drag_out: Option<u64>,
    /// Windows' icons for finished files.
    pub(crate) file_icons: super::icons::FileIcons,
    /// Where finished zips were unpacked this session (for the notification's button).
    extracted: HashMap<u64, std::path::PathBuf>,
    /// Jump-list tasks and taskbar preview buttons, handed over from the window procedure.
    commands: std::sync::Arc<std::sync::Mutex<Vec<u32>>>,
    /// The state of the global shortcut last asked of Windows.
    hotkey_set: Option<bool>,
    /// The language the jump list was last written in.
    jump_lang: Option<Language>,
    /// Downloads were running last frame; when the last one finished (for "all done").
    pub(crate) was_running: bool,
    pub(crate) last_completed_at: f64,
    /// The logo's "all done" moment started then.
    pub(crate) done_at: Option<f64>,
    /// Speed record: since when the total speed has been above the best, the best this
    /// session, and when the "New best" chip last showed (its speed).
    pub(crate) record_since: Option<f64>,
    pub(crate) best_speed: f64,
    pub(crate) record_shown: Option<(f64, f64)>,
    /// Where each visible row was drawn this frame, and the toolbar bin (removals fly there).
    pub(crate) row_rects: HashMap<u64, egui::Rect>,
    pub(crate) bin_rect: Option<egui::Rect>,
    /// This frame's row highlights, waiting to be painted under the trail.
    pub(crate) row_fills: Vec<egui::Shape>,
    pub(crate) bin_bump_at: f64,
    /// Removed rows flying to the bin: (from, category, start).
    pub(crate) ghosts: Vec<(egui::Rect, crate::model::Category, f64)>,
    /// New downloads flying from the dialog's button into their rows: (id, from, start,
    /// category, name). The row appears in place as its card lands.
    pub(crate) launches: Vec<(u64, egui::Rect, f64, crate::model::Category, String)>,
    /// Where a launching row's file icon will be drawn, while the row waits for its card.
    pub(crate) launch_targets: HashMap<u64, egui::Pos2>,
    /// Brings the list to rest on whole rows, and where its rows and headings start.
    pub(crate) detent: super::detent::Detent,
    pub(crate) list_edges: Vec<f32>,
    /// Rows delivered by a card: they don't slide in as other new rows do.
    pub(crate) flown: std::collections::HashSet<u64>,
    /// The add dialog's button, until the next Add action uses it.
    pending_launch: Option<egui::Rect>,
    /// Where the trail leaves the toolbar's Add button (the foot of its circle).
    pub(crate) add_foot: f32,
    /// New downloads the accent is running down the trail to, and when it set off.
    pub(crate) trail_run: Option<(Vec<u64>, f64)>,
    /// A download just added, to scroll into view once it reaches the list (until the time).
    pub(crate) pending_reveal: Option<(u64, f64)>,
    /// Text typed in the right-click menu's "New tag" box.
    pub(crate) new_tag: String,
    /// The tags in use, for the right-click menu.
    pub(crate) cache_tags: Vec<(String, usize)>,
    /// The list's extra filters (size, date added, site).
    pub(crate) smart: crate::model::SmartFilter,
    /// The filter bar is open.
    pub(crate) filter_bar: bool,
    /// The name typed for "Save view".
    pub(crate) view_name: String,
    /// A failure shown under the wordmark for a moment: (download, name, until).
    pub(crate) brand_fail: Option<(u64, String, f64)>,
    /// The last finished download, worked out when the list changes: (rows rev, id).
    pub(crate) brand_last: Option<(u64, Option<u64>)>,
    /// What clicking the line under the wordmark does: (download, open it).
    pub(crate) brand_target: Option<(u64, bool)>,
    /// The command palette (Ctrl+K), while open: (query, highlighted row, opened at).
    pub(crate) palette: Option<(String, usize, f64)>,
    /// When the palette began fading out (it stays drawn, without taking input, until gone).
    pub(crate) palette_closing: Option<f64>,
    /// Rows being dragged inside the window (to drop on a queue): the ids, and the row grabbed.
    pub(crate) row_drag: Option<(Vec<u64>, u64)>,
    /// The sidebar queue under a dragged row, if any (set by the sidebar each frame).
    pub(crate) drop_queue: Option<u64>,
    /// The sidebar items' height last frame (the usage card shows only when they fit).
    pub(crate) nav_content_h: f32,
    close_dialog: Option<CloseDialog>,
    tray: Option<Tray>,
    tray_lang: Option<Language>,
    /// Set once the user chose to quit, so the next close request goes through.
    allow_close: bool,
    pub(crate) toasts: Toasts,
    pub(crate) details_open: bool,
    pub(crate) details_id: Option<u64>,
    /// Details panel tab: 0 Info, 1 Connections, 2 Log.
    pub(crate) details_tab: usize,
    /// The palette this frame is drawn with (set at the start of each frame).
    pub(crate) pal: Option<Palette>,
    applied_pal: Option<Palette>,
    pal_fade: Option<theme::ThemeFade>,
    japanese_fonts: Option<bool>,
    compact_applied: Option<bool>,
    first_frame: bool,
    /// Whether this start's "updated to ..." check has run.
    version_checked: bool,
    /// Start in the tray: the window (cloaked meanwhile) moves there once eframe has shown it,
    /// which it does after the first paint (and which would undo an earlier move).
    tray_start_pending: bool,
    /// Windows 11 rounds the window and draws its border (compact mode sets the colour).
    pub(crate) dwm_round: bool,
    pub(crate) dwm_border: Option<Color32>,
    /// Total speed, sampled twice a second over the last 30 s (brand sparkline), and when the
    /// last sample was taken.
    /// The warp starfield behind the brand: (direction in radians, distance 0..1, size).
    pub(crate) stars: Vec<super::widgets::Star>,
    pub(crate) star_seed: u64,
    /// The zoom last applied to egui (keyboard zoom changes it; Settings sets it).
    applied_zoom: f32,
    pub(crate) usage_dialog: Option<super::dialogs::UsageDialog>,
    history_dialog: Option<super::dialogs::HistoryDialog>,
    tidy_dialog: Option<super::tidy::TidyDialog>,
    pub(crate) shortcuts_dialog: Option<super::dialogs::ShortcutsDialog>,
    /// Ctrl+F: focus the search box on the next frame.
    pub(crate) focus_search: bool,
    /// Current sidebar width, and how far it has folded to icons only (0..1).
    pub(crate) nav_w: f32,
    pub(crate) nav_narrow: f32,
    /// Details panel height while its edge is being dragged (saved when released).
    pub(crate) details_drag: Option<f32>,
    /// The details panel's height on screen this frame; notifications stay above it.
    pub(crate) details_shown: f32,
    /// Free space on the download folder's drive, and when it was last read.
    pub(crate) disk_free: (f64, Option<u64>),
    /// When rows were added (they slide in) and when downloads finished (green sweep, check).
    pub(crate) arrived: HashMap<u64, f64>,
    /// Groups the user has opened, and those whose files are still on screen (a closing group
    /// keeps them until it has shut).
    pub(crate) open_groups: HashSet<u64>,
    pub(crate) shown_groups: HashSet<u64>,
    /// A group just opened: the list keeps its files in view while they slide out.
    pub(crate) reveal_group: Option<u64>,
    /// That group, where the list scrolls from and to for it, and how open it was then.
    pub(crate) reveal_plan: Option<(u64, [f32; 3])>,
    pub(crate) finished_at: HashMap<u64, f64>,
    /// First frame drawn (the logo intro plays from here).
    pub(crate) intro_at: Option<f64>,
    /// Theme/accent last frame, and when a change set the line off.
    last_look: Option<(ThemeId, usize)>,
    line_change: Option<f64>,
    /// A finished download's victory run up the trail, and when it set off (None until the
    /// list is next drawn).
    pub(crate) victory: Option<(u64, Option<f64>)>,
    /// The colour behind that download's mark, as its row last painted it.
    pub(crate) victory_behind: egui::Color32,
    /// Perf log only: when the last frame ended, and the gap before it (ms).
    frame_pacing: (Option<std::time::Instant>, f64),
    /// Frames drawn so far (start-up notes in the perf log).
    frames_drawn: u64,
    /// Last text of status bar items, so they can fade out after they're gone.
    pub(crate) sb_texts: HashMap<&'static str, String>,
    scan_unavailable_told: bool,
    /// Links from the command line, waiting for the first frame.
    pending_links: Vec<String>,
    /// A changed window placement waiting to be saved, and when it last changed.
    placement_pending: Option<(WindowPlacement, f64)>,
    /// Perf mode only: which code requested repaints, flushed to the perf log every 5 s.
    repaint_causes: (HashMap<String, usize>, f64),
}

impl App {
    /// `start_in_tray`: launched at sign-in with "Start minimized" on.
    /// `links`: from the command line; they open in the New download dialog once the window is up.
    pub fn new(cc: &eframe::CreationContext<'_>, engine: Engine, start_in_tray: bool, links: Vec<String>, command: Option<u32>) -> Self {
        crate::perf::note("startup: creating the app (window and renderer are up)");
        if let Some(rs) = &cc.wgpu_render_state {
            let i = rs.adapter.get_info();
            crate::perf::note(&format!("startup: GPU {} ({:?}, {:?})", i.name, i.backend, i.device_type));
        }
        let drawn_with = match cc.wgpu_render_state.as_ref().map(|rs| rs.adapter.get_info().backend) {
            Some(eframe::wgpu::Backend::Vulkan) => "Vulkan",
            Some(eframe::wgpu::Backend::Dx12) => "DirectX 12",
            _ => "OpenGL",
        };
        let _ = super::DRAWN_WITH.set(drawn_with);
        engine.attach_ctx(cc.egui_ctx.clone());
        // COM/OLE for the taskbar progress and drag and drop (winit's own drop support is off).
        crate::win32::init_ole();
        setup_style(&cc.egui_ctx);
        let settings = engine.settings();
        let details_tab = settings.details_tab.min(2);
        let settings_best = settings.best_speed;
        // The window handle lets the app check "minimized" and hide/show itself for the tray.
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = cc.window_handle() {
                if let RawWindowHandle::Win32(w) = handle.as_raw() {
                    crate::win32::set_main_window(w.hwnd.get());
                }
            }
        }
        crate::perf::note(&format!("window handle captured: {}", crate::win32::available()));
        if let Some(h) = crate::win32::main_window() {
            let ctx = cc.egui_ctx.clone();
            let ok = crate::dropzone::register(h, move || ctx.request_repaint());
            crate::perf::note(&format!("drop target registered: {ok}"));
        }
        i18n::set_language(settings.language);
        // Before the first frame: the named font families must exist when it paints.
        i18n::install_fonts(&cc.egui_ctx, i18n::current());
        let tray =Tray::create(engine.clone());
        if let Some(t) = &tray {
            t.set_recent(&engine.recent_completed(3));
        }
        let zoom = settings.ui_zoom;
        cc.egui_ctx.set_zoom_factor(zoom);
        engine.start_update_checks();
        engine.start_watch_checks();
        // A link sent from the browser while the window is in the tray brings it back.
        engine.set_attention_handler(crate::win32::show);
        // Clipboard watcher (opt-in): offers to download links to files copied in other apps.
        {
            let engine = engine.clone();
            crate::win32::on_clipboard_change(move || {
                let s = engine.settings();
                // Quiet hours hold the offer back too.
                crate::dropzone::clipboard_changed(s.clipboard_watch && !s.quiet_now());
            });
            let ctx = cc.egui_ctx.clone();
            crate::notify::set_offer_wake(move || ctx.request_repaint());
        }
        // Tray tooltip with the download status, kept current even while in the tray.
        crate::win32::on_tray_status(super::tray::apply_status);
        engine.set_status_handler(super::tray::set_status);
        {
            let engine = engine.clone();
            super::tray::set_may_sound(move || {
                let s = engine.settings();
                s.attention_sound && !s.quiet_now()
            });
        }
        // Windows shutdown/sign-out and installers (Restart Manager) close the app without a
        // close request: save and exit the same way the tray's Quit does.
        {
            let engine = engine.clone();
            crate::win32::on_session_end(move || super::tray::quit_now(&engine));
        }
        // Jump-list tasks (also one this copy was started with) and the taskbar preview buttons.
        let commands = std::sync::Arc::new(std::sync::Mutex::new(command.into_iter().collect::<Vec<u32>>()));
        {
            let (commands, engine, ctx) = (commands.clone(), engine.clone(), cc.egui_ctx.clone());
            crate::win32::on_command(move |c| {
                use crate::win32::command;
                match c {
                    command::PAUSE_ALL => engine.pause_all(),
                    command::RESUME_ALL => engine.resume_all(),
                    _ => commands.lock().unwrap().push(c),
                }
                ctx.request_repaint();
            });
        }
        let dwm_round = crate::win32::round_corners();
        let mut tray_start_pending = false;
        if start_in_tray {
            if tray.is_some() && crate::win32::available() {
                crate::win32::prepare_tray_start();
                tray_start_pending = true;
            } else {
                cc.egui_ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
        }
        Self {
            // The window was created with matching decorations (see main.rs).
            compact_applied: Some(settings.compact_titlebar),
            sort: (SortKey::from_number(settings.sort_column), settings.sort_ascending),
            settings,
            queues: engine.queues(),
            engine,
            filter: Filter::All,
            search: String::new(),
            selected: HashSet::new(),
            anchor: None,
            cursor: None,
            scroll_to: None,
            keep_in_view: None,
            list_scroll: None,
            cache: RowCache::default(),
            seen: HashMap::new(),
            removing: HashMap::new(),
            undo_batches: Vec::new(),
            hash_clip: 0,
            hash_held: String::new(),
            next_undo: 0,
            actions: Vec::new(),
            add_dialog: None,
            settings_dialog: None,
            queue_dialog: None,
            delete_dialog: None,
            refresh_dialog: None,
            rename_dialog: None,
            checksum_dialog: None,
            mirrors_dialog: None,
            move_batch: None,
            was_focused: true,
            col_override: None,
            drag_out: None,
            file_icons: super::icons::FileIcons::new(&cc.egui_ctx),
            extracted: HashMap::new(),
            commands,
            hotkey_set: None,
            jump_lang: None,
            was_running: false,
            last_completed_at: f64::NEG_INFINITY,
            done_at: None,
            record_since: None,
            best_speed: settings_best,
            record_shown: None,
            row_rects: HashMap::new(),
            row_fills: Vec::new(),
            bin_rect: None,
            bin_bump_at: f64::NEG_INFINITY,
            ghosts: Vec::new(),
            launches: Vec::new(),
            launch_targets: HashMap::new(),
            flown: Default::default(),
            detent: Default::default(),
            list_edges: Vec::new(),
            pending_launch: None,
            add_foot: 0.0,
            trail_run: None,
            pending_reveal: None,
            new_tag: String::new(),
            cache_tags: Vec::new(),
            smart: Default::default(),
            filter_bar: false,
            view_name: String::new(),
            brand_fail: None,
            brand_last: None,
            brand_target: None,
            palette: None,
            palette_closing: None,
            row_drag: None,
            drop_queue: None,
            nav_content_h: f32::INFINITY,
            close_dialog: None,
            tray,
            tray_lang: Some(i18n::current()),
            allow_close: false,
            toasts: Toasts::default(),
            details_open: true,
            details_id: None,
            details_tab,
            pal: None,
            applied_pal: None,
            pal_fade: None,
            japanese_fonts: Some(i18n::current() == Language::Ja),
            first_frame: true,
            version_checked: false,
            tray_start_pending,
            dwm_round,
            dwm_border: None,
            placement_pending: None,
            stars: Vec::new(),
            star_seed: 0x9E37_79B9_7F4A_7C15,
            applied_zoom: zoom,
            usage_dialog: None,
            history_dialog: None,
            tidy_dialog: None,
            shortcuts_dialog: None,
            focus_search: false,
            nav_w: SIDEBAR_W,
            nav_narrow: 0.0,
            details_drag: None,
            details_shown: 0.0,
            disk_free: (f64::NEG_INFINITY, None),
            arrived: HashMap::new(),
            open_groups: HashSet::new(),
            shown_groups: HashSet::new(),
            reveal_group: None,
            reveal_plan: None,
            finished_at: HashMap::new(),
            intro_at: None,
            last_look: None,
            line_change: None,
            victory: None,
            victory_behind: egui::Color32::TRANSPARENT,
            frame_pacing: (None, f64::INFINITY),
            frames_drawn: 0,
            sb_texts: HashMap::new(),
            scan_unavailable_told: false,
            pending_links: links,
            repaint_causes: (HashMap::new(), 0.0),
        }
    }

    /// Current palette, easing towards the selected theme so any theme switch cross-fades.
    fn palette(&mut self, ctx: &Context) -> Palette {
        let system_dark = ctx.system_theme().is_none_or(|t| t == egui::Theme::Dark);
        let accent = theme::accent_color(self.settings.accent, theme::is_dark(self.settings.theme, system_dark));
        // A Windows contrast theme takes the place of the app's theme and accent.
        let target = match crate::win32::contrast_colors() {
            Some(colors) => Palette::from_contrast(colors),
            None => Palette::for_theme(self.settings.theme, accent, system_dark).with_on_accent(theme::on_accent_for(self.settings.accent, accent)),
        };
        let cur = match self.pal {
            Some(prev) if anim::enabled() && prev != target => {
                let dt = ctx.input(|i| i.unstable_dt).clamp(0.0, 0.05);
                // A new choice during a fade sets off from the colours on screen.
                let mut fade = self.pal_fade.filter(|f| f.target() == target).unwrap_or_else(|| theme::ThemeFade::new(prev, target));
                let next = fade.advance(dt * anim::speed() / theme::THEME_FADE);
                self.pal_fade = (!fade.done()).then_some(fade);
                if !fade.done() {
                    anim::request_frame(ctx);
                }
                next
            }
            _ => {
                self.pal_fade = None;
                target
            }
        };
        self.pal = Some(cur);
        if self.applied_pal != Some(cur) {
            theme::apply(ctx, &cur);
            self.applied_pal = Some(cur);
        }
        cur
    }

    fn sync_language(&mut self, ctx: &Context) {
        i18n::set_language(self.settings.language);
        let japanese = i18n::current() == Language::Ja;
        if self.japanese_fonts != Some(japanese) {
            i18n::install_fonts(ctx, i18n::current());
            self.japanese_fonts = Some(japanese);
        }
        if self.tray_lang != Some(i18n::current()) {
            if let Some(t) = &self.tray {
                t.relabel();
            }
            self.tray_lang = Some(i18n::current());
        }
        // The taskbar's right-click menu, in the interface language. Not for a test copy: the
        // list belongs to the installed app's ID.
        if self.jump_lang != Some(i18n::current()) && !crate::engine::isolated() {
            let tasks = [
                (tr("jump.new").to_string(), "--new"),
                (tr("jump.paste").to_string(), "--paste"),
                (tr("jump.folder").to_string(), "--open-folder"),
            ];
            std::thread::spawn(move || {
                crate::win32::init_ole();
                crate::win32::set_jump_list(&tasks);
            });
            self.jump_lang = Some(i18n::current());
        }
    }

    fn sync_window_chrome(&mut self, ctx: &Context) {
        let compact = self.settings.compact_titlebar;
        if self.compact_applied != Some(compact) {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(!compact));
            self.compact_applied = Some(compact);
        }
    }

    /// Records when each download first appeared (for its entrance animation). Only runs on
    /// frames where the list membership changed.
    fn track_seen(&mut self, cache: &RowCache, now: f64) {
        let rows = &cache.rows;
        let first = self.first_frame;
        if first {
            // On launch, the newest rows cascade in one after another.
            let mut order: Vec<&RowData> = rows.iter().collect();
            order.sort_by_key(|r| std::cmp::Reverse(r.rec.added_at));
            for (i, r) in order.iter().enumerate() {
                self.seen.insert(r.id, now + (i as f64 * 0.035).min(0.6) + 0.1);
            }
        } else {
            for r in rows {
                self.seen.entry(r.id).or_insert(now);
            }
        }
        self.first_frame = false;
        let live: HashSet<u64> = rows.iter().map(|r| r.id).collect();
        self.seen.retain(|id, _| live.contains(id));
        self.selected.retain(|id| live.contains(id));
    }

    /// The sidebar choice the list shows: a saved view's own choice while one is open.
    pub(crate) fn base_filter(&self) -> Filter {
        match self.filter {
            Filter::View(i) => self.settings.views.get(i as usize).map_or(Filter::All, |v| Filter::from_key(&v.base)),
            f => f,
        }
    }

    /// Selects a download and scrolls to it (showing everything if the view hides it).
    pub(crate) fn show_row(&mut self, id: u64, cache: &RowCache) {
        if !cache.visible_ids.contains(&id) {
            self.filter = Filter::All;
            self.smart = Default::default();
            self.search.clear();
        }
        self.open_group_of(id, cache);
        self.selected.clear();
        self.selected.insert(id);
        self.anchor = Some(id);
        self.cursor = Some(id);
        self.scroll_to = Some(id);
    }

    /// A download about to be shown by itself: its group, if it has one, opens.
    pub(crate) fn open_group_of(&mut self, id: u64, cache: &RowCache) {
        if let Some(g) = cache.row(id).and_then(|r| r.rec.group.as_ref()) {
            self.open_groups.insert(g.id);
            self.shown_groups.insert(g.id);
        }
    }

    /// Opens a saved view: its sidebar choice, filters and search.
    pub(crate) fn open_view(&mut self, i: usize) {
        if let Some(v) = self.settings.views.get(i).cloned() {
            self.filter = Filter::View(i as u16);
            self.smart = v.smart;
            self.search = v.search;
            self.filter_bar = self.smart.is_active();
        }
    }

    pub(crate) fn removal_t(&self, id: u64, now: f64) -> f32 {
        self.removing
            .get(&id)
            .map(|(start, _)| anim::ease_in_out(anim::progress(now, *start, 0.32)))
            .unwrap_or(0.0)
    }

    fn finish_removals(&mut self, now: f64) {
        let done: Vec<(u64, bool)> = self
            .removing
            .iter()
            .filter(|(_, (start, _))| anim::progress(now, *start, 0.32) >= 1.0)
            .map(|(id, (_, del))| (*id, *del))
            .collect();
        // One engine call per batch: removing a large selection one id at a time is quadratic.
        for delete_files in [false, true] {
            let ids: Vec<u64> = done.iter().filter(|(_, d)| *d == delete_files).map(|(id, _)| *id).collect();
            if ids.is_empty() {
                continue;
            }
            for id in &ids {
                self.removing.remove(id);
            }
            if delete_files {
                self.engine.remove(&ids, true);
                continue;
            }
            // Files are kept, so the removal can be undone from the toast.
            let records = self.engine.remove_for_undo(&ids);
            let text = match records.as_slice() {
                [(rec, _)] => trf("toast.removed_one", &[("name", &rec.file_name)]),
                _ => trf("toast.removed_n", &[("n", &records.len())]),
            };
            self.offer_undo(text, records, now);
        }
    }

    /// Says what was removed, with Undo (the toast's button, or Ctrl+Z).
    fn offer_undo(&mut self, text: String, records: Vec<(DownloadRecord, bool)>, now: f64) {
        self.next_undo += 1;
        let batch = self.next_undo;
        self.undo_batches.push((batch, records));
        // Only recent removals can be undone (each toast lives a few seconds).
        if self.undo_batches.len() > 8 {
            self.undo_batches.remove(0);
        }
        self.toasts.push_with(text, ToastKind::Info, now, vec![(tr("toast.undo").into(), ToastAction::Undo(batch))]);
    }

    /// Puts a removal back: the one `batch` names, or else the latest still remembered.
    fn undo_removal(&mut self, batch: Option<u64>) {
        let at = match batch {
            Some(batch) => self.undo_batches.iter().position(|(b, _)| *b == batch),
            None => self.undo_batches.len().checked_sub(1),
        };
        if let Some(at) = at {
            let (_, records) = self.undo_batches.remove(at);
            self.engine.restore(records);
        }
    }

    pub(crate) fn open_add(&mut self, text: String, name: Option<String>, headers: Headers) {
        if let Some(d) = self.add_dialog.as_mut().filter(|d| d.open) {
            d.append(&text);
            return;
        }
        let queue = match self.filter {
            Filter::Queue(q) => q,
            _ => MAIN_QUEUE,
        };
        self.add_dialog = Some(AddDialog::new(text, name, headers, &self.settings, queue));
    }

    /// The queue `--queue` named, if there is one of that name.
    fn cli_queue(&self, cli: Option<&crate::cli::CliAdd>) -> Option<u64> {
        let wanted = cli?.queue.as_ref()?.to_lowercase();
        self.engine.queues().iter().find(|q| q.name.to_lowercase() == wanted || q.display_name().to_lowercase() == wanted).map(|q| q.id)
    }

    /// The queue the toolbar's queue button controls: the one in view, else the main queue.
    pub(crate) fn target_queue(&self) -> Option<&Queue> {
        let id = match self.filter {
            Filter::Queue(q) => q,
            _ => MAIN_QUEUE,
        };
        self.queues.iter().find(|q| q.id == id)
    }

    fn process_events(&mut self, ctx: &Context, now: f64) {
        // Windows notifications only when Downtrail isn't in front (unfocused, minimized or in
        // the tray); otherwise the in-app toasts are enough.
        let in_front = ctx.input(|i| i.viewport().focused.unwrap_or(true))
            && !crate::win32::is_minimized()
            && !crate::win32::in_tray();
        // Quiet hours: nothing on the desktop and no chime; the list still says it.
        let quiet = self.settings.quiet_now();
        let desktop = self.settings.desktop_notify && !in_front && !quiet;
        let events = self.engine.drain_events();
        // One sound for everything that happened together: the one that matters most.
        crate::sound::set_level(self.settings.sound_level);
        if !quiet {
            let worst = events.iter().filter_map(|e| sound_for(e, &self.settings)).reduce(|a, b| if b > a { b } else { a });
            if let Some(tone) = worst {
                crate::sound::for_event(tone);
            }
        }
        for e in events {
            // Where Windows has to show the notification, it stays silent if ours is on.
            let ours = match e {
                Event::Completed { .. } | Event::QueueFinished(..) => self.settings.finish_sound,
                _ => self.settings.attention_sound,
            };
            crate::notify::own_sound(ours);
            match e {
                Event::Completed { id, name, path } => {
                    // What the user asked for when it finishes.
                    match self.engine.items().iter().find(|i| i.id == id).map(|i| i.rec.lock().after) {
                        Some(1) => self.actions.push(Action::OpenFile(id)),
                        Some(2) => self.actions.push(Action::OpenFolder(id)),
                        Some(3) if self.settings.allow_commands && !self.settings.after_command.trim().is_empty() => {
                            run_after_command(&self.settings.after_command, &path);
                        }
                        _ => {}
                    }
                    self.last_completed_at = now;
                    self.finished_at.insert(id, now);
                    if self.settings.celebrate && self.engine.total_size(id).unwrap_or(0) > (1 << 30) {
                        self.celebrate(id);
                    }
                    if let Some(t) = &self.tray {
                        t.set_recent(&self.engine.recent_completed(3));
                    }
                    if self.settings.notify && self.settings.notify_finished {
                        let actions = vec![
                            (tr("toast.open").into(), ToastAction::OpenFile(id)),
                            (tr("menu.folder").into(), ToastAction::OpenFolder(id)),
                        ];
                        let many = vec![(tr("toast.show").to_string(), ToastAction::ShowCompleted)];
                        self.toasts.push_grouped(
                            "finished",
                            trf("toast.finished", &[("name", &name)]),
                            ToastKind::Success,
                            now,
                            actions,
                            |n| trf("toast.finished_n", &[("n", &n)]),
                            many,
                        );
                    }
                    if desktop && self.settings.notify_finished {
                        let buttons = crate::notify::FileButtons { id, path, open: tr("toast.open").into(), folder: tr("menu.folder").into() };
                        crate::notify::show_with(crate::notify::Kind::Success, tr("notif.done").into(), name, Some(buttons));
                    }
                }
                Event::Scanned { name, result } => {
                    use crate::engine::ScanResult;
                    match result {
                        ScanResult::Clean => self.toasts.push(trf("toast.scan_clean", &[("name", &name)]), ToastKind::Success, now),
                        ScanResult::Threat => {
                            let msg = trf("toast.scan_threat", &[("name", &name)]);
                            self.toasts.push(msg.clone(), ToastKind::Error, now);
                            crate::notify::show(crate::notify::Kind::Error, tr("notif.scan_threat").into(), msg);
                        }
                        ScanResult::Unavailable => {
                            // Said once per session, not for every download.
                            if !self.scan_unavailable_told {
                                self.scan_unavailable_told = true;
                                self.toasts.push(tr("toast.scan_unavailable"), ToastKind::Info, now);
                            }
                        }
                    }
                }
                Event::DiskFull { free } => {
                    let msg = trf("toast.disk_full", &[("free", &util::format_size(free))]);
                    self.toasts.push(msg.clone(), ToastKind::Error, now);
                    if desktop {
                        crate::notify::show(crate::notify::Kind::Error, tr("notif.disk_full").into(), msg);
                    }
                }
                Event::NetworkResumed { names } => {
                    let msg = if names.len() == 1 {
                        trf("toast.net_back_one", &[("name", &names[0])])
                    } else {
                        trf("toast.net_back_n", &[("n", &names.len())])
                    };
                    self.toasts.push(msg, ToastKind::Success, now);
                }
                Event::Restriction(r) => {
                    use crate::engine::Reason;
                    use crate::model::PowerAction;
                    let key = match (r.action, r.why) {
                        (PowerAction::Continue, _) => "toast.policy_off",
                        (PowerAction::SlowDown, Reason::Metered) => "toast.policy_slow_metered",
                        (PowerAction::SlowDown, Reason::Battery) => "toast.policy_slow_battery",
                        (PowerAction::SlowDown, Reason::FullScreen) => "toast.policy_slow_fullscreen",
                        (PowerAction::Pause, Reason::Metered) => "toast.policy_pause_metered",
                        (PowerAction::Pause, Reason::Battery) => "toast.policy_pause_battery",
                        (PowerAction::Pause, Reason::FullScreen) => "toast.policy_pause_fullscreen",
                        // Only ever a pause; the user's own one is named in the status bar.
                        (_, Reason::Snooze) => "toast.policy_pause_snooze",
                        (_, Reason::DataLimit) => "toast.policy_pause_limit",
                    };
                    self.toasts.push(tr(key), ToastKind::Info, now);
                }
                Event::DataLimit { percent } => {
                    let key = if percent >= 100 { "toast.limit_full" } else { "toast.limit_near" };
                    self.toasts.push(trf(key, &[("n", &self.settings.month_limit_gb)]), ToastKind::Info, now);
                    if desktop {
                        crate::notify::show(crate::notify::Kind::Error, tr("notif.limit").into(), trf(key, &[("n", &self.settings.month_limit_gb)]));
                    }
                }
                Event::ChecksumChecked { id, name, ok, algo, source } => {
                    let what = super::dialogs::checksum_what(algo, source.as_ref());
                    if ok {
                        self.toasts.push(trf("toast.checksum_ok", &[("name", &name)]), ToastKind::Success, now);
                        self.toasts.set_detail(what);
                    } else {
                        let actions = vec![
                            (tr("menu.again").to_string(), ToastAction::Restart(id)),
                            (tr("menu.delete").to_string(), ToastAction::AskDelete(id)),
                        ];
                        self.toasts.push_with(trf("toast.checksum_bad", &[("name", &name)]), ToastKind::Error, now, actions);
                        self.toasts.set_detail(trf("toast.checksum_bad_sub", &[("what", &what)]));
                        if desktop {
                            crate::notify::show(crate::notify::Kind::Error, tr("notif.checksum_bad").into(), name);
                        }
                    }
                }
                Event::NewVersion { id, name, tag } => {
                    let actions = vec![(tr("toast.get_newer").into(), ToastAction::GetNewer(id))];
                    let msg = trf("toast.newer", &[("name", &name), ("v", &tag)]);
                    // The daily check usually runs while Downtrail is in the tray.
                    if desktop {
                        crate::notify::show(crate::notify::Kind::Info, tr("det.updates").into(), msg.clone());
                    }
                    self.toasts.push_with(msg, ToastKind::Info, now, actions);
                }
                Event::NoNewVersion { name } => self.toasts.push(trf("toast.up_to_date", &[("name", &name)]), ToastKind::Info, now),
                Event::WatchFailed { name } => self.toasts.push(trf("toast.watch_failed", &[("name", &name)]), ToastKind::Error, now),
                Event::UpdateAvailable { version } => {
                    let label = if self.engine.can_self_update() { tr("upd.now") } else { tr("upd.get_short") };
                    let actions = vec![(label.into(), ToastAction::OpenUpdate)];
                    self.toasts.push_with(trf("upd.toast", &[("v", &version)]), ToastKind::Info, now, actions);
                }
                Event::Failed { id, name, error, retry_minutes } => {
                    // In plain words; the server's own message stays in the Log.
                    let error = super::widgets::friendly_error(&error);
                    self.brand_fail = Some((id, name.clone(), now + 4.0));
                    if self.settings.notify && self.settings.notify_failed {
                        // The name on top, what went wrong underneath (it wraps), so neither
                        // is cut off.
                        let msg = trf("toast.failed", &[("name", &name)]);
                        let actions = vec![(tr("menu.log").to_string(), ToastAction::ShowLog(id))];
                        self.toasts.push_with(msg, ToastKind::Error, now, actions);
                        let detail = match retry_minutes {
                            Some(m) => format!("{error} · {}", trf("toast.retry_in", &[("n", &m)])),
                            None => error.clone(),
                        };
                        self.toasts.set_detail(detail);
                    }
                    if desktop && self.settings.notify_failed {
                        let engine = self.engine.clone();
                        crate::notify::show_failed(tr("notif.failed").into(), format!("{name}\n{error}"), tr("menu.retry").into(), id, move || engine.start(id));
                    }
                }
                Event::Extracted { id, name, folder, files } => {
                    if self.settings.notify {
                        let actions = vec![(tr("menu.folder").to_string(), ToastAction::OpenExtracted(id))];
                        self.toasts.push_with(trf("toast.extracted", &[("name", &name), ("n", &files)]), ToastKind::Success, now, actions);
                    }
                    self.extracted.insert(id, folder);
                }
                Event::ExtractFailed { name, error } => {
                    self.toasts.push(trf("toast.extract_failed", &[("name", &name)]), ToastKind::Error, now);
                    self.toasts.set_detail(error);
                }
                // A big file takes a while: what has been copied meanwhile isn't written over.
                Event::LinkCaptured { id, url, headers } => {
                    // The dialog that asked for it checks it and says how that went.
                    if let Some(d) = self.refresh_dialog.as_mut().filter(|d| d.open && d.id() == id) {
                        d.captured(&self.engine, url, headers);
                        crate::win32::show();
                    }
                }
                Event::PhonePaired { id, name } => {
                    let unpair = u64::from_str_radix(&id, 16).ok().map(|id| (tr("toast.unpair").to_string(), ToastAction::Unpair(id)));
                    self.toasts.push_with(trf("toast.phone_paired", &[("name", &name)]), ToastKind::Info, now, unpair.into_iter().collect());
                }
                Event::PhoneAdded { name, file } => {
                    self.toasts.push(trf("toast.phone_added", &[("name", &name), ("file", &file)]), ToastKind::Info, now)
                }
                Event::PhoneDid { name, what } => {
                    use crate::engine::PhoneDeed;
                    match what {
                        PhoneDeed::Paused(file) => self.toasts.push(trf("toast.phone_paused", &[("name", &name), ("file", &file)]), ToastKind::Info, now),
                        PhoneDeed::StoppedQueue(queue) => self.toasts.push(trf("toast.phone_stopped", &[("name", &name), ("queue", &queue)]), ToastKind::Info, now),
                        PhoneDeed::PausedAll(minutes) => self.toasts.push(trf("toast.phone_paused_all", &[("name", &name), ("n", &minutes)]), ToastKind::Info, now),
                        PhoneDeed::Removed(records) => {
                            if let [(rec, _)] = records.as_slice() {
                                let text = trf("toast.phone_removed", &[("name", &name), ("file", &rec.file_name)]);
                                self.offer_undo(text, records, now);
                            }
                        }
                    }
                }
                Event::BackupFailed(error) => {
                    self.toasts.push(trf("set.backup_failed", &[("error", &error)]), ToastKind::Error, now);
                    self.toasts.set_detail(tr("set.backup_sub").to_string());
                }
                Event::Hashed(Some(hash)) if crate::win32::clipboard_sequence() == self.hash_clip => {
                    crate::dropzone::ignore_clipboard(&hash);
                    ctx.copy_text(hash);
                    self.toasts.push(tr("toast.checksum_copied"), ToastKind::Info, now);
                }
                Event::Hashed(Some(hash)) => {
                    self.hash_held = hash;
                    self.toasts.push_with(tr("toast.checksum_ready"), ToastKind::Info, now, vec![(tr("menu.copy_checksum").into(), ToastAction::CopyHash)]);
                }
                Event::Hashed(None) => self.toasts.push(tr("toast.hash_failed"), ToastKind::Error, now),
                Event::QueueFinished(name, then) => {
                    // Sleep or shut down: armed like the tray's "When downloads finish", so it
                    // waits for any other running download and counts down with a way to cancel.
                    super::tray::arm_after_done(then);
                    // The run starts at whichever of its downloads finished last.
                    let last = self.finished_at.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|(id, _)| *id);
                    if let Some(id) = last.filter(|_| self.settings.celebrate) {
                        self.celebrate(id);
                    }
                    if desktop {
                        crate::notify::show(crate::notify::Kind::Success, tr("notif.queue").into(), name.clone());
                    }
                    self.toasts.push(trf("toast.queue_finished", &[("name", &name)]), ToastKind::Info, now)
                }
                Event::StateTrouble(what) => {
                    let file = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let msg = match &what {
                        StateTrouble::Restored(kept) => trf("toast.state_restored", &[("file", &file(kept))]),
                        StateTrouble::Lost(kept) => trf("toast.state_lost", &[("file", &file(kept))]),
                        StateTrouble::Unreadable => tr("toast.state_locked").into(),
                    };
                    self.toasts.push(msg, ToastKind::Error, now)
                }
                Event::SchedulerStarted(name) => {
                    self.toasts.push(trf("toast.sched_started", &[("name", &name)]), ToastKind::Info, now)
                }
                Event::SchedulerStopped(name) => {
                    self.toasts.push(trf("toast.sched_stopped", &[("name", &name)]), ToastKind::Info, now)
                }
                Event::AddRequest { urls, name, headers, checksum, title, later: Some(queue), .. } if urls.len() == 1 => {
                    let url = urls.into_iter().next().unwrap_or_default();
                    if let AddResult::Add(mut req) = AddDialog::quick(url, name, headers, checksum, &self.settings, queue, None) {
                        (req.silent, req.start, req.start_at, req.queue) = (true, false, None, queue);
                        req.page_title = title;
                        self.actions.push(Action::Add(req));
                    }
                }
                Event::AddRequest { urls, name, headers, checksum, checksums, silent: true, title, cli, .. } if urls.len() == 1 => {
                    // Settings → Integration: one link from the extension (or `--start`) starts
                    // at once, as the dialog would have added it, with Undo on the toast.
                    let named = self.cli_queue(cli.as_ref());
                    // A queue that isn't there: ask, rather than start it somewhere else.
                    if let (Some(c), None) = (cli.as_ref().filter(|c| c.queue.is_some()), named) {
                        self.open_add(urls.join("\n"), name, headers);
                        if let Some(d) = self.add_dialog.as_mut() {
                            d.apply_cli(c, None);
                        }
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                        continue;
                    }
                    let queue = named.unwrap_or(match self.filter {
                        Filter::Queue(q) => q,
                        _ => MAIN_QUEUE,
                    });
                    let _ = checksums;
                    let url = urls.into_iter().next().unwrap_or_default();
                    if let AddResult::Add(mut req) = AddDialog::quick(url, name, headers, checksum, &self.settings, queue, cli.as_ref()) {
                        req.silent = true;
                        req.page_title = title;
                        self.actions.push(Action::Add(req));
                    }
                }
                Event::AddRequest { urls, name, headers, checksum, checksums, page, silent: _, unchecked, title, cli, later: _ } => {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    let fresh = !self.add_dialog.as_ref().is_some_and(|d| d.open);
                    self.open_add(urls.join("\n"), name, headers);
                    // Links a web page sent (not the extension): the dialog names the page.
                    if let (Some(site), Some(d)) = (page, self.add_dialog.as_mut()) {
                        d.set_sent_by(site);
                    }
                    if let (false, Some(d)) = (unchecked.is_empty(), self.add_dialog.as_mut()) {
                        d.untick(unchecked);
                    }
                    // The page's checksums belong to these links, so only a new dialog takes them.
                    if let (true, Some(d)) = (fresh, self.add_dialog.as_mut()) {
                        d.set_page_title(title);
                        if let Some(hash) = checksum {
                            d.set_found_checksum(hash, crate::model::ChecksumSource::Page);
                        }
                        if !checksums.is_empty() {
                            d.set_page_checksums(checksums);
                        }
                    }
                    let queue = self.cli_queue(cli.as_ref());
                    if let (true, Some(c), Some(d)) = (fresh, cli.as_ref(), self.add_dialog.as_mut()) {
                        d.apply_cli(c, queue);
                    }
                }
            }
        }
    }

    /// Intercepts the window close (title-bar X, compact close button, Alt+F4).
    fn handle_close(&mut self, ctx: &Context) {
        if self.allow_close || !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        match self.settings.close_action {
            CloseAction::Quit => {}
            CloseAction::Tray => {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.hide_to_tray(ctx);
            }
            CloseAction::Ask => {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                if !self.close_dialog.as_ref().is_some_and(|d| d.open) {
                    self.close_dialog = Some(CloseDialog::new());
                }
            }
        }
    }

    /// Hides the window to the tray, or just minimizes it if no tray icon could be created.
    fn hide_to_tray(&self, ctx: &Context) {
        if self.tray.is_some() && crate::win32::available() {
            crate::win32::to_tray();
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    }

    fn any_dialog_open(&self) -> bool {
        self.add_dialog.as_ref().is_some_and(|d| d.open)
            || self.settings_dialog.as_ref().is_some_and(|d| d.open)
            || self.queue_dialog.as_ref().is_some_and(|d| d.open)
            || self.delete_dialog.as_ref().is_some_and(|d| d.open)
            || self.refresh_dialog.as_ref().is_some_and(|d| d.open)
            || self.rename_dialog.as_ref().is_some_and(|d| d.open)
            || self.checksum_dialog.as_ref().is_some_and(|d| d.open)
            || self.mirrors_dialog.as_ref().is_some_and(|d| d.open)
            || self.close_dialog.as_ref().is_some_and(|d| d.open)
            || self.usage_dialog.as_ref().is_some_and(|d| d.open)
            || self.history_dialog.as_ref().is_some_and(|d| d.open)
            || self.tidy_dialog.as_ref().is_some_and(|d| d.open)
            || self.shortcuts_dialog.as_ref().is_some_and(|d| d.open)
            || (self.palette.is_some() && self.palette_closing.is_none())
    }

    fn shortcuts(&mut self, ctx: &Context, cache: &RowCache) {
        // Ctrl+K: the command palette (and closes it again).
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::K)) {
            if self.palette.is_some() && self.palette_closing.is_none() {
                self.palette_closing = Some(ctx.input(|i| i.time));
            } else if !self.any_dialog_open() {
                self.palette = Some((String::new(), 0, ctx.input(|i| i.time)));
                self.palette_closing = None;
            }
            return;
        }
        if self.any_dialog_open() {
            return;
        }
        let typing = ctx.wants_keyboard_input();
        // F1, Ctrl+/ or "?" (when not typing): the shortcuts list. Ctrl+, settings. Ctrl+F search.
        let (details, queues) = ctx.input(|i| (i.modifiers.command && i.key_pressed(Key::D), i.modifiers.command && i.key_pressed(Key::Q)));
        if details {
            self.actions.push(Action::ToggleDetails);
        }
        if queues {
            self.actions.push(Action::OpenQueues);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::H)) {
            self.history_dialog = Some(super::dialogs::HistoryDialog::new());
        }
        let (help, settings, find, copy) = ctx.input(|i| {
            let question = i.events.iter().any(|e| matches!(e, egui::Event::Text(t) if t == "?"));
            (
                // Ctrl+/ by the key's position too: with Ctrl held, Windows turns "/" into a
                // control character, so the logical key isn't always Slash.
                i.events.iter().any(|e| {
                    matches!(e, egui::Event::Key { key, physical_key, pressed: true, modifiers, .. }
                        if modifiers.command && (*key == Key::Slash || *physical_key == Some(Key::Slash)))
                }) || i.key_pressed(Key::F1) || (question && !typing),
                i.modifiers.command && i.key_pressed(Key::Comma),
                i.modifiers.command && i.key_pressed(Key::F),
                i.events.iter().any(|e| matches!(e, egui::Event::Copy)) || (i.modifiers.command && i.key_pressed(Key::C)),
            )
        });
        if help {
            self.actions.push(Action::ShowShortcuts);
        }
        if settings {
            self.actions.push(Action::OpenSettings);
        }
        if find {
            self.focus_search = true;
        }
        if copy && !typing && !self.selected.is_empty() {
            self.actions.push(Action::CopyLink(self.selected.iter().copied().collect()));
        }
        let (paste, cmd_n, del, cmd_a, esc, space) = ctx.input(|i| {
            let paste = i.events.iter().find_map(|e| match e {
                egui::Event::Paste(s) => Some(s.clone()),
                _ => None,
            });
            (
                paste,
                i.modifiers.command && i.key_pressed(Key::N),
                i.key_pressed(Key::Delete),
                i.modifiers.command && i.key_pressed(Key::A),
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::Space),
            )
        });
        if cmd_n {
            self.actions.push(Action::OpenAdd);
        }
        if typing {
            return;
        }
        if let Some(text) = paste {
            if ["http://", "https://", "ftp://", "ftps://", "ftpes://"].iter().any(|s| text.contains(s)) {
                self.open_add(text, None, Headers::new());
            }
        }
        if ctx.input(|i| i.modifiers.command && !i.modifiers.shift && i.key_pressed(Key::Z)) {
            self.undo_removal(None);
        }
        // A control focused with Tab (button, toggle, tab) gets the keys; the list only takes
        // them when nothing has keyboard focus.
        if ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        self.list_keys(ctx, cache);
        let ids: Vec<u64> = self.selected.iter().copied().collect();
        if ids.len() == 1 && ctx.input(|i| i.key_pressed(Key::F2)) {
            self.actions.push(Action::RenameFile(ids[0]));
        }
        if del && !ids.is_empty() {
            let shift = ctx.input(|i| i.modifiers.shift);
            self.actions.push(if shift { Action::AskDelete(ids.clone(), true) } else { Action::Remove(ids.clone()) });
        }
        if cmd_a {
            self.selected = cache.visible_ids.iter().copied().collect();
        }
        if esc {
            self.selected.clear();
        }
        if space && !ids.is_empty() {
            let running = ids.iter().any(|id| cache.row(*id).is_some_and(|r| r.running));
            self.actions
                .push(if running { Action::Pause(ids) } else { Action::Start(ids) });
        }
    }

    /// Remembers the window's position, size and maximized state (saved once it has stopped
    /// changing for a moment, so dragging the window doesn't cause a burst of saves).
    fn track_placement(&mut self, ctx: &Context, now: f64) {
        if crate::win32::is_minimized() || crate::win32::in_tray() || self.tray_start_pending {
            return;
        }
        let (outer, inner, maximized) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.maximized.unwrap_or(false))
        });
        let mut p = self.settings.window.unwrap_or(WindowPlacement { x: 0.0, y: 0.0, w: 0.0, h: 0.0, maximized: false });
        // While maximized, keep the last normal rectangle so un-maximizing goes back there.
        if !maximized {
            let (Some(o), Some(i)) = (outer, inner) else { return };
            // Saved unzoomed: the window is created before the zoom applies.
            let z = ctx.zoom_factor();
            p = WindowPlacement {
                x: (o.min.x * z).round(),
                y: (o.min.y * z).round(),
                w: (i.width() * z).round(),
                h: (i.height() * z).round(),
                maximized: false,
            };
        }
        p.maximized = maximized;
        if p.w < 1.0 {
            return;
        }
        match self.placement_pending {
            Some((q, _)) if q != p => self.placement_pending = Some((p, now)),
            None if Some(p) != self.settings.window => self.placement_pending = Some((p, now)),
            Some((q, t)) if now - t > 0.8 => {
                let mut s = self.settings.clone();
                s.window = Some(q);
                self.engine.update_settings(s);
                self.placement_pending = None;
            }
            _ => {}
        }
        if self.placement_pending.is_some() {
            anim::request_after(ctx, 0.3);
        }
    }

    /// "Drop to download" overlay while links are dragged over the window.
    fn drop_overlay(&mut self, ctx: &Context, pal: &theme::Palette, now: f64) {
        let t = anim::bool_anim(ctx, Id::new("drop_overlay"), crate::dropzone::hovering(), 14.0);
        if t <= 0.01 {
            return;
        }
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop_overlay")));
        let screen = ctx.screen_rect();
        painter.rect_filled(screen, 0.0, anim::fade(pal.bg, 0.82 * t));
        // Where a drop would land: a still dashed edge around the window.
        dashed_border(&painter, screen.shrink(12.0), Stroke::new(2.0f32, anim::fade(pal.accent, t)));
        let c = screen.center();
        // A station sign like every dialog: dark header, route stripe.
        let card = Rect::from_center_size(c, vec2(380.0, 200.0) * anim::mix(0.94, 1.0, t));
        painter.rect_filled(card.translate(vec2(0.0, 6.0)), 6.0, anim::fade(pal.shadow, 0.5 * t));
        painter.rect_filled(card, 6.0, anim::fade(pal.surface, t));
        let sign = super::theme::on_sign(pal);
        let band = Rect::from_min_size(card.min, vec2(card.width(), 44.0));
        painter.rect_filled(band, egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, anim::fade(super::theme::SIGN_BAND, t));
        painter.rect_filled(Rect::from_min_size(band.left_bottom(), vec2(card.width(), 3.0)), 0.0, anim::fade(sign.accent, t));
        let n = crate::dropzone::hover_count();
        let title = if n > 1 { trf("drop.title_n", &[("n", &n)]) } else { tr("drop.title").to_string() };
        super::widgets::paint_text(&painter, band.center(), egui::Align2::CENTER_CENTER, &title, 16.0, anim::fade(sign.text, t), card.width() - 32.0);
        // A stop rides down the line into the icon, as on the empty list.
        let logo = Rect::from_center_size(pos2(c.x, card.top() + 134.0), vec2(52.0, 52.0));
        let top = band.bottom() + 10.0;
        painter.rect_filled(Rect::from_min_max(pos2(c.x - 2.0, top), pos2(c.x + 2.0, logo.top() + 4.0)), 0.0, anim::fade(pal.accent, t));
        if anim::enabled() {
            let ph = ((now * 0.45) % 1.0) as f32;
            let y = egui::lerp(top..=logo.top(), anim::ease_in_out(ph));
            painter.circle_filled(pos2(c.x, y), 5.0, anim::fade(pal.accent, t * (ph * std::f32::consts::PI).sin()));
        }
        // The logo streams as if downloading while something hovers over the window.
        super::widgets::paint_logo(&painter, logo, now, t);
        super::widgets::paint_text(&painter, pos2(c.x, card.top() + 180.0), egui::Align2::CENTER_CENTER, tr("drop.sub"), 12.5, anim::fade(pal.text_dim, t), card.width() - 32.0);
        anim::request_frame(ctx);
    }

    /// Keyboard navigation in the download list: arrows, Home/End, Page Up/Down (Shift extends
    /// the selection), Enter opens a finished file or pauses/resumes, like a double-click.
    fn list_keys(&mut self, ctx: &Context, cache: &RowCache) {
        let (up, down, home, end, page_up, page_down, enter, shift, left, right) = ctx.input(|i| {
            (
                i.key_pressed(Key::ArrowUp),
                i.key_pressed(Key::ArrowDown),
                i.key_pressed(Key::Home),
                i.key_pressed(Key::End),
                i.key_pressed(Key::PageUp),
                i.key_pressed(Key::PageDown),
                i.key_pressed(Key::Enter),
                i.modifiers.shift,
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
            )
        });
        let n = cache.lines.len();
        let at = self.cursor.and_then(|c| cache.line_of(c));
        // As in a tree: Right opens a group, Left shuts it, or goes to it from one of its files.
        if let Some(set) = self.cursor.and_then(|c| cache.set_of(c)).map(|s| s.id) {
            let on_group = at.is_some_and(|k| matches!(cache.lines[k], super::groups::Line::Head(_)));
            if right && on_group {
                self.set_group_open(set, true);
            } else if left && on_group {
                self.set_group_open(set, false);
            } else if left {
                self.select_line(cache, super::groups::group_key(set));
            }
        }
        if n > 0 && (up || down || home || end || page_up || page_down) {
            const PAGE: usize = 10;
            let next = match at {
                // The first key press lands on the first row (or the last, going up).
                None => if up || end || page_up { n - 1 } else { 0 },
                Some(k) if up => k.saturating_sub(1),
                Some(k) if down => (k + 1).min(n - 1),
                Some(_) if home => 0,
                Some(_) if end => n - 1,
                Some(k) if page_up => k.saturating_sub(PAGE),
                Some(k) => (k + PAGE).min(n - 1),
            };
            let key = cache.line_keys[next];
            if shift {
                let anchor = self.anchor.filter(|a| cache.line_of(*a).is_some()).unwrap_or(key);
                let a = cache.line_of(anchor).unwrap_or(next);
                let (lo, hi) = (a.min(next), a.max(next));
                self.selected = (lo..=hi).flat_map(|k| cache.line_ids(k)).collect();
                self.anchor = Some(anchor);
                self.cursor = Some(key);
                self.scroll_to = Some(key);
            } else {
                self.select_line(cache, key);
            }
        }
        if enter {
            if let Some(set) = self.cursor.and_then(super::groups::key_group) {
                let first = cache.sets.iter().find(|s| s.id == set).map(|s| cache.rows[s.rows[0]].id);
                match first.filter(|_| ctx.input(|i| i.modifiers.command)) {
                    Some(id) => self.actions.push(Action::OpenFolder(id)),
                    None => {
                        let open = self.open_groups.contains(&set);
                        self.set_group_open(set, !open);
                    }
                }
            } else if let Some(row) = self.cursor.and_then(|c| cache.row(c)) {
                self.actions.push(if ctx.input(|i| i.modifiers.command) {
                    Action::OpenFolder(row.id)
                } else if row.rec.status == Status::Completed {
                    Action::OpenFile(row.id)
                } else if row.running {
                    Action::Pause(vec![row.id])
                } else {
                    Action::Start(vec![row.id])
                });
            }
        }
    }

    /// Selects one line (all of a group's files for its row) and scrolls to it.
    fn select_line(&mut self, cache: &RowCache, key: u64) {
        let Some(k) = cache.line_of(key) else { return };
        self.selected = cache.line_ids(k).into_iter().collect();
        self.anchor = Some(key);
        self.cursor = Some(key);
        self.scroll_to = Some(key);
    }

    pub(crate) fn set_group_open(&mut self, group: u64, open: bool) {
        if open {
            if self.open_groups.insert(group) {
                self.reveal_group = Some(group);
            }
            self.shown_groups.insert(group);
        } else {
            self.open_groups.remove(&group);
        }
    }

    /// Reports how "Move to folder…" went: "Moving…" when it takes more than a second (another
    /// drive), then how many moved and, for any that didn't, why.
    fn move_batch_progress(&mut self, ctx: &Context) {
        let Some((state, dir, started, announced)) = &mut self.move_batch else { return };
        let now = ctx.input(|i| i.time);
        let s = state.lock().clone();
        if !s.finished {
            // Wall time from when the folder was picked: the frame's time was read before the
            // picker opened, and the engine only wakes the window after each file.
            let wait = std::time::Duration::from_secs(1).saturating_sub(started.elapsed());
            if !*announced && !wait.is_zero() {
                ctx.request_repaint_after(wait);
            } else if !*announced {
                *announced = true;
                let text = if s.total == 1 { tr("ren.moving").to_string() } else { trf("toast.moving_files", &[("n", &s.total)]) };
                self.toasts.push(text, ToastKind::Info, now);
            }
            return;
        }
        let folder = short_path(dir);
        if s.failed.is_empty() {
            let key = if s.moved == 1 { "toast.one_moved" } else { "toast.files_moved" };
            self.toasts.push(trf(key, &[("n", &s.moved), ("path", &folder)]), ToastKind::Success, now);
        } else {
            let text = if s.moved == 0 {
                tr("toast.moved_none").to_string()
            } else {
                trf("toast.moved_some", &[("moved", &s.moved), ("total", &s.total), ("path", &folder)])
            };
            self.toasts.push(text, ToastKind::Error, now);
            let (name, e) = &s.failed[0];
            let mut detail = format!("{name}: {}", super::dialogs::file_error_text(e));
            if s.failed.len() > 1 {
                detail.push_str(&trf("toast.and_more", &[("n", &(s.failed.len() - 1))]));
            }
            self.toasts.set_detail(detail);
        }
        self.move_batch = None;
    }

    fn apply_actions(&mut self, ctx: &Context, cache: &RowCache, now: f64) {
        // egui runs a frame twice when a pass asks to be discarded (e.g. something new laid out
        // for the first time), with the same input: the clicks come again in the next pass.
        // Acting on both would toggle things twice (the details panel wouldn't reopen).
        if ctx.will_discard() {
            self.actions.clear();
            return;
        }
        let find = |id: u64| cache.row(id);
        // Several rows go onto the clipboard in the order the list shows them.
        let in_list_order = |ids: &[u64]| -> Vec<&RowData> {
            let mut rows: Vec<&RowData> = ids.iter().filter_map(|id| find(*id)).collect();
            if rows.len() > 1 {
                let pos: std::collections::HashMap<u64, usize> = cache.visible_ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
                rows.sort_by_key(|r| pos.get(&r.id).copied().unwrap_or(usize::MAX));
            }
            rows
        };
        for action in std::mem::take(&mut self.actions) {
            match action {
                Action::Start(ids) => {
                    for id in ids {
                        if find(id).is_some_and(|r| r.rec.status != Status::Completed) {
                            self.engine.start(id);
                        }
                    }
                }
                Action::Pause(ids) => ids.into_iter().for_each(|id| self.engine.pause(id)),
                Action::Restart(ids) => ids.into_iter().for_each(|id| self.engine.restart(id)),
                Action::Remove(ids) => {
                    // The first few visible rows fly into the toolbar's bin.
                    if anim::enabled() && self.bin_rect.is_some() {
                        for (k, id) in ids.iter().filter(|id| self.row_rects.contains_key(id)).take(6).enumerate() {
                            if let (Some(r), Some(row)) = (self.row_rects.get(id), find(*id)) {
                                self.ghosts.push((*r, row.category, now + k as f64 * 0.05));
                            }
                        }
                    }
                    for id in ids {
                        self.removing.entry(id).or_insert((now, false));
                        self.selected.remove(&id);
                    }
                }
                Action::RefreshLink(id) => {
                    if let Some(r) = find(id) {
                        self.refresh_dialog = Some(RefreshDialog::new(id, r.rec.file_name.clone(), r.rec.url.clone(), r.rec.page_url.clone(), self.settings.integration));
                    }
                }
                Action::Mirrors(id) => {
                    if let Some(r) = find(id) {
                        self.mirrors_dialog = Some(super::dialogs::MirrorsDialog::new(id, r.rec.file_name.clone(), self.engine.mirrors(id)));
                    }
                }
                Action::PlaceInQueue(id, target, after) => self.engine.place_in_queue(id, target, after),
                Action::AskDelete(ids, delete_files) => {
                    if !ids.is_empty() {
                        let mut d = DeleteDialog::new(ids);
                        d.permanently = self.settings.delete_permanently;
                        d.delete_files = delete_files;
                        self.delete_dialog = Some(d);
                    }
                }
                Action::ConfirmDelete(ids, delete_files) => {
                    for id in ids {
                        self.removing.entry(id).or_insert((now, delete_files));
                        self.selected.remove(&id);
                    }
                }
                Action::OpenFile(id) => {
                    if let Some(r) = find(id) {
                        // An unpacked archive that's gone opens as the folder it left.
                        let path = r.rec.unpacked_to.as_ref().filter(|_| r.unpacked).map_or_else(|| r.rec.path(), std::path::PathBuf::from);
                        if !path.exists() {
                            self.toasts.push(tr("toast.file_missing"), ToastKind::Error, now);
                            self.engine.check_files();
                        } else if open::that(path).is_err() {
                            self.toasts.push(tr("toast.open_failed"), ToastKind::Error, now);
                        }
                    }
                }
                Action::RenameFile(id) => {
                    // Only a finished file has a name of its own to change.
                    if let Some(r) = find(id).filter(|r| r.rec.status == Status::Completed && !r.rec.checksum_checking) {
                        if r.rec.path().is_file() {
                            self.rename_dialog = Some(RenameDialog::new(id, r.rec.path()));
                        } else {
                            self.toasts.push(tr("toast.file_missing"), ToastKind::Error, now);
                            self.engine.check_files();
                        }
                    }
                }
                Action::LocateFile(id) => {
                    if let Some(r) = find(id) {
                        let mut pick = super::file_dialog().set_file_name(&r.rec.file_name);
                        if r.rec.save_dir.is_dir() {
                            pick = pick.set_directory(&r.rec.save_dir);
                        }
                        if let Some(p) = pick.pick_file() {
                            match self.engine.locate_file(id, &p) {
                                Ok(()) => {
                                    let path = short_path(&p);
                                    self.toasts.push(trf("toast.file_moved", &[("path", &path)]), ToastKind::Success, now);
                                }
                                Err(e) => self.toasts.push(file_error_text(&e), ToastKind::Error, now),
                            }
                        }
                    }
                }
                Action::OpenWith(id) => {
                    if let Some(r) = find(id) {
                        let path = r.rec.path();
                        if path.is_file() {
                            crate::win32::open_with(&path);
                        } else {
                            self.engine.check_files();
                            self.toasts.push(tr("toast.open_failed"), ToastKind::Error, now);
                        }
                    }
                }
                Action::OpenFolder(id) => {
                    if let Some(r) = find(id) {
                        match r.rec.unpacked_to.as_ref().filter(|_| r.unpacked) {
                            Some(folder) => util::reveal_in_folder(std::path::Path::new(folder)),
                            None => util::reveal_in_folder(&r.rec.path()),
                        }
                    }
                }
                Action::MoveFiles(ids) => {
                    // Finished files that are there and not being checked; the others stay.
                    let rows: Vec<&RowData> = ids
                        .iter()
                        .filter_map(|id| find(*id))
                        .filter(|r| r.rec.status == Status::Completed && !r.missing && !r.rec.checksum_checking)
                        .collect();
                    let busy = self.move_batch.as_ref().is_some_and(|(s, ..)| !s.lock().finished);
                    if rows.is_empty() || busy {
                        let key = if busy { "file.busy" } else { "toast.nothing_to_move" };
                        self.toasts.push(tr(key), ToastKind::Error, now);
                    } else if let Some(first) = rows.first() {
                        let mut pick = super::file_dialog();
                        if first.rec.save_dir.is_dir() {
                            pick = pick.set_directory(&first.rec.save_dir);
                        }
                        if let Some(dir) = pick.pick_folder() {
                            let state = std::sync::Arc::default();
                            self.engine.move_files(rows.iter().map(|r| r.id).collect(), dir.clone(), std::sync::Arc::clone(&state));
                            self.move_batch = Some((state, dir, std::time::Instant::now(), false));
                        }
                    }
                }
                Action::CopyFiles(ids) => {
                    let paths: Vec<std::path::PathBuf> = in_list_order(&ids)
                        .into_iter()
                        .filter(|r| r.rec.status == Status::Completed && !r.missing)
                        .map(|r| r.rec.path())
                        .filter(|p| p.is_file())
                        .collect();
                    if paths.is_empty() {
                        self.engine.check_files();
                        self.toasts.push(tr("toast.file_missing"), ToastKind::Error, now);
                    } else if crate::win32::copy_files(&paths) {
                        let msg = if paths.len() == 1 { tr("toast.file_copied").to_string() } else { trf("toast.files_copied", &[("n", &paths.len())]) };
                        self.toasts.push(msg, ToastKind::Info, now);
                    } else {
                        self.toasts.push(tr("toast.clipboard_busy"), ToastKind::Error, now);
                    }
                }
                Action::CopyPath(ids) => {
                    let paths: Vec<String> = in_list_order(&ids).into_iter().map(|r| r.rec.path().display().to_string()).collect();
                    if !paths.is_empty() {
                        let text = paths.join("\n");
                        // Not offered back as a link to download.
                        crate::dropzone::ignore_clipboard(&text);
                        ctx.copy_text(text);
                        let msg = if paths.len() == 1 { tr("toast.path_copied").to_string() } else { trf("toast.paths_copied", &[("n", &paths.len())]) };
                        self.toasts.push(msg, ToastKind::Info, now);
                    }
                }
                Action::CopyLink(ids) => {
                    let links: Vec<String> = in_list_order(&ids).into_iter().map(|r| r.rec.url.clone()).collect();
                    if !links.is_empty() {
                        crate::dropzone::ignore_clipboard(&links.join("\n"));
                        ctx.copy_text(links.join("\n"));
                        let msg = if links.len() == 1 {
                            tr("toast.link_copied").to_string()
                        } else {
                            trf("toast.links_copied", &[("n", &links.len())])
                        };
                        self.toasts.push(msg, ToastKind::Info, now);
                    }
                }
                Action::MoveToQueue(ids, q) => self.engine.set_queue(&ids, Some(q)),
                Action::MoveInQueue(id, to) => self.engine.move_in_queue(id, to),
                Action::Add(req) => {
                    if !self.settings.onboarding_done {
                        let mut s = self.settings.clone();
                        s.onboarding_done = true;
                        self.engine.update_settings(s);
                    }
                    if req.dir_picked {
                        let dir = req.dir.display().to_string();
                        let mut s = self.settings.clone();
                        s.recent_folders.retain(|f| *f != dir);
                        s.recent_folders.insert(0, dir);
                        s.recent_folders.truncate(5);
                        self.engine.update_settings(s.clone());
                        self.settings = s;
                    }
                    let single = req.urls.len() == 1 && req.zip.is_empty();
                    let count = req.urls.len();
                    let mut last_new = None;
                    let mut new_ids = Vec::new();
                    for (i, url) in req.urls.into_iter().enumerate() {
                        let page_ck = req.page_checksums.get(&url).cloned();
                        let file_name = if single { req.name.clone() } else { req.names.get(i).cloned().flatten() };
                        // Sorting by type: each link goes into its own type's folder.
                        let save_dir = match &req.sort {
                            Some(s) if !single => {
                                s.folder_for(&file_name.clone().or_else(|| util::filename_from_url(&url)).unwrap_or_default())
                            }
                            _ => req.dir.clone(),
                        };
                        // A file out of an archive keeps its folders, under one named after it.
                        let job = req.zip.get(i).cloned();
                        let (file_name, save_dir) = match &job {
                            Some(j) => {
                                let (inside, name) = j.name.rsplit_once('/').unwrap_or(("", &j.name));
                                let mut dir = req.dir.join(&req.zip_folder);
                                dir.extend(inside.split('/').filter(|p| !p.is_empty()));
                                (Some(name.to_string()), dir)
                            }
                            None => (file_name, save_dir),
                        };
                        let link = url.clone();
                        let opts = AddOptions {
                            after: req.after,
                            url,
                            file_name,
                            save_dir,
                            connections: req.connections,
                            queue_id: if req.start || req.start_at.is_some() { None } else { Some(req.queue) },
                            start: req.start,
                            size_hint: job.as_ref().map(|j| j.size).or(if single { req.size } else { None }),
                            resumable_hint: single && req.resumable,
                            checksum: if single { req.checksum.clone() } else { page_ck.clone() },
                            checksum_source: if single {
                                req.checksum_source.clone()
                            } else {
                                page_ck.is_some().then_some(crate::model::ChecksumSource::Page)
                            },
                            find_checksum: req.find_checksum,
                            overwrite: req.overwrite,
                            headers: req.headers.clone(),
                        };
                        let new_id = match &req.media {
                            None if job.is_some() => self.engine.add_zip(opts, job.expect("checked")),
                            None => self.engine.add(opts),
                            Some(MediaPick::Stream { choice, quality }) => {
                                self.engine.add_stream(opts, crate::model::StreamJob { source: link, choice: *choice, quality: quality.clone(), ..Default::default() })
                            }
                            Some(MediaPick::Video { choice, quality, est }) => {
                                self.engine.add_video(opts, crate::model::VideoJob { choice: *choice, quality: quality.clone(), est_bytes: *est, ..Default::default() })
                            }
                        };
                        last_new = Some(new_id);
                        new_ids.push(new_id);
                        if !req.page_title.is_empty() {
                            self.engine.set_page_title(new_id, &req.page_title);
                        }
                        if let Some(at) = req.start_at {
                            self.engine.schedule(new_id, at);
                        }
                        if req.limit_kbps > 0 {
                            self.engine.set_speed_limit(&[new_id], req.limit_kbps);
                        }
                        // Fresh from the dialog: the first few fly out of its button, and each row
                        // slides in as its card lands.
                        let k = self.launches.len();
                        match self.pending_launch {
                            Some(from) if anim::enabled() && k < 6 => {
                                let start = now + k as f64 * 0.07;
                                let name = self.engine.items().iter().find(|i| i.id == new_id).map(|i| i.rec.lock().file_name.clone()).unwrap_or_default();
                                let cat = crate::model::Category::from_file_name(&name);
                                self.launches.push((new_id, from, start, cat, name));
                                // One run down the trail for the batch, reaching its lowest row.
                                match &mut self.trail_run {
                                    Some((ids, at)) if *at == now => ids.push(new_id),
                                    run => *run = Some((vec![new_id], now)),
                                }
                                // Lands when the card does (the flight follows the animation speed).
                                self.arrived.insert(new_id, start + (LAUNCH_FLIGHT / anim::speed().max(0.05)) as f64);
                                // The card is the entrance: no second fade or slide on the row.
                                self.flown.insert(new_id);
                                self.seen.insert(new_id, 0.0);
                            }
                            _ => {
                                self.arrived.insert(new_id, now);
                            }
                        }
                    }
                    self.pending_launch = None;
                    if let Some(name) = req.group.as_deref().filter(|_| new_ids.len() > 1) {
                        self.engine.set_group(&new_ids, Some(name));
                    }
                    // Scroll the newest one into view as soon as the list has it (a frame or two).
                    if let Some(id) = last_new {
                        self.pending_reveal = Some((id, now + 2.0));
                    }
                    if count > 1 {
                        self.toasts.push(trf("toast.added_n", &[("n", &count)]), ToastKind::Info, now);
                    } else if let (true, Some(id)) = (req.silent, last_new) {
                        let said = if req.start { "toast.started" } else { "toast.queued_name" };
                        // Started without the dialog: say so, and let it be taken back.
                        let file = self.engine.items().iter().find(|i| i.id == id).map(|i| i.rec.lock().file_name.clone()).unwrap_or_default();
                        self.toasts.push_with(
                            trf(said, &[("name", &file)]),
                            ToastKind::Info,
                            now,
                            vec![(tr("toast.undo").into(), ToastAction::CancelAdded(id))],
                        );
                    } else if !req.start {
                        self.toasts.push(tr("toast.added_queue"), ToastKind::Info, now);
                    }
                }
                Action::OpenAdd => self.open_add(String::new(), None, Headers::new()),
                Action::ShowShortcuts => {
                    if self.shortcuts_dialog.as_ref().is_some_and(|d| d.open) {
                        if let Some(d) = &mut self.shortcuts_dialog {
                            d.open = false;
                        }
                    } else {
                        self.shortcuts_dialog = Some(super::dialogs::ShortcutsDialog::new());
                    }
                }
                Action::OpenSettings => {
                    self.settings_dialog = Some(SettingsDialog::new(self.settings.clone()))
                }
                Action::OpenSettingsTab(tab) => {
                    self.settings_dialog = Some(SettingsDialog::new(self.settings.clone()).at_tab(tab))
                }
                Action::OpenImport => {
                    self.settings_dialog = Some(SettingsDialog::new(self.settings.clone()).at_import())
                }
                Action::OpenWhatsNew => {
                    // About is the last tab; its release notes load from GitHub as they are opened.
                    let slot = std::sync::Arc::new(parking_lot::Mutex::new(crate::engine::ReleasesState::Loading));
                    self.engine.fetch_releases(slot.clone());
                    self.settings_dialog = Some(SettingsDialog::new(self.settings.clone()).at_tab(6).with_changelog(slot));
                }
                Action::OpenTidy => self.tidy_dialog = Some(super::tidy::TidyDialog::new(&self.engine)),
                Action::OpenQueues => {
                    let sel = match self.filter {
                        Filter::Queue(q) => q,
                        _ => MAIN_QUEUE,
                    };
                    self.queue_dialog = Some(QueueDialog::new(sel));
                }
                Action::StartQueue(q) => self.engine.start_queue(q),
                Action::StopQueue(q) => self.engine.stop_queue(q),
                Action::DrainQueue(q) => self.engine.drain_queue(q),
                Action::PauseFor(until) => self.engine.pause_for(until),
                Action::EndPause => self.engine.end_pause(),
                Action::InOrder(ids, on) => self.engine.set_in_order(&ids, on),
                Action::Ungroup(ids) => self.engine.set_group(&ids, None),
                Action::PlayNow(id) => {
                    if let Some(path) = self.engine.file_path(id) {
                        let _ = open::that(path);
                    }
                }
                Action::ToggleDetails => self.details_open = !self.details_open,
                Action::ShowLog(id) => {
                    if !cache.visible_ids.contains(&id) {
                        self.filter = Filter::All;
                        self.search.clear();
                    }
                    self.open_group_of(id, &cache);
                    self.selected.clear();
                    self.selected.insert(id);
                    self.anchor = Some(id);
                    self.cursor = Some(id);
                    self.scroll_to = Some(id);
                    self.details_open = true;
                    self.set_details_tab(2);
                }
                Action::CheckAgain(id) => {
                    let exists = self.engine.file_path(id).is_some_and(|p| p.exists());
                    if !exists {
                        self.toasts.push(tr("toast.file_missing"), ToastKind::Error, now);
                    } else if self.engine.verify_again(id) {
                        self.toasts.push(tr("toast.checking"), ToastKind::Info, now);
                    }
                }
                Action::CopyChecksum(id) => {
                    if let Some(hash) = find(id).and_then(|r| r.rec.checksum.clone()) {
                        crate::dropzone::ignore_clipboard(&hash);
                        ctx.copy_text(hash);
                        self.toasts.push(tr("toast.checksum_copied"), ToastKind::Info, now);
                    } else if self.engine.file_path(id).is_some_and(|p| p.is_file()) {
                        // None on record: work one out, and copy it when it's ready.
                        self.toasts.push(tr("toast.hashing"), ToastKind::Info, now);
                        self.hash_clip = crate::win32::clipboard_sequence();
                        self.engine.hash_file(id);
                    } else {
                        self.toasts.push(tr("toast.file_missing"), ToastKind::Error, now);
                    }
                }
                Action::AskChecksum(id) => {
                    if let Some(r) = find(id) {
                        self.checksum_dialog = Some(ChecksumDialog::new(id, r.rec.file_name.clone()));
                    }
                }
                Action::CopyReport(id) => {
                    if let Some(text) = self.engine.problem_report(id) {
                        // It holds a link: not one to offer to download.
                        crate::dropzone::ignore_clipboard(&text);
                        ctx.copy_text(text);
                        self.toasts.push(tr("toast.report_copied"), ToastKind::Info, now);
                    }
                }
                Action::Watch(ids, on) => {
                    self.engine.set_watch(&ids, on);
                    if on {
                        self.toasts.push(tr("toast.watching"), ToastKind::Info, now);
                    }
                }
                Action::CheckNewer(ids) => self.engine.check_now(&ids),
                Action::GetNewer(id) => {
                    // The record itself, not the cached row: a toast's button can come late.
                    let old = self.engine.items().iter().find(|i| i.id == id).map(|i| i.rec.lock().clone());
                    let Some(old) = old else { continue };
                    let Some(newer) = old.newer else { continue };
                    let new_id = self.engine.add(AddOptions {
                        url: newer.url,
                        after: 0,
                        file_name: Some(newer.name),
                        save_dir: old.save_dir,
                        connections: old.connections,
                        queue_id: None,
                        start: true,
                        size_hint: None,
                        resumable_hint: false,
                        // Where the old one came from stays with the new one, and so do its tags.
                        headers: if old.page_url.is_empty() { Headers::new() } else { vec![("referer".into(), old.page_url.clone())] },
                        checksum: None,
                        checksum_source: None,
                        find_checksum: self.settings.find_checksums,
                        overwrite: false,
                    });
                    self.engine.set_page_title(new_id, &old.page_title);
                    for tag in &old.tags {
                        self.engine.set_tag(&[new_id], tag, true);
                    }
                    // The newer copy is the one to watch from now on.
                    self.engine.set_watch(&[id], false);
                    self.engine.set_watch(&[new_id], true);
                }
            }
        }
    }

    fn dialogs(&mut self, ctx: &Context, pal: &Palette, cache: &RowCache) {
        if let Some(d) = &mut self.add_dialog {
            match d.show(ctx, pal, &self.engine, &self.queues) {
                AddResult::None => {}
                AddResult::Cancel => d.open = false,
                AddResult::VideoSettings => self.actions.push(Action::OpenSettingsTab(5)),
                AddResult::Show(id) => {
                    d.open = false;
                    self.filter = Filter::All;
                    self.selected.clear();
                    self.selected.insert(id);
                    self.scroll_to = Some(id);
                }
                AddResult::Add(req) => {
                    d.open = false;
                    self.pending_launch = d.launched_from.take();
                    self.actions.push(Action::Add(req));
                }
            }
            if !d.open && !d.visible {
                self.add_dialog = None;
            }
        }
        if let Some(d) = &mut self.settings_dialog {
            if d.show(ctx, pal, &self.engine) {
                d.open = false;
            }
            if !d.open {
                d.finish_rule_removal();
            }
            // Values that change outside the dialog; its copy must not overwrite them.
            d.s.window = self.settings.window;
            d.s.onboarding_done = self.settings.onboarding_done;
            d.s.columns = self.settings.columns.clone();
            if d.s != self.settings {
                self.engine.update_settings(d.s.clone());
            }
            // "Show history" in Settings: the history takes its place.
            if std::mem::take(&mut d.want_history) {
                d.open = false;
                d.finish_rule_removal();
                self.history_dialog = Some(super::dialogs::HistoryDialog::new());
            }
            // A pairing code is only good while it can be seen.
            if !d.open {
                self.engine.cancel_pairing();
            }
            if !d.open && !d.visible {
                self.settings_dialog = None;
            }
        }
        if let Some(d) = &mut self.history_dialog {
            let again = d.show(ctx, pal, &self.engine);
            if !d.open && !d.visible {
                self.history_dialog = None;
            }
            if let Some(url) = again {
                self.open_add(url, None, Headers::new());
            }
        }
        if let Some(d) = &mut self.shortcuts_dialog {
            d.show(ctx, pal);
            if !d.open && !d.visible {
                self.shortcuts_dialog = None;
            }
        }
        if let Some(d) = &mut self.usage_dialog {
            d.show(ctx, pal, &self.engine);
            if !d.open && !d.visible {
                self.usage_dialog = None;
            }
        }
        if let Some(d) = &mut self.tidy_dialog {
            if let Some(ids) = d.show(ctx, pal) {
                self.actions.push(Action::AskDelete(ids, true));
            }
            if !d.open && !d.visible {
                self.tidy_dialog = None;
            }
        }
        if let Some(d) = &mut self.queue_dialog {
            if d.show(ctx, pal, &self.engine, &self.queues, &cache.counts.queues) {
                d.open = false;
            }
            if !d.open && !d.visible {
                self.queue_dialog = None;
            }
        }
        let mut close_choice = None;
        if let Some(d) = &mut self.close_dialog {
            if let Some(choice) = d.show(ctx, pal, cache.counts.active) {
                d.open = false;
                close_choice = Some((choice, d.remember));
            }
            if !d.open && !d.visible {
                self.close_dialog = None;
            }
        }
        if let Some((choice, remember)) = close_choice {
            if remember && choice != CloseChoice::Cancel {
                let action = if choice == CloseChoice::Tray { CloseAction::Tray } else { CloseAction::Quit };
                let mut s = self.settings.clone();
                s.close_action = action;
                self.engine.update_settings(s);
                // An open Settings dialog pushes its own copy every frame; keep it in step.
                if let Some(sd) = &mut self.settings_dialog {
                    sd.s.close_action = action;
                }
            }
            match choice {
                CloseChoice::Tray => self.hide_to_tray(ctx),
                CloseChoice::Quit => {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                CloseChoice::Cancel => {}
            }
        }
        if let Some(d) = &mut self.refresh_dialog {
            match d.show(ctx, pal, &self.engine) {
                Some(RefreshOutcome::Resumed(name)) => {
                    self.toasts.push(trf("toast.link_refreshed", &[("name", &name)]), ToastKind::Success, ctx.input(|i| i.time));
                }
                Some(RefreshOutcome::Restarted(name)) => {
                    self.toasts.push(trf("toast.link_restarted", &[("name", &name)]), ToastKind::Info, ctx.input(|i| i.time));
                }
                _ => {}
            }
            if !d.open && !d.visible {
                self.refresh_dialog = None;
            }
        }
        if let Some(d) = &mut self.rename_dialog {
            if let Some(new) = d.show(ctx, pal, &self.engine) {
                let path = short_path(&new);
                self.toasts.push(trf("toast.file_moved", &[("path", &path)]), ToastKind::Success, ctx.input(|i| i.time));
            }
            if !d.open && !d.visible {
                self.rename_dialog = None;
            }
        }
        if let Some(d) = &mut self.mirrors_dialog {
            d.show(ctx, pal, &self.engine);
            if !d.open && !d.visible {
                self.mirrors_dialog = None;
            }
        }
        if let Some(d) = &mut self.checksum_dialog {
            if d.show(ctx, pal, &self.engine) {
                self.toasts.push(tr("toast.checking"), ToastKind::Info, ctx.input(|i| i.time));
            }
            if !d.open && !d.visible {
                self.checksum_dialog = None;
            }
        }
        if let Some(error) = ctx.data_mut(|d| d.remove_temp::<String>(super::dialogs::save_failed_id())) {
            self.toasts.push(trf("set.backup_failed", &[("error", &error)]), ToastKind::Error, ctx.input(|i| i.time));
        }
        self.move_batch_progress(ctx);
        if let Some(d) = &mut self.delete_dialog {
            if let Some(confirm) = d.show(ctx, pal) {
                d.open = false;
                if confirm {
                    self.actions.push(Action::ConfirmDelete(d.ids.clone(), d.delete_files));
                }
            }
            if !d.open && !d.visible {
                self.delete_dialog = None;
            }
        }
    }
}

fn setup_style(ctx: &Context) {
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    ctx.all_styles_mut(|s| {
        use egui::{FontId, TextStyle};
        s.spacing.item_spacing = vec2(8.0, 8.0);
        // Thin scrollbars that show while the pointer is over the list, like Windows 11's.
        s.spacing.scroll = egui::style::ScrollStyle {
            floating: true,
            bar_width: 8.0,
            floating_width: 3.0,
            floating_allocated_width: 0.0,
            dormant_handle_opacity: 0.0,
            dormant_background_opacity: 0.0,
            active_handle_opacity: 0.5,
            active_background_opacity: 0.0,
            interact_handle_opacity: 0.8,
            interact_background_opacity: 0.1,
            ..egui::style::ScrollStyle::floating()
        };
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.slider_width = 220.0;
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(20.0));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5));
        s.animation_time = 0.18;
    });
}

impl eframe::App for App {
    /// A minimized window has nothing to lay out: with no size, egui keeps the last one, so a
    /// frame drawn meanwhile doesn't collapse the sidebar (and reopen it after the restore).
    fn raw_input_hook(&mut self, _ctx: &Context, input: &mut egui::RawInput) {
        if crate::win32::is_minimized() {
            input.screen_rect = None;
        }
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let frame_start = std::time::Instant::now();
        if self.frames_drawn < 3 {
            crate::perf::note(&format!("startup: frame {} begins", self.frames_drawn + 1));
        }
        self.frames_drawn += 1;
        let now = ctx.input(|i| i.time);
        if self.tray_start_pending {
            if crate::win32::is_visible() {
                // Minimize through egui so winit knows; the tray style follows once it has.
                crate::perf::note("tray start: shown by eframe, minimizing");
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                crate::win32::finish_tray_start();
                self.tray_start_pending = false;
            } else {
                ctx.request_repaint();
            }
        }
        if let Some(p) = ctx.input(|i| i.pointer.any_click().then(|| i.pointer.interact_pos()).flatten()) {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("last_click"), (p, now)));
        }
        let (kb, mouse) = ctx.input(|i| {
            let keys = [Key::Tab, Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End, Key::PageUp, Key::PageDown];
            (keys.iter().any(|k| i.key_pressed(*k)), i.pointer.any_pressed())
        });
        if mouse {
            super::widgets::set_keyboard_nav(false);
        } else if kb {
            super::widgets::set_keyboard_nav(true);
        }
        self.settings = self.engine.settings();
        if !self.version_checked {
            // Once per start: after an update, say so, with a way to read what changed. A fresh
            // install (no version kept and the first-run checklist not done) says nothing.
            self.version_checked = true;
            let current = env!("CARGO_PKG_VERSION");
            if self.settings.last_version != current {
                if !self.settings.last_version.is_empty() || self.settings.onboarding_done {
                    self.toasts.push_with(trf("upd.updated", &[("v", &current)]), ToastKind::Info, now, vec![(tr("upd.whats_new").into(), ToastAction::WhatsNew)]);
                }
                let mut s = self.settings.clone();
                s.last_version = current.to_string();
                self.engine.update_settings(s.clone());
                self.settings = s;
            }
        }
        super::tray::sync_after_done();
        // The sort order comes back after a restart.
        if (self.sort.0 as u8, self.sort.1) != (self.settings.sort_column, self.settings.sort_ascending) {
            let mut s = self.settings.clone();
            (s.sort_column, s.sort_ascending) = (self.sort.0 as u8, self.sort.1);
            self.engine.update_settings(s.clone());
            self.settings = s;
        }
        if !self.pending_links.is_empty() {
            let text = std::mem::take(&mut self.pending_links).join("\n");
            self.open_add(text, None, Headers::new());
        }
        {
            let look = (self.settings.theme, self.settings.accent);
            if self.last_look.is_some_and(|l| l != look) && anim::enabled() {
                self.line_change = Some(ctx.input(|i| i.time));
            }
            self.last_look = Some(look);
        }
        {
            let t = ctx.input(|i| i.time);
            self.arrived.retain(|_, at| t - *at < 3.0);
            self.flown.retain(|id| self.arrived.contains_key(id));
            self.finished_at.retain(|_, at| t - *at < 3.0);
        }
        {
            let narrow = ctx.screen_rect().width() < NARROW_WINDOW;
            self.nav_narrow = anim::ease_in_out(anim::timed_toggle(ctx, Id::new("nav_narrow"), narrow, anim::MOVE));
            self.nav_w = egui::lerp(SIDEBAR_W..=SIDEBAR_NARROW_W, self.nav_narrow);
        }
        // Zoom: Settings → Appearance sets it; Ctrl + / Ctrl - / Ctrl 0 (egui) change it and
        // are remembered.
        if (self.settings.ui_zoom - self.applied_zoom).abs() > 0.001 {
            ctx.set_zoom_factor(self.settings.ui_zoom);
            self.applied_zoom = self.settings.ui_zoom;
        } else if (ctx.zoom_factor() - self.applied_zoom).abs() > 0.001 {
            let z = ((ctx.zoom_factor() * 10.0).round() / 10.0).clamp(0.7, 1.6);
            ctx.set_zoom_factor(z);
            self.applied_zoom = z;
            if let Some(d) = &mut self.settings_dialog {
                d.s.ui_zoom = z;
            }
            let mut s = self.settings.clone();
            s.ui_zoom = z;
            self.engine.update_settings(s.clone());
            self.settings = s;
        }
        self.queues = self.engine.queues();
        let speed = if self.settings.reduce_motion || anim::os_motion_off(ctx) { 0.0 } else { self.settings.anim_speed };
        anim::set_speed(speed);
        // egui's own fades (menus, dropdowns, tooltips, collapsing) follow the same setting.
        let egui_time = if speed <= 0.01 { 0.0 } else { 0.18 / speed };
        if (ctx.style().animation_time - egui_time).abs() > 1e-4 {
            ctx.all_styles_mut(|s| s.animation_time = egui_time);
        }
        self.sync_language(ctx);
        self.sync_window_chrome(ctx);
        self.handle_close(ctx);
        self.track_placement(ctx, now);
        let pal = self.palette(ctx);
        let compact = self.settings.compact_titlebar;
        // Desktop popups are drawn outside egui; they get the theme's colours from here.
        let rgb = |c: egui::Color32| [c.r(), c.g(), c.b()];
        crate::popup::set_look(crate::popup::Look {
            surface: rgb(pal.surface),
            surface2: rgb(pal.surface2),
            border: rgb(pal.border),
            text: rgb(pal.text),
            text_dim: rgb(pal.text_dim),
            band: rgb(theme::SIGN_BAND),
            info: rgb(pal.accent),
            success: rgb(pal.success),
            danger: rgb(pal.danger),
            motion: anim::enabled(),
        });

        self.process_events(ctx, now);
        // The global shortcut follows its setting. It needs the window, so it is set from here.
        if crate::win32::available() && self.hotkey_set != Some(self.settings.paste_hotkey) {
            self.hotkey_set = Some(self.settings.paste_hotkey);
            if !crate::win32::set_hotkey(self.settings.paste_hotkey) {
                self.toasts.push(tr("toast.hotkey_taken"), ToastKind::Error, now);
            }
        }
        // Rows whose removal animation has ended leave the engine before the list is read, so the
        // list and the removal agree within this frame. (Done after reading it, the removed row
        // got its height back for one frame and the rows below jumped: a flicker as the "Removed"
        // notification appeared.)
        self.finish_removals(now);
        // The row cache is moved out for the frame so panels can borrow it alongside `self`.
        let mut cache = std::mem::take(&mut self.cache);
        crate::perf::time("ui.snapshot", || cache.refresh(&self.engine, &self.queues));
        // Taskbar preview buttons: Pause all / Resume all, enabled when they'd do something.
        crate::win32::set_thumb_buttons(
            cache.counts.active > 0,
            cache.counts.unfinished > cache.counts.active,
            (tr("tray.pause_all"), tr("tray.resume_all")),
            i18n::current() as u64,
        );
        let pending: Vec<u32> = std::mem::take(&mut *self.commands.lock().unwrap());
        for c in pending {
            use crate::win32::command;
            match c {
                command::NEW => self.actions.push(Action::OpenAdd),
                command::PASTE => {
                    let text = crate::win32::clipboard_text().unwrap_or_default();
                    if ["http://", "https://", "ftp://", "ftps://", "ftpes://"].iter().any(|s| text.contains(s)) {
                        self.open_add(text, None, Headers::new());
                    } else {
                        self.actions.push(Action::OpenAdd);
                    }
                }
                // Only here when this copy was started with it (`--resume-all`).
                command::PAUSE_ALL => self.engine.pause_all(),
                command::RESUME_ALL => self.engine.resume_all(),
                command::OPEN_FOLDER => {
                    let dir = self.settings.download_dir.clone();
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = open::that_detached(dir);
                }
                _ => {}
            }
        }
        if cache.rebuilt {
            crate::perf::time("ui.track_seen", || self.track_seen(&cache, now));
        }
        cache.refresh_expected(&self.queues, &self.settings, now);
        let base = self.base_filter();
        let expanded: HashSet<u64> = self.open_groups.union(&self.shown_groups).copied().collect();
        crate::perf::time("ui.view",|| cache.update_view(base, &self.search, &self.smart, self.sort, super::list::fold_hidden(ctx, self.settings.collapsed_groups), &expanded, &self.queues, now));
        self.shortcuts(ctx, &cache);
        self.command_palette(ctx, &pal, &cache);

        // While a dialog is open the backdrop stops the pointer and Tab, but a screen reader can
        // ask for any button by name. Its requests are held back from the window's own panels
        // and handed on to what is drawn after them: the dialog.
        let mut held = Vec::new();
        if ctx.memory(|m| m.top_modal_layer().is_some()) {
            ctx.input_mut(|i| {
                i.events.retain(|e| {
                    let asked = matches!(e, egui::Event::AccessKitActionRequest(_));
                    if asked {
                        held.push(e.clone());
                    }
                    !asked
                })
            });
        }

        egui::TopBottomPanel::top("topbar")
            .exact_height(if compact { 46.0 } else { 52.0 })
            .show_separator_line(false)
            .frame(Frame::default().fill(pal.bg))
            .show(ctx, |ui| crate::perf::time("ui.top_bar", || self.top_bar(ui, &pal, &cache, compact)));

        // Before the status bar, so the sidebar runs to the bottom and the status bar begins at
        // its edge, on the trail.
        egui::SidePanel::left("sidebar")
            .exact_width(self.nav_w)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::default().fill(pal.sidebar).inner_margin(Margin::symmetric(12, 0)))
            .show(ctx, |ui| crate::perf::time("ui.sidebar", || self.sidebar(ui, &pal, &cache)));

        egui::TopBottomPanel::bottom("status")
            .exact_height(30.0)
            .show_separator_line(false)
            .frame(Frame::default().fill(pal.bg))
            .show(ctx, |ui| self.status_bar(ui, &pal, &cache, now));

        self.details(ctx, &pal, &cache);

        egui::CentralPanel::default()
            .frame(Frame::default().fill(pal.bg))
            .show(ctx, |ui| crate::perf::time("ui.list", || self.list(ui, &pal, &cache)));

        ctx.input_mut(|i| i.events.append(&mut held));
        self.dialogs(ctx, &pal, &cache);
        // A clicked notification: its download, whatever the list was showing.
        if let Some(id) = crate::notify::take_select().filter(|id| self.engine.items().iter().any(|i| i.id == *id)) {
            self.filter = Filter::All;
            self.search.clear();
            self.open_group_of(id, &cache);
            self.selected.clear();
            self.selected.insert(id);
            self.anchor = Some(id);
            self.cursor = Some(id);
            self.scroll_to = Some(id);
        }
        if let Some(links) = crate::notify::take_offer() {
            self.open_add(links, None, Headers::new());
        }
        if let Some(links) = crate::dropzone::take_dropped() {
            if links.is_empty() {
                self.toasts.push(tr("toast.drop_none"), ToastKind::Error, now);
            } else {
                self.open_add(links.join("\n"), None, Headers::new());
            }
        }
        self.drop_overlay(ctx, &pal, now);
        self.line_change_overlay(ctx, &pal, now);
        self.ghost_overlay(ctx, &pal, now);
        self.launch_overlay(ctx, &pal, now);
        self.toasts.show(ctx, &pal, now, self.details_shown);
        for action in self.toasts.take_triggered() {
            match action {
                ToastAction::Undo(batch) => self.undo_removal(Some(batch)),
                ToastAction::CopyHash => {
                    crate::dropzone::ignore_clipboard(&self.hash_held);
                    ctx.copy_text(self.hash_held.clone());
                    self.toasts.push(tr("toast.checksum_copied"), ToastKind::Info, now);
                }
                ToastAction::OpenFile(id) => self.actions.push(Action::OpenFile(id)),
                ToastAction::Restart(id) => self.actions.push(Action::Restart(vec![id])),
                ToastAction::ShowLog(id) => self.actions.push(Action::ShowLog(id)),
                ToastAction::OpenExtracted(id) => {
                    if let Some(folder) = self.extracted.get(&id) {
                        let _ = open::that_detached(folder);
                    }
                }
                ToastAction::AskDelete(id) => self.actions.push(Action::AskDelete(vec![id], true)),
                ToastAction::CancelAdded(id) => {
                    self.engine.remove(&[id], true);
                    self.selected.remove(&id);
                    // Its "Finished" toast would offer to open a file that's gone.
                    self.toasts.dismiss_for(id, now);
                }
                ToastAction::Unpair(id) => {
                    if let Err(e) = self.engine.remove_phone(&format!("{id:016x}")) {
                        self.toasts.push(trf("set.phone_save_failed", &[("error", &e)]), ToastKind::Error, now);
                    }
                }
                ToastAction::OpenFolder(id) => self.actions.push(Action::OpenFolder(id)),
                ToastAction::ShowCompleted => {
                    self.filter = Filter::Completed;
                    self.search.clear();
                }
                ToastAction::WhatsNew => self.actions.push(Action::OpenWhatsNew),
                ToastAction::GetNewer(id) => self.actions.push(Action::GetNewer(id)),
                ToastAction::OpenUpdate => {
                    if self.engine.can_self_update() {
                        self.engine.install_update();
                    } else if let crate::engine::UpdateState::Available { url, .. } = self.engine.update_state() {
                        let _ = open::that(url);
                    }
                }
            }
        }
        if compact {
            self.window_frame(ctx, &pal);
        }
        self.apply_actions(ctx, &cache, now);

        // Frame pacing. Focused: transitions (hover, dialogs, panels) at the display's refresh
        // rate, live download data at 60 fps (it moves for as long as downloads run). In the
        // background everything runs at 20 fps; with nothing moving, a 1 s heartbeat; while
        // minimized or in the tray, nothing at all. A sleeping window still wakes for engine
        // events (they request their own repaint) and redraws as soon as it is restored.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        // Back from Explorer or another program: files may have been moved or deleted there.
        if focused && !self.was_focused {
            self.engine.check_files();
        }
        self.was_focused = focused;
        // egui doesn't report "minimized" on Windows, so ask the OS.
        let sleeping = crate::win32::is_minimized() || crate::win32::in_tray()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        let animating = cache.any_running || !self.removing.is_empty();
        if sleeping {
            // Running animations (anim::smooth) must not schedule frames either.
            anim::set_frame_interval(f32::INFINITY);
            anim::set_live_interval(f32::INFINITY);
        } else {
            // Unfocused: 30 fps, so progress still looks fluid while you work in another window.
            let live = if focused { 1.0 / 60.0 } else { 1.0 / 30.0 };
            anim::set_frame_interval(if focused { 0.0 } else { live });
            anim::set_live_interval(live);
            anim::request_after(ctx, if animating { live } else { 1.0 });
        }
        self.cache_tags = cache.counts.tags.clone();
        self.cache = cache;
        if crate::perf::enabled() {
            for c in ctx.repaint_causes() {
                *self.repaint_causes.0.entry(format!("{}:{}", c.file, c.line)).or_default() += 1;
            }
            if now - self.repaint_causes.1 > 5.0 {
                let mut v: Vec<_> = self.repaint_causes.0.drain().collect();
                v.sort_by(|a, b| b.1.cmp(&a.1));
                let top: Vec<String> = v.iter().take(4).map(|(k, n)| format!("{k} x{n}")).collect();
                crate::perf::note(&format!("repaint causes: {}", top.join(", ")));
                let full: Vec<String> = anim::take_full_rate().iter().take(5).map(|(k, n)| format!("{k} x{n}")).collect();
                if !full.is_empty() {
                    crate::perf::note(&format!("full-rate requests: {}", full.join(", ")));
                }
                self.repaint_causes.1 = now;
            }
        }
        crate::perf::record("ui.update (total)", frame_start.elapsed());
        // Frame pacing (perf log only): the time between frames, which includes the GPU and
        // presenting, not just this code. A "hitch" is a late frame in the middle of a smooth
        // run: the previous gap was a normal frame, this one is over 40 ms.
        if crate::perf::enabled() {
            let t = std::time::Instant::now();
            let prev_gap = self.frame_pacing.1;
            if let Some(last) = self.frame_pacing.0 {
                let gap = t.duration_since(last);
                if gap < std::time::Duration::from_millis(500) {
                    crate::perf::record("ui.frame_gap", gap);
                }
                // Over two display frames but too short to be idling (idle frames are ~1 s apart).
                let _ = prev_gap;
                if gap > std::time::Duration::from_millis(34) && gap < std::time::Duration::from_millis(300) {
                    crate::perf::note(&format!(
                        "hitch: {:.0} ms between frames (this frame's update {:.1} ms)",
                        gap.as_secs_f64() * 1000.0,
                        frame_start.elapsed().as_secs_f64() * 1000.0
                    ));
                }
                self.frame_pacing.1 = gap.as_secs_f64() * 1000.0;
            }
            self.frame_pacing.0 = Some(t);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.engine.shutdown();
    }
}

/// A dashed rectangle.
fn dashed_border(p: &egui::Painter, r: Rect, stroke: Stroke) {
    let (dash, gap) = (14.0f32, 10.0f32);
    let period = dash + gap;
    let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    let mut walked = 0.0f32;
    for w in corners.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = a.distance(b);
        let dir = (b - a) / len;
        let mut s = -(walked.rem_euclid(period));
        while s < len {
            let (from, to) = (s.max(0.0), (s + dash).min(len));
            if to > from {
                p.line_segment([a + dir * from, a + dir * to], stroke);
            }
            s += period;
        }
        walked += len;
    }
}

/// How long a new download's card takes to fly from the dialog to its row (seconds).
pub(crate) const LAUNCH_FLIGHT: f32 = 0.6;

impl App {
    /// New downloads flying from the dialog's button into their rows: a card with the file's
    /// icon and name arcs over to the row's slot, shrinking to the row's icon, and hands over to
    /// the row's own slide-in as it lands.
    fn launch_overlay(&mut self, ctx: &Context, pal: &Palette, now: f64) {
        if self.launches.is_empty() {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("launches")));
        let screen = ctx.screen_rect();
        let targets = &self.launch_targets;
        // The row's own icon: its size, and the neutral colour the list draws it in.
        let icon_r = if self.settings.compact_rows { 11.0 } else { 14.0 };
        self.launches.retain(|(id, from, start, cat, name)| {
            if now < *start {
                return true;
            }
            let t = anim::progress(now, *start, LAUNCH_FLIGHT);
            if t >= 1.0 {
                return false;
            }
            let e = anim::ease_in_out(t);
            // Into the row's icon spot; if the row isn't on screen (another view), toward the
            // top of the list.
            let b = targets.get(id).copied().unwrap_or(egui::pos2(screen.center().x, screen.top() + 140.0));
            let a = from.center();
            let c = egui::pos2(a.x + (b.x - a.x) * 0.35, a.y.min(b.y) - 70.0);
            let p = a.lerp(c, e).lerp(c.lerp(b, e), e);
            // From button-sized to the row icon's size; the name fades out on the way.
            let w = egui::lerp(from.width().max(140.0)..=30.0, e);
            let h = egui::lerp(from.height()..=30.0, e);
            // Centred on the button at the start; the icon's end of the card follows the path,
            // so it finishes exactly on the row's icon.
            let card = egui::Rect::from_center_size(p + egui::vec2((w - 30.0) / 2.0 * e, 0.0), egui::vec2(w, h));
            let r = egui::lerp(10.0..=15.0, e);
            // The card itself is gone by the landing, leaving only the icon the row takes over.
            let solid = 1.0 - e * e * e;
            painter.rect_filled(card.translate(egui::vec2(0.0, 4.0)), r, anim::fade(pal.shadow, 0.35 * solid));
            painter.rect_filled(card, r, anim::fade(anim::lerp_color(pal.accent_fill, pal.surface2, e), solid));
            let icon_c = egui::pos2(card.left() + 15.0, card.center().y);
            let tint = anim::lerp_color(pal.on_accent, pal.text_dim, e);
            super::widgets::icon_disc(&painter, icon_c, egui::lerp(11.0..=icon_r, e), super::sidebar::cat_icon(*cat), tint, 1.0);
            let name_a = (1.0 - e * 1.8).max(0.0);
            if name_a > 0.01 && card.width() > 60.0 {
                let clip = painter.with_clip_rect(card.shrink(4.0));
                super::widgets::paint_text(&clip, egui::pos2(card.left() + 32.0, card.center().y), egui::Align2::LEFT_CENTER, name, 12.5, anim::fade(pal.on_accent, name_a), card.width() - 40.0);
            }
            true
        });
        ctx.request_repaint();
    }

    /// Removed rows flying into the toolbar's bin: a small card with the file's icon follows
    /// an arc, shrinking, and the bin's lid bumps as it lands.
    fn ghost_overlay(&mut self, ctx: &Context, pal: &Palette, now: f64) {
        let Some(bin) = self.bin_rect else {
            self.ghosts.clear();
            return;
        };
        if self.ghosts.is_empty() {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("ghosts")));
        let mut landed = false;
        self.ghosts.retain(|(from, cat, start)| {
            if now < *start {
                return true;
            }
            let t = anim::progress(now, *start, 0.55);
            if t >= 1.0 {
                landed = true;
                return false;
            }
            let e = anim::ease_in_out(t);
            let a = egui::pos2(from.left() + 42.0, from.center().y);
            let b = bin.center();
            // A quadratic arc that rises before it drops into the bin.
            let c = egui::pos2((a.x + b.x) / 2.0, a.y.min(b.y) - 80.0);
            let p = a.lerp(c, e).lerp(c.lerp(b, e), e);
            let scale = 1.0 - 0.65 * e;
            let card = egui::Rect::from_center_size(p, egui::vec2(46.0, 34.0) * scale);
            let alpha = if t > 0.8 { (1.0 - t) / 0.2 } else { 1.0 };
            painter.rect_filled(card.translate(egui::vec2(0.0, 3.0)), 9.0 * scale, anim::fade(pal.shadow, 0.35 * alpha));
            painter.rect_filled(card, 9.0 * scale, anim::fade(pal.surface2, alpha));
            painter.rect_stroke(card, 9.0 * scale, egui::Stroke::new(1.0f32, anim::fade(pal.border, alpha)), egui::StrokeKind::Inside);
            super::widgets::icon_disc(&painter, p, 11.0 * scale, super::sidebar::cat_icon(*cat), pal.text_dim, alpha);
            true
        });
        if landed {
            self.bin_bump_at = now;
        }
        ctx.request_repaint();
    }

    /// Marks a finished download for the victory run up the trail (big download or queue
    /// finished, when enabled). It starts the next time the list is drawn.
    pub(crate) fn celebrate(&mut self, id: u64) {
        if self.victory.is_none_or(|(had, _)| had != id) {
            self.victory = Some((id, None));
        }
    }

    /// Changing the theme or accent is a line change: the wordmark's stripe runs on along the
    /// foot of the top bar, a station at its head, and its tail follows it in at the far end.
    /// With a dialog open the station travels the dialog's own stripe, laying it anew.
    fn line_change_overlay(&mut self, ctx: &Context, pal: &theme::Palette, now: f64) {
        let Some(t0) = self.line_change else { return };
        let t = ((now - t0) / 0.9) as f32;
        let route: Option<(egui::Rect, bool)> = ctx.data(|d| d.get_temp(Id::new("line_route")));
        let Some((route, dialog)) = route.filter(|_| t < 1.0) else {
            self.line_change = None;
            return;
        };
        let end = route.right() - if dialog { 6.0 } else { 12.0 };
        let at = |p: f32| egui::lerp(route.left()..=end, anim::ease_in_out(p.clamp(0.0, 1.0)));
        let head = at(t / 0.65);
        let y = route.center().y;
        let color = theme::on_sign(pal).accent;
        // The station lets go once it (and, on the top bar, the tail) is in.
        let left = 1.0 - ((t - 0.85) / 0.15).clamp(0.0, 1.0);
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("line_change")));
        if dialog {
            // Track ahead of the station, the laid line behind it.
            if t < 0.65 {
                painter.rect_filled(route.with_min_x(head), 0.0, pal.border);
            }
        } else {
            let tail = at((t - 0.3) / 0.65);
            painter.line_segment([egui::pos2(tail, y), egui::pos2(head, y)], Stroke::new(3.0f32, anim::fade(color, left)));
        }
        let ground = if dialog { pal.surface } else { pal.bg };
        painter.circle(egui::pos2(head, y), 5.0 * left, ground, Stroke::new(2.0 * left, color));
        anim::request_frame(ctx);
    }
}


/// What a command palette row does.
#[derive(Clone)]
enum PaletteCmd {
    New,
    Tidy,
    RetryFailed,
    ClearFinished,
    Settings,
    Queues,
    Details,
    Keys,
    Go(Filter),
    View(usize),
    Show(u64),
    Theme(crate::model::ThemeId),
    Usage,
    History,
    Filters,
    ResumeAll,
    PauseAll,
    StartQueue(u64),
    StopQueue(u64),
    DrainQueue(u64),
    /// Minutes, as in `util::PAUSE_CHOICES`.
    PauseFor(u32),
    EndPause,
}

/// How well `q` matches `text`: higher is better, None if it doesn't. A substring beats
/// letters in order ("nq" finds "New queue"); earlier matches beat later ones.
fn palette_score(text: &str, q: &str) -> Option<i32> {
    if q.is_empty() {
        return Some(0);
    }
    let t = text.to_lowercase();
    if let Some(i) = t.find(q) {
        return Some(1000 - i as i32 - if t.starts_with(q) { 0 } else { 50 });
    }
    let mut it = t.chars();
    let mut gaps = 0;
    for c in q.chars() {
        loop {
            match it.next() {
                Some(x) if x == c => break,
                Some(_) => gaps += 1,
                None => return None,
            }
        }
    }
    Some(500 - gaps)
}

impl App {
    /// Ctrl+K: one box for every command, place, theme and download.
    fn command_palette(&mut self, ctx: &Context, pal: &Palette, cache: &RowCache) {
        let Some((mut query, mut sel, opened)) = self.palette.clone() else { return };
        let now = ctx.input(|i| i.time);
        let q = query.trim().to_lowercase();
        // (label, shortcut, command)
        let mut items: Vec<(String, &str, PaletteCmd)> = vec![
            (tr("pal.new").into(), "Ctrl+N", PaletteCmd::New),
            (tr("pal.settings").into(), "Ctrl+,", PaletteCmd::Settings),
            (tr("pal.queues").into(), "Ctrl+Q", PaletteCmd::Queues),
            (tr("pal.tidy").into(), "", PaletteCmd::Tidy),
            (tr("pal.details").into(), "Ctrl+D", PaletteCmd::Details),
            (tr("pal.keys").into(), "F1", PaletteCmd::Keys),
            (tr("pal.usage").into(), "", PaletteCmd::Usage),
            (tr("pal.history").into(), "Ctrl+H", PaletteCmd::History),
            (tr("pal.filters").into(), "", PaletteCmd::Filters),
            (tr("pal.resume_all").into(), "", PaletteCmd::ResumeAll),
            (tr("pal.pause_all").into(), "", PaletteCmd::PauseAll),
            (trf("pal.go", &[("place", &tr("nav.all"))]), "", PaletteCmd::Go(Filter::All)),
            (trf("pal.go", &[("place", &tr("nav.downloading"))]), "", PaletteCmd::Go(Filter::Active)),
            (trf("pal.go", &[("place", &tr("nav.completed"))]), "", PaletteCmd::Go(Filter::Completed)),
            (trf("pal.go", &[("place", &tr("nav.unfinished"))]), "", PaletteCmd::Go(Filter::Unfinished)),
        ];
        if cache.counts.failed > 0 {
            items.insert(10, (tr("pal.retry_failed").into(), "", PaletteCmd::RetryFailed));
        }
        if !cache.finished_ids().is_empty() {
            items.insert(10, (tr("menu.clear_finished").into(), "", PaletteCmd::ClearFinished));
        }
        for c in Category::all() {
            items.push((trf("pal.go", &[("place", &c.label())]), "", PaletteCmd::Go(Filter::Category(c))));
        }
        for qu in &self.queues {
            items.push((trf("pal.go", &[("place", &qu.display_name())]), "", PaletteCmd::Go(Filter::Queue(qu.id))));
            // Start or stop it, when that does something.
            let ready = cache.counts.queue_ready.get(&qu.id).copied().unwrap_or(0);
            if qu.active {
                items.push((trf("tb.stop_queue_tip", &[("name", &qu.display_name())]), "", PaletteCmd::StopQueue(qu.id)));
                if !qu.drain {
                    items.push((trf("pal.drain", &[("name", &qu.display_name())]), "", PaletteCmd::DrainQueue(qu.id)));
                }
            } else if ready > 0 {
                items.push((trf("tb.start_queue_tip", &[("name", &qu.display_name())]), "", PaletteCmd::StartQueue(qu.id)));
            }
        }
        for (minutes, key) in crate::util::PAUSE_CHOICES {
            items.push((tr(key).into(), "", PaletteCmd::PauseFor(minutes)));
        }
        if self.engine.snoozed_until().is_some() {
            items.push((tr("sb.resume_now").into(), "", PaletteCmd::EndPause));
        }
        for (t, _) in &cache.counts.tags {
            items.push((trf("pal.go", &[("place", &format!("#{t}"))]), "", PaletteCmd::Go(Filter::Tag(crate::model::tag_id(t)))));
        }
        for (i, v) in self.settings.views.iter().enumerate() {
            items.push((trf("pal.go", &[("place", &v.name)]), "", PaletteCmd::View(i)));
        }
        for t in crate::model::ThemeId::ALL {
            items.push((trf("pal.theme", &[("theme", &t.label())]), "", PaletteCmd::Theme(t)));
        }
        let mut scored: Vec<(i32, (String, &str, PaletteCmd))> =
            items.into_iter().filter_map(|it| palette_score(&it.0, &q).map(|s| (s, it))).collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        let mut rows: Vec<(String, &str, PaletteCmd)> = scored.into_iter().map(|x| x.1).take(7).collect();
        // Downloads whose name matches (only once something is typed).
        if q.len() >= 2 {
            let mut hits: Vec<(i32, u64, String)> = cache
                .rows
                .iter()
                .filter_map(|r| palette_score(&r.rec.file_name, &q).filter(|s| *s >= 500).map(|s| (s, r.id, r.rec.file_name.clone())))
                .collect();
            hits.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, id, name) in hits.into_iter().take(5) {
                rows.push((trf("pal.show", &[("name", &name)]), "", PaletteCmd::Show(id)));
            }
        }
        sel = sel.min(rows.len().saturating_sub(1));
        // Closing: it fades out where it is and no longer takes keys or clicks.
        let closing = self.palette_closing;
        let (up, down, enter, esc) = if closing.is_some() {
            (false, false, false, false)
        } else {
            ctx.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)))
        };
        if down && !rows.is_empty() {
            sel = (sel + 1) % rows.len();
        }
        if up && !rows.is_empty() {
            sel = (sel + rows.len() - 1) % rows.len();
        }
        let mut run: Option<PaletteCmd> = None;
        let mut close = esc;
        let t = match closing {
            Some(at) => anim::ease_out_cubic(anim::progress(now, opened, 0.18)).min(1.0 - anim::ease_in_out(anim::progress(now, at, 0.14))),
            None => anim::ease_out_cubic(anim::progress(now, opened, 0.18)),
        };
        if t < 1.0 {
            anim::request_frame(ctx);
        }
        if closing.is_some() && t <= 0.001 {
            self.palette = None;
            self.palette_closing = None;
            return;
        }
        let screen = ctx.screen_rect();
        // A dim backdrop; clicking it closes the palette.
        egui::Area::new(Id::new("palette_backdrop")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            let r = ui.allocate_rect(screen, if closing.is_some() { egui::Sense::hover() } else { egui::Sense::click() });
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha((90.0 * t) as u8));
            if r.clicked() {
                close = true;
            }
        });
        let w = 560.0f32.min(screen.width() - 40.0);
        let pos = pos2(screen.center().x - w / 2.0, screen.top() + 70.0 - 8.0 * (1.0 - t));
        egui::Area::new(Id::new("palette")).order(egui::Order::Tooltip).fixed_pos(pos).show(ctx, |ui| {
            ui.set_opacity(t);
            if closing.is_some() {
                ui.disable();
            }
            Frame::default()
                .fill(pal.surface)
                .stroke(Stroke::new(1.0f32, pal.border))
                .corner_radius(super::widgets::RADIUS)
                .inner_margin(Margin::same(10))
                .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(70) })
                .show(ui, |ui| {
                    ui.set_width(w - 20.0);
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut query)
                            .hint_text(super::widgets::hint(&pal, tr("pal.hint")))
                            .desired_width(f32::INFINITY)
                            .font(egui::FontId::proportional(16.0))
                            .frame(false)
                            .margin(Margin::symmetric(6, 6)),
                    );
                    if closing.is_none() {
                        edit.request_focus();
                    }
                    if edit.changed() {
                        sel = 0;
                    }
                    ui.add_space(4.0);
                    ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top(), Stroke::new(1.0f32, pal.border));
                    ui.add_space(6.0);
                    if rows.is_empty() {
                        ui.label(egui::RichText::new(tr("pal.none")).size(13.0).color(pal.text_faint));
                    }
                    // The highlight slides to the chosen row (painted beneath the rows).
                    let hl = ui.painter().add(egui::Shape::Noop);
                    let top0 = ui.cursor().top();
                    for (i, (label, keys, cmd)) in rows.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
                        if resp.hovered() && ui.input(|inp| inp.pointer.delta().length_sq() > 0.0) {
                            sel = i;
                        }
                        let on = anim::bool_anim(ctx, Id::new(("pal_row_on", i)), i == sel, 22.0);
                        if i == sel {
                            let y = anim::smooth(ctx, Id::new("pal_hl_y"), r.top() - top0, 22.0);
                            let hr = Rect::from_min_size(pos2(r.left(), top0 + y), r.size());
                            ui.painter().set(hl, egui::Shape::rect_filled(hr, super::widgets::RADIUS, pal.accent_soft));
                        }
                        super::widgets::paint_text(ui.painter(), pos2(r.left() + 10.0, r.center().y), egui::Align2::LEFT_CENTER, label, 13.5, anim::lerp_color(pal.text_dim, pal.text, on), r.width() - 110.0);
                        if !keys.is_empty() {
                            super::widgets::paint_text(ui.painter(), pos2(r.right() - 10.0, r.center().y), egui::Align2::RIGHT_CENTER, keys, 12.0, pal.text_faint, 100.0);
                        }
                        if resp.clicked() {
                            run = Some(cmd.clone());
                        }
                    }
                });
        });
        if enter {
            run = rows.get(sel).map(|r| r.2.clone());
        }
        if let Some(cmd) = run {
            close = true;
            match cmd {
                PaletteCmd::New => self.actions.push(Action::OpenAdd),
                PaletteCmd::Settings => self.actions.push(Action::OpenSettings),
                PaletteCmd::Queues => self.actions.push(Action::OpenQueues),
                PaletteCmd::Tidy => self.actions.push(Action::OpenTidy),
                PaletteCmd::Details => self.actions.push(Action::ToggleDetails),
                PaletteCmd::Keys => self.actions.push(Action::ShowShortcuts),
                PaletteCmd::Go(f) => {
                    self.filter = f;
                    self.smart = Default::default();
                }
                PaletteCmd::View(i) => self.open_view(i),
                PaletteCmd::Show(id) => self.show_row(id, cache),
                PaletteCmd::Theme(t) => {
                    let mut s = self.settings.clone();
                    s.theme = t;
                    self.engine.update_settings(s.clone());
                    self.settings = s;
                }
                PaletteCmd::Usage => self.usage_dialog = Some(super::dialogs::UsageDialog::new()),
                PaletteCmd::History => self.history_dialog = Some(super::dialogs::HistoryDialog::new()),
                PaletteCmd::Filters => self.filter_bar = !self.filter_bar,
                // The same as the toolbar's and the tray's: paused downloads only. Failed ones
                // have "Retry failed".
                PaletteCmd::ResumeAll => self.engine.resume_all(),
                PaletteCmd::RetryFailed => self.engine.retry_failed(),
                PaletteCmd::ClearFinished => self.actions.push(Action::Remove(cache.finished_ids())),
                PaletteCmd::StartQueue(q) => self.actions.push(Action::StartQueue(q)),
                PaletteCmd::StopQueue(q) => self.actions.push(Action::StopQueue(q)),
                PaletteCmd::DrainQueue(q) => self.actions.push(Action::DrainQueue(q)),
                PaletteCmd::PauseFor(minutes) => self.actions.push(Action::PauseFor(crate::util::pause_until(minutes))),
                PaletteCmd::EndPause => self.actions.push(Action::EndPause),
                PaletteCmd::PauseAll => {
                    let ids: Vec<u64> = cache.running_rows().map(|r| r.id).collect();
                    self.actions.push(Action::Pause(ids));
                }
            }
        }
        self.palette = Some((query, sel, opened));
        if close && closing.is_none() {
            self.palette_closing = Some(now);
        }
    }
}


/// Runs the user's after-download command, with {file}, {folder} and {name} filled in (quoted).
/// Only when Settings allow it; detached, so a slow command doesn't hold anything up.
/// The sound an event makes, if any, by the user's switches.
fn sound_for(e: &Event, s: &Settings) -> Option<Tone> {
    let (alert, tone) = match e {
        Event::Completed { .. } => return s.finish_sound.then_some(Tone::Finish),
        Event::QueueFinished(..) => return s.finish_sound.then_some(Tone::Queue),
        // One that will be tried again by itself isn't a problem yet.
        Event::Failed { retry_minutes: None, .. } => (ALERT_FAILED, Tone::Failed),
        Event::Scanned { result: crate::engine::ScanResult::Threat, .. } => (ALERT_THREAT, Tone::Unsafe),
        Event::ChecksumChecked { ok: false, .. } => (ALERT_CHECKSUM, Tone::Unsafe),
        Event::DiskFull { .. } => (ALERT_DISK, Tone::Limit),
        Event::DataLimit { percent } if *percent >= 100 => (ALERT_LIMIT, Tone::Limit),
        Event::PhonePaired { .. } => (ALERT_PHONE, Tone::Phone),
        _ => return None,
    };
    s.alerts(alert).then_some(tone)
}

#[cfg(test)]
mod sound_tests {
    use super::*;

    #[test]
    fn each_alert_sounds_by_its_own_switch() {
        let failed = |retry_minutes| Event::Failed { id: 1, name: "a".into(), error: "x".into(), retry_minutes };
        let mut s = Settings::default();
        assert_eq!(sound_for(&failed(None), &s), Some(Tone::Failed));
        assert_eq!(sound_for(&failed(Some(5)), &s), None);
        assert_eq!(sound_for(&Event::DataLimit { percent: 80 }, &s), None);
        assert_eq!(sound_for(&Event::DataLimit { percent: 100 }, &s), Some(Tone::Limit));
        s.quiet_alerts = ALERT_FAILED;
        assert_eq!(sound_for(&failed(None), &s), None);
        assert_eq!(sound_for(&Event::DiskFull { free: 0 }, &s), Some(Tone::Limit));
        s.attention_sound = false;
        assert_eq!(sound_for(&Event::DiskFull { free: 0 }, &s), None);
    }

    #[test]
    fn sounds_come_on_once_for_an_older_settings_file() {
        let mut old: Settings = serde_json::from_str(r#"{"finish_sound":false}"#).unwrap();
        assert!(!old.sounds_introduced);
        old.turn_sounds_on_once();
        assert!(old.finish_sound && old.attention_sound);
        old.finish_sound = false;
        let mut again: Settings = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
        again.turn_sounds_on_once();
        assert!(!again.finish_sound);
    }
}

fn run_after_command(template: &str, path: &std::path::Path) {
    let q = |s: &str| format!("\"{}\"", s.replace('"', ""));
    let file = path.display().to_string();
    let folder = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let cmd = template.replace("{file}", &q(&file)).replace("{folder}", &q(&folder)).replace("{name}", &q(&name));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("cmd").arg("/C").raw_arg(&cmd).creation_flags(CREATE_NO_WINDOW).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("sh").arg("-c").arg(&cmd).spawn();
    }
}
