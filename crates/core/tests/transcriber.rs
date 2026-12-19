use autocaption_core::error::ErrorKind;
use autocaption_core::transcribe::{run, Progress};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Stands in for the sidecar: a tiny Python program that misbehaves on purpose.
fn fake(body: &str) -> Command {
    let mut c = Command::new("python");
    c.args(["-u", "-c", &format!("import json,sys,time\ndef out(**k): print(json.dumps(k), flush=True)\n{body}")]);
    c
}

fn go(body: &str, stall: u64, cancel: &AtomicBool) -> (autocaption_core::error::Result<Vec<autocaption_core::engine::Word>>, Vec<Progress>) {
    let mut seen = Vec::new();
    let result = run(fake(body), Duration::from_secs(stall), cancel, &mut |p| seen.push(p.clone()));
    (result, seen)
}

#[test]
fn progress_and_words_arrive() {
    let (words, seen) = go("out(type='progress',stage='transcribing',fraction=0.5,eta=3)\nout(type='result',words=[{'text':'hi','start':0.1,'end':0.4,'confidence':0.9,'language':'en'}])", 30, &AtomicBool::new(false));
    assert_eq!(words.unwrap()[0].text, "hi");
    assert_eq!((seen[0].stage.as_str(), seen[0].fraction, seen[0].eta), ("transcribing", 0.5, Some(3.0)));
}

#[test]
fn a_reported_error_is_passed_on_in_plain_words() {
    let e = go("out(type='error',message='No memory.',action='Close things.')\nsys.exit(1)", 30, &AtomicBool::new(false)).0.unwrap_err();
    assert_eq!((e.kind, e.message.as_str(), e.action.as_str()), (ErrorKind::Transcription, "No memory.", "Close things."));
}

#[test]
fn a_crash_is_reported_with_a_next_step() {
    let e = go("sys.exit(3)", 30, &AtomicBool::new(false)).0.unwrap_err();
    assert_eq!(e.kind, ErrorKind::Transcription);
    assert!(!e.action.is_empty());
}

#[test]
fn silence_from_a_stuck_process_is_an_error() {
    let started = std::time::Instant::now();
    let e = go("time.sleep(60)", 2, &AtomicBool::new(false)).0.unwrap_err();
    assert_eq!(e.kind, ErrorKind::Transcription);
    assert!(started.elapsed() < Duration::from_secs(20));
}

#[test]
fn cancel_stops_it_promptly() {
    let cancel = AtomicBool::new(false);
    let started = std::time::Instant::now();
    let result = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(800));
            cancel.store(true, Ordering::Relaxed);
        });
        go("time.sleep(60)", 120, &cancel).0
    });
    assert_eq!(result.unwrap_err().kind, ErrorKind::Cancelled);
    assert!(started.elapsed() < Duration::from_secs(10));
}
