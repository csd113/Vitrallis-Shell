//! Native list-based file manager with shared navigation and streamed operations.
use sdl2::keyboard::Keycode;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use vitrallis_native::{
    browser::Browser,
    files,
    ui::{Input, Options, Ui},
};
const BUTTONS: [&str; 4] = ["Open", "Menu", "Refresh", "Close"];

/// # Errors
/// Reports startup/SDL failures. Operational errors remain inside the usable UI.
pub fn run() -> Result<(), String> {
    let Some(options) = Options::parse("vitrallis-files")? else {
        return Ok(());
    };
    let session = vitrallis_native::ui::Session::new("Files", &options)?;
    let creator = session.canvas.texture_creator();
    let mut ui = Ui::new(session, &creator)?;
    let inbox = ui.inbox("files")?;
    let start = options.path.clone().unwrap_or_else(vitrallis_native::home);
    let browser = match Browser::new(&start) {
        Ok(browser) => browser,
        Err(e) => {
            ui.error(&e.to_string())?;
            Browser::new(&vitrallis_native::home())
                .map_err(|fallback_error| fallback_error.to_string())?
        }
    };
    let mut manager = Manager {
        browser,
        footer: None,
    };
    manager.render(&mut ui)?;
    if ui.finish_preview(&options)? {
        return Ok(());
    }
    loop {
        let input = ui.wait()?;
        if inbox
            .as_ref()
            .is_some_and(vitrallis_native::ipc::Inbox::take_close_request)
            && ui.idle_for_auto_close(&input)
        {
            return Ok(());
        }
        if matches!(input, Input::Ignore | Input::Wake) {
            continue;
        }
        match manager.input(&mut ui, &input) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(e) => ui.error(&e)?,
        }
        manager.render(&mut ui)?;
        ui.present();
    }
}
struct Manager {
    browser: Browser,
    footer: Option<usize>,
}
impl Manager {
    fn render(&mut self, ui: &mut Ui) -> Result<(), String> {
        ui.clear();
        let count = self.browser.entries.len();
        let position = if self.browser.selected == 0 {
            format!("{count} items")
        } else {
            format!("{} of {count}", self.browser.selected)
        };
        let visibility = if self.browser.hidden {
            "   Hidden shown"
        } else {
            ""
        };
        let title = format!("Files   {position}{visibility}");
        ui.header_path(&title, &self.browser.path.to_string_lossy())?;
        self.browser.render(
            ui,
            ui.header_height().saturating_add(4),
            self.footer.is_none(),
        )?;
        ui.buttons(&BUTTONS, self.footer)
    }
    fn input(&mut self, ui: &mut Ui, input: &Input) -> Result<bool, String> {
        let rows = Browser::visible_rows(ui, ui.header_height().saturating_add(4));
        let action = match *input {
            Input::Close => Some(3),
            Input::Key(Keycode::Escape, _) => {
                self.browser.parent().map_err(|e| e.to_string())?;
                self.footer = None;
                None
            }
            Input::Key(Keycode::Tab | Keycode::F6, _) => {
                self.footer = match self.footer {
                    None => Some(0),
                    Some(3) => None,
                    Some(i) => Some(i.saturating_add(1)),
                };
                None
            }
            Input::Key(key @ (Keycode::Left | Keycode::Right), _) if self.footer.is_some() => {
                let step = if key == Keycode::Right { 1 } else { 3 };
                self.footer = Some((self.footer.unwrap_or(0) % 4).saturating_add(step) % 4);
                None
            }
            Input::Key(Keycode::Up, _) => {
                self.browser.move_by(-1, rows);
                self.footer = None;
                None
            }
            Input::Key(Keycode::Down, _) => {
                self.browser.move_by(1, rows);
                self.footer = None;
                None
            }
            Input::Key(Keycode::PageUp, _) => {
                self.footer = None;
                self.browser
                    .move_by(isize::try_from(rows).unwrap_or(1).saturating_neg(), rows);
                None
            }
            Input::Key(Keycode::PageDown, _) => {
                self.footer = None;
                self.browser
                    .move_by(isize::try_from(rows).unwrap_or(1), rows);
                None
            }
            Input::Key(Keycode::Home, _) => {
                self.footer = None;
                self.browser.selected = 0;
                None
            }
            Input::Key(Keycode::End, _) => {
                self.footer = None;
                self.browser.selected = self.browser.entries.len();
                None
            }
            Input::Key(Keycode::Left | Keycode::Backspace, _) => {
                self.browser.parent().map_err(|e| e.to_string())?;
                None
            }
            Input::Key(Keycode::Return | Keycode::KpEnter, _) => Some(self.footer.unwrap_or(0)),
            Input::Key(Keycode::F5, _) => Some(2),
            Input::Key(Keycode::H, m) if vitrallis_native::ui::ctrl(m) => {
                self.browser.hidden = !self.browser.hidden;
                Some(2)
            }
            Input::Key(Keycode::Delete, _) => {
                self.operation(ui, 4)?;
                None
            }
            Input::Key(Keycode::F2, _) => {
                self.operation(ui, 3)?;
                None
            }
            Input::Key(Keycode::M, _) => Some(1),
            Input::Scroll(y) => {
                self.footer = None;
                self.browser.move_by(
                    isize::try_from(y)
                        .unwrap_or(0)
                        .saturating_neg()
                        .saturating_mul(3),
                    rows,
                );
                None
            }
            Input::Click(x, y) => self.click(ui, x, y),
            Input::Key(_, _) | Input::Text(_) | Input::Resize | Input::Wake | Input::Ignore => None,
        };
        match action {
            Some(0) => {
                if self.browser.activate().map_err(|e| e.to_string())? {
                    self.open(ui)?;
                }
            }
            Some(1) => self.menu(ui)?,
            Some(2) => self.browser.refresh().map_err(|e| e.to_string())?,
            Some(3) => return Ok(true),
            _ => {}
        }
        Ok(false)
    }
    fn click(&mut self, ui: &Ui, x: i32, y: i32) -> Option<usize> {
        if let Some(button) = ui.button_at(x, y, 4) {
            return Some(button);
        }
        let row = ui.row_at(
            y,
            ui.header_height().saturating_add(4),
            Browser::row_height(ui),
            Browser::visible_rows(ui, ui.header_height().saturating_add(4)),
        )?;
        let index = self.browser.offset.checked_add(row)?;
        if index > self.browser.entries.len() {
            return None;
        }
        let already_focused = self.footer.take().is_none();
        if self.browser.selected == index && already_focused {
            return Some(0);
        }
        self.browser.selected = index;
        None
    }
    fn path(&self) -> Result<PathBuf, String> {
        self.browser
            .selected_entry()
            .map(|e| e.path.clone())
            .ok_or_else(|| "Select a file or directory first".into())
    }
    fn open(&self, ui: &mut Ui) -> Result<(), String> {
        let path = self.path()?;
        match files::handler(&path).map_err(|e| e.to_string())? {
            files::Handler::Text => {
                if !vitrallis_native::ipc::request_notepad(&path).map_err(|e| e.to_string())? {
                    // Standalone Files waits for its single editor child and reaps it.
                    // Inside Vitrallis all requests use the launcher's supervisor instead.
                    let status = std::process::Command::new(
                        vitrallis_native::companion("vitrallis-notepad")
                            .map_err(|e| e.to_string())?,
                    )
                    .arg("--")
                    .arg(&path)
                    .status()
                    .map_err(|e| e.to_string())?;
                    if !status.success() {
                        return Err(format!("Notepad exited: {status}"));
                    }
                }
            }
            files::Handler::Properties => {
                let info = files::properties(&path).map_err(|e| e.to_string())?;
                let _closed_properties = ui.choose("File properties", &info, &["Back"])?;
            }
        }
        Ok(())
    }
    fn menu(&mut self, ui: &mut Ui) -> Result<(), String> {
        let labels = [
            "Back",
            "Properties",
            "New folder",
            "Rename",
            "Delete",
            "Copy to",
            "Move to",
            "Hidden",
            "Go to path",
        ];
        let mut selected: usize = 0;
        let mut last = 0;
        let mut offset = 0;
        loop {
            let top = ui.header_height().saturating_add(6);
            let rows = Browser::visible_rows(ui, top);
            let height = Browser::row_height(ui);
            if selected < labels.len() {
                last = selected;
                if selected < offset {
                    offset = selected;
                } else if selected >= offset.saturating_add(rows) {
                    offset = selected.saturating_add(1).saturating_sub(rows);
                }
            }
            ui.clear();
            ui.header("Files menu", "Up / Down / Tab select   Enter activates")?;
            for (i, label) in labels.iter().enumerate().skip(offset).take(rows) {
                let y = top.saturating_add(
                    i32::try_from(i.saturating_sub(offset))
                        .unwrap_or(0_i32)
                        .saturating_mul(height),
                );
                if i == selected {
                    ui.fill(
                        sdl2::rect::Rect::new(
                            4,
                            y,
                            ui.width.saturating_sub(8).unsigned_abs(),
                            height.unsigned_abs(),
                        ),
                        vitrallis_native::theme::SELECTED,
                    )?;
                }
                // The label shares the list rows' vertical centre.
                ui.text(
                    label,
                    12,
                    y.saturating_add(height.saturating_sub(ui.cell()) / 2),
                    ui.width.saturating_sub(24),
                    vitrallis_native::theme::TEXT,
                )?;
            }
            ui.buttons(&["Back", "Choose"], selected.checked_sub(labels.len()))?;
            ui.present();
            let action = match ui.wait()? {
                Input::Close | Input::Key(Keycode::Escape, _) => Some(0),
                Input::Key(Keycode::Up | Keycode::Left, _) => {
                    selected = selected.saturating_sub(1);
                    None
                }
                Input::Key(Keycode::Down | Keycode::Right | Keycode::Tab, _) => {
                    selected = selected
                        .saturating_add(1)
                        .checked_rem(labels.len().saturating_add(2))
                        .unwrap_or(0);
                    None
                }
                Input::Key(Keycode::Return | Keycode::KpEnter, _) => {
                    Some(match selected.cmp(&labels.len()) {
                        std::cmp::Ordering::Equal => 0,
                        std::cmp::Ordering::Greater => last,
                        std::cmp::Ordering::Less => selected,
                    })
                }
                Input::Click(x, y) => ui
                    .button_at(x, y, 2)
                    .map(|i| if i == 0 { 0 } else { last })
                    .or_else(|| {
                        ui.row_at(y, top, height, rows)
                            .and_then(|row| row.checked_add(offset))
                            .filter(|row| *row < labels.len())
                    }),
                Input::Key(_, _)
                | Input::Text(_)
                | Input::Scroll(_)
                | Input::Resize
                | Input::Wake
                | Input::Ignore => None,
            };
            if let Some(operation) = action {
                return self.operation(ui, operation);
            }
        }
    }
    fn operation(&mut self, ui: &mut Ui, action: usize) -> Result<(), String> {
        match action {
            0 => return Ok(()),
            1 => {
                let _closed_properties = ui.choose(
                    "Properties",
                    &files::properties(&self.path()?).map_err(|e| e.to_string())?,
                    &["Back"],
                )?;
            }
            2 => {
                if let Some(name) = ui.prompt("New folder", "")? {
                    files::create_folder(&self.browser.path, &name).map_err(|e| e.to_string())?;
                }
            }
            3 => {
                let path = self.path()?;
                let initial=path.file_name().ok_or("Missing name")?.to_str().ok_or("This name is not UTF-8; use the terminal to rename it without changing its bytes")?;
                if let Some(name) = ui.prompt("Rename", initial)? {
                    let target =
                        files::named(&self.browser.path, &name).map_err(|e| e.to_string())?;
                    files::move_entry(&path, &target).map_err(|e| e.to_string())?;
                }
            }
            4 => {
                let path = self.path()?;
                if ui.choose(
                    "Delete permanently?",
                    &format!("{}\nNonempty folders are protected.", path.display()),
                    &["Cancel", "Delete"],
                )? == 1
                {
                    files::delete(&path, true).map_err(|e| e.to_string())?;
                }
            }
            5 | 6 => {
                let path = self.path()?;
                if let Some(target) = ui.prompt(
                    if action == 5 {
                        "Copy to full destination path"
                    } else {
                        "Move to full destination path"
                    },
                    &self.browser.path.to_string_lossy(),
                )? {
                    let destination = PathBuf::from(target);
                    if action == 5 {
                        transfer(ui, Transfer::Copy(path, destination))?;
                    } else if let Some(plan) =
                        files::begin_move(&path, &destination).map_err(|error| error.to_string())?
                    {
                        transfer(ui, Transfer::Move(plan))?;
                    }
                }
            }
            7 => self.browser.hidden = !self.browser.hidden,
            8 => {
                if let Some(path) =
                    ui.prompt("Go to directory", &self.browser.path.to_string_lossy())?
                {
                    self.browser
                        .enter(&PathBuf::from(path))
                        .map_err(|e| e.to_string())?;
                }
            }
            _ => {}
        }
        self.browser.refresh().map_err(|e| e.to_string())
    }
}
#[derive(Default)]
struct Progress {
    bytes: u64,
    changed: bool,
    result: Option<Result<(), String>>,
}
enum Transfer {
    Copy(PathBuf, PathBuf),
    Move(files::CrossFileMove),
}

