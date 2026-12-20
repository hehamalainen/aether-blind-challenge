# Can an AI agent catch the wrong specification?

Three jobs arrive with priorities **0, 0, 2**. Which one should run?

A deliberately flawed specification picked **job 1**. It passed the same five example assertions as the correct specification. An independent mathematical reading rejected it. Aether found those three numbers without being given a test case and proved why **job 0** was eligible.

[Project Aether](https://github.com/hehamalainen/project-aether) explores version control for teams of coding agents. Agents propose changes and Aether decides which ones to accept. Here we asked whether Aether could catch a mistake in the specification before an agent wrote the code.

This repository replays the proof checks locally on saved source files. You can reproduce the mathematical result without a Codex account, an Aether installation or a database.

## Where Anthropic’s Rattle and AnTT came in

We started by porting two Aether history comparisons to [Anthropic’s Rattle](https://github.com/anthropics/rattle). Its proof assistant, [AnTT](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt/README.md), helped us check which edits two versions share. That raised a question for the next experiment. **Who checks that the specification says what we meant?**

We published our [Apple Silicon fork](https://github.com/hehamalainen/antt-macos) so others can run both AnTT proof checkers and use the cache on a Mac. The fast checker already worked here. We adapted the second checker and the cache. Rattle’s compiler still targets x86-64 Linux.

The three-agent experiment below uses [Verus](https://github.com/verus-lang/verus) to prove that the two specifications agree and the Rust implementation satisfies them. You can run this replay without installing Rattle or AnTT.

## What the live run did

| Check | Result |
|---|---|
| Flawed specification against its own examples | All 5 passed |
| Same specification against the challenger | Blocked before implementation |
| Corrected specification against the challenger | Proved equivalent for all inputs and outputs |
| Deliberately broken Rust that always returned 0 | Rejected, repository still empty |
| Rust satisfying both readings | Automatically promoted to revision 1 |
| Compiled Rust against an independent reference | 16,777,216 input triples, 0 mismatches |

The recorded three-session run took **240.263 seconds** from English intake to automatic promotion. The final gate, including two verifier invocations, took **528 ms** within that time. Aether checked the exact frozen prefix, required three distinct session IDs and bound the proof programs to the promoted source. The stored bytes matched after a server restart. This is one local PostgreSQL run on an Apple Silicon Mac. It includes both deliberate controls and excludes setup, an earlier stopped attempt and the after-the-fact exhaustive run. [See the measured results](result.json).

## The entire task

> Three jobs are waiting in arrival order. Each has a priority from 0 to 255. Run the oldest job whose priority is within two points of the highest priority, including exactly two points below. Return its position, counting from zero.

All three jobs in the example are within two points of the maximum. Position zero wins by arrival order. The [deliberate fault](example/flawed.rs) allowed the first job only one point of slack. The five examples in the [original specification](example/contract.rs) missed that distinction.

## Three sessions, three different jobs

| Order | Task input | Output |
|---|---|---|
| 1 · Challenger | [English request](example/intent.txt) | [A relation that accepts or rejects a proposed answer](example/challenge.rs) |
| 2 · Specification author | The same English, without the challenge | [A function giving the expected answer](example/contract.rs) |
| 3 · Implementation author | The approved specification alone | [Executable Rust with its Verus postcondition](example/candidate.rs) |

Aether sealed the independent relation in PostgreSQL before the specification author started. A coordinator gave each live Codex session a fresh directory, a [role prompt](prompts/) and one task file. The prompts define a shared interface with three unsigned byte inputs and an unsigned byte result. They include no scheduling formulas, examples, implementation or solution proof. Local binary paths are replaced with placeholders in these prompt copies.

Aether asked Verus to prove the following for **every** input triple and result byte.

```text
admissible(a, b, c, r)  ⇔  r = expected(a, b, c)
```

The left side comes from the challenger. The right side comes from the author. Checking both directions rules out an answer the challenger rejects and a challenger that accepts extra answers. The proof covers invalid position numbers as well.

A failed proof can have several causes. On a mismatch Aether uses 40 bounded queries to narrow down five bytes, the three priorities and two conflicting results. A separate positive theorem must prove all three facts before Aether reports a counterexample.

- The proposed model actually returns the disputed result.
- The independent relation rejects that result.
- The relation accepts the alternative.

The [implementation](example/candidate.rs) widens the priorities to 16 bits before adding two. This avoids overflow at 254 and 255. The executable check then proves that calling the Rust function satisfies both readings. Aether compiles the submitted file by itself as well. The [proof clients](tools/blind_protocol.rs) are the same Rust source used by the server.

## Replay

The recorded run used Apple Silicon, Python 3, Rust 1.94.0 and [Verus 0.2026.04.12.f1166c4](https://github.com/verus-lang/verus/releases/tag/release%2F0.2026.04.12.f1166c4). Use Python 3.11 or newer and install the matching Rust toolchain and Verus distribution. Keep the Verus distribution together. See the [Verus installation guide](https://github.com/verus-lang/verus/blob/main/INSTALL.md). Set the path below to your local executable.

```sh
export VERUS=/absolute/path/to/verus
python3 -B replay.py --verus "$VERUS" --toolchain 1.94.0
```

The default run checks the saved counterexample, the specification, the actual code and the intentional failures. To repeat the search and run the compiled Rust over all **16,777,216** priority triples, use the following command.

```sh
python3 -B replay.py --verus "$VERUS" --toolchain 1.94.0 --search --runtime
```

The script exits unsuccessfully if an expected proof fails, a negative control succeeds, a source hash changes, or an assembled proof differs from the original run. It writes build products to a temporary directory. The runtime flag compiles and executes the supplied source. Review it first. [The independent runtime reference](tools/runtime.rs) was written after the model design and was never supplied to an agent.

## What went wrong in the first attempt

An earlier run stopped before implementation. Its author supplied a counterexample for the deliberately flawed model. For priorities **1, 3, 5**, that model picked job 2. The author claimed job 0 was right. The challenger rejected that claim, too. Job 0 is four points below the maximum. Job 1 is exactly two points below it and comes first among the eligible jobs.

That second error was unplanned. The [original files](first-attempt/) include the author's false claim unchanged. The replay verifies why it fails and why job 1 is acceptable. For the fresh full run, Aether derived the counterexample itself.

## Limits

Formal equivalence checks agreement between two mathematical readings. Both agents could share a misunderstanding. These were separate sessions of the same AI service, with a trusted coordinator, shared types and toolchain. Session isolation is procedural. This is a single deterministic function with no concurrency, side effects or changing state.

The [result summary](result.json) records the source hashes, proof program hashes, tool versions and timings from the successful run. Hashes help detect mismatches. The summary is not a signed attestation. The offline replay rechecks the mathematics and optionally the executable. Reproducing the live sessions or PostgreSQL transaction requires the separate Aether setup. The full Aether server, private logs, session identifiers and database are excluded.

## Experiment graphic

<img src="challenge.png" width="600" alt="Five examples passed. The deliberately flawed specification picked job 1 for priorities 0, 0, 2. All three qualify, so job 0 should run." />

## License

This repository is released under the [MIT License](LICENSE).
