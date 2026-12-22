//! Candidate list renderer for kime.
//!
//! This process draws candidates and reports the pick. While the application
//! keeps keyboard focus, kime decodes candidate keys in the engine and drives
//! this renderer over stdin. This window is an ordinary toplevel, though, so a
//! compositor may give it focus instead, and then no key reaches kime: the
//! window handles the same keys itself. A key goes to one or the other, never
//! to both. kime-wayland draws the list itself as an input method popup where
//! it can, and this window is the fallback.
//!
//! See `kime_engine_candidate::client` for the wire format.

use std::{
    collections::BTreeMap,
    io::{self, BufRead, Stdout, Write},
    sync::{
        mpsc::{self, Receiver},
        Arc,
    },
    thread,
};

/// Candidates per page. Must match `kime_engine_backend_hanja::PAGE_SIZE`.
const PAGE_SIZE: usize = 10;

/// A command from the input method.
enum Command {
    Page(usize),
    Highlight(usize),
    Quit,
}

/// What a key pressed in this window asks for.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Select(usize),
    Close,
}

/// Where the user is in a list of `len` candidates.
struct Position {
    len: usize,
    page: usize,
    highlight: usize,
}

impl Position {
    fn new(len: usize) -> Self {
        Self {
            len,
            page: 0,
            highlight: 0,
        }
    }

    fn last_page(&self) -> usize {
        self.len.saturating_sub(1) / PAGE_SIZE
    }

    fn set_highlight(&mut self, index: usize) {
        self.highlight = index.min(self.len.saturating_sub(1));
        self.page = self.highlight / PAGE_SIZE;
    }

    /// Show `page`, parking the highlight on its first candidate.
    fn set_page(&mut self, page: usize) {
        let page = page.min(self.last_page());
        if page != self.page {
            self.set_highlight(page * PAGE_SIZE);
        }
    }

    fn pick(&self, row: usize) -> Option<Outcome> {
        let index = self.page * PAGE_SIZE + row;
        (index < self.len).then_some(Outcome::Select(index))
    }

    /// Same bindings as the engine's hanja mode. Other keys do nothing: they
    /// cannot be handed back to the application from here.
    fn press(&mut self, key: egui::Key) -> Option<Outcome> {
        use egui::Key::*;

        match key {
            Num1 => return self.pick(0),
            Num2 => return self.pick(1),
            Num3 => return self.pick(2),
            Num4 => return self.pick(3),
            Num5 => return self.pick(4),
            Num6 => return self.pick(5),
            Num7 => return self.pick(6),
            Num8 => return self.pick(7),
            Num9 => return self.pick(8),
            Num0 => return self.pick(9),
            Enter | Tab => return Some(Outcome::Select(self.highlight)),
            Escape | Q => return Some(Outcome::Close),

            ArrowUp | K => self.set_highlight(self.highlight.saturating_sub(1)),
            ArrowDown | J => self.set_highlight(self.highlight + 1),
            ArrowLeft | H | PageUp => self.set_page(self.page.saturating_sub(1)),
            ArrowRight | L | PageDown => self.set_page(self.page + 1),
            Home => self.set_highlight(0),
            End => self.set_highlight(self.len),
            _ => {}
        }

        None
    }
}

struct CandidateApp {
    stdout: Stdout,
    commands: Receiver<Command>,
    position: Position,
    candidate_list: Vec<(String, String)>,
    /// Closing, so further input must not report a second pick.
    finished: bool,
}

impl CandidateApp {
    /// Report the chosen candidate by absolute index. An index rather than the
    /// text keeps the reply unambiguous; kime resolves it against the same
    /// dictionary slice it sent us.
    fn select(&mut self, index: usize, ctx: &egui::Context) {
        if self.finished {
            return;
        }
        let _ = writeln!(self.stdout, "{index}");
        let _ = self.stdout.flush();
        self.close(ctx);
    }

    fn close(&mut self, ctx: &egui::Context) {
        self.finished = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for CandidateApp {
    /// Takes the keys before egui sees them, which would otherwise use Tab,
    /// Enter and the arrows for its own widget focus.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        let mut keys = Vec::new();
        raw_input.events.retain(|event| match event {
            egui::Event::Key { key, pressed, .. } => {
                if *pressed {
                    keys.push(*key);
                }
                false
            }
            _ => true,
        });

        for key in keys {
            match self.position.press(key) {
                Some(Outcome::Select(index)) => return self.select(index, ctx),
                Some(Outcome::Close) => return self.close(ctx),
                None => {}
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(command) = self.commands.try_recv() {
            match command {
                Command::Page(page) => self.position.set_page(page),
                Command::Highlight(index) => self.position.set_highlight(index),
                Command::Quit => {
                    self.close(ctx);
                    return;
                }
            }
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let from = self.position.page * PAGE_SIZE;
            let to = (from + PAGE_SIZE).min(self.candidate_list.len());

            let mut clicked = None;

            for (offset, (key, value)) in self.candidate_list[from..to].iter().enumerate() {
                let index = from + offset;
                // The digit that picks this row, matching kime's key handling:
                // 1-9 then 0 for the tenth.
                let hotkey = (offset + 1) % PAGE_SIZE;

                let selected = index == self.position.highlight;
                let label = format!("{hotkey}.  {key}    {value}");

                if ui
                    .add_sized(
                        [ui.available_width(), 0.0],
                        egui::Button::selectable(selected, label),
                    )
                    .clicked()
                {
                    clicked = Some(index);
                }
            }

            if let Some(index) = clicked {
                self.select(index, ctx);
            }
        });

        egui::TopBottomPanel::bottom("candidate-footer").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for page in 0..=self.position.last_page() {
                    let label = if page == self.position.page {
                        egui::RichText::new(format!("[{}]", page + 1)).color(egui::Color32::YELLOW)
                    } else {
                        egui::RichText::new(format!("{}", page + 1))
                    };

                    if ui.button(label).clicked() {
                        self.position.set_page(page);
                    }
                }
            });
        });
    }
}

