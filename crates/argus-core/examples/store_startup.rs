//! Checks from inside the Store package that what the app changes reaches the
//! real system: `store_startup.exe <Run value to turn off> <Run value to
//! delete> <Startup folder file to delete> <report>`.
//! The caller looks from outside (`.github/workflows/dokon.yml`).
#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [off, gone, file, report] = args.as_slice() else {
        std::process::exit(87);
    };
    let lines = [
        format!("packaged={}", argus_core::store::packaged()),
        format!(
            "disable={:?}",
            argus_core::startup::set_enabled(&format!("hkcuRun|{off}"), false)
        ),
        format!(
            "delete={:?}",
            argus_core::startup::delete(&format!("hkcuRun|{gone}"))
        ),
        format!(
            "file={:?}",
            argus_core::startup::delete(&format!("userFolder|{file}"))
        ),
    ];
    std::fs::write(report, lines.join("\n")).expect("report");
}

#[cfg(not(windows))]
fn main() {}
