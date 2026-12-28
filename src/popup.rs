//! Downtrail's own desktop notification: a card in the style of the in-app toasts, at the
//! bottom right of the desktop. A plain Win32 window on a thread of its own, so it shows while
//! the app's window is minimized or in the tray (when the app draws no frames). It never takes
//! the focus.

/// Colours of the current theme, and whether the app animates.
#[derive(Clone, Copy, PartialEq)]
pub struct Look {
    pub surface: [u8; 3],
    pub surface2: [u8; 3],
    pub border: [u8; 3],
    pub text: [u8; 3],
    pub text_dim: [u8; 3],
    pub band: [u8; 3],
    pub info: [u8; 3],
    pub success: [u8; 3],
    pub danger: [u8; 3],
    pub motion: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Info,
    Success,
    Error,
}

pub type Act = Box<dyn FnOnce() + Send>;

pub struct Popup {
    pub kind: Kind,
    pub title: String,
    pub detail: String,
    pub buttons: Vec<(String, Act)>,
    /// A click on the card itself.
    pub on_click: Act,
    /// Seconds on screen, when not the usual.
    pub life: Option<f32>,
    /// Cards of one kind that would pile up: while one is on screen, the next replaces it with
    /// a card for all of them, made from how many that is.
    pub group: Option<Group>,
}

pub struct Group {
    pub name: &'static str,
    pub many: Box<dyn FnOnce(usize) -> Popup + Send>,
}

static LOOK: std::sync::Mutex<Option<Look>> = std::sync::Mutex::new(None);

/// Keeps the popups in the app's theme; cheap enough to call every frame.
pub fn set_look(look: Look) {
    *LOOK.lock().unwrap() = Some(look);
}

#[cfg(not(windows))]
pub fn available() -> bool {
    false
}

#[cfg(not(windows))]
pub fn show(_popup: Popup) {}

#[cfg(windows)]
pub use imp::{available, show};

#[cfg(windows)]
mod imp {
    use super::{Act, Kind, Look, Popup, LOOK};
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::sync::Mutex;
    use std::time::Instant;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct WndClass {
        size: u32,
        style: u32,
        proc: unsafe extern "system" fn(isize, u32, usize, isize) -> isize,
        class_extra: i32,
        window_extra: i32,
        instance: isize,
        icon: isize,
        cursor: isize,
        background: isize,
        menu: *const u16,
        class: *const u16,
        small_icon: isize,
    }

    #[repr(C)]
    struct Msg {
        hwnd: isize,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: Point,
    }

    #[repr(C)]
    struct PaintStruct {
        hdc: isize,
        erase: i32,
        paint: Rect,
        restore: i32,
        inc_update: i32,
        reserved: [u8; 32],
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(c: *const WndClass) -> u16;
        #[allow(clippy::too_many_arguments)]
        fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, instance: isize, param: *const c_void) -> isize;
        fn DefWindowProcW(h: isize, msg: u32, w: usize, l: isize) -> isize;
        fn ShowWindow(h: isize, cmd: i32) -> i32;
        fn SetWindowPos(h: isize, after: isize, x: i32, y: i32, w: i32, hh: i32, flags: u32) -> i32;
        fn DestroyWindow(h: isize) -> i32;
        fn PeekMessageW(m: *mut Msg, h: isize, min: u32, max: u32, remove: u32) -> i32;
        fn DispatchMessageW(m: *const Msg) -> isize;
        fn InvalidateRect(h: isize, r: *const Rect, erase: i32) -> i32;
        fn BeginPaint(h: isize, p: *mut PaintStruct) -> isize;
        fn EndPaint(h: isize, p: *const PaintStruct) -> i32;
        fn GetDC(h: isize) -> isize;
        fn ReleaseDC(h: isize, dc: isize) -> i32;
        fn GetCursorPos(p: *mut Point) -> i32;
        fn GetWindowRect(h: isize, r: *mut Rect) -> i32;
        fn SystemParametersInfoW(action: u32, param: u32, out: *mut c_void, win_ini: u32) -> i32;
        fn GetDpiForSystem() -> u32;
        fn LoadCursorW(instance: isize, name: usize) -> isize;
        fn SetCursor(c: isize) -> isize;
        fn FillRect(dc: isize, r: *const Rect, brush: isize) -> i32;
        fn DrawTextW(dc: isize, text: *const u16, len: i32, r: *mut Rect, format: u32) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(dc: isize) -> isize;
        fn CreateCompatibleBitmap(dc: isize, w: i32, h: i32) -> isize;
        fn SelectObject(dc: isize, o: isize) -> isize;
        fn DeleteObject(o: isize) -> i32;
        fn DeleteDC(dc: isize) -> i32;
        fn BitBlt(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, rop: u32) -> i32;
        #[allow(clippy::too_many_arguments)]
        fn StretchBlt(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, sw: i32, sh: i32, rop: u32) -> i32;
        fn SetStretchBltMode(dc: isize, mode: i32) -> i32;
        fn CreateSolidBrush(color: u32) -> isize;
        fn CreatePen(style: i32, width: i32, color: u32) -> isize;
        fn MoveToEx(dc: isize, x: i32, y: i32, old: *mut Point) -> i32;
        fn LineTo(dc: isize, x: i32, y: i32) -> i32;
        fn SetBkMode(dc: isize, mode: i32) -> i32;
        fn SetTextColor(dc: isize, color: u32) -> u32;
        #[allow(clippy::too_many_arguments)]
        fn CreateFontW(h: i32, w: i32, esc: i32, orient: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> isize;
        fn AddFontMemResourceEx(data: *const c_void, size: u32, reserved: *const c_void, count: *mut u32) -> isize;
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(h: isize, attr: u32, value: *const c_void, size: u32) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    }