/// Read the candidate list, terminated by an `end` line.
///
/// The list used to be terminated by EOF, which meant stdin could not stay open
/// for later commands.
fn read_candidate_list(stdin: &mut impl BufRead) -> io::Result<Vec<(String, String)>> {
    let mut candidate_list = Vec::new();
    let mut buf = String::with_capacity(4096);

    loop {
        buf.clear();

        if stdin.read_line(&mut buf)? == 0 {
            break;
        }

        let line = buf.trim_end_matches(['\n', '\r']);

        if line == "end" {
            break;
        }

        match line.split('\t').collect::<Vec<_>>()[..] {
            ["c", key, value] => candidate_list.push((key.to_string(), value.to_string())),
            _ => eprintln!("kime-candidate-window: ignoring malformed line {line:?}"),
        }
    }

    Ok(candidate_list)
}

/// Forward commands from the input method into the UI thread.
fn spawn_command_reader(ctx: egui::Context) -> Receiver<Command> {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let stdin = io::stdin();
        let mut lines = stdin.lock().lines();

        while let Some(Ok(line)) = lines.next() {
            let command = match line.trim().split_once(' ') {
                Some(("page", arg)) => arg.parse().ok().map(Command::Page),
                Some(("hl", arg)) => arg.parse().ok().map(Command::Highlight),
                _ if line.trim() == "quit" => Some(Command::Quit),
                _ => None,
            };

            let Some(command) = command else {
                eprintln!("kime-candidate-window: ignoring unknown command {line:?}");
                continue;
            };

            let quit = matches!(command, Command::Quit);

            if tx.send(command).is_err() {
                break;
            }

            ctx.request_repaint();

            if quit {
                return;
            }
        }

        // stdin closed: the input method is gone, so this window is orphaned.
        let _ = tx.send(Command::Quit);
        ctx.request_repaint();
    });

    rx
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();

    let candidate_list = {
        let stdin = io::stdin();
        let mut stdin = stdin.lock();
        read_candidate_list(&mut stdin)?
    };

    if candidate_list.is_empty() {
        eprintln!("kime-candidate-window: empty candidate list");
        return Ok(());
    }

    eframe::run_native(
        "kime-candidate",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([400.0, 400.0])
                .with_decorations(false)
                .with_window_level(egui::WindowLevel::AlwaysOnTop),
            ..Default::default()
        },
        Box::new(move |cc| {
            let config = kime_engine_core::load_engine_config_from_config_dir().unwrap_or_default();
            let (font_bytes, _index) = config.candidate_font;
            let mut font_data = BTreeMap::<_, Arc<egui::FontData>>::new();
            let mut families = BTreeMap::new();

            font_data.insert(
                "Font".to_string(),
                Arc::new(egui::FontData::from_owned(font_bytes.to_vec())),
            );

            families.insert(egui::FontFamily::Proportional, vec!["Font".to_string()]);
            families.insert(egui::FontFamily::Monospace, vec!["Font".to_string()]);

            cc.egui_ctx.set_fonts(egui::FontDefinitions {
                font_data,
                families,
            });

            let commands = spawn_command_reader(cc.egui_ctx.clone());

            Ok(Box::new(CandidateApp {
                stdout,
                commands,
                position: Position::new(candidate_list.len()),
                candidate_list,
                finished: false,
            }))
        }),
    )
    .map_err(|e| io::Error::other(e.to_string()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Key;

    #[test]
    fn digits_pick_on_the_current_page() {
        let mut position = Position::new(23);
        assert_eq!(position.press(Key::Num1), Some(Outcome::Select(0)));
        assert_eq!(position.press(Key::Num0), Some(Outcome::Select(9)));

        position.set_page(2);
        assert_eq!(position.press(Key::Num3), Some(Outcome::Select(22)));
        assert_eq!(position.press(Key::Num4), None);
    }

    #[test]
    fn enter_picks_the_highlight() {
        let mut position = Position::new(23);
        assert_eq!(position.press(Key::ArrowDown), None);
        assert_eq!(position.press(Key::Enter), Some(Outcome::Select(1)));
        assert_eq!(position.press(Key::PageDown), None);
        assert_eq!(position.press(Key::Tab), Some(Outcome::Select(10)));
    }

    #[test]
    fn navigation_clamps_at_both_ends() {
        let mut position = Position::new(23);
        position.press(Key::ArrowUp);
        position.press(Key::ArrowLeft);
        assert_eq!((position.page, position.highlight), (0, 0));

        position.press(Key::End);
        position.press(Key::ArrowDown);
        position.press(Key::ArrowRight);
        assert_eq!((position.page, position.highlight), (2, 22));
    }

    #[test]
    fn escape_closes_without_a_pick() {
        assert_eq!(Position::new(1).press(Key::Escape), Some(Outcome::Close));
        assert_eq!(Position::new(1).press(Key::A), None);
    }
}
