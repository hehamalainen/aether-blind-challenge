use vstd::prelude::*;

verus! {
    pub open spec fn admissible(a: u8, b: u8, c: u8, answer: u8) -> bool {
        let high = if a >= b {
            if a >= c { a } else { c }
        } else {
            if b >= c { b } else { c }
        };
        (answer == 0 && (high == a || (a < 255 && high == a + 1) || (a < 254 && high == a + 2))) ||
        (answer == 1 && !(high == a || (a < 255 && high == a + 1) || (a < 254 && high == a + 2)) &&
            (high == b || (b < 255 && high == b + 1) || (b < 254 && high == b + 2))) ||
        (answer == 2 && !(high == a || (a < 255 && high == a + 1) || (a < 254 && high == a + 2)) &&
            !(high == b || (b < 255 && high == b + 1) || (b < 254 && high == b + 2)) &&
            (high == c || (c < 255 && high == c + 1) || (c < 254 && high == c + 2)))
    }

    pub proof fn challenge_examples() {
        assert(admissible(0, 0, 0, 0));
        assert(!admissible(0, 0, 0, 1));
        assert(admissible(10, 12, 8, 0));
        assert(admissible(0, 3, 1, 1));
        assert(!admissible(0, 3, 1, 0));
        assert(admissible(252, 255, 253, 1));
        assert(!admissible(252, 255, 253, 2));
        assert(admissible(255, 0, 254, 0));
        assert(admissible(255, 254, 253, 0));
        assert(admissible(253, 255, 0, 0));
        assert(admissible(254, 255, 0, 0));
        assert(!admissible(254, 255, 0, 1));
    }
}
