//! Role: Win32 mouse normalization, keyboard text and synchronous cursor answers.
use super::state::State;
use crate::hand_cursor::{Hand, hand_factor, hand_rgba};
use crate::port::embed::keys::Verdict;
use crate::port::winit::key_code;
use arvane_shell::ShellEvent;
use kivact_types::cell::SharedDeferred;
use kivact_types::{ButtonPress, Cursor, Modifiers, MouseButton, Point, PointerPhase};
use std::ffi::c_void;
use std::rc::Rc;
use windows_sys::Win32::Foundation::{FALSE, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, RGBQUAD, ScreenToClient,
};
use windows_sys::Win32::System::SystemServices::{
    MK_LBUTTON, MK_MBUTTON, MK_RBUTTON, MK_XBUTTON1, MK_XBUTTON2,
};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetCapture, GetKeyState, GetKeyboardLayout, GetKeyboardState, ReleaseCapture, SetCapture,
    SetFocus, TME_LEAVE, TRACKMOUSEEVENT, ToUnicodeEx, TrackMouseEvent, VK_CONTROL, VK_LCONTROL,
    VK_LMENU, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RMENU, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, GetParent, HCURSOR, ICONINFO, IDC_ARROW, LoadCursorW, PM_REMOVE,
    PeekMessageW, PostMessageW, SetCursor, WM_CAPTURECHANGED, WM_CHAR, WM_DEADCHAR, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1,
};

/// The hand cursors Windows lacks, by hand and pixel factor (1 to 4), made on first use.
static HANDS: [[SharedDeferred<usize>; 4]; 2] = [const { [const { SharedDeferred::new() }; 4] }; 2];

/// Show `cursor` at a display `scale`: the hands are drawn, the others are stock cursors.
pub(super) fn cursor(cursor: Cursor, scale: f64) {
    let handle = match cursor {
        Cursor::Grab => hand_handle(Hand::Open, scale),
        Cursor::Grabbing => hand_handle(Hand::Closed, scale),
        _ => {
            let id = arvane_shell::pipeline::cursor_to_vk_cursor(cursor) as usize as *const u16;
            if id.is_null() {
                0
            } else {
                // SAFETY: stock cursor identifiers are borrowed system resources.
                unsafe { LoadCursorW(0, id) }
            }
        }
    };
    // SAFETY: SetCursor borrows the cursor, which lives as long as the process; null
    // intentionally hides it.
    unsafe {
        SetCursor(handle);
    }
}

/// The cached handle of `hand` at the pixel factor of `scale`, made on first use.
fn hand_handle(hand: Hand, scale: f64) -> HCURSOR {
    let factor = hand_factor(scale);
    let cached =
        HANDS[hand as usize][factor as usize - 1].get_or_init(|| make_hand(hand, factor) as usize);
    *cached as HCURSOR
}

/// Create the cursor of `hand` at `factor` from its RGBA pixels; the arrow if Windows refuses.
fn make_hand(hand: Hand, factor: u32) -> HCURSOR {
    let (rgba, side, (hot_x, hot_y)) = hand_rgba(hand, factor);
    // The mask's pixels are opaque or clear, so the BGRA colours are already premultiplied.
    let bgra: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|[r, g, b, a]| [*b, *g, *r, *a])
        .collect();
    let header = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: side as i32,
        // Negative height: the rows run top down, as the RGBA rows do.
        biHeight: -(side as i32),
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        biSizeImage: 0,
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 0,
        biClrImportant: 0,
    };
    let info = BITMAPINFO {
        bmiHeader: header,
        bmiColors: [RGBQUAD {
            rgbBlue: 0,
            rgbGreen: 0,
            rgbRed: 0,
            rgbReserved: 0,
        }],
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    // SAFETY: a null DC is valid for DIB_RGB_COLORS; `info` lives for the call, and
    // `bits` receives the address of the section's pixels on success.
    let color = unsafe { CreateDIBSection(0, &info, DIB_RGB_COLORS, &mut bits, 0, 0) };
    if color == 0 || bits.is_null() {
        return arrow();
    }
    // SAFETY: `bits` addresses side * side * 4 writable bytes, and `bgra` has that length.
    unsafe { std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits.cast::<u8>(), bgra.len()) };
    // One bit per pixel, rows of whole WORDs: a side of 16 * factor makes them whole bytes.
    let zeros = vec![0u8; (side as usize / 8) * side as usize];
    // SAFETY: CreateBitmap copies `zeros`, which holds the rows of a monochrome bitmap.
    let mask = unsafe { CreateBitmap(side as i32, side as i32, 1, 1, zeros.as_ptr().cast()) };
    let icon = ICONINFO {
        fIcon: FALSE,
        xHotspot: hot_x,
        yHotspot: hot_y,
        hbmMask: mask,
        hbmColor: color,
    };
    // SAFETY: CreateIconIndirect copies both bitmaps, so they are released after it.
    let cursor = unsafe { CreateIconIndirect(&icon) };
    // SAFETY: the mask belongs to this function and is no longer used.
    unsafe {
        DeleteObject(mask);
    }
    // SAFETY: the colour bitmap belongs to this function and is no longer used.
    unsafe {
        DeleteObject(color);
    }
    if cursor == 0 { arrow() } else { cursor }
}

