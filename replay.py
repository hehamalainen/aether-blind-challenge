"""Re-run Aether's independently authored proof obligations. No cloud calls."""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent
EXAMPLE = ROOT / "example"
TOOLS = ROOT / "tools"


def require(condition: bool, reason: str) -> None:
    if not condition:
        raise RuntimeError(reason)


def sha(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_manifest(receipt: dict[str, Any]) -> None:
    for name, digest in receipt["files"].items():
        file = ROOT / name
        require(file.is_file() and sha(file) == digest, f"Changed input {name}")
    require(sha(EXAMPLE / "candidate.rs") == receipt["head_sha256"], "Head source changed")
    good = (EXAMPLE / "contract.rs").read_bytes()
    bad = (EXAMPLE / "flawed.rs").read_bytes()
    marker = b"proof fn spec_examples"
    require(
        good != bad
        and marker in good
        and marker in bad
        and good.partition(marker)[2] == bad.partition(marker)[2],
        "Specification control changed the example proof",
    )


def invoke(argv: list[str | Path], work: Path) -> None:
    subprocess.run(argv, check=True, cwd=work, timeout=90)


def check_verus(
    verus: Path, work: Path, source: Path, success: bool | None, names: list[str], count: int
) -> dict[str, Any] | bool:
    # The live server writes every proof to this same crate name.
    shutil.copyfile(source, work / "submission.rs")
    artifact = work / "libsubmitted.rlib"
    artifact.unlink(missing_ok=True)
    proc = subprocess.run(
        [
            verus,
            "--no-cheating",
            "--compile",
            "--output-json",
            "--crate-type=lib",
            "--crate-name",
            "submitted",
            "submission.rs",
        ],
        cwd=work,
        capture_output=True,
        text=True,
        timeout=90,
        check=False,
    )
    try:
        log = json.loads(proc.stdout)
        verdict = log["verification-results"]
    except (ValueError, KeyError) as exc:
        raise RuntimeError(proc.stderr or proc.stdout[:900]) from exc
    missing = [n for n in names if "submitted::" + n not in log.get("func-details", {})]
    common = (
        verdict.get("is-verifying-entire-crate") is True
        and verdict.get("encountered-vir-error") is False
        and not missing
    )
    searching = success is None
    if searching:
        success = proc.returncode == 0
    if success:
        ok = (
            proc.returncode == 0
            and verdict.get("success") is True
            and verdict.get("encountered-error") is False
            and verdict.get("errors") == 0
            and verdict.get("verified", 0) >= count
            and artifact.is_file()
            and artifact.stat().st_size > 0
        )
    else:
        ok = (
            proc.returncode == 1
            and verdict.get("success") is False
            and verdict.get("errors", 0) > 0
            and ("assertion failed" in proc.stderr or "postcondition not satisfied" in proc.stderr)
        )
    require(
        common and ok,
        f"{source.name} unexpected verdict {verdict} missing {missing}\n{proc.stderr}",
    )
    if searching:
        return success
    print(f"{'VERIFIED' if success else 'REJECTED as intended'}  {source.name}", flush=True)
    return log


def find_disagreement(verus: Path, work: Path, example: Path) -> list[int]:
    """Mirror Aether's five-byte search. Only the final theorem certifies a witness."""
    fixed = []
    for _ in range(5):
        lo, hi = 0, 255
        while lo < hi:
            mid = (lo + hi) // 2
            invoke([work / "assemble", example, "exclude", str(mid), *map(str, fixed)], work)
            empty = check_verus(verus, work, work / "exclude.rs", None, ["aether_exclusion"], 3)
            if empty:
                lo = mid + 1
            else:
                hi = mid
        fixed.append(lo)
    return fixed


def earlier_diagnosis(verus: Path, work: Path) -> None:
    """The first agent's proposed correction was itself false."""
    early = ROOT / "first-attempt"
    x, wrong, claim = json.loads((early / "witness.json").read_text())
    for allowed, success in [(claim, False), (1, True)]:
        invoke([work / "assemble", early, "witness", *map(str, [*x, wrong, allowed])], work)
        check_verus(verus, work, work / "diagnosis.rs", success, ["aether_witness"], 3)
    print(
        f"Earlier attempt {x} selected {wrong}. The author's proposed answer {claim} also failed. Position 1 satisfies the challenger."
    )


def replay(args: argparse.Namespace, work: Path) -> None:
    receipt = json.loads((ROOT / "result.json").read_text())
    check_manifest(receipt)
    verus = args.verus.resolve(strict=True)
    rustc = [args.rustc]
    if args.toolchain:
        rustc.append("+" + args.toolchain)
    invoke([*rustc, "--edition=2021", TOOLS / "assemble.rs", "-o", work / "assemble"], work)
    earlier_diagnosis(verus, work)
    discovered = find_disagreement(verus, work, EXAMPLE) if args.search else None
    x, wrong, right = json.loads((EXAMPLE / "witness.json").read_text())
    if discovered is not None:
        require(discovered == [*x, wrong, right], "Search gave a different answer")
        print("Recovered the live counterexample in 40 solver queries.")
    require(len(x) == 3 and wrong != right, "Invalid counterexample")
    invoke([work / "assemble", EXAMPLE, *map(str, [*x, wrong, right])], work)
    for name, digest in receipt["proof_programs"].items():
        require(sha(work / name) == digest, f"Generated proof differs from Aether for {name}")

    def verify(name: str, ok: bool, functions: str, count: int = 1) -> dict[str, Any]:
        source = (EXAMPLE if (EXAMPLE / name).is_file() else work) / name
        report = check_verus(verus, work, source, ok, functions.split(), count)
        if not isinstance(report, dict):
            raise TypeError("Missing verifier report")
        return report

    verify("challenge.rs", True, "challenge_examples admissible")
    verify("flawed.rs", True, "spec_examples expected")
    verify("disagreement.rs", False, "aether_agreement")
    verify("witness.rs", True, "aether_witness", 3)
    print(
        f"Counterexample {x} gives {wrong}. The independent relation rejects {wrong} and accepts {right}."
    )
    verify("contract.rs", True, "spec_examples expected")
    verify(
        "agreement.rs", True, "aether_agreement independent::challenge_examples spec_examples", 3
    )
    verify("incorrect.rs", False, "decide")
    verify("wrong_joint.rs", False, "decide")
    verify(
        "joint.rs",
        True,
        "decide aether_implementation aether_agreement independent::challenge_examples spec_examples",
        5,
    )
    log = verify("candidate.rs", True, "decide spec_examples", 2)
    print("Verified source SHA-256", sha(EXAMPLE / "candidate.rs"), flush=True)
    print("Verus", log["verus"]["version"], flush=True)
    if args.runtime:
        invoke(
            [
                *rustc,
                "--edition=2021",
                "-O",
                TOOLS / "runtime.rs",
                "--extern",
                "submitted=libsubmitted.rlib",
                "-L",
                f"dependency={verus.parent}",
                "-o",
                work / "runtime",
            ],
            work,
        )
        invoke([work / "runtime"], work)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument(
        "--verus",
        type=Path,
        required=True,
        help="Path to the Verus distribution's verus executable",
    )
    cli.add_argument("--rustc", default="rustc")
    cli.add_argument(
        "--toolchain",
        default=os.environ.get("AETHER_REPLAY_TOOLCHAIN", ""),
        help="Optional installed rustup toolchain, e.g. 1.94.0",
    )
    cli.add_argument(
        "--runtime",
        action="store_true",
        help="Also link and execute the compiled Rust for all input triples",
    )
    cli.add_argument(
        "--search",
        action="store_true",
        help="Repeat the 40-query search before validating its witness",
    )
    with tempfile.TemporaryDirectory(prefix="aether-offline-") as tmp:
        replay(cli.parse_args(), Path(tmp))
