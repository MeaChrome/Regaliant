//! The benchmark (`--prepare-play bench`, run by `prepplay`), after Monumental 0.2.0's
//! (github.com/v-maxson/Monumental, GPL v3): the self-play's route through levels in real time,
//! in a window, with the player's settings; here its measurements. Every flip's time and, every
//! `SAMPLE_MS`, the process's memory and video memory are recorded while it runs; the route's
//! markers (`dsport-bench: ...` lines, at their log times) cut them into segments, and `report`
//! writes the table to `<user>\benchmark\<time>.txt` and `.csv` in Monumental's layout, so that
//! the two compare, and one line for the run to `<user>\benchmark\results.txt` (the launcher's
//! Benchmark page lists them; `DS_BENCH_WARMUP=1`, its warm-up run: none).

use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);
/// Flips' process times, us (`gpu::pacing::note_flip`).
static FLIPS: Mutex<Vec<u64>> = Mutex::new(Vec::new());
static SAMPLES: Mutex<Vec<Sample>> = Mutex::new(Vec::new());
const SAMPLE_MS: u64 = 250;

#[derive(Clone, Copy)]
struct Sample {
    us: u64,
    working_set: u64,
    private: u64,
    vram: u64,
}

/// Records from now on.
pub fn start() {
    if ON.swap(true, Relaxed) {
        return;
    }
    let r = std::thread::Builder::new().name("bench-sampler".into()).spawn(|| {
        crate::log::set_thread_name("bench-sampler");
        while ON.load(Relaxed) {
            let (working_set, private) = memory();
            let vram = crate::native_rt::local_heap_use().or_else(|| crate::gpu::vk::try_ctx().and_then(|c| c.local_heap_use())).map_or(0, |v| v.0);
            SAMPLES.lock().push(Sample { us: crate::hle::kernel::time::process_time_us(), working_set, private, vram });
            std::thread::sleep(std::time::Duration::from_millis(SAMPLE_MS));
        }
    });
    if let Err(e) = r {
        crate::warn!("benchmark: no sampler thread: {e}");
    }
}

/// A flip presented at process time `us` (`gpu::pacing::note_flip`).
#[inline]
pub fn note_flip(us: u64) {
    if ON.load(Relaxed) {
        FLIPS.lock().push(us);
    }
}

/// The process's working set and private bytes.
fn memory() -> (u64, u64) {
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: FFI with a zeroed counters struct of its size.
    let mut c: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    c.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut c).cast::<PROCESS_MEMORY_COUNTERS>(), c.cb) };
    if ok == 0 {
        return (0, 0);
    }
    (c.WorkingSetSize as u64, c.PrivateUsage as u64)
}

/// A log time (ms since the log began) as process time, us.
pub fn log_ms_to_us(ms: f64) -> u64 {
    let offset_ms = crate::hle::kernel::time::process_time_us() as f64 / 1000.0 - crate::log::elapsed_ms();
    ((ms + offset_ms).max(0.0) * 1000.0) as u64
}

struct Frames {
    secs: f64,
    fps: f64,
    low1: f64,
    low01: f64,
    worst_ms: f64,
    over33: usize,
    over50: usize,
}

/// The frames between flips: the frame rate, and the 1% and 0.1% lows as Monumental computes them
/// (the frame rate over the slowest 1% and 0.1% of the frames).
fn frames(flips: &[u64]) -> Option<Frames> {
    if flips.len() < 3 {
        return None;
    }
    let mut iv: Vec<u64> = flips.windows(2).map(|w| w[1].saturating_sub(w[0]).max(1)).collect();
    let total: u64 = iv.iter().sum();
    let over = |us: u64| iv.iter().filter(|&&d| d > us).count();
    let (over33, over50) = (over(33_400), over(50_000));
    iv.sort_unstable_by(|a, b| b.cmp(a));
    let low = |share: f64| {
        let k = ((iv.len() as f64 * share).ceil() as usize).clamp(1, iv.len());
        k as f64 * 1e6 / iv[..k].iter().sum::<u64>() as f64
    };
    Some(Frames { secs: total as f64 / 1e6, fps: iv.len() as f64 * 1e6 / total as f64, low1: low(0.01), low01: low(0.001), worst_ms: iv[0] as f64 / 1000.0, over33, over50 })
}

#[derive(Default)]
pub struct Marks {
    /// (what, seconds).
    pub loads: Vec<(String, f64)>,
    /// (name, from, to: process time, us).
    pub segments: Vec<(String, u64, u64)>,
}

fn gb(b: u64) -> f64 {
    b as f64 / (1u64 << 30) as f64
}