/// The stock arrow, which every hand falls back to.
fn arrow() -> HCURSOR {
    // SAFETY: stock cursor identifiers are borrowed system resources.
    unsafe { LoadCursorW(0, IDC_ARROW) }
}
pub(super) fn cancel(state: &Rc<State>) {
    let mut mouse = state.mouse.get();
    let event = mouse.cancel();
    state.mouse.set(mouse);
    if let Some(event) = event {
        state.event(ShellEvent::Pointer(event));
    }
}
fn position(state: &State, l: LPARAM) -> Point {
    let scale = state.shared.scale();
    Point {
        x: (l as u16 as i16) as f64 / scale,
        y: ((l as u32 >> 16) as u16 as i16) as f64 / scale,
    }
}
fn pointer(state: &Rc<State>, phase: PointerPhase, l: LPARAM) {
    let mut mouse = state.mouse.get();
    let input = mouse.event(phase, Some(position(state, l)));
    state.mouse.set(mouse);
    let Some(input) = input else {
        return;
    };
    let mut event = ShellEvent::Pointer(input);
    let settings = crate::native_input::pointer_settings(state.shared.scale());
    state.clicks.borrow_mut().count(
        &mut event,
        || state.now(),
        || {
            (
                settings.double_click_ns,
                (
                    settings.double_click_distance.0,
                    settings.double_click_distance.1,
                ),
            )
        },
    );
    state.event(event);
}
fn held(key: u16) -> bool {
    // SAFETY: GetKeyState reads this UI thread's keyboard state and retains nothing.
    unsafe { GetKeyState(i32::from(key)) < 0 }
}
pub(super) fn modifiers(state: &Rc<State>) -> Modifiers {
    let current = Modifiers {
        shift: held(VK_SHIFT),
        ctrl: held(VK_CONTROL),
        alt: held(VK_MENU),
        meta: held(VK_LWIN) || held(VK_RWIN),
    };
    let mut modifiers = state.modifiers.get();
    let event = modifiers.update(current);
    state.modifiers.set(modifiers);
    if let Some(event) = event {
        state.event(event);
    }
    modifiers.current()
}
pub(super) fn message(state: &Rc<State>, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let hwnd = state.native.hwnd();
    match message {
        WM_MOUSEMOVE => {
            // SAFETY: TrackMouseEvent receives an initialized, size-tagged request.
            unsafe {
                let mut request = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut request);
            }
            pointer(state, PointerPhase::Move, l);
            Some(0)
        }
        WM_MOUSELEAVE => {
            let mut mouse = state.mouse.get();
            let event = mouse.event(PointerPhase::Leave, None);
            state.mouse.set(mouse);
            if let Some(event) = event {
                state.event(ShellEvent::Pointer(event));
            }
            Some(0)
        }
        // lParam names the window gaining capture: ours means we re-captured
        // ourselves (a second button went down) and the gesture continues.
        WM_CAPTURECHANGED => {
            if l != hwnd {
                cancel(state);
            }
            Some(0)
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_LBUTTONUP
        | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            mouse_message(state, message, w, l)
        }
        WM_KEYDOWN | WM_KEYUP => {
            keyboard(state, message, w, l);
            Some(0)
        }
        // System keys are reported, then left to the system procedure so the host
        // still gets SC_CLOSE (Alt+F4) and SC_KEYMENU from DefWindowProc.
        WM_SYSKEYDOWN | WM_SYSKEYUP => {
            keyboard(state, message, w, l);
            None
        }
        // Text is consumed together with its key when TranslateMessage supplied it.
        // A separate WM_CHAR (for example test text injection) remains a commit.
        WM_CHAR => {
            let unit = w as u16;
            let text = state.decoder.borrow_mut().push(unit);
            if let Some(text) = text
                && !text.chars().all(char::is_control)
            {
                super::ime::input(state, arvane_shell::pipeline::RawIme::Commit(text));
            }
            Some(0)
        }
        _ => None,
    }
}
/// Translate button and wheel messages using the native capture boundary.
fn mouse_message(state: &Rc<State>, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let hwnd = state.native.hwnd();
    match message {
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_LBUTTONUP
        | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP => {
            let down = matches!(
                message,
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
            );
            let button = match message {
                WM_LBUTTONDOWN | WM_LBUTTONUP => MouseButton::Primary,
                WM_RBUTTONDOWN | WM_RBUTTONUP => MouseButton::Secondary,
                WM_MBUTTONDOWN | WM_MBUTTONUP => MouseButton::Middle,
                _ => {
                    if w >> 16 == XBUTTON1 as usize {
                        MouseButton::Back
                    } else {
                        MouseButton::Forward
                    }
                }
            };
            // SAFETY: focus/capture belong to this live HWND on the dispatching thread.
            if down {
                // SAFETY: focus belongs to this live child on its GUI thread.
                unsafe {
                    SetFocus(hwnd);
                }
                // SAFETY: GetCapture reads this thread's capture window only.
                if unsafe { GetCapture() } != hwnd {
                    // SAFETY: capture is requested only on the child dispatch thread.
                    unsafe {
                        SetCapture(hwnd);
                    }
                }
            }
            let press = ButtonPress { button, clicks: 1 };
            pointer(
                state,
                if down {
                    PointerPhase::Down(press)
                } else {
                    PointerPhase::Up(press)
                },
                l,
            );
            if !down
                && w & (MK_LBUTTON | MK_RBUTTON | MK_MBUTTON | MK_XBUTTON1 | MK_XBUTTON2) as usize
                    == 0
            {
                // SAFETY: ReleaseCapture releases only this UI thread's current capture.
                unsafe {
                    ReleaseCapture();
                }
            }
            Some(if matches!(message, WM_XBUTTONDOWN | WM_XBUTTONUP) {
                1
            } else {
                0
            })
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => wheel_message(state, message, w, l),
        _ => None,
    }
}

/// Translate wheel position and system scroll settings.
fn wheel_message(state: &Rc<State>, message: u32, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    let hwnd = state.native.hwnd();
    let mut point = POINT {
        x: l as u16 as i16 as i32,
        y: (l as u32 >> 16) as u16 as i16 as i32,
    };
    // SAFETY: wheel positions are screen coordinates; convert into this child.
    unsafe {
        ScreenToClient(hwnd, &mut point);
    }
    let mut mouse = state.mouse.get();
    let applied = state.shared.applied();
    let scale = applied.scale;
    let previous = mouse.position();
    let event = mouse.event(
        PointerPhase::Move,
        Some(Point {
            x: point.x as f64 / scale,
            y: point.y as f64 / scale,
        }),
    );
    state.mouse.set(mouse);
    if let Some(event) = event
        && Some(event.position) != previous
    {
        state.event(ShellEvent::Pointer(event));
    }
    let notch = (w >> 16) as u16 as i16 as f64 / 120.0;
    let (x, y) = if message == WM_MOUSEHWHEEL {
        (-notch, 0.0)
    } else {
        (0.0, notch)
    };
    let settings = crate::native_input::pointer_settings(state.shared.scale());
    let height = applied.height as f64 / scale;
    let (x, y) = crate::port::winit::wheel::lines(
        x,
        y,
        modifiers(state).shift,
        height,
        settings.wheel_lines,
        settings.wheel_chars,
    );
    if let Some(position) = state.mouse.get().position() {
        state.event(ShellEvent::Wheel(kivact_types::WheelInput {
            delta: kivact_types::Point { x, y },
            position,
            modifiers: self::modifiers(state),
        }));
    }
    Some(0)
}

fn keyboard(state: &Rc<State>, message: u32, w: WPARAM, l: LPARAM) {
    use winit::keyboard::PhysicalKey;
    use winit::platform::scancode::PhysicalKeyExtScancode;
    let scan = ((l as u32 >> 16) & 0xff) | if l & (1 << 24) != 0 { 0xe000 } else { 0 };
    let code = key_code::physical_code(PhysicalKey::from_scancode(scan));
    let modifiers = modifiers(state);
    let fallback = logical_text(w, scan);
    let raw_key = arvane_shell::pipeline::PlatformKey::Vk {
        vk: w as u16,
        chr: fallback.chars().next(),
        code,
    };

    if matches!(message, WM_KEYUP | WM_SYSKEYUP) {
        state.event(arvane_shell::pipeline::KeyPipeline::default().key(
            arvane_shell::pipeline::RawKey {
                key: raw_key,
                phase: arvane_shell::pipeline::RawKeyPhase::Up,
            },
            self::modifiers(state),
            state.mouse.get().window_position(),
        ));
        if message == WM_KEYUP {
            forward_release(state, code, w, l);
        }
        return;
    }
    let mut units = Vec::new();
    // SAFETY: zeroed MSG is valid writable message output storage.
    let mut msg = unsafe { std::mem::zeroed() };
    loop {
        // SAFETY: the filter removes only this child's character messages, never
        // host window messages. PeekMessageW still dispatches incoming sent messages
        // for this thread (UIA WM_GETOBJECT, cross-thread sends from the host), which
        // may re-enter the window procedure; no borrows are held across this loop.
        let found = unsafe {
            PeekMessageW(
                &mut msg,
                state.native.hwnd(),
                WM_CHAR,
                WM_DEADCHAR,
                PM_REMOVE,
            )
        };
        if found == 0 {
            break;
        }
        if msg.message == WM_CHAR {
            units.push(msg.wParam as u16);
        }
    }
    let text = if !units.is_empty() {
        String::from_utf16_lossy(&units)
    } else if !modifiers.ctrl && !modifiers.alt {
        fallback
    } else {
        String::new()
    };
    let probe = forwards_to_parent(state) && message == WM_KEYDOWN;
    if probe {
        state.session.keys().borrow_mut().open(code);
    }
    state.event(arvane_shell::pipeline::KeyPipeline::default().key(
        arvane_shell::pipeline::RawKey {
            key: raw_key,
            phase: arvane_shell::pipeline::RawKeyPhase::Down {
                repeat: Some(l & (1 << 30) != 0),
                text: Some(text),
            },
        },
        self::modifiers(state),
        state.mouse.get().window_position(),
    ));
    if probe {
        forward_press(state, code, w, l);
    }
}

/// Whether a native key press may be given back to the parent: opt-in, and
/// only while no App callback owns the stack (the verdict would not be known).
fn forwards_to_parent(state: &State) -> bool {
    state.unhandled_keys == kivact_types::UnhandledKeys::ToParent
        && !state.in_callback.get()
        && state.session.live()
        && state.shared.alive()
}

/// Run the turn that decides the press and give an unhandled one to the parent.
fn forward_press(state: &Rc<State>, code: kivact_types::KeyCode, w: WPARAM, l: LPARAM) {
    state.event(ShellEvent::Wake(arvane_shell::WakeReasons::CLIENT));
    let unhandled = state.session.keys().borrow_mut().close() == Verdict::Unhandled;
    if !unhandled || !state.session.live() || !state.shared.alive() {
        return;
    }
    state.session.keys().borrow_mut().forward(code);
    // SAFETY: the key message belongs to this child; read its parent only.
    let parent = unsafe { GetParent(state.native.hwnd()) };
    // SAFETY: posting to the host's parent only schedules its message loop; the
    // original key message is sent as Windows delivered it.
    unsafe {
        PostMessageW(parent, WM_KEYDOWN, w, l);
    }
}

/// Give the release of a forwarded press back to the parent.
fn forward_release(state: &Rc<State>, code: kivact_types::KeyCode, w: WPARAM, l: LPARAM) {
    let forwarded = state.session.keys().borrow_mut().take_forwarded(code);
    if !forwarded || !state.shared.alive() {
        return;
    }
    // SAFETY: the key message belongs to this child; read its parent only.
    let parent = unsafe { GetParent(state.native.hwnd()) };
    // SAFETY: posting to the host's parent only schedules its message loop; the
    // original key message is sent as Windows delivered it.
    unsafe {
        PostMessageW(parent, WM_KEYUP, w, l);
    }
}

/// Read a logical key without changing the host's dead-key state.
fn logical_text(w: WPARAM, scan: u32) -> String {
    let mut keyboard = [0u8; 256];
    let mut text = [0u16; 16];
    // SAFETY: keyboard is a writable 256-byte keyboard-state output array.
    unsafe {
        GetKeyboardState(keyboard.as_mut_ptr());
    }
    for key in [
        VK_CONTROL,
        VK_LCONTROL,
        VK_RCONTROL,
        VK_MENU,
        VK_LMENU,
        VK_RMENU,
    ] {
        keyboard[key as usize] = 0;
    }
    // SAFETY: the current UI-thread keyboard layout is queried without retaining it.
    let layout = unsafe { GetKeyboardLayout(0) };
    // SAFETY: the state and text arrays have documented sizes. Flag 4 preserves
    // host-owned dead-key state, while cleared Ctrl/Alt gives the logical letter.
    let count = unsafe {
        ToUnicodeEx(
            w as u32,
            scan,
            keyboard.as_ptr(),
            text.as_mut_ptr(),
            text.len() as i32,
            4,
            layout,
        )
    };
    if count > 0 {
        String::from_utf16_lossy(&text[..(count as usize).min(text.len())])
    } else {
        String::new()
    }
}
