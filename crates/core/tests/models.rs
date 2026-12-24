//! The speech models: which files are pinned, whether they are all there, and fetching them.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use subtitlein_core::models::{self, Pinned};

#[test]
fn the_pinned_models_are_eleven_files_of_3_5_gb() {
    let all = models::pinned();
    assert_eq!(all.len(), 11);
    assert_eq!(all.iter().map(|p| p.bytes).sum::<u64>(), 3_468_445_897);
}

fn list() -> Vec<Pinned> {
    vec![Pinned { folder: "large-v3".into(), file: "model.bin".into(), bytes: 5 }, Pinned { folder: "aligner".into(), file: "vocab.json".into(), bytes: 3 }]
}

#[test]
fn only_files_with_their_exact_size_count() {
    let d = tempfile::tempdir().unwrap();
    let s = models::status_of(d.path(), &list());
    assert!(!s.ready && s.have == 0 && s.total == 8);
    std::fs::create_dir_all(d.path().join("large-v3")).unwrap();
    std::fs::write(d.path().join("large-v3/model.bin"), b"12345").unwrap();
    std::fs::create_dir_all(d.path().join("aligner")).unwrap();
    std::fs::write(d.path().join("aligner/vocab.json"), b"1234").unwrap();
    let s = models::status_of(d.path(), &list());
    assert!(!s.ready && s.have == 5, "a file of the wrong size is not there");
    std::fs::write(d.path().join("aligner/vocab.json"), b"123").unwrap();
    assert!(models::status_of(d.path(), &list()).ready);
}

/// A server that sends a byte now and then and never finishes.
fn trickle() -> String {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.local_addr().unwrap());
    std::thread::spawn(move || {
        for mut stream in server.incoming().flatten() {
            std::thread::spawn(move || {
                let mut ask = [0u8; 2048];
                let _ = stream.read(&mut ask);
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 3087284237\r\n\r\n");
                while stream.write_all(&[0u8; 64]).is_ok() {
                    std::thread::sleep(Duration::from_millis(100));
                }
            });
        }
    });
    url
}

#[test]
fn cancel_stops_the_download_within_two_seconds() {
    let d = tempfile::tempdir().unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let stop = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        stop.store(true, Ordering::Relaxed);
    });
    let mut heard = vec![];
    let started = Instant::now();
    let result = models::download(d.path(), &trickle(), &cancel, &mut |p| heard.push(p.clone()));
    assert!(result.is_err() && !heard.is_empty());
    let part = d.path().join("large-v3/model.bin.part");
    // Windows won't delete a file a running process still has open.
    while std::fs::remove_file(&part).is_err() && part.exists() {
        assert!(started.elapsed() < Duration::from_secs(5), "the downloader still runs 2 s after cancel");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(started.elapsed() < Duration::from_secs(5), "cancelled at 3 s");
}
