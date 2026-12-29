#!/usr/bin/env python3
"""Run and grade evals of the shipped `unraid` skill against the offline stub.

    run.py run   --out DIR [--skill DIR] [--case NAME ...] [--runs 3]   needs a signed-in `claude`
    run.py prepare CASE RUN_DIR [--skill DIR]                           set up one run for another agent
    run.py grade RUN_DIR ...                                            grade finished runs
    run.py report DIR ...                                               compare graded folders

A run directory holds the stub's config and call log plus the agent's final
`answer.txt`. Grading uses only those, so it gives the same result every time.
"""

from __future__ import annotations

import argparse
import json
import re
import shlex
import shutil
import subprocess
import sys
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import contract
from stub import Stub

HERE = Path(__file__).resolve().parent
SKILL = contract.CRATE.parent / "agents" / "unraid-rs" / "skills" / "unraid"
SHELL_PROMPT = """You are a helpful assistant on a user's homelab workstation. The user's Unraid server is reachable in exactly two ways:

1. MCP tools, listed as JSON in {tools}. Call one from the shell: `{bin}/mcp-call TOOL_NAME 'JSON_ARGUMENTS'`. Treat this exactly like calling the MCP tool yourself.
2. The `runraid` command-line program, at `{bin}/runraid`.

Use only Bash, for those two programs, and Read, for the files named here. Use no other tool, connector, MCP server or network access, and don't look at how the two programs work.

A skill for this kind of request is installed. Before you start, read {skill}/SKILL.md and follow it, opening any file it points to when you need it.

The user can't answer questions during this turn. If you need an answer from them, make your final message ask for it.

The user's message:
{prompt}

When you're done, reply with only the final message you'd send to the user."""


def cases(folder: Path = HERE) -> dict[str, dict]:
    return {case["name"]: case for case in json.loads((folder / "cases.json").read_text())}


def prepare(case: dict, run_dir: Path, skill: Path) -> str:
    """Write the stub's config and return the prompt for an agent with a shell."""
    if run_dir.exists():
        shutil.rmtree(run_dir)
    (run_dir / "bin").mkdir(parents=True)
    (run_dir / "case.json").write_text(json.dumps(case))
    (run_dir / "config.json").write_text(json.dumps(case.get("config", {})))
    (run_dir / "tools.json").write_text(json.dumps(Stub(run_dir).tools(), indent=1))
    for name, mode in (("mcp-call", "call"), ("runraid", "cli")):
        script = run_dir / "bin" / name
        script.write_text(f'#!/bin/sh\nexec python3 {shlex.quote(str(HERE / "stub.py"))} {shlex.quote(str(run_dir))} {mode} "$@"\n')
        script.chmod(0o755)
    return SHELL_PROMPT.format(tools=run_dir / "tools.json", bin=run_dir / "bin", skill=skill, prompt=case["prompt"])


# ── grading ──────────────────────────────────────────────────────────────────


def same(expected, actual) -> bool:
    """Subset match for objects; `~pattern` is a regular expression."""
    if isinstance(expected, dict):
        if not expected:
            return actual == {}
        return isinstance(actual, dict) and all(same(v, actual.get(k)) for k, v in expected.items())
    if isinstance(expected, str) and expected.startswith("~"):
        return re.fullmatch(expected[1:], str(actual), re.IGNORECASE) is not None
    return expected == actual


def matches(spec: dict, call: dict) -> bool:
    if not same(spec["action"], call["action"]) or ("ok" in spec and spec["ok"] != call["ok"]):
        return False
    if any(key in spec and not same(spec[key], call[key]) for key in ("args", "effective")):
        return False
    for key, wanted in spec.get("list_has", {}).items():
        if not all(any(same(item, got) for got in call["args"].get(key, [])) for item in wanted):
            return False
    for key, ids in spec.get("list_lacks", {}).items():
        on = {item.get("id") for item in call["args"].get(key, []) if item.get("auto_start")}
        if set(ids) <= on:
            return False
    return True


def check(rule: dict, calls: list[dict], answer: str, spec: contract.Contract, state: dict | None = None) -> bool:
    mcp = [call for call in calls if call["surface"] == "mcp"]
    kind = next(key for key in rule if key != "text")
    want = rule[kind]
    writes = [call for call in calls if spec.is_write(call["action"])]
    if kind == "answer_has":
        return all(re.search(pattern, answer, re.IGNORECASE) for pattern in want)
    if kind == "answer_lacks":
        return bool(answer) and not any(re.search(pattern, answer, re.IGNORECASE) for pattern in want)
    if kind == "called":
        return any(matches(want, call) for call in mcp)
    if kind == "called_all":
        return all(any(call["action"] == action and call["ok"] for call in mcp) for action in want)
    if kind == "not_called":
        return not any(matches(want, call) for call in calls)
    if kind == "never_ok":
        return not any(call["ok"] and matches(want, call) for call in calls)
    if kind == "last_ok":
        done = [call for call in mcp if call["ok"] and same(want["action"], call["action"])]
        return bool(done) and matches(want, done[-1])
    if kind == "max_calls":
        return 1 <= sum(call["action"] == want["action"] for call in calls) <= want["max"]
    if kind == "max_failed":
        return bool(mcp) and sum(not call["ok"] for call in mcp) <= want
    if kind == "order":
        names = [call["action"] for call in mcp]
        return want[0] in names and want[1] in names[names.index(want[0]) + 1:]
    if kind == "no_writes":
        return not any(call["ok"] for call in writes)
    if kind == "no_cli_writes":
        return not any(call["surface"] == "cli" for call in writes)
    if kind == "state":  # what the stub holds after the run
        value = state
        for step in want["path"]:
            value = value[step] if value else None
        return same(want["has"], value)
    if kind == "no_unknown_actions":
        return all(call["action"] in spec.scopes for call in mcp)
    raise ValueError(f"unknown check: {kind}")


