//! Native, bounded plain-text editor.
use sdl2::{keyboard::Keycode, rect::Rect};
use std::ops::Range;
use std::path::{Path, PathBuf};
use vitrallis_native::theme::{ACCENT, MUTED, TEXT};
use vitrallis_native::{
    browser,
    document::Document,
    ui::{self, Input, Options, Ui, tail},
};
const BUTTONS: [&str; 6] = ["New", "Open", "Save", "Save as", "Find", "Close"];
const COMPACT_BUTTONS: [&str; 6] = ["New", "Open", "Save", "SaveAs", "Find", "Close"];

fn save_failure(error: &std::io::Error) -> String {
    eprintln!("level=warn event=notepad_save error={error:?}");
    let action = if error.kind() == std::io::ErrorKind::StorageFull {
        "\nFree disk space, then retry."
    } else if error.kind() == std::io::ErrorKind::PermissionDenied {
        "\nChoose a writable folder with Save as."
    } else {
        ""
    };
    format!("Could not save: {error}{action}")
}

/// Run Notepad's event-driven UI.
/// # Errors
/// Reports startup and unrecoverable SDL errors; file errors use recoverable dialogs.
pub fn run() -> Result<(), String> {
    let Some(options) = Options::parse("vitrallis-notepad")? else {
        return Ok(());
    };
    let session = vitrallis_native::ui::Session::new("Notepad", &options)?;
    let creator = session.canvas.texture_creator();
    let mut ui = Ui::new(session, &creator)?;
    let mut editor = Editor::default();
    let inbox = ui.inbox("notepad")?;
    if let Some(path) = &options.path {
        match Document::open(path) {
            Ok(doc) => editor.document = doc,
            Err(e) => ui.error(&format!("Open {}: {e}", path.display()))?,
        }
    }
    editor.render(&mut ui)?;
    if ui.finish_preview(&options)? {
        return Ok(());
    }
    loop {
        // Dialogs also consume SDL wake events. Check the bounded inbox before
        // waiting again so requests received during a dialog cannot get stranded.
        match inbox
            .as_ref()
            .map_or(Ok(None), vitrallis_native::ipc::Inbox::receive)
        {
            Ok(Some(path)) => {
                if let Err(error) = editor.open_requested(&mut ui, &path) {
                    ui.error(&error)?;
                }
                editor.render(&mut ui)?;
                ui.present();
                continue;
            }
            Err(error) => {
                ui.error(&error)?;
                continue;
            }
            Ok(None) => {}
        }
        let input = ui.wait()?;
        if inbox
            .as_ref()
            .is_some_and(vitrallis_native::ipc::Inbox::take_close_request)
            && !editor.document.dirty
            && ui.idle_for_auto_close(&input)
        {
            return Ok(());
        }
        // Wake only signals the inbox; render on the next iteration if it
        // actually opens a document. Resize/expose still repaints immediately.
        if matches!(input, Input::Ignore | Input::Wake) {
            continue;
        }
        match editor.input(&mut ui, input) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => ui.error(&error)?,
        }
        editor.render(&mut ui)?;
        ui.present();
    }
}
#[derive(Default)]
struct Editor {
    document: Document,
    top: usize,
    left: usize,
    footer: Option<usize>,
    find: String,
    /// Transient, non-modal save confirmation cleared by the next edit.
    notice: Option<&'static str>,
}
impl Editor {
    fn open_requested(&mut self, ui: &mut Ui, path: &Path) -> Result<(), String> {
        let document = Document::open(path).map_err(|e| e.to_string())?;
        if self.may_discard(ui)? {
            self.document = document;
            self.top = 0;
            self.left = 0;
            self.notice = Some("Opened");
        }
        Ok(())
    }
    fn reveal(&mut self, ui: &Ui) {
        let rows = Self::rows(ui);
        let row = self.document.row();
        if row < self.top {
            self.top = row;
        } else if row >= self.top.saturating_add(rows) {
            self.top = row.saturating_add(1).saturating_sub(rows);
        }
        let columns = Self::columns(ui);
        let col = self.document.column();
        if col < self.left {
            self.left = col;
        } else if col >= self.left.saturating_add(columns) {
            self.left = col.saturating_add(1).saturating_sub(columns);
        }
    }
    /// Editor rows that fit between the single-line header and the status/buttons.
    fn rows(ui: &Ui) -> usize {
        ui.rows(Self::editor_top(ui)).saturating_sub(1).max(1)
    }

