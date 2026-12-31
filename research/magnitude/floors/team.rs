//! Threads that start each step together, and the time of each step.
use std::sync::Barrier;
use std::time::Instant;

/// Seconds of each step, for each timed round: `seconds[step][round]`.
///
/// Each thread builds its own state, so the memory it reads is first written by
/// itself. A round runs every step once, in order: what drifts during a run
/// (heat, clock frequency, another program) weighs on all steps alike. A step
/// starts when all threads are ready and ends when the last one is done. The
/// round before the timed ones is not counted.
pub(super) fn timed<S>(
    threads: usize,
    rounds: usize,
    steps: usize,
    make: impl Fn(usize) -> S + Sync,
    work: impl Fn(&mut S, usize) + Sync,
) -> Vec<Vec<f64>> {
    let start = Barrier::new(threads + 1);
    let done = Barrier::new(threads + 1);
    let mut seconds = vec![Vec::with_capacity(rounds); steps];
    std::thread::scope(|scope| {
        for thread in 0..threads {
            let (start, done, make, work) = (&start, &done, &make, &work);
            scope.spawn(move || {
                let mut state = make(thread);
                for _ in 0..=rounds {
                    for step in 0..steps {
                        start.wait();
                        work(&mut state, step);
                        done.wait();
                    }
                }
            });
        }
        for round in 0..=rounds {
            for step in seconds.iter_mut() {
                start.wait();
                let clock = Instant::now();
                done.wait();
                if round > 0 {
                    step.push(clock.elapsed().as_secs_f64());
                }
            }
        }
    });
    seconds
}
