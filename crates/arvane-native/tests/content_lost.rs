//! Role: Native test: a window whose content the system lost shows all of it again.
#![cfg(windows)]
#![allow(
    unsafe_code,
    reason = "GDI wipes the window as the system does, and reads back what it shows"
)]

use arvane_protocol::PixelRect;
use arvane_shell::{
    EventTarget, ShellControl, ShellError, ShellEvent, ShellHandler, ShellLoop, ShellWaker,
    WakeReasons,
};
use kivact_types::{Size, WindowId, WindowRequest};
use raw_window_handle::RawWindowHandle;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    GetDC, GetPixel, InvalidateRect, PatBlt, ReleaseDC, WHITENESS,
};

/// The colour of the frame, as softbuffer takes it and as GDI gives it.
const FRAME: u32 = 0x0033_6699;
const FRAME_BGR: u32 = 0x0099_6633;
/// A point no partial frame of the test covers.
const FAR: (i32, i32) = (60, 60);

/// The next redraw of the test window.
enum Step {
    /// Present the whole frame. The wake that follows loses it: the end of a paint marks the window
    /// as painted, so a loss inside the redraw would not ask for another one.
    First,
    /// Present one pixel of it and read what the window shows at `FAR`.
    Partial,
}

struct Lost {
    waker: Option<ShellWaker>,
    step: Step,
    shown: Option<u32>,
}

/// The Win32 handle of the main window.
fn hwnd(window: &mut dyn arvane_shell::ShellWindow) -> Result<HWND, ShellError> {
    let (send, receive) = std::sync::mpsc::channel();
    window.surface().with_gpu_target(Box::new(move |target| {
        if let Ok(RawWindowHandle::Win32(handle)) = target.window_handle().map(|h| h.as_raw()) {
            let _ = send.send(handle.hwnd.get());
        }
    }))?;
    Ok(receive.recv().expect("a Win32 window") as HWND)
}

impl ShellHandler for Lost {
    fn close(&mut self, _shell: &mut dyn ShellLoop) {}
    fn start(
        &mut self,
        _shell: &mut dyn ShellLoop,
        waker: ShellWaker,
    ) -> Result<ShellControl, ShellError> {
        self.waker = Some(waker);
        Ok(ShellControl::Wait)
    }
    fn event(
        &mut self,
        target: EventTarget,
        event: ShellEvent,
        shell: &mut dyn ShellLoop,
    ) -> Result<ShellControl, ShellError> {
        let (EventTarget::Window(id), ShellEvent::Redraw) = (target, &event) else {
            if let (ShellEvent::Wake(_), Some(window)) = (&event, shell.window(WindowId::MAIN)) {
                lose_content(window)?;
            }
            return Ok(ShellControl::Wait);
        };
        let Some(window) = shell.window(id) else {
            return Ok(ShellControl::Wait);
        };
        let (width, height) = window.physical_size();
        let one_pixel = [PixelRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        }];
        let damage = match self.step {
            Step::First => None,
            Step::Partial => Some(&one_pixel[..]),
        };
        window
            .surface()
            .present_with(width, height, damage, &mut |pixels, _age| {
                pixels.fill(FRAME);
                true
            })?;
        match self.step {
            Step::First => {
                self.step = Step::Partial;
                let waker = self.waker.as_ref().expect("the shell has started");
                waker.wake(WakeReasons::CLIENT);
                Ok(ShellControl::Wait)
            }
            Step::Partial => {
                let hwnd = hwnd(window)?;
                // SAFETY: `hwnd` is the live window of this thread; the context is released below.
                let dc = unsafe { GetDC(hwnd) };
                // SAFETY: reads one pixel of the live context.
                self.shown = Some(unsafe { GetPixel(dc, FAR.0, FAR.1) });
                // SAFETY: gives back the context taken above.
                unsafe { ReleaseDC(hwnd, dc) };
                Ok(ShellControl::Exit)
            }
        }
    }
}

/// Wipe what the window shows and mark all of it for painting, as the system does.
fn lose_content(window: &mut dyn arvane_shell::ShellWindow) -> Result<(), ShellError> {
    let (width, height) = window.physical_size();
    let hwnd = hwnd(window)?;
    // SAFETY: `hwnd` is the live window of this thread; the context is released below.
    let dc = unsafe { GetDC(hwnd) };
    // SAFETY: paints over the client area through its own context.
    unsafe { PatBlt(dc, 0, 0, width as i32, height as i32, WHITENESS) };
    // SAFETY: gives back the context taken above.
    unsafe { ReleaseDC(hwnd, dc) };
    // SAFETY: marks the whole client area of the live window.
    unsafe { InvalidateRect(hwnd, std::ptr::null(), 0) };
    Ok(())
}

#[allow(
    clippy::print_stderr,
    reason = "report an unavailable display explicitly when skipping the test"
)]
fn main() {
    let backend = match arvane_native::backend(WindowRequest::main(
        "Arvane native content lost",
        Size {
            width: 160.0,
            height: 120.0,
        },
    )) {
        Ok(backend) => backend,
        Err(error) => {
            eprintln!("content lost skipped: display unavailable: {error}");
            return;
        }
    };
    let mut lost = Lost {
        waker: None,
        step: Step::First,
        shown: None,
    };
    backend.run(&mut lost).expect("native window runs");
    assert_eq!(
        lost.shown,
        Some(FRAME_BGR),
        "a partial frame after a system repaint leaves the rest of the window blank"
    );
}