    const CLASS: &str = "DowntrailPopup";
    // Sizes in points; `px` turns them into pixels.
    const W: f32 = 350.0;
    const CELL: f32 = 44.0;
    const TEXT_X: f32 = 60.0;
    const BUTTON_H: f32 = 28.0;
    const MARGIN: f32 = 16.0;
    const SLIDE: f32 = 0.35;
    const MAX_CARDS: usize = 3;

    struct Queue {
        waiting: Vec<Popup>,
        running: bool,
    }

    static QUEUE: Mutex<Queue> = Mutex::new(Queue { waiting: Vec::new(), running: false });

    #[derive(Clone, Copy, PartialEq)]
    enum Hit {
        Card,
        Close,
        Button(usize),
    }

    struct Card {
        hwnd: isize,
        kind: Kind,
        title: String,
        detail: String,
        buttons: Vec<(String, Option<Act>, Rect)>,
        on_click: Option<Act>,
        w: i32,
        h: i32,
        title_h: i32,
        detail_h: i32,
        age: f32,
        life: f32,
        leaving: Option<f32>,
        hover: Option<Hit>,
        y: Option<f32>,
        /// Its group, and how many it stands for.
        group: Option<(&'static str, usize)>,
        /// It took another card's place, so it doesn't slide in.
        settled: bool,
    }

    #[derive(Default)]
    struct State {
        cards: Vec<Card>,
        scale: f32,
        fonts: [isize; 3],
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::default());
    }

    /// Whether Windows is taking notifications now. When it isn't (a full-screen program,
    /// presentation mode, quiet time), the Windows notification is used instead, which Windows
    /// holds back and keeps for later.
    pub fn available() -> bool {
        let mut state = 0;
        // 5: QUNS_ACCEPTS_NOTIFICATIONS.
        unsafe { SHQueryUserNotificationState(&mut state) == 0 && state == 5 }
    }