fn transfer(ui: &mut Ui, operation: Transfer) -> Result<(), String> {
    let moving = matches!(&operation, Transfer::Move(_));
    let state = Arc::new(Mutex::new(Progress::default()));
    let output = Arc::clone(&state);
    let control = Arc::new(files::TransferControl::default());
    let worker_control = Arc::clone(&control);
    let sender = ui.sdl.event()?.event_sender();
    let worker = std::thread::Builder::new()
        .name("files-transfer".into())
        .spawn(move || {
            let mut last = Instant::now();
            let mut progress = |bytes| {
                if last.elapsed() >= Duration::from_millis(100) {
                    last = Instant::now();
                    if let Ok(mut progress_update) = output.lock() {
                        progress_update.bytes = bytes;
                        if !progress_update.changed {
                            progress_update.changed = true;
                            if let Err(error) = vitrallis_native::ui::wake(&sender) {
                                eprintln!("Copy progress wake failed: {error}");
                            }
                        }
                    } else {
                        eprintln!("Copy progress state was poisoned");
                        if let Err(error) = vitrallis_native::ui::wake(&sender) {
                            eprintln!("Copy state error wake failed: {error}");
                        }
                    }
                }
            };
            let result = match operation {
                Transfer::Move(plan) => plan.finish(&worker_control, &mut progress),
                Transfer::Copy(source, destination) => files::copy_entry_controlled(
                    &source,
                    &destination,
                    &worker_control,
                    &mut progress,
                ),
            }
            .map_err(|error| error.to_string());
            match output.lock() {
                Ok(mut completed) => completed.result = Some(result),
                Err(error) => eprintln!("Copy completion state unavailable: {error}"),
            }
            if let Err(error) = vitrallis_native::ui::wake(&sender) {
                eprintln!("Copy completion wake failed: {error}");
            }
        })
        .map_err(|e| e.to_string())?;
    let result = transfer_progress(ui, &state, &control, moving);
    if result.is_err() {
        let _requested = control.cancel();
    }
    worker
        .join()
        .map_err(|payload| format!("Transfer worker stopped: {payload:?}"))?;
    result
}