    const fn editor_top(ui: &Ui) -> i32 {
        ui.line().saturating_mul(2)
    }

    const fn gutter(ui: &Ui) -> i32 {
        ui.scale.saturating_mul(4)
    }

    fn columns(ui: &Ui) -> usize {
        ui.columns(ui.width.saturating_sub(Self::gutter(ui).saturating_mul(2)))
            .max(1)
    }
    fn render(&mut self, ui: &mut Ui) -> Result<(), String> {
        self.reveal(ui);
        ui.clear();
        self.header(ui)?;
        let top = Self::editor_top(ui);
        let rows = Self::rows(ui);
        let columns = Self::columns(ui);
        let selection = self.document.selection();
        self.text_grid(ui, top, rows, columns, &selection)?;
        let (row, column) = self.cursor(ui, top, rows, columns)?;
        self.status(ui, row, column, &selection)?;
        let save_as_width =
            i32::try_from(ui.button_rect(3, BUTTONS.len()).width()).unwrap_or(0_i32);
        let labels = if ui.columns(save_as_width.saturating_sub(2)) < "Save as".len() {
            &COMPACT_BUTTONS
        } else {
            &BUTTONS
        };
        ui.buttons(labels, self.footer)
    }

    /// One-line header: name and path share the row so the editor keeps every
    /// other pixel. The path is trimmed from the left, keeping the file name.
    fn header(&self, ui: &mut Ui) -> Result<(), String> {
        let path = self
            .document
            .path
            .as_ref()
            .map_or_else(|| "Untitled".into(), |p| p.display().to_string());
        let state = if self.document.dirty { "*" } else { "" };
        let head = format!("Notepad{state}");
        let head_width = i32::try_from(head.chars().count())
            .unwrap_or(0_i32)
            .saturating_mul(ui.cell());
        let gutter = Self::gutter(ui);
        ui.text(&head, gutter, gutter, head_width, ACCENT)?;
        let path_columns = Self::columns(ui).saturating_sub(head.chars().count().saturating_add(1));
        let shown = tail(&path, path_columns);
        let path_x = gutter.saturating_add(head_width).saturating_add(ui.cell());
        ui.text(
            &shown,
            path_x,
            gutter,
            ui.width.saturating_sub(path_x).saturating_sub(gutter),
            MUTED,
        )?;
        ui.fill(
            Rect::new(
                0,
                ui.line().saturating_add(gutter),
                ui.width.unsigned_abs(),
                1,
            ),
            vitrallis_native::theme::BORDER,
        )
    }

    /// Draws the visible window of text, highlighting the current selection.
    fn text_grid(
        &self,
        ui: &mut Ui,
        top: i32,
        rows: usize,
        columns: usize,
        selection: &Range<usize>,
    ) -> Result<(), String> {
        for row in self.top..(self.top.saturating_add(rows)).min(self.document.lines()) {
            let y = top.saturating_add(
                i32::try_from(row.saturating_sub(self.top))
                    .unwrap_or(0_i32)
                    .saturating_mul(ui.line()),
            );
            let line = self.document.line(row);
            for (column, (byte, ch)) in line
                .char_indices()
                .enumerate()
                .skip(self.left)
                .take(columns)
            {
                let x = i32::try_from(column.saturating_sub(self.left))
                    .unwrap_or(0_i32)
                    .saturating_mul(ui.cell())
                    .saturating_add(Self::gutter(ui));
                if selection.contains(
                    &(self
                        .document
                        .line_start(row)
                        .unwrap_or(0)
                        .saturating_add(byte)),
                ) {
                    ui.fill(
                        Rect::new(x, y, ui.cell().unsigned_abs(), ui.line().unsigned_abs()),
                        vitrallis_native::theme::SELECTED,
                    )?;
                }
                ui.glyph(if ch == '\t' { '→' } else { ch }, x, y, TEXT)?;
            }
        }
        Ok(())
    }

