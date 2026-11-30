//! Role: Verify the window's app theme follows the first changing settings message.
#![cfg_attr(
    windows,
    allow(
        unsafe_code,
        reason = "the test sends the window its messages through Win32 FFI"
    )
)]

#[cfg(windows)]
use arvane_shell::{
    EventTarget, ShellControl, ShellError, ShellEvent, ShellHandler, ShellLoop, ShellWaker,
    WakeReasons,
};
#[cfg(windows)]
use kivact_types::{Size, ThemeMode, WindowRequest};
#[cfg(windows)]
use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, RegisterWindowMessageW, SendMessageW, WM_SETTINGCHANGE,
};

#[cfg(windows)]
const TITLE: &str = "Arvane native theme";
/// The window's `ArvaneDebugTheme` hook takes the mode as `wparam`: 1 light, 2 dark.
#[cfg(windows)]
const LIGHT: WPARAM = 1;
#[cfg(windows)]
const DARK: WPARAM = 2;

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Set the color mode through the hook, then send the window the
/// `WM_SETTINGCHANGE` Windows sends for an app theme change.
#[cfg(windows)]
fn change_theme(hwnd: HWND, mode: WPARAM) {
    let hook = wide("ArvaneDebugTheme");
    // SAFETY: `hook` is NUL-terminated and outlives the call.
    let message = unsafe { RegisterWindowMessageW(hook.as_ptr()) };
    // SAFETY: `hwnd` is this process's own live window, and this runs on
    // its thread, so the message is handled before the call returns.
    unsafe { SendMessageW(hwnd, message, mode, 0) };
    let set = wide("ImmersiveColorSet");
    // SAFETY: `set` is NUL-terminated and outlives the call, which the
    // window reads only while it handles the message.
    unsafe { SendMessageW(hwnd, WM_SETTINGCHANGE, 0, set.as_ptr() as LPARAM) };
}

/// The window titled `title`, which this process opened.
#[cfg(windows)]
fn window_titled(title: &str) -> HWND {
    let title = wide(title);
    // SAFETY: a null class name matches any class; `title` is
    // NUL-terminated and outlives the call.
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    assert!(hwnd != 0, "the test window is found by its title");
    hwnd
}

/// The steps: 0 the light change (made at start), 1 the dark change (made
/// at the first wake), then the first environment change after it.
#[cfg(windows)]
struct Theme {
    hwnd: HWND,
    waker: Option<ShellWaker>,
    step: u8,
    /// The theme the window reports at the first environment change after the dark change.
    first_change: Option<ThemeMode>,
}

#[cfg(windows)]
impl ShellHandler for Theme {
    fn close(&mut self, _shell: &mut dyn ShellLoop) {}

    fn start(
        &mut self,
        _shell: &mut dyn ShellLoop,
        waker: ShellWaker,
    ) -> Result<ShellControl, ShellError> {
        self.hwnd = window_titled(TITLE);
        change_theme(self.hwnd, LIGHT);
        waker.wake(WakeReasons::CLIENT);
        self.waker = Some(waker);
        Ok(ShellControl::Wait)
    }

    fn event(
        &mut self,
        target: EventTarget,
        event: ShellEvent,
        shell: &mut dyn ShellLoop,
    ) -> Result<ShellControl, ShellError> {
        match (target, event, self.step) {
            (EventTarget::Loop, ShellEvent::Wake(_), 0) => {
                change_theme(self.hwnd, DARK);
                self.step = 1;
                if let Some(waker) = &self.waker {
                    waker.wake(WakeReasons::CLIENT);
                }
            }
            (EventTarget::Window(id), ShellEvent::EnvironmentChanged, 1)
                if self.first_change.is_none() =>
            {
                self.first_change = shell
                    .window(id)
                    .map(|window| window.environment().theme_hint);
            }
            (EventTarget::Loop, ShellEvent::Wake(_), 1) => return Ok(ShellControl::Exit),
            _ => {}
        }
        Ok(ShellControl::Wait)
    }
}

#[cfg(windows)]
#[allow(
    clippy::print_stderr,
    reason = "report an unavailable display explicitly when skipping the test"
)]
fn main() {
    let backend = match arvane_native::backend(WindowRequest::main(
        TITLE,
        Size {
            width: 160.0,
            height: 120.0,
        },
    )) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("theme test skipped: display unavailable: {error}");
            return;
        }
    };
    let mut theme = Theme {
        hwnd: 0,
        waker: None,
        step: 0,
        first_change: None,
    };
    backend.run(&mut theme).expect("native window runs");
    assert_eq!(
        theme.first_change,
        Some(ThemeMode::Dark),
        "the first environment change after the dark settings message reports the dark theme"
    );
}

#[cfg(not(windows))]
fn main() {}
