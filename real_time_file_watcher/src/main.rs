use notify::{RecommendedWatcher, RecursiveMode, Watcher, EventKind};
use std::sync::mpsc::channel;
use std::time::Duration;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file-or-directory-to-watch>", args[0]);
        return;
    }

    let path = &args[1];

    println!("👁️ Watching for changes in: {}", path);

    let (tx, rx) = channel();

    let mut watcher: RecommendedWatcher = Watcher::new(tx, Duration::from_secs(1)).unwrap();
    watcher.watch(path, RecursiveMode::Recursive).unwarp();

    loop {
        match rx.recv() {
            Ok(event) => match event {
                Ok(e) => {
                    if let EventKind::Modify(_) = e.kind {
                        println!("📝 File modified: {:?}", e.paths);
                    } else {
                        println!("📦 Event: {:?}", e);
                    }
                }
                Err(e) => eprintln!("❌ Watch error: {:?}", e);
            },
            Err(_) => break,
        }
    }
}