/// The report: `<dir>\<time>.txt` and `.csv` (the path of the text).
pub fn report(marks: &Marks, header: &str, label: &str, dir: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    ON.store(false, Relaxed);
    let flips = std::mem::take(&mut *FLIPS.lock());
    let samples = std::mem::take(&mut *SAMPLES.lock());
    let mut txt = format!("{header}\n\nLoads\n");
    let mut csv = String::from("kind,name,seconds,fps,low1,low01,worst_ms,over33,over50,ram_avg_gb,ram_peak_gb,private_peak_gb,vram_peak_gb,pipelines\n");
    for (name, s) in &marks.loads {
        txt.push_str(&format!("  {name:<32} {s:>7.1} s\n"));
        csv.push_str(&format!("load,{name},{s:.2},,,,,,,,,,,\n"));
    }
    txt.push_str(&format!("\nSegments\n  {:<26} {:>6} {:>6} {:>6} {:>7} {:>8} {:>5} {:>5} {:>13} {:>8} {:>6}\n", "", "secs", "fps", "1%", "0.1%", "worst ms", ">33", ">50", "RAM avg/peak", "private", "VRAM"));
    let mut all: Vec<u64> = Vec::new();
    let mut summary = None;
    for (name, from, to) in &marks.segments {
        let f: Vec<u64> = flips.iter().copied().filter(|t| t >= from && t <= to).collect();
        let s: Vec<&Sample> = samples.iter().filter(|x| x.us >= *from && x.us <= *to).collect();
        let Some(fr) = frames(&f) else {
            txt.push_str(&format!("  {name:<26} (too few frames)\n"));
            continue;
        };
        all.extend(f.windows(2).map(|w| w[1] - w[0]));
        let peak = |g: &dyn Fn(&Sample) -> u64| s.iter().map(|x| g(x)).max().unwrap_or(0);
        let ram_avg = s.iter().map(|x| x.working_set).sum::<u64>() / s.len().max(1) as u64;
        let (ram_peak, private, vram) = (peak(&|x| x.working_set), peak(&|x| x.private), peak(&|x| x.vram));
        txt.push_str(&format!(
            "  {name:<26} {:>6.1} {:>6.1} {:>6.1} {:>7.1} {:>8.1} {:>5} {:>5} {:>6.1}/{:<6.1} {:>8.1} {:>6.1}\n",
            fr.secs,
            fr.fps,
            fr.low1,
            fr.low01,
            fr.worst_ms,
            fr.over33,
            fr.over50,
            gb(ram_avg),
            gb(ram_peak),
            gb(private),
            gb(vram)
        ));
        csv.push_str(&format!("segment,{name},{:.2},{:.2},{:.2},{:.2},{:.2},{},{},{:.3},{:.3},{:.3},{:.3},\n", fr.secs, fr.fps, fr.low1, fr.low01, fr.worst_ms, fr.over33, fr.over50, gb(ram_avg), gb(ram_peak), gb(private), gb(vram)));
    }
    if !all.is_empty() {
        let mut ts = vec![0u64];
        for d in &all {
            ts.push(ts.last().unwrap() + d);
        }
        if let Some(fr) = frames(&ts) {
            txt.push_str(&format!("\nAll segments: {:.1} fps, 1% low {:.1}, 0.1% low {:.1}, worst frame {:.1} ms, {} frames over 33 ms, {} over 50 ms\n", fr.fps, fr.low1, fr.low01, fr.worst_ms, fr.over33, fr.over50));
            summary = Some(format!("{:.1} fps | 1% low {:.1} | 0.1% low {:.1} | worst {:.1} ms", fr.fps, fr.low1, fr.low01, fr.worst_ms));
        }
    }
    if let Some(p) = samples.iter().map(|x| x.private).max() {
        txt.push_str(&format!(
            "Peaks over the run: private memory {:.1} GB, working set {:.1} GB, video memory {:.1} GB\n",
            gb(p),
            gb(samples.iter().map(|x| x.working_set).max().unwrap_or(0)),
            gb(samples.iter().map(|x| x.vram).max().unwrap_or(0))
        ));
    }
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.txt", crate::utc_stamp()));
    std::fs::write(&path, &txt)?;
    std::fs::write(path.with_extension("csv"), csv)?;
    // One line a run: `<local time> | <version> | <GPU> | <anti-aliasing> | <render size> | <fps> |
    // 1% low | 0.1% low | worst | <report>` (the label `prepplay::bench_label` gives the middle).
    if std::env::var("DS_BENCH_WARMUP").ok().as_deref() != Some("1") {
        if let Some(sum) = summary {
            use std::io::Write;
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let line = format!("{} | {label} | {sum} | {name}\n", local_stamp());
            std::fs::OpenOptions::new().create(true).append(true).open(dir.join("results.txt"))?.write_all(line.as_bytes())?;
        }
    }
    crate::info!("benchmark:\n{txt}");
    Ok(path)
}

/// The local time as "YYYY-MM-DD HH:MM" (results.txt's lines).
fn local_stamp() -> String {
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: FFI, a plain out parameter.
    let t = unsafe {
        let mut t = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    format!("{:04}-{:02}-{:02} {:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute)
}