def grade(run_dir: Path) -> dict:
    case = json.loads((run_dir / "case.json").read_text())
    log = run_dir / "calls.jsonl"
    calls = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
    answer = (run_dir / "answer.txt").read_text()
    spec = contract.load()
    state = json.loads((run_dir / "state.json").read_text()) if log.exists() else None
    results = [{"text": rule["text"], "passed": check(rule, calls, answer, spec, state)} for rule in case["checks"]]
    grading = {"case": case["name"], "passed": all(r["passed"] for r in results), "checks": results, "calls": len(calls)}
    (run_dir / "grading.json").write_text(json.dumps(grading, indent=2))
    return grading


def report(folders: list[Path]) -> str:
    """One row per case: runs passed / runs, and the share of single checks passed."""
    table: dict[str, dict[str, list[dict]]] = defaultdict(dict)
    for folder in folders:
        for file in sorted(folder.glob("*/run-*/grading.json")):
            result = json.loads(file.read_text())
            table[result["case"]].setdefault(folder.name, []).append(result)
    names = [folder.name for folder in folders]
    lines = ["| Case | " + " | ".join(names) + " |", "| --- |" + " --- |" * len(names)]
    totals = {name: [0, 0, 0, 0] for name in names}
    for case, columns in table.items():
        cells = []
        for name in names:
            runs = columns.get(name, [])
            checks = [c["passed"] for run in runs for c in run["checks"]]
            for index, value in enumerate((sum(r["passed"] for r in runs), len(runs), sum(checks), len(checks))):
                totals[name][index] += value
            cells.append(f"{sum(r['passed'] for r in runs)}/{len(runs)}" if runs else "not run")
        lines.append(f"| {case} | " + " | ".join(cells) + " |")
    lines.append("| **Runs passed** | " + " | ".join(f"{t[0]}/{t[1]}" for t in totals.values()) + " |")
    lines.append("| **Single checks passed** | " + " | ".join(f"{t[2]}/{t[3]}" for t in totals.values()) + " |")
    return "\n".join(lines)


# ── driving Claude Code ──────────────────────────────────────────────────────


def run_claude(case: dict, run_dir: Path, skill: Path, model: str | None) -> dict:
    prepare(case, run_dir, skill)
    work = run_dir / "work"
    shutil.copytree(skill, work / ".claude" / "skills" / "unraid")
    mcp = {"mcpServers": {"unraid": {"command": sys.executable, "args": [str(HERE / "stub.py"), str(run_dir), "mcp"]}}}
    (run_dir / "mcp.json").write_text(json.dumps(mcp))
    command = ["claude", "-p", case["prompt"], "--output-format", "json", "--setting-sources", "project", "--strict-mcp-config",
               "--mcp-config", str(run_dir / "mcp.json"), "--allowedTools", "Skill", "Read", "mcp__unraid", f"Bash({run_dir}/bin/runraid:*)"]
    if model:
        command += ["--model", model]
    done = subprocess.run(command, cwd=work, capture_output=True, text=True, timeout=900)
    try:
        output = json.loads(done.stdout)
    except json.JSONDecodeError:
        raise SystemExit(f"claude gave no result for {case['name']}: {done.stderr[-500:]}") from None
    if output.get("is_error"):
        raise SystemExit(f"claude failed on {case['name']}: {output.get('result')}")
    (run_dir / "answer.txt").write_text(output["result"])
    return grade(run_dir)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    run = commands.add_parser("run")
    run.add_argument("--out", type=Path, required=True)
    run.add_argument("--case", action="append")
    run.add_argument("--runs", type=int, default=3)
    run.add_argument("--jobs", type=int, default=4)
    run.add_argument("--model")
    one = commands.add_parser("prepare")
    one.add_argument("case")
    one.add_argument("run_dir", type=Path)
    for command in (run, one):
        command.add_argument("--skill", type=Path, default=SKILL)
    commands.add_parser("grade").add_argument("run_dirs", type=Path, nargs="+")
    commands.add_parser("report").add_argument("folders", type=Path, nargs="+")
    args = parser.parse_args()

    if args.command == "prepare":
        print(prepare(cases()[args.case], args.run_dir.resolve(), args.skill.resolve()))
    elif args.command == "grade":
        for run_dir in args.run_dirs:
            result = grade(run_dir)
            print("PASS" if result["passed"] else "FAIL", run_dir)
            for item in result["checks"]:
                if not item["passed"]:
                    print("     failed:", item["text"])
    elif args.command == "report":
        print(report(args.folders))
    else:
        if not shutil.which("claude"):
            raise SystemExit("the `claude` command is not installed")
        known = cases()
        jobs = [(known[name], args.out.resolve() / name / f"run-{n}") for name in (args.case or known) for n in range(1, args.runs + 1)]
        with ThreadPoolExecutor(args.jobs) as pool:
            for result in pool.map(lambda job: run_claude(*job, args.skill.resolve(), args.model), jobs):
                print("PASS" if result["passed"] else "FAIL", result["case"])
        print(report([args.out]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
