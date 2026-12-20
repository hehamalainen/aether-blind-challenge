# Why the first attempt stopped

The [fault description](fault.txt) and [suggested correction](witness.json) are the original agent outputs. They contain an error. For inputs 1, 3 and 5, job 0 is four points below the maximum. Position **1** is the correct choice.

The [flawed specification](flawed.rs) was a deliberate control. The faulty explanation was unplanned. The independent reading rejected the proposed answer and the first run stopped before implementation. The replay checks the original assertion fails and separately proves the corrected assertion. The second run searched for a concrete counterexample without relying on the author's proposed answer.
