// Independent runs of the subset-rebuild search on QOBLIB problem 03 (minimum Birkhoff decomposition).
//
//   subset_rebuild <instances_dir> <jobs.txt> <out_dir> <seconds_per_run> <threads>
//
// Each line of jobs.txt:  <instance_id> <instance_file> <arm> <seed> <start>
//   arm   : scratch | warm   (a label, used in the output file names)
//   start : "scratch", or the path of a solution file to start from
//
// Every run uses one thread, its own random stream and its own operator statistics; nothing is shared between runs.
// A run whose result file already exists is skipped, so an interrupted batch can be resumed.

mod kuyruk;
mod temel;
mod yapici;

use kuyruk::{Istatistik, Kuyruk, DENGE, GURULTU, KURALLAR};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use temel::*;
use yapici::{Kural, Yapici};

/// Seconds of constructive restarts at the beginning of a from-scratch run (part of the run's time budget).
const RESTART_SECONDS: f64 = 15.0;
/// A perturbation is made after this many seconds without a new best.
const KICK_SECONDS: f64 = 8.0;
/// Probability of accepting a rebuilt subset of equal length.
const PLATEAU: f64 = 0.4;

struct Job {
    id: String,
    file: String,
    arm: String,
    seed: u64,
    start: String,
}

#[cfg(windows)]
mod os {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetPriorityClass(h: isize, c: u32) -> i32;
        fn GetCurrentThread() -> isize;
        fn GetThreadTimes(h: isize, c: *mut u64, e: *mut u64, k: *mut u64, u: *mut u64) -> i32;
    }
    pub fn low_priority() {
        unsafe {
            SetPriorityClass(GetCurrentProcess(), 0x4000); // BELOW_NORMAL_PRIORITY_CLASS
        }
    }
    /// CPU seconds of the calling thread.
    pub fn cpu() -> f64 {
        let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
        unsafe {
            GetThreadTimes(GetCurrentThread(), &mut c, &mut e, &mut k, &mut u);
        }
        (k + u) as f64 * 1e-7
    }
}
#[cfg(not(windows))]
mod os {
    pub fn low_priority() {}
    pub fn cpu() -> f64 {
        f64::NAN
    }
}

fn fnv(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

fn run(job: &Job, s: &Soru, yap: &mut Yapici, seconds: f64, out: &Path) -> String {
    let t0 = Instant::now();
    let cpu0 = os::cpu();
    let mut rng = Rng::new(fnv(&format!("{}/{}/{}", job.id, job.arm, job.seed)));
    let mut series: Vec<(f64, usize)> = Vec::new();
    let first: Cozum = if job.start == "scratch" {
        let mut best: Option<Cozum> = None;
        let mut count = 0usize;
        while count < 2 || t0.elapsed().as_secs_f64() < RESTART_SECONDS.min(seconds) {
            let (z, c) = KURALLAR[count % 5];
            let (denge, denge_tur) = DENGE[rng.below(DENGE.len())];
            let k = Kural { z, c, us: 0.0, oran_say: 1, oran_adim: 0.0, gurultu: GURULTU[(count / 5) % 3], eps: 0.0, denge, denge_tur, es: 0.0 };
            let bound = best.as_ref().map_or(usize::MAX, |e| e.k());
            if let Some(x) = yap.kur(&s.d, &k, &mut rng, bound) {
                if x.k() < bound {
                    series.push((t0.elapsed().as_secs_f64(), x.k()));
                    best = Some(x);
                }
            }
            count += 1;
        }
        best.unwrap()
    } else {
        let c = cozum_oku(&PathBuf::from(&job.start));
        series.push((0.0, c.k()));
        c
    };
    first.denetle(s).expect("invalid starting solution");
    let start_k = series[0].1;
    let mut ist = Istatistik::new();
    let mut ky = Kuyruk::new(first);
    ky.sarsinti_sn = KICK_SECONDS;
    while t0.elapsed().as_secs_f64() < seconds {
        if ky.adim(yap, &mut ist, &mut rng, PLATEAU) {
            series.push((t0.elapsed().as_secs_f64(), ky.en_iyi.k()));
        }
    }
    let wall = t0.elapsed().as_secs_f64();
    let cpu = os::cpu() - cpu0;
    ky.en_iyi.denetle(s).expect("invalid final solution");
    let k = ky.en_iyi.k();
    let tts = series.iter().find(|x| x.1 == k).unwrap().0;
    let name = format!("{}_{}_s{}", job.id, job.arm, job.seed);
    let ser: Vec<String> = series.iter().map(|(t, k)| format!("[{t:.3},{k}]")).collect();
    let rec = format!(
        "{{\"id\":\"{}\",\"arm\":\"{}\",\"seed\":{},\"start_k\":{start_k},\"k\":{k},\"wall_s\":{wall:.3},\"cpu_s\":{cpu:.3},\"tts_s\":{tts:.3},\"rebuilds\":{},\"kicks\":{},\"series\":[{}]}}",
        job.id, job.arm, job.seed, ist.deneme, ky.sarsinti_say, ser.join(",")
    );
    let write = |file: PathBuf, text: &str| {
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, text).unwrap();
        std::fs::rename(&tmp, &file).unwrap();
    };
    write(out.join(format!("{name}_solution.json")), &ky.en_iyi.json(s));
    write(out.join(format!("{name}_run.json")), &rec);
    rec
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() != 5 {
        eprintln!("usage: subset_rebuild <instances_dir> <jobs.txt> <out_dir> <seconds_per_run> <threads>");
        std::process::exit(2);
    }
    os::low_priority();
    let (dir, out) = (PathBuf::from(&a[0]), PathBuf::from(&a[2]));
    let seconds: f64 = a[3].parse().unwrap();
    let threads: usize = a[4].parse().unwrap();
    std::fs::create_dir_all(&out).unwrap();
    let jobs: Vec<Job> = std::fs::read_to_string(&a[1])
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<&str> = l.splitn(5, ' ').collect();
            Job { id: v[0].into(), file: v[1].into(), arm: v[2].into(), seed: v[3].parse().unwrap(), start: v[4].trim().into() }
        })
        .filter(|j| !out.join(format!("{}_{}_s{}_run.json", j.id, j.arm, j.seed)).exists())
        .collect();
    let t = Instant::now();
    let mut instances: HashMap<String, Arc<Soru>> = HashMap::new();
    let mut files: Vec<&String> = jobs.iter().map(|j| &j.file).collect();
    files.sort();
    files.dedup();
    for f in files {
        for s in sorular_oku(&dir.join(f)) {
            instances.insert(s.id.clone(), Arc::new(s));
        }
    }
    println!("{} runs, {threads} threads, {seconds} s each; instance files read in {:.1} s", jobs.len(), t.elapsed().as_secs_f64());
    let shared = Arc::new((jobs, instances, AtomicUsize::new(0), Mutex::new(())));
    let workers: Vec<_> = (0..threads)
        .map(|_| {
            let (sh, out) = (shared.clone(), out.clone());
            std::thread::Builder::new()
                .stack_size(8 << 20)
                .spawn(move || loop {
                    let i = sh.2.fetch_add(1, Ordering::SeqCst);
                    let Some(job) = sh.0.get(i) else { break };
                    let s = &sh.1[&job.id];
                    let rec = run(job, s, &mut Yapici::new(s.n), seconds, &out);
                    let _g = sh.3.lock().unwrap();
                    println!("{rec}");
                    std::io::stdout().flush().unwrap();
                })
                .unwrap()
        })
        .collect();
    for w in workers {
        w.join().unwrap();
    }
}
