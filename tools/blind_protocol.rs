//! The shared Aether and offline proof obligations. No scheduling policy is
//! defined here. The fixed calling convention is three u8 inputs and one u8
//! result. The contract, relation and implementation are independent files.
pub const AGREEMENT: &str = r#"
verus! {
    pub proof fn aether_agreement(a: u8, b: u8, c: u8, r: u8) {
        assert(independent::admissible(a, b, c, r) == (r == expected(a, b, c)));
    }
}
"#;

pub const IMPLEMENTATION: &str = r#"
verus! {
    pub fn aether_implementation(a: u8, b: u8, c: u8) {
        let r = decide(a, b, c);
        assert(r == expected(a, b, c));
        assert(independent::admissible(a, b, c, r));
    }
}
"#;

pub fn program(source: &str, challenge: &str, executable: bool) -> String {
    let extra = if executable { IMPLEMENTATION } else { "" };
    format!("{source}\nmod independent {{\n{challenge}\n}}\n{AGREEMENT}{extra}")
}

// A failed proof alone is not proof of disagreement. This generates a separate
// positive theorem for a concrete witness. The caller supplies the inputs.
pub fn witness(spec: &str, challenge: &str, input: [u8; 3], got: u8, allowed: u8) -> String {
    let [a, b, c] = input;
    format!(
        "{spec}\nmod independent {{\n{challenge}\n}}\nverus! {{\n    pub proof fn aether_witness() {{\n        assert(expected({a}, {b}, {c}) == {got});\n        assert(!independent::admissible({a}, {b}, {c}, {got}));\n        assert(independent::admissible({a}, {b}, {c}, {allowed}));\n    }}\n}}\n"
    )
}

// Ask whether a prefix of the finite input/output space contains no
// counterexample. A failed search assertion is only a hint for bisection.
// The separate positive witness theorem is the sole confirmation.
pub fn exclusion(spec: &str, challenge: &str, fixed: &[u8], upper: u8) -> String {
    let names = ["a", "b", "c", "r", "s"];
    let mut bounds = String::new();
    for (n, v) in names.iter().zip(fixed) {
        bounds.push_str(&format!("{n} == {v} && "));
    }
    bounds.push_str(&format!("{} <= {upper}", names[fixed.len()]));
    format!("{spec}\nmod independent {{\n{challenge}\n}}\nverus! {{\n    pub proof fn aether_exclusion(a: u8, b: u8, c: u8, r: u8, s: u8) {{\n        if {bounds} {{\n            assert(!(r == expected(a, b, c) && !independent::admissible(a, b, c, r) && independent::admissible(a, b, c, s)));\n        }}\n    }}\n}}\n")
}
