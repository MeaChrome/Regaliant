//! The Benchmark page: the game's benchmark (`dsport --prepare-play bench`, after Monumental
//! 0.2.0's): a fixed route through six levels the game plays by itself, in a window, with the
//! player's settings and without the frame rate limit, measured. Run benchmark makes what it
//! needs first (the new game's save the route starts from: `--prepare-play newgame`, as the
//! shader preparation's first step), then a warm-up run if asked (its shaders made, not
//! counted), then the counted run. Each counted run adds a line to
//! `<user>\benchmark\results.txt` (the game writes it, with its report per segment beside it);
//! the page lists the latest.

use crate::App;
use crate::ui::{self, Builder};
use std::path::PathBuf;
use windows_sys::Win32::Foundation::{HWND, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_OK, PostMessageW, SW_MINIMIZE, SW_RESTORE, SetForegroundWindow, ShowWindow,
    WM_APP,
};

const ID_RUN: i32 = 501;
const ID_WARMUP: i32 = 502;
const ID_OPEN: i32 = 503;
const ID_LIST: i32 = 504;

/// Posted when a benchmark step's game exits (WPARAM: its exit code).
pub const WM_BENCH_EXIT: u32 = WM_APP + 9;

/// The game's exit status when the benchmark found no new game's save (`prepplay::EXIT_NO_NEWGAME`).
const NO_NEWGAME: i32 = 18;
/// Lines of results.txt listed at most.
const LISTED: usize = 50;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    /// The new game played for the save the route starts from.
    NewGame,
    /// A run not counted.
    Warmup,
    /// The counted run.
    Run,
}

#[derive(Default)]
pub struct Page {
    run: usize,
    warmup: usize,
    list: usize,
    note: usize,
    /// The steps left, the running one first.
    steps: Vec<Step>,
    /// The new game was played once in this benchmark (not again when the route still finds none).
    newgame_played: bool,
    /// results.txt's lines when the counted run began.
    lines_before: usize,
}

fn h(v: usize) -> HWND {
    v as HWND
}

fn results_file(app: &App) -> PathBuf {
    app.paths.user.join("benchmark").join("results.txt")
}

/// The new game's save the route starts from (the self-play's own folders, `prepplay::setup`).
fn newgame_save(app: &App) -> PathBuf {
    app.paths
        .cache
        .join("prepare")
        .join("user")
        .join("saves-newgame")
}

fn has_character(dir: &std::path::Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|rd| {
        rd.flatten().any(|e| {
            e.file_name().to_string_lossy().contains("PlayerProfile")
                || (e.path().is_dir() && has_character(&e.path()))
        })
    })
}

pub fn build(app: &mut App) {
    let b: Builder = app.builder();
    unsafe {
        let r = (16, 52, 748, 60);
        app.put(
            4,
            b.label(
                "The game plays a fixed route through six levels by itself, in a window with your settings and without the frame rate limit, and measures it. A run takes about 7 minutes. Leave the mouse and keyboard alone meanwhile.",
                r,
                -1,
            ),
            r,
        );
        let r = (16, 116, 748, 22);
        app.benchmark.warmup = app.put(
            4,
            b.check(
                "Warm-up run first (not counted: it also makes the shaders the route needs)",
                r,
                ID_WARMUP,
            ),
            r,
        ) as usize;
        ui::set_check(h(app.benchmark.warmup), true);
        let r = (16, 146, 160, 30);
        app.benchmark.run = app.put(4, b.button("Run benchmark", r, ID_RUN), r) as usize;
        let r = (184, 146, 140, 30);
        app.put(4, b.button("Open folder", r, ID_OPEN), r);
        let r = (336, 152, 428, 22);
        app.benchmark.note = app.put(4, b.label("", r, -1), r) as usize;
        let r = (16, 190, 748, 20);
        app.put(
            4,
            b.label("Latest runs (user\\benchmark\\results.txt):", r, -1),
            r,
        );
        let r = (16, 212, 748, 296);
        let cols = [("Date", 100), ("Version", 105), ("GPU", 85), ("AA", 120), ("Render", 135), ("FPS", 42), ("1% low", 48), ("0.1% low", 55), ("Worst", 55)];
        app.benchmark.list = app.put(4, ui::list_view(&b, r, ID_LIST, &cols), r) as usize;
    }
    refresh(app);
}

/// The list from results.txt, newest first.
pub fn refresh(app: &App) {
    let l = h(app.benchmark.list);
    unsafe { ui::lv_clear(l) };
    let text = std::fs::read_to_string(results_file(app)).unwrap_or_default();
    for line in text
        .lines()
        .rev()
        .filter(|l| !l.trim().is_empty())
        .take(LISTED)
    {
        let f: Vec<&str> = line.split(" | ").map(str::trim).collect();
        let at = |i: usize| f.get(i).copied().unwrap_or("").to_string();
        let strip = |s: String, p: &str| s.strip_prefix(p).map(str::to_string).unwrap_or(s);
        // (Lines before 2026-12-13 had no anti-aliasing and render size: 8 fields, not 10.)
        let (aa, render, k) = if f.len() >= 10 { (at(3), at(4).replace(" -> ", "\u{2192}"), 5) } else { ("-".to_string(), "-".to_string(), 3) };
        let gpu = ["NVIDIA GeForce ", "AMD Radeon ", "Intel(R) Arc(TM) ", "Intel Arc "].iter().fold(at(2), |g, p| strip(g, *p));
        let cells = [
            at(0),
            strip(at(1), "Regaliant "),
            gpu,
            aa,
            render,
            at(k).trim_end_matches(" fps").to_string(),
            strip(at(k + 1), "1% low "),
            strip(at(k + 2), "0.1% low "),
            strip(at(k + 3), "worst "),
        ];
        unsafe { ui::lv_add(l, &cells) };
    }
}

