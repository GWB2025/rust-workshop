use std::{sync::mpsc, thread};

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut workers = Vec::new();
    for (id, log) in [(1, vec![7, 2]), (2, vec![1, 9])] {
        let sender = tx.clone();
        workers.push(thread::spawn(move || {
            let peak = log.into_iter().max();
            sender.send((id, peak)).expect("receiver closed");
        }));
    }
    drop(tx);
    let mut peaks: Vec<_> = rx.into_iter().collect();
    for worker in workers {
        worker.join().expect("worker panicked");
    }
    peaks.sort_by_key(|pair| pair.0);
    for (id, peak) in peaks {
        println!("bank {id} = {peak:?}");
    }
}
