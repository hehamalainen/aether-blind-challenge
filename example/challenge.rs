use vstd::prelude::*;

verus! {
    pub open spec fn admissible(a: u8, b: u8, c: u8, answer: u8) -> bool {
        (answer == 0 && (a as int) + 2 >= b as int && (a as int) + 2 >= c as int)
        || (answer == 1
            && ((a as int) + 2 < b as int || (a as int) + 2 < c as int)
            && (b as int) + 2 >= a as int
            && (b as int) + 2 >= c as int)
        || (answer == 2
            && (a as int) + 2 < c as int
            && (b as int) + 2 < c as int)
    }

    pub proof fn challenge_examples() {
        assert(admissible(10, 12, 12, 0));
        assert(admissible(10, 13, 12, 1));
        assert(admissible(10, 11, 14, 2));
        assert(admissible(0, 2, 255, 2));
        assert(admissible(253, 255, 0, 0));
        assert(admissible(0, 255, 253, 1));
        assert(!admissible(10, 12, 12, 1));
        assert(!admissible(10, 13, 12, 0));
        assert(!admissible(10, 11, 14, 1));
        assert(!admissible(10, 11, 14, 3));
        assert(!admissible(255, 0, 0, 1));
    }
}