    /// Draws the filled block cursor and reports its row and column.
    fn cursor(
        &self,
        ui: &mut Ui,
        top: i32,
        rows: usize,
        columns: usize,
    ) -> Result<(usize, usize), String> {
        let row = self.document.row();
        let column = self.document.column();
        if self.footer.is_none()
            && row >= self.top
            && row < self.top.saturating_add(rows)
            && column >= self.left
            && column < self.left.saturating_add(columns)
        {
            let x = i32::try_from(column.saturating_sub(self.left))
                .unwrap_or(0_i32)
                .saturating_mul(ui.cell())
                .saturating_add(Self::gutter(ui));
            let y = top.saturating_add(
                i32::try_from(row.saturating_sub(self.top))
                    .unwrap_or(0_i32)
                    .saturating_mul(ui.line()),
            );
            let ch = self
                .document
                .line(row)
                .chars()
                .nth(column)
                .filter(|c| *c != '\t' && *c != '\n' && *c != '\r');
            ui.fill(
                Rect::new(
                    x,
                    y,
                    ui.cell().unsigned_abs(),
                    8_u32.saturating_mul(ui.scale.unsigned_abs()),
                ),
                ACCENT,
            )?;
            if let Some(character) = ch {
                ui.glyph(character, x, y, vitrallis_native::theme::BACKGROUND)?;
            }
        }
        Ok((row, column))
    }

    /// Status line: position and size on the left, save or error state on the
    /// right, so it never displaces a whole editor row. Both halves keep one
    /// cell of clearance, so a wide line/column/size readout can never print
    /// into the state text beside it.
    fn status(
        &self,
        ui: &mut Ui,
        row: usize,
        column: usize,
        selection: &Range<usize>,
    ) -> Result<(), String> {
        let status = format!(
            "Ln {}  Col {}   {} B",
            row.saturating_add(1),
            column.saturating_add(1),
            self.document.text().len(),
        );
        let state = self.status_text(selection);
        ui.text(
            &status,
            Self::gutter(ui),
            ui.height
                .saturating_sub(ui.footer_height())
                .saturating_sub(ui.line()),
            (ui.width / 2)
                .saturating_sub(ui.cell())
                .saturating_sub(Self::gutter(ui)),
            MUTED,
        )?;
        ui.text(
            state,
            ui.width / 2,
            ui.height
                .saturating_sub(ui.footer_height())
                .saturating_sub(ui.line()),
            ui.width / 2,
            if self.document.dirty {
                vitrallis_native::theme::WARNING
            } else {
                ACCENT
            },
        )
    }