pub fn command(app: &mut App, id: i32) {
    match id {
        ID_RUN => start(app),
        ID_OPEN => {
            let dir = app.paths.user.join("benchmark");
            let _ = std::fs::create_dir_all(&dir);
            ui::open_path(&dir);
        }
        _ => {}
    }
}

fn note(app: &App, s: &str) {
    unsafe { ui::set_text(h(app.benchmark.note), s) };
}

pub fn running(app: &App) -> bool {
    !app.benchmark.steps.is_empty()
}

fn start(app: &mut App) {
    if running(app) {
        return;
    }
    let busy = if !app.game.ok {
        Some("Choose a working game folder on the Game page first.")
    } else if app.running.is_some() {
        Some("Close the game first.")
    } else if crate::shaders::running(app) {
        Some("The shaders are being prepared. Run the benchmark when that is done.")
    } else if crate::game::compressing(app) {
        Some("The game folder is being compressed. Run the benchmark when that is done.")
    } else if crate::cachemove::moving(app) {
        Some("Prepared shaders and logs are being moved. Run the benchmark when that is done.")
    } else if crate::update::downloading(app) {
        Some("An update is being downloaded. Run the benchmark when it is done.")
    } else {
        None
    };
    if let Some(t) = busy {
        note(app, t);
        return;
    }
    let mut steps = Vec::new();
    if !has_character(&newgame_save(app)) {
        steps.push(Step::NewGame);
    }
    if unsafe { ui::checked(h(app.benchmark.warmup)) } {
        steps.push(Step::Warmup);
    }
    steps.push(Step::Run);
    app.benchmark.steps = steps;
    app.benchmark.newgame_played = false;
    crate::shaders::wait_check();
    crate::shaders::settle_probe(app);
    launch(app);
}

/// Starts the step at the front.
fn launch(app: &mut App) {
    let Some(&step) = app.benchmark.steps.first() else {
        return;
    };
    let exe = dsconfig::paths::game_exe_in(&app.paths.exe_dir);
    let mut cmd = std::process::Command::new(&exe);
    cmd.current_dir(&app.paths.exe_dir);
    match step {
        Step::NewGame => {
            cmd.arg("--prepare-play").arg("newgame");
            // (Main's renderer: the new game is played without a window, and the native
            // renderer cannot run without one. The save it leaves is the same.)
            cmd.env("DS_RENDERER", "main");
            note(
                app,
                "Playing a new game for the save the route starts from (a few minutes, no window)...",
            );
        }
        Step::Warmup | Step::Run => {
            cmd.arg("--prepare-play").arg("bench");
            // (No frame rate limit: the benchmark measures what the PC can do.)
            cmd.env("DS_UNCAPPED", "1").env("DS_FRAME_CAP", "0");
            if step == Step::Warmup {
                cmd.env("DS_BENCH_WARMUP", "1");
                note(app, "Warm-up run (not counted)...");
            } else {
                app.benchmark.lines_before = line_count(app);
                note(app, "Benchmark run...");
            }
        }
    }
    match cmd.spawn() {
        Ok(mut child) => {
            app.running = Some(child.id());
            app.update_play();
            unsafe { ui::enable(h(app.benchmark.run), false) };
            let hwnd = app.hwnd as usize;
            std::thread::spawn(move || {
                let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
                unsafe { PostMessageW(hwnd as HWND, WM_BENCH_EXIT, code as u32 as WPARAM, 0) };
            });
            app.set_status("The benchmark runs.");
            if step != Step::NewGame {
                unsafe { ShowWindow(app.hwnd, SW_MINIMIZE) };
            }
        }
        Err(e) => {
            app.benchmark.steps.clear();
            unsafe {
                ui::message(
                    app.hwnd,
                    &format!("Could not start {}: {e}", exe.display()),
                    crate::TITLE,
                    MB_ICONERROR | MB_OK,
                )
            };
            finish(app, "");
        }
    }
}

fn line_count(app: &App) -> usize {
    std::fs::read_to_string(results_file(app))
        .map(|t| t.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0)
}

/// A step's game exited.
pub fn exited(app: &mut App, code: i32) {
    app.running = None;
    let Some(step) = app.benchmark.steps.first().copied() else {
        app.update_play();
        return;
    };
    // (The route found no new game's save: the new game first, once.)
    if code == NO_NEWGAME && step != Step::NewGame && !app.benchmark.newgame_played {
        app.benchmark.steps.insert(0, Step::NewGame);
        launch(app);
        return;
    }
    if code != 0 {
        let what = match step {
            Step::NewGame => "The new game for the benchmark's save",
            Step::Warmup => "The warm-up run",
            Step::Run => "The benchmark run",
        };
        app.benchmark.steps.clear();
        finish(
            app,
            &format!("{what} ended early (code {code}). Open logs shows its log."),
        );
        return;
    }
    if step == Step::NewGame {
        app.benchmark.newgame_played = true;
    }
    app.benchmark.steps.remove(0);
    if !app.benchmark.steps.is_empty() {
        launch(app);
        return;
    }
    let msg = if line_count(app) > app.benchmark.lines_before {
        "Done: the new run is at the top of the list."
    } else {
        "The run ended without a result (closed early?)."
    };
    finish(app, msg);
}

fn finish(app: &mut App, msg: &str) {
    note(app, msg);
    app.set_status("");
    refresh(app);
    unsafe { ui::enable(h(app.benchmark.run), true) };
    app.update_play();
    unsafe {
        ShowWindow(app.hwnd, SW_RESTORE);
        SetForegroundWindow(app.hwnd);
        ui::redraw(app.hwnd);
    }
}