    pub fn show(popup: Popup) {
        let mut q = QUEUE.lock().unwrap();
        q.waiting.push(popup);
        if !q.running {
            q.running = true;
            std::thread::spawn(run);
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn rgb(c: [u8; 3]) -> u32 {
        c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16
    }

    fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
        std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
    }

    fn look() -> Look {
        LOOK.lock().unwrap().unwrap_or(Look {
            surface: [255, 255, 255],
            surface2: [238, 240, 243],
            border: [208, 212, 219],
            text: [20, 24, 31],
            text_dim: [74, 81, 92],
            band: [18, 22, 29],
            info: [47, 101, 144],
            success: [36, 122, 72],
            danger: [178, 58, 51],
            motion: true,
        })
    }

    /// The app's font, or for Chinese and Japanese text the system's, which GDI has glyphs for.
    fn face(text: &str, semibold: bool) -> Vec<u16> {
        let kana = text.chars().any(|c| ('\u{3040}'..='\u{30ff}').contains(&c));
        let cjk = text.chars().any(|c| c >= '\u{2e80}');
        wide(match (kana, cjk, semibold) {
            (true, _, _) => "Yu Gothic UI",
            (false, true, _) => "Microsoft YaHei UI",
            (false, false, true) => "Overpass SemiBold",
            (false, false, false) => "Overpass",
        })
    }

    unsafe fn font(px: i32, text: &str, semibold: bool) -> isize {
        // 5: ClearType.
        CreateFontW(-px, 0, 0, 0, if semibold { 600 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0, face(text, semibold).as_ptr())
    }

    unsafe fn text(dc: isize, s: &str, f: isize, color: [u8; 3], mut r: Rect, format: u32) -> Rect {
        let old = SelectObject(dc, f);
        SetTextColor(dc, rgb(color));
        let s = wide(s);
        // DT_NOPREFIX: a "&" in a file name is just a "&".
        DrawTextW(dc, s.as_ptr(), -1, &mut r, format | 0x800);
        SelectObject(dc, old);
        r
    }

    unsafe fn fill(dc: isize, r: Rect, color: [u8; 3]) {
        let brush = CreateSolidBrush(rgb(color));
        FillRect(dc, &r, brush);
        DeleteObject(brush);
    }

    /// The kind's mark, drawn four times as large and scaled down, which smooths its edges.
    unsafe fn mark(dc: isize, kind: Kind, x: i32, y: i32, size: i32, ground: [u8; 3]) {
        const BIG: i32 = 4;
        let n = size * BIG;
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, n, n);
        let old_bmp = SelectObject(mem, bmp);
        fill(mem, Rect { left: 0, top: 0, right: n, bottom: n }, ground);
        let pen = CreatePen(0, n / 9, rgb([255, 255, 255]));
        let old_pen = SelectObject(mem, pen);
        let at = |v: f32| (v * n as f32).round() as i32;
        let stroke = |points: &[(f32, f32)]| {
            MoveToEx(mem, at(points[0].0), at(points[0].1), std::ptr::null_mut());
            for p in &points[1..] {
                LineTo(mem, at(p.0), at(p.1));
            }
        };
        match kind {
            Kind::Success => stroke(&[(0.12, 0.52), (0.38, 0.78), (0.88, 0.26)]),
            Kind::Error => {
                stroke(&[(0.5, 0.12), (0.5, 0.62)]);
                stroke(&[(0.5, 0.82), (0.5, 0.86)]);
            }
            // The download arrow.
            Kind::Info => {
                stroke(&[(0.5, 0.1), (0.5, 0.66)]);
                stroke(&[(0.24, 0.42), (0.5, 0.68), (0.76, 0.42)]);
                stroke(&[(0.18, 0.9), (0.82, 0.9)]);
            }
        }
        // 4: HALFTONE; 0x00CC0020: SRCCOPY.
        SetStretchBltMode(dc, 4);
        StretchBlt(dc, x, y, size, size, mem, 0, 0, n, n, 0x00CC_0020);
        SelectObject(mem, old_pen);
        DeleteObject(pen);
        SelectObject(mem, old_bmp);
        DeleteObject(bmp);
        DeleteDC(mem);
    }

    fn close_rect(card: &Card, scale: f32) -> Rect {
        let px = |v: f32| (v * scale).round() as i32;
        Rect { left: card.w - px(34.0), top: px(8.0), right: card.w - px(8.0), bottom: px(34.0) }
    }

    fn inside(r: Rect, p: Point) -> bool {
        p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom
    }

    fn hit(card: &Card, scale: f32, p: Point) -> Option<Hit> {
        if p.x < 0 || p.y < 0 || p.x >= card.w || p.y >= card.h {
            return None;
        }
        if inside(close_rect(card, scale), p) {
            return Some(Hit::Close);
        }
        Some(card.buttons.iter().position(|b| inside(b.2, p)).map_or(Hit::Card, Hit::Button))
    }

    unsafe fn paint(dc: isize, card: &Card, fonts: [isize; 3], scale: f32) {
        let px = |v: f32| (v * scale).round() as i32;
        let look = look();
        let color = match card.kind {
            Kind::Info => look.info,
            Kind::Success => look.success,
            Kind::Error => look.danger,
        };
        let all = Rect { left: 0, top: 0, right: card.w, bottom: card.h };
        fill(dc, all, look.surface);
        // The dark sign cell with the kind's colour along its edge.
        fill(dc, Rect { right: px(CELL), ..all }, look.band);
        fill(dc, Rect { left: px(CELL), right: px(CELL + 3.0), ..all }, color);
        let size = px(18.0);
        mark(dc, card.kind, (px(CELL) - size) / 2, px(17.0), size, look.band);

        SetBkMode(dc, 1);
        let right = card.w - px(14.0);
        // DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS: long file names break. The title
        // stops short of the close button.
        let title_bottom = px(14.0) + card.title_h;
        text(dc, &card.title, fonts[0], look.text, Rect { left: px(TEXT_X), top: px(14.0), right: card.w - px(38.0), bottom: title_bottom }, 0xA010);
        let top = title_bottom + px(5.0);
        text(dc, &card.detail, fonts[1], look.text_dim, Rect { left: px(TEXT_X), top, right, bottom: top + card.detail_h }, 0xA010);

        // DT_CENTER | DT_VCENTER | DT_SINGLELINE.
        let close = close_rect(card, scale);
        if card.hover == Some(Hit::Close) {
            fill(dc, close, look.surface2);
        }
        text(dc, "\u{00d7}", fonts[0], look.text_dim, close, 0x25);
        for (i, (label, _, r)) in card.buttons.iter().enumerate() {
            let hover = card.hover == Some(Hit::Button(i));
            fill(dc, *r, if hover { mix(look.surface2, color, 0.25) } else { look.surface2 });
            text(dc, label, fonts[2], if hover { look.text } else { look.text_dim }, *r, 0x25);
        }

        let left = (1.0 - card.age / card.life).clamp(0.0, 1.0);
        let full = (right - px(TEXT_X)) as f32;
        fill(dc, Rect { left: px(TEXT_X), top: card.h - px(5.0), right: px(TEXT_X) + (full * left) as i32, bottom: card.h - px(3.0) }, color);
    }

    unsafe extern "system" fn proc(h: isize, msg: u32, w: usize, l: isize) -> isize {
        match msg {
            // WM_PAINT: drawn off screen first, so the countdown doesn't flicker.
            0x000F => {
                let mut ps: PaintStruct = std::mem::zeroed();
                let dc = BeginPaint(h, &mut ps);
                STATE.with(|s| {
                    let Ok(s) = s.try_borrow() else { return };
                    let Some(card) = s.cards.iter().find(|c| c.hwnd == h) else { return };
                    let mem = CreateCompatibleDC(dc);
                    let bmp = CreateCompatibleBitmap(dc, card.w, card.h);
                    let old = SelectObject(mem, bmp);
                    paint(mem, card, s.fonts, s.scale);
                    BitBlt(dc, 0, 0, card.w, card.h, mem, 0, 0, 0x00CC_0020);
                    SelectObject(mem, old);
                    DeleteObject(bmp);
                    DeleteDC(mem);
                });
                EndPaint(h, &ps);
                0
            }
            // WM_ERASEBKGND: painted whole above.
            0x0014 => 1,
            // WM_SETCURSOR: the whole card can be clicked.
            0x0020 => {
                SetCursor(LoadCursorW(0, 32649));
                1
            }
            // WM_MOUSEACTIVATE: MA_NOACTIVATE.
            0x0021 => 3,
            // WM_LBUTTONUP.
            0x0202 => {
                let p = Point { x: (l & 0xffff) as i16 as i32, y: ((l >> 16) & 0xffff) as i16 as i32 };
                let act = STATE.with(|s| {
                    let mut s = s.try_borrow_mut().ok()?;
                    let scale = s.scale;
                    let card = s.cards.iter_mut().find(|c| c.hwnd == h && c.leaving.is_none())?;
                    let hit = hit(card, scale, p)?;
                    card.leaving = Some(0.0);
                    match hit {
                        Hit::Close => None,
                        Hit::Card => card.on_click.take(),
                        Hit::Button(i) => card.buttons[i].1.take(),
                    }
                });
                // Run after the borrow ends: it may take a while or show a window.
                if let Some(act) = act {
                    std::thread::spawn(act);
                }
                0
            }
            _ => DefWindowProcW(h, msg, w, l),
        }
    }

    /// Makes the window for a popup, sized to its text. It starts off screen; the loop slides
    /// it in.
    unsafe fn open(popup: Popup, fonts: [isize; 3], scale: f32, off_x: i32, off_y: i32) -> Card {
        let px = |v: f32| (v * scale).round() as i32;
        let w = px(W);
        let screen = GetDC(0);
        // The height a text takes in `width`, up to `lines` lines.
        let height = |s: &str, f: isize, width: i32, lines: i32| {
            // DT_CALCRECT | DT_WORDBREAK | DT_EDITCONTROL.
            let all = text(screen, s, f, [0, 0, 0], Rect { right: width, ..Rect::default() }, 0x2410);
            let one = text(screen, "Ag", f, [0, 0, 0], Rect { right: width, ..Rect::default() }, 0x400);
            (all.bottom - all.top).min((one.bottom - one.top) * lines)
        };
        let title_h = height(&popup.title, fonts[0], w - px(TEXT_X + 38.0), 2);
        let detail_h = height(&popup.detail, fonts[1], w - px(TEXT_X + 14.0), 3);
        let h = px(19.0) + title_h + detail_h + if popup.buttons.is_empty() { px(16.0) } else { px(14.0 + BUTTON_H + 14.0) };

        // Buttons sit at the right, in their given order.
        let mut right = w - px(14.0);
        let mut buttons = Vec::new();
        for (label, act) in popup.buttons.into_iter().rev() {
            let old = SelectObject(screen, fonts[2]);
            let mut r = Rect::default();
            DrawTextW(screen, wide(&label).as_ptr(), -1, &mut r, 0x420);
            SelectObject(screen, old);
            let bw = r.right - r.left + px(24.0);
            let top = h - px(14.0 + BUTTON_H);
            buttons.push((label, Some(act), Rect { left: right - bw, top, right, bottom: top + px(BUTTON_H) }));
            right -= bw + px(8.0);
        }
        buttons.reverse();
        ReleaseDC(0, screen);

        let name = wide(&format!("{}: {}", popup.title, popup.detail));
        // WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE; WS_POPUP.
        let hwnd = CreateWindowExW(0x0800_0088, wide(CLASS).as_ptr(), name.as_ptr(), 0x8000_0000, off_x, off_y, w, h, 0, 0, 0, std::ptr::null());
        // Windows 11: the small corner radius (33, DWMWCP_ROUNDSMALL: the 4 px of every other
        // toast) and an edge in the theme's border colour (34). Windows 10 refuses both and
        // shows a square card.
        let round = 3i32;
        DwmSetWindowAttribute(hwnd, 33, &round as *const i32 as *const c_void, 4);
        let edge = rgb(look().border);
        DwmSetWindowAttribute(hwnd, 34, &edge as *const u32 as *const c_void, 4);
        let life = popup.life.unwrap_or(if buttons.is_empty() { 6.0 } else { 8.0 });
        Card { hwnd, kind: popup.kind, title: popup.title, detail: popup.detail, buttons, on_click: Some(popup.on_click), w, h, title_h, detail_h,age: 0.0, life, leaving: None, hover: None, y: None, group: None, settled: false }
    }

    fn run() {
        unsafe {
            static SETUP: std::sync::Once = std::sync::Once::new();
            SETUP.call_once(|| {
                for bytes in [crate::i18n::OVERPASS_REGULAR, crate::i18n::OVERPASS_SEMIBOLD] {
                    let mut count = 0;
                    AddFontMemResourceEx(bytes.as_ptr() as *const c_void, bytes.len() as u32, std::ptr::null(), &mut count);
                }
                let class = wide(CLASS);
                let wc = WndClass { size: std::mem::size_of::<WndClass>() as u32, style: 0, proc, class_extra: 0, window_extra: 0, instance: 0, icon: 0, cursor: 0, background: 0, menu: std::ptr::null(), class: class.as_ptr(), small_icon: 0 };
                RegisterClassExW(&wc);
            });
        }
        let mut last = Instant::now();
        loop {
            let dt = last.elapsed().as_secs_f32().min(0.1);
            last = Instant::now();
            let new = {
                let mut q = QUEUE.lock().unwrap();
                let new = std::mem::take(&mut q.waiting);
                if new.is_empty() && STATE.with(|s| s.borrow().cards.is_empty()) {
                    q.running = false;
                    STATE.with(|s| {
                        for f in std::mem::take(&mut s.borrow_mut().fonts) {
                            unsafe { DeleteObject(f) };
                        }
                    });
                    return;
                }
                new
            };
            unsafe { step(new, dt) };
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    }

    /// One tick: opens what is new, counts down, moves and repaints the cards, and closes the
    /// ones that have left. Windows calls that send messages are made with `STATE` not borrowed.
    unsafe fn step(new: Vec<Popup>, dt: f32) {
        // SPI_GETWORKAREA: the primary monitor without the taskbar.
        let mut work = Rect::default();
        SystemParametersInfoW(0x30, 0, &mut work as *mut Rect as *mut c_void, 0);
        let scale = GetDpiForSystem().max(96) as f32 / 96.0;
        let px = |v: f32| (v * scale).round() as i32;

        for popup in new {
            let fonts = STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.scale = scale;
                // Made once per run of the thread, from the first popup's text (all popups are
                // in the app's language).
                if s.fonts[0] == 0 {
                    let sample = format!("{}{}", popup.title, popup.buttons.first().map_or("", |b| b.0.as_str()));
                    s.fonts = [font(px(14.0), &sample, true), font(px(12.5), &sample, false), font(px(12.0), &sample, false)];
                }
                s.fonts
            });
            let mut popup = popup;
            // A card of the same group still up gives way to one for both.
            let mut group = None;
            let mut replaced = None;
            if let Some(g) = popup.group.take() {
                let old = STATE.with(|s| {
                    let mut s = s.borrow_mut();
                    let i = s.cards.iter().position(|c| c.leaving.is_none() && c.group.is_some_and(|x| x.0 == g.name))?;
                    Some(s.cards.remove(i))
                });
                let count = old.as_ref().and_then(|c| c.group).map_or(1, |x| x.1 + 1);
                group = Some((g.name, count));
                if let Some(old) = old {
                    replaced = Some((old.hwnd, old.y));
                    popup = (g.many)(count);
                }
            }
            let mut card = open(popup, fonts, scale, work.right, work.bottom);
            card.group = group;
            if let Some((old, y)) = replaced {
                // In its place, already slid in.
                (card.age, card.y) = (0.0, y);
                card.settled = true;
                DestroyWindow(old);
            }
            let hwnd = card.hwnd;
            STATE.with(|s| s.borrow_mut().cards.push(card));
            // SW_SHOWNOACTIVATE.
            ShowWindow(hwnd, 4);
        }

        let mut cursor = Point::default();
        GetCursorPos(&mut cursor);
        let motion = look().motion;
        let slide = if motion { SLIDE } else { 0.001 };
        let hwnds: Vec<isize> = STATE.with(|s| s.borrow().cards.iter().map(|c| c.hwnd).collect());
        let under: Vec<Point> = hwnds
            .iter()
            .map(|&h| {
                let mut r = Rect::default();
                GetWindowRect(h, &mut r);
                Point { x: cursor.x - r.left, y: cursor.y - r.top }
            })
            .collect();

        let mut moves = Vec::new();
        let mut gone = Vec::new();
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            let live = s.cards.iter().filter(|c| c.leaving.is_none()).count();
            for c in s.cards.iter_mut().filter(|c| c.leaving.is_none()).take(live.saturating_sub(MAX_CARDS)) {
                c.leaving = Some(0.0);
            }
            let scale = s.scale;
            let mut bottom = work.bottom - px(MARGIN);
            // Newest at the bottom.
            for c in s.cards.iter_mut().rev() {
                c.hover = hwnds.iter().position(|&h| h == c.hwnd).and_then(|i| hit(c, scale, under[i]));
                match c.leaving {
                    Some(t) => c.leaving = Some(t + dt),
                    // The pointer over it holds the countdown.
                    None => {
                        c.age += dt;
                        if c.hover.is_some() {
                            c.age -= dt;
                        } else if c.age >= c.life {
                            c.leaving = Some(0.0);
                        }
                    }
                }
                let out = c.leaving.map_or(0.0, |t| (t / slide).min(1.0));
                if out >= 1.0 {
                    gone.push(c.hwnd);
                    continue;
                }
                let target = (bottom - c.h) as f32;
                let y = match c.y {
                    Some(y) if motion => y + (target - y) * (dt * 14.0).min(1.0),
                    _ => target,
                };
                c.y = Some(y);
                bottom -= ((c.h + px(10.0)) as f32 * (1.0 - out)) as i32;
                // Slides in from the right edge, and back out the same way.
                let entered = if c.settled { 1.0 } else { (c.age / slide).min(1.0) };
                let hidden = (1.0 - entered).powi(3).max(out * out);
                let shown_x = work.right - px(MARGIN) - c.w;
                let x = shown_x + (hidden * (c.w + px(MARGIN)) as f32) as i32;
                moves.push((c.hwnd, x, y.round() as i32));
            }
            s.cards.retain(|c| !gone.contains(&c.hwnd));
        });
        for (h, x, y) in moves {
            // SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE.
            SetWindowPos(h, 0, x, y, 0, 0, 0x15);
            InvalidateRect(h, std::ptr::null(), 0);
        }
        for h in gone {
            DestroyWindow(h);
        }
        let mut msg: Msg = std::mem::zeroed();
        // PM_REMOVE.
        while PeekMessageW(&mut msg, 0, 0, 0, 1) != 0 {
            DispatchMessageW(&msg);
        }
    }
}