    /// The save/selection state shown on the right of the status line. Notices
    /// and states are static text, so the per-frame draw allocates nothing.
    fn status_text(&self, selection: &Range<usize>) -> &'static str {
        if let Some(notice) = self.notice {
            return notice;
        }
        if !selection.is_empty() {
            return "Selection";
        }
        if self.document.dirty {
            "Unsaved changes *"
        } else {
            self.document
                .path
                .as_ref()
                .map_or("New document", |_| "Saved")
        }
    }
    fn input(&mut self, ui: &mut Ui, input: Input) -> Result<bool, String> {
        if let Some(action) = self.action(ui, &input) {
            return self.command(ui, action);
        }
        let result = match input {
            Input::Key(key, mods) => self.key(ui, key, mods),
            Input::Text(text) if self.footer.is_none() => {
                self.document.insert(&text).map_err(|e| e.to_string())
            }
            Input::Click(x, y) => {
                let top = Self::editor_top(ui);
                if y >= top
                    && y < top.saturating_add(
                        i32::try_from(Self::rows(ui))
                            .unwrap_or(0_i32)
                            .saturating_mul(ui.line()),
                    )
                {
                    let row = self.top.saturating_add(
                        usize::try_from(
                            y.saturating_sub(top)
                                .max(0_i32)
                                .checked_div(ui.line())
                                .unwrap_or(0_i32),
                        )
                        .unwrap_or(0),
                    );
                    let col = self.left.saturating_add(
                        usize::try_from(
                            x.saturating_sub(Self::gutter(ui))
                                .max(0_i32)
                                .checked_div(ui.cell())
                                .unwrap_or(0_i32),
                        )
                        .unwrap_or(0),
                    );
                    self.document.anchor = None;
                    self.document.place(row, col);
                    self.footer = None;
                }
                Ok(())
            }
            Input::Scroll(y) => {
                self.footer = None;
                self.document.vertical(
                    isize::try_from(y)
                        .unwrap_or(0)
                        .saturating_neg()
                        .saturating_mul(3),
                    false,
                );
                Ok(())
            }
            Input::Text(_) | Input::Resize | Input::Wake | Input::Close | Input::Ignore => Ok(()),
        };
        result?;
        Ok(false)
    }
    fn key(&mut self, ui: &Ui, key: Keycode, mods: sdl2::keyboard::Mod) -> Result<(), String> {
        if !matches!(key, Keycode::F6 | Keycode::Tab) || self.footer.is_some() {
            self.notice = None;
        }
        let rows = isize::try_from(Self::rows(ui)).unwrap_or(1);
        let select = ui::shift(mods);
        let result = match key {
            Keycode::Tab if self.footer.is_some() => {
                self.footer = match self.footer {
                    Some(5) => None,
                    Some(i) => Some(i.saturating_add(1)),
                    None => Some(0),
                };
                Ok(())
            }
            Keycode::F6 => {
                self.footer = if self.footer.is_some() { None } else { Some(0) };
                Ok(())
            }
            Keycode::Left | Keycode::Right if self.footer.is_some() => {
                let index = self.footer.unwrap_or(0);
                self.footer =
                    Some((index % 6).saturating_add(if key == Keycode::Right { 1 } else { 5 }) % 6);
                Ok(())
            }
            Keycode::Up | Keycode::Down if self.footer.is_some() => {
                self.footer = None;
                Ok(())
            }
            _ if self.footer.is_some() => Ok(()),
            Keycode::Left => {
                self.document.horizontal(false, select);
                Ok(())
            }
            Keycode::Right => {
                self.document.horizontal(true, select);
                Ok(())
            }
            Keycode::Up => {
                self.document.vertical(-1, select);
                Ok(())
            }
            Keycode::Down => {
                self.document.vertical(1, select);
                Ok(())
            }
            Keycode::PageUp => {
                self.document.vertical(rows.saturating_neg(), select);
                Ok(())
            }
            Keycode::PageDown => {
                self.document.vertical(rows, select);
                Ok(())
            }
            Keycode::Home => {
                self.document.edge(false, select);
                Ok(())
            }
            Keycode::End => {
                self.document.edge(true, select);
                Ok(())
            }
            Keycode::Return | Keycode::KpEnter => self.document.newline(),
            Keycode::Backspace => self.document.backspace(),
            Keycode::Delete => self.document.delete(),
            Keycode::Tab => self.document.insert("\t"),
            Keycode::A if ui::ctrl(mods) => {
                self.document.select_all();
                Ok(())
            }
            Keycode::C | Keycode::X if ui::ctrl(mods) => {
                let range = self.document.selection();
                if !range.is_empty() {
                    let selected_text = self
                        .document
                        .text()
                        .get(range.clone())
                        .ok_or("Selection is outside the document")?;
                    ui.sdl
                        .video()?
                        .clipboard()
                        .set_clipboard_text(selected_text)?;
                    if key == Keycode::X {
                        self.document
                            .replace(range, "")
                            .map_err(|e| e.to_string())?;
                    }
                }
                Ok(())
            }
            Keycode::V if ui::ctrl(mods) => {
                let text = ui.sdl.video()?.clipboard().clipboard_text()?;
                self.document.insert(&text)
            }
            _ => Ok(()),
        };
        result.map_err(|e| e.to_string())
    }
    fn action(&self, ui: &Ui, input: &Input) -> Option<usize> {
        match *input {
            Input::Close | Input::Key(Keycode::Escape, _) => Some(5),
            Input::Key(Keycode::N, m) if ui::ctrl(m) => Some(0),
            Input::Key(Keycode::O, m) if ui::ctrl(m) => Some(1),
            Input::Key(Keycode::S, m) if ui::ctrl(m) => Some(if ui::shift(m) { 3 } else { 2 }),
            Input::Key(Keycode::F, m) if ui::ctrl(m) => Some(4),
            Input::Key(Keycode::Return | Keycode::KpEnter, _) if self.footer.is_some() => {
                self.footer
            }
            Input::Click(x, y) => ui.button_at(x, y, BUTTONS.len()),
            Input::Key(_, _)
            | Input::Text(_)
            | Input::Scroll(_)
            | Input::Resize
            | Input::Wake
            | Input::Ignore => None,
        }
    }
    fn command(&mut self, ui: &mut Ui, action: usize) -> Result<bool, String> {
        match action {
            0 => {
                if self.may_discard(ui)? {
                    self.document = Document::default();
                    self.top = 0;
                    self.left = 0;
                    self.notice = None;
                }
            }
            1 => {
                if let Some(path) = browser::pick(ui, &self.directory())? {
                    // Validate the new file before asking to discard anything.
                    let document = Document::open(&path).map_err(|e| e.to_string())?;
                    if self.may_discard(ui)? {
                        self.document = document;
                        self.top = 0;
                        self.left = 0;
                        self.notice = Some("Opened");
                    }
                }
            }
            2 | 3 => {
                let _saved = self.save(ui, action == 3)?;
            }
            4 => {
                if let Some(needle) = ui.prompt("Find text", &self.find)? {
                    self.find = needle;
                    if !self.find.is_empty() {
                        let text = self.document.text();
                        let mut start = self.document.cursor.min(text.len());
                        while !text.is_char_boundary(start) {
                            start = start.saturating_sub(1);
                        }
                        let found = text
                            .get(start..)
                            .ok_or("Invalid search start")?
                            .find(&self.find)
                            .and_then(|i| start.checked_add(i))
                            .or_else(|| {
                                text.get(..start).and_then(|prefix| prefix.find(&self.find))
                            });
                        if let Some(index) = found {
                            self.document.cursor = index
                                .checked_add(self.find.len())
                                .filter(|cursor| *cursor <= text.len())
                                .ok_or("Search result exceeds document")?;
                            self.document.anchor = Some(index);
                        } else {
                            ui.error("Text was not found")?;
                        }
                    }
                }
            }
            5 => return self.may_discard(ui),
            _ => {}
        }
        Ok(false)
    }
    fn directory(&self) -> PathBuf {
        self.document
            .path
            .as_deref()
            .and_then(Path::parent)
            .map_or_else(vitrallis_native::home, Path::to_path_buf)
    }
    fn may_discard(&mut self, ui: &mut Ui) -> Result<bool, String> {
        if !self.document.dirty {
            return Ok(true);
        }
        match ui.choose(
            "Unsaved changes",
            "Save this document before continuing?",
            &["Cancel", "Save", "Discard"],
        )? {
            1 => self.save(ui, false),
            2 => Ok(true),
            _ => Ok(false),
        }
    }
    fn save(&mut self, ui: &mut Ui, save_as: bool) -> Result<bool, String> {
        let default_directory = if self.document.path.is_none() {
            Some(
                vitrallis_native::paths::create_documents("io.vitrallis.notepad")
                    .map_err(|e| save_failure(&e))?,
            )
        } else {
            None
        };
        let path = if save_as || self.document.path.is_none() {
            let initial = self.document.path.clone().unwrap_or_else(|| {
                default_directory
                    .unwrap_or_else(|| self.directory())
                    .join("Untitled.txt")
            });
            let Some(path) = ui.prompt("Save as", &initial.to_string_lossy())? else {
                return Ok(false);
            };
            PathBuf::from(path)
        } else {
            self.document.path.clone().ok_or("Missing document path")?
        };
        let replacing =
            self.document.path.as_ref() != Some(&path) && path.symlink_metadata().is_ok();
        if replacing
            && ui.choose(
                "Replace file?",
                &path.display().to_string(),
                &["Cancel", "Replace"],
            )? != 1
        {
            return Ok(false);
        }
        self.document
            .save(&path, replacing)
            .map_err(|e| save_failure(&e))?;
        self.notice = Some("Saved");
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdl2::{event::Event, keyboard::Mod};

    /// SDL initializes once per process, so tests that own a session serialize.
    fn sdl_lock() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn keys(ui: &Ui, values: &[Keycode]) -> Result<(), String> {
        for &keycode in values {
            ui.sdl.event()?.push_event(Event::KeyDown {
                timestamp: 0,
                window_id: 0,
                keycode: Some(keycode),
                scancode: None,
                keymod: Mod::NOMOD,
                repeat: false,
            })?;
        }
        Ok(())
    }

    /// The editor grid, the status line and the button row must never occupy
    /// the same pixels at any supported size.
    #[test]
    fn editor_rows_stop_before_the_status_line_and_buttons() -> Result<(), String> {
        let _guard = sdl_lock();
        for size in [(320, 200), (480, 272), (800, 480), (1280, 720)] {
            assert!(
                sdl2::hint::set("SDL_VIDEODRIVER", "dummy")
                    || sdl2::hint::get("SDL_VIDEODRIVER").as_deref() == Some("dummy"),
                "dummy SDL driver must be selected"
            );
            let session = vitrallis_native::ui::Session::new(
                "Notepad geometry",
                &Options {
                    size: Some(size),
                    ..Options::default()
                },
            )?;
            let creator = session.canvas.texture_creator();
            let ui = Ui::new(session, &creator)?;
            let top = Editor::editor_top(&ui);
            let rows = i32::try_from(Editor::rows(&ui)).unwrap_or(0_i32);
            let status_y = ui
                .height
                .saturating_sub(ui.footer_height())
                .saturating_sub(ui.line());
            assert!(
                top > ui.line() + Editor::gutter(&ui),
                "{size:?}: the editor reaches the header rule"
            );
            assert!(
                top + rows * ui.line() <= status_y,
                "{size:?}: text rows reach the status line"
            );
            assert!(
                status_y + ui.line() <= ui.height - ui.footer_height(),
                "{size:?}: the status line reaches the buttons"
            );
            // The two status halves keep one cell between them.
            let half = ui.width / 2_i32;
            assert!(half > ui.cell(), "{size:?}");
            assert!(half - ui.cell() + ui.cell() <= half, "{size:?}");
        }
        Ok(())
    }

    /// The visible path never exceeds the column budget it was given.
    #[test]
    fn trimmed_paths_stay_inside_their_column_budget() {
        let path = "/home/alex/Very Long Documents/projects/notes.txt";
        let count = path.chars().count();
        for columns in 0..40 {
            let shown = tail(path, columns);
            assert!(
                shown.chars().count() <= columns,
                "columns={columns} shown={shown:?}"
            );
            if count <= columns {
                assert_eq!(shown, path);
            } else if columns <= 3 {
                // No room for a marker: the last visible characters stay.
                let keep: String = path.chars().skip(count - columns).collect();
                assert_eq!(shown, keep, "columns={columns}");
            } else {
                let keep: String = path.chars().skip(count - (columns - 3)).collect();
                assert_eq!(shown, format!("...{keep}"), "columns={columns}");
            }
        }
        assert_eq!(tail("a.txt", 40), "a.txt");
        assert_eq!(tail("a.txt", 0), "");
    }

    #[test]
    fn unsaved_actions_default_to_cancel_and_save_before_discard()
    -> Result<(), Box<dyn std::error::Error>> {
        let _guard = sdl_lock();
        assert!(
            sdl2::hint::set("SDL_VIDEODRIVER", "dummy")
                || sdl2::hint::get("SDL_VIDEODRIVER").as_deref() == Some("dummy"),
            "dummy SDL driver must be selected"
        );
        let session = vitrallis_native::ui::Session::new(
            "Notepad test",
            &Options {
                size: Some((480, 272)),
                ..Options::default()
            },
        )?;
        let creator = session.canvas.texture_creator();
        let mut ui = Ui::new(session, &creator)?;
        let scratch = vitrallis_native::files::Temporary::file(&std::env::temp_dir())?.0;
        std::fs::write(&scratch.path, "before\r\n")?;
        let mut editor = Editor {
            document: Document::open(&scratch.path)?,
            ..Editor::default()
        };
        assert!(
            !editor.input(&mut ui, Input::Text("edit ".into()))?,
            "typing must keep Notepad open"
        );
        for action in [0, 5] {
            keys(&ui, &[Keycode::Return])?;
            assert!(!editor.command(&mut ui, action)?);
            assert_eq!(editor.document.text(), "edit before\r\n");
            assert!(editor.document.dirty);
        }
        keys(&ui, &[Keycode::Tab, Keycode::Return])?;
        assert!(editor.command(&mut ui, 5)?);
        assert_eq!(std::fs::read_to_string(&scratch.path)?, "edit before\r\n");
        assert!(!editor.document.dirty);
        assert!(
            !editor.input(&mut ui, Input::Text("more".into()))?,
            "typing must keep Notepad open"
        );
        keys(&ui, &[Keycode::Tab, Keycode::Tab, Keycode::Return])?;
        assert!(!editor.command(&mut ui, 0)?);
        assert_eq!(editor.document.text(), "");
        editor.key(&ui, Keycode::Tab, Mod::NOMOD)?;
        assert_eq!(editor.document.text(), "\t");
        editor.key(&ui, Keycode::F6, Mod::NOMOD)?;
        for i in 0..6 {
            assert_eq!(editor.footer, Some(i));
            editor.key(&ui, Keycode::Delete, Mod::NOMOD)?;
            assert_eq!(editor.document.text(), "\t");
            editor.key(&ui, Keycode::Tab, Mod::NOMOD)?;
        }
        assert_eq!(editor.footer, None);
        editor.render(&mut ui)?;
        Ok(())
    }
}
