"""Reject partial Aeneas output and changes to the reviewed external boundary."""
import re
import sys
from pathlib import Path

DURATION = "core.time.Duration"
NANOS = "core.num.niche_types.Nanoseconds"
SECONDS = {DURATION, DURATION + ".from_secs"}
EXPECTED = {
    "Probe": {NANOS, NANOS + ".ZERO", NANOS + ".as_inner", NANOS + ".new_unchecked"},
    "Protocol": SECONDS | {
        DURATION + ".as_nanos", DURATION + ".checked_add",
        "alloc.string.String.as_str", "alloc.string.String.push_str", "alloc.string.String.push",
        "alloc.string.String.Insts.CoreCloneClone.clone",
        "alloc.string.String.Insts.CoreOpsDerefDerefStr.deref", "prepare.relative_path",
    },
    "Pages": {DURATION},
    "Refinement": SECONDS,
    "Pre943": SECONDS | {"core.num.U64.pow"},
    "Overflow": SECONDS | {"core.num.U64.pow"},
}


def audit(root, profile):
    expected = EXPECTED[profile]
    for name in ("Types.lean", "Funs.lean"):
        if re.search(r"\b(sorry|admit|axiom|opaque)\b", (root / name).read_text()):
            raise SystemExit(f"Partial or opaque translation: {root / name}")
    names = []
    for path in sorted(root.glob("*External_Template.lean")):
        declarations = re.findall(r"^\s*(?:axiom|opaque)\s+([^\s:]+)", path.read_text(), re.M)
        if not declarations:
            raise SystemExit(f"Unrecognized external template: {path}")
        names.extend(declarations)
    print(f"{profile} externals: {', '.join(sorted(names))}")
    if sorted(names) != sorted(expected):
        raise SystemExit(f"Expected exactly: {', '.join(sorted(expected))}")


if __name__ == "__main__":
    audit(Path("Probe"), "Probe")
    audit(Path("StripeClientCore"), sys.argv[1])
