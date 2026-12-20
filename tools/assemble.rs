// Build the same proof clients as the live Aether gate, without a database.
mod blind_protocol;
use std::{env, fs, path::Path};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let dir = Path::new(&args[0]);
    let read = |file: &str| fs::read_to_string(dir.join(file)).expect("read source");
    let challenge = read("challenge.rs");
    let have_spec = read("contract.rs");
    let flawed = read("flawed.rs");
    let num = |i: usize| args[i].parse::<u8>().expect("expected u8");
    if args[1] == "exclude" {
        let coords: Vec<_> = (3..args.len()).map(num).collect();
        let program = blind_protocol::exclusion(&flawed, &challenge, &coords, num(2));
        fs::write("exclude.rs", program).unwrap();
        return;
    }
    if args[1] == "witness" {
        let text = blind_protocol::witness(
            &flawed,
            &challenge,
            [num(2), num(3), num(4)],
            num(5),
            num(6),
        );
        fs::write("diagnosis.rs", text).unwrap();
        return;
    }
    let render = |source: &str, exec| blind_protocol::program(source, &challenge, exec);
    fs::write("agreement.rs", render(&have_spec, false)).unwrap();
    fs::write("disagreement.rs", render(&flawed, false)).unwrap();
    fs::write(
        "witness.rs",
        blind_protocol::witness(
            &flawed,
            &challenge,
            [num(1), num(2), num(3)],
            num(4),
            num(5),
        ),
    )
    .unwrap();
    for (input, output) in [
        ("candidate.rs", "joint.rs"),
        ("incorrect.rs", "wrong_joint.rs"),
    ] {
        let source = read(input);
        assert!(source.starts_with(&have_spec), "immutable contract changed");
        fs::write(output, render(&source, true)).unwrap();
    }
}
