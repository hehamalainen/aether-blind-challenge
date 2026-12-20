use vstd::prelude::*;

verus! {
    pub open spec fn expected(a: u8, b: u8, c: u8) -> u8 {
        let highest = if a >= b {
            if a >= c { a } else { c }
        } else {
            if b >= c { b } else { c }
        };
        if highest <= 2 || a >= highest - 2 {
            0
        } else if b >= highest - 2 {
            1
        } else {
            2
        }
    }

    pub proof fn spec_examples() {
        assert(expected(200, 100, 100) == 0);
        assert(expected(0, 200, 199) == 1);
        assert(expected(10, 20, 30) == 2);
        assert(expected(0, 0, 1) == 0);
        assert(expected(10, 12, 20) == 2);
    }
}
