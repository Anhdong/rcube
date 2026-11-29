mod app;
mod big;
mod clipboard;
mod cube;
mod scramble;
mod stats;
mod store;
mod typed;
mod ui;

use app::App;
use ratatui::crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::supports_keyboard_enhancement;
use ratatui::DefaultTerminal;
use std::error::Error;
use std::io::{self, stdout};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const HELP: &str = "\
rcube - a vim-style 3x3 speedcubing timer for the terminal

USAGE:
    rcube [OPTIONS]

OPTIONS:
        --tap            Start in tap mode (space = inspect/start/stop).
                         Chosen automatically when the terminal can't report
                         key releases; press t inside rcube to switch
        --typing         Start in typing mode: type the time instead of timing
                         it (1234 = 12.34, 12. = 12.00, .123 = 0.12);
                         press m inside rcube to switch
        --no-inspect     Disable the 15 second inspection
        --data <FILE>    Use a different solves file
    -h, --help           Show this help

KEYS:
    ?                press inside rcube for the full list of key bindings
    space            inspect -> hold (green) -> release to start -> space to stop
    t                switch between hold mode and tap mode
    m                switch between timer mode and typing mode
    q or Ctrl-C      quit

DATA:
    solves are stored as JSON at $XDG_DATA_HOME/rcube/solves.json
    (default ~/.local/share/rcube/solves.json) - copy that file to back up.
";

struct Options {
    tap: bool,
    typing: bool,
    inspect: bool,
    data: Option<PathBuf>,
}

fn parse_args() -> Result<Options, String> {
    let mut o = Options { tap: false, typing: false, inspect: true, data: None };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--tap" => o.tap = true,
            "--typing" => o.typing = true,
            "--no-inspect" => o.inspect = false,
            "--data" => {
                o.data = Some(args.next().ok_or("--data needs a file path")?.into());
            }
            other => return Err(format!("unknown option {other:?} (see --help)")),
        }
    }
    Ok(o)
}

fn main() -> Result<(), Box<dyn Error>> {
    let opts = parse_args()?;
    let path = opts.data.unwrap_or_else(store::Store::default_path);
    let (store, solves) = store::Store::open(path)?;
    let mut app = App::new(store, solves, false, opts.inspect);

    let mut terminal = ratatui::init();

    // Ask the terminal to report key *releases* (kitty keyboard protocol) so
    // "hold space, release to start" works. Not available everywhere. If
    // anything about this fails we simply stay in tap mode (and never bail out
    // with `?` here: the terminal is already in raw mode and must be restored).
    //
    // The protocol is requested even with `--tap`, so that `t` can still switch
    // to hold mode later; `--tap` only chooses the starting mode.
    let enhanced = supports_keyboard_enhancement().unwrap_or(false)
        && execute!(
            stdout(),
            PushKeyboardEnhancementFlags(
                KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                    | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                    | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
            )
        )
        .is_ok();
    if enhanced {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
            prev(info);
        }));
    }
    app.can_hold = enhanced;
    app.hold_mode = enhanced && !opts.tap;
    app.typing = opts.typing;

    let result = run(&mut terminal, &mut app);

    if enhanced {
        let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
    }
    ratatui::restore();
    Ok(result?)
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(app.tick_interval())? {
            // Drain everything that's queued so key handling never lags behind.
            loop {
                let now = Instant::now(); // taken before read(): that's the key's timestamp
                if let Event::Key(key) = event::read()? {
                    app.on_key(key, now);
                }
                if app.should_quit || !event::poll(Duration::ZERO)? {
                    break;
                }
            }
        }
        app.on_tick(Instant::now());
    }
    Ok(())
}
