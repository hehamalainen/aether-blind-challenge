use vstd::prelude::*;

verus! {
    pub open spec fn expected(a: u8, b: u8, c: u8) -> u8 {
        let highest = if a >= b {
            if a >= c { a } else { c }
        } else {
            if b >= c { b } else { c }
        };
        if (a as int) + 2 >= highest as int {
            0
        } else if (b as int) + 2 >= highest as int {
            1
        } else {
            2
        }
    }

    pub proof fn spec_examples() {
        assert(expected(10, 8, 7) == 0);
        assert(expected(5, 6, 8) == 1);
        assert(expected(0, 3, 5) == 1);
        assert(expected(4, 4, 9) == 2);
        assert(expected(0, 0, 0) == 0);
    }
}

verus! {
    pub fn decide(a: u8, b: u8, c: u8) -> (result: u8)
        ensures result == expected(a, b, c)
    {
        let highest = if a >= b {
            if a >= c { a } else { c }
        } else {
            if b >= c { b } else { c }
        };
        if (a as u16) + 2 >= highest as u16 {
            0
        } else if (b as u16) + 2 >= highest as u16 {
            1
        } else {
            2
        }
    }
}
