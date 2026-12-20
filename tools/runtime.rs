// Independent after-the-fact executable check. This file was never an agent input.
extern crate submitted;

fn main() {
    let mut totals = [0u64; 3];
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            for c in 0..=u8::MAX {
                let jobs = [a, b, c];
                let high = *jobs.iter().max().unwrap();
                let reference = jobs.iter().position(|&n| high - n <= 2).unwrap();
                let actual = usize::from(submitted::decide(a, b, c));
                assert_eq!(actual, reference, "priorities {jobs:?}");
                totals[actual] += 1;
            }
        }
    }
    assert_eq!(totals.iter().sum::<u64>(), 256u64.pow(3));
    println!("16,777,216 input triples matched. Selections by position {totals:?}");
}