fn transfer_progress(
    ui: &mut Ui,
    state: &Mutex<Progress>,
    control: &files::TransferControl,
    moving: bool,
) -> Result<(), String> {
    loop {
        let mut shared = state
            .lock()
            .map_err(|error| format!("Copy worker state unavailable: {error}"))?;
        if let Some(result) = shared.result.take() {
            drop(shared);
            return result;
        }
        let bytes = shared.bytes;
        shared.changed = false;
        drop(shared);
        ui.clear();
        ui.header(
            if moving { "Moving" } else { "Copying" },
            &format!("{bytes} bytes copied"),
        )?;
        let can_cancel = !control.cancelling() && !control.committing();
        let message = if control.cancelling() {
            "Cancelling. Leaving the original in place."
        } else if control.committing() {
            "Finishing. The transfer can no longer be cancelled."
        } else if moving {
            "The copy is checked before removing the original."
        } else {
            "The destination appears only when the copy is complete."
        };
        ui.text(
            message,
            8,
            ui.header_height().saturating_add(16),
            ui.width.saturating_sub(16),
            vitrallis_native::theme::TEXT,
        )?;
        if can_cancel {
            ui.buttons(&["Cancel"], Some(0))?;
        }
        ui.present();
        let input = ui.wait()?;
        if can_cancel
            && (matches!(
                input,
                Input::Close
                    | Input::Key(
                        Keycode::Escape | Keycode::Return | Keycode::KpEnter | Keycode::Space,
                        _
                    )
            ) || matches!(input, Input::Click(x, y) if ui.button_at(x, y, 1) == Some(0)))
        {
            let _requested = control.cancel();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdl2::{event::Event, keyboard::Mod};

    fn sdl_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            if let Err(error) = std::fs::remove_dir_all(&self.0) {
                eprintln!(
                    "Cannot remove Files test directory {}: {error}",
                    self.0.display()
                );
            }
        }
    }

    /// Every visible row, its highlight and its text column stay inside the
    /// listing area above the button row at every supported size.
    #[test]
    fn list_rows_keep_text_inside_the_highlight_and_above_the_buttons() -> Result<(), String> {
        let _guard = sdl_lock();
        for size in [(320, 200), (480, 272), (800, 480), (1280, 720)] {
            assert!(
                sdl2::hint::set("SDL_VIDEODRIVER", "dummy")
                    || sdl2::hint::get("SDL_VIDEODRIVER").as_deref() == Some("dummy"),
                "dummy SDL driver must be selected"
            );
            let session = vitrallis_native::ui::Session::new(
                "Files geometry",
                &Options {
                    size: Some(size),
                    ..Options::default()
                },
            )?;
            let creator = session.canvas.texture_creator();
            let ui = Ui::new(session, &creator)?;
            let top = ui.header_height().saturating_add(4_i32);
            let rows = Browser::visible_rows(&ui, top);
            let height = Browser::row_height(&ui);
            assert!(rows >= 1, "{size:?}");
            // One row holds a glyph cell inside its 2px highlight lead-in.
            assert!(height >= ui.cell() + 2_i32, "{size:?}");
            // The bottom row and its highlight stay above the buttons.
            let highlight_bottom = top + i32::try_from(rows).unwrap_or(0_i32) * height - 2_i32;
            assert!(
                highlight_bottom <= ui.height - ui.footer_height(),
                "{size:?}: rows reach the button row"
            );
            // The tag column never grows into the name column.
            assert!(8_i32 + 32_i32 * ui.scale <= 40_i32 * ui.scale, "{size:?}");
            assert!(ui.width - 48_i32 * ui.scale > 0_i32, "{size:?}");
            assert!(top >= ui.header_height(), "{size:?}");
        }
        Ok(())
    }

    #[test]
    fn keyboard_controls_and_cancel_default_delete_preserve_selection()
    -> Result<(), Box<dyn std::error::Error>> {
        let _guard = sdl_lock();
        assert!(
            sdl2::hint::set("SDL_VIDEODRIVER", "dummy")
                || sdl2::hint::get("SDL_VIDEODRIVER").as_deref() == Some("dummy"),
            "dummy SDL driver must be selected"
        );
        let session = vitrallis_native::ui::Session::new(
            "Files test",
            &Options {
                size: Some((480, 272)),
                ..Options::default()
            },
        )?;
        let creator = session.canvas.texture_creator();
        let mut ui = Ui::new(session, &creator)?;
        let directory =
            std::env::temp_dir().join(format!("vitrallis-files-ui-{}", std::process::id()));
        std::fs::create_dir(&directory)?;
        let scratch = Scratch(directory.canonicalize()?);
        let path = scratch.0.join("note.txt");
        std::fs::write(&path, "keep")?;
        let mut manager = Manager {
            browser: Browser::new(&scratch.0)?,
            footer: None,
        };
        manager.browser.selected = 1;
        ui.sdl.event()?.push_event(Event::KeyDown {
            timestamp: 0,
            window_id: 0,
            keycode: Some(Keycode::Return),
            scancode: None,
            keymod: Mod::NOMOD,
            repeat: false,
        })?;
        manager.operation(&mut ui, 4)?;
        assert!(path.exists());
        for (key, selected) in [
            (Keycode::F6, 0),
            (Keycode::Left, 3),
            (Keycode::Left, 2),
            (Keycode::Right, 3),
            (Keycode::Right, 0),
        ] {
            assert!(!manager.input(&mut ui, &Input::Key(key, Mod::NOMOD))?);
            assert_eq!(manager.footer, Some(selected));
        }
        manager.footer = None;
        for i in 0..4 {
            assert!(
                !manager.input(&mut ui, &Input::Key(Keycode::Tab, Mod::NOMOD))?,
                "Tab must keep Files open"
            );
            assert_eq!(manager.footer, Some(i));
        }
        assert!(manager.input(&mut ui, &Input::Key(Keycode::Return, Mod::NOMOD))?);
        manager.footer = None;
        assert!(
            !manager.input(&mut ui, &Input::Key(Keycode::End, Mod::NOMOD))?,
            "End must keep Files open"
        );
        assert_eq!(manager.browser.selected, manager.browser.entries.len());
        assert!(
            !manager.input(&mut ui, &Input::Key(Keycode::Home, Mod::NOMOD))?,
            "Home must keep Files open"
        );
        assert_eq!(manager.browser.selected, 0);
        manager.render(&mut ui)?;
        assert!(Browser::row_height(&ui) >= 20_i32);
        ui.sdl.event()?.push_event(Event::KeyDown {
            timestamp: 0,
            window_id: 0,
            keycode: Some(Keycode::Escape),
            scancode: None,
            keymod: Mod::NOMOD,
            repeat: false,
        })?;
        manager.menu(&mut ui)?;
        assert_eq!(manager.browser.path, scratch.0); // Modal consumes Escape first.
        assert!(!manager.input(&mut ui, &Input::Key(Keycode::Escape, Mod::NOMOD))?);
        assert_eq!(manager.browser.path, scratch.0.parent().ok_or("parent")?);
        manager.browser = Browser::new(std::path::Path::new("/"))?;
        assert!(!manager.input(&mut ui, &Input::Key(Keycode::Escape, Mod::NOMOD))?);
        assert_eq!(manager.browser.path, std::path::Path::new("/"));
        assert!(manager.input(&mut ui, &Input::Close)?);
        Ok(())
    }
}
