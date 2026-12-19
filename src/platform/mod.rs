pub mod generic;
pub mod linux_handheld;

pub mod command;
pub mod hardware;
pub mod system;
pub mod update;

/// Session policy and an independently refreshed system backend.
pub trait Platform: system::System + Copy {
    fn fullscreen(&self) -> bool;
    /// Preferred display dimensions; `--size` can override this default without
    /// selecting a different system backend or changing input support.
    fn resolution(&self) -> (u16, u16);
    fn prepare_app(&self, _app: &mut crate::app::AppEntry) {}
    fn raise_after_exit(&self) -> bool {
        true
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AppWindow {
    Calibration,
}

impl AppWindow {
    pub fn for_entry(entry: &std::path::Path) -> Option<Self> {
        if entry == std::path::Path::new(crate::platform::linux_handheld::CALIBRATION) {
            return Some(Self::Calibration);
        }
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusResult {
    Focused,
    Missing,
}

pub fn wayland_session() -> bool {
    std::env::var_os("VITRALLIS_SESSION").as_deref() == Some(std::ffi::OsStr::new("wayland"))
}

pub fn focus_application(pid: u32, hint: Option<AppWindow>) -> Result<FocusResult, String> {
    if matches!(hint, Some(AppWindow::Calibration)) {
        return Ok(FocusResult::Focused);
    }
    if !wayland_session() {
        return Err("use the window manager to return to the running app".into());
    }
    application_window(pid, true)
}

pub fn application_window(pid: u32, focus: bool) -> Result<FocusResult, String> {
    #[cfg(target_os = "linux")]
    {
        use std::os::{
            linux::net::SocketAddrExt,
            unix::net::{SocketAddr, UnixDatagram},
        };
        let endpoint =
            std::env::var_os("VITRALLIS_FOCUS").ok_or("Missing compositor control socket")?;
        let request = || -> std::io::Result<FocusResult> {
            let name = format!("vitrallis-{}-{pid}-{focus}", std::process::id());
            let socket = UnixDatagram::bind_addr(&SocketAddr::from_abstract_name(name)?)?;
            socket.set_read_timeout(Some(std::time::Duration::from_millis(500)))?;
            socket.set_write_timeout(Some(std::time::Duration::from_millis(500)))?;
            socket.connect(endpoint)?;
            let [a, b, c, d] = pid.to_le_bytes();
            let _sent = socket.send(&[u8::from(focus), a, b, c, d])?;
            let mut answer = [0; 1];
            if socket.recv(&mut answer)? == 1 && answer == [1] {
                Ok(FocusResult::Focused)
            } else {
                Ok(FocusResult::Missing)
            }
        };
        request().map_err(|error| format!("Compositor focus request failed: {error}"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (pid, focus);
        Err("Use the window manager to return to the running app".into())
    }
}
