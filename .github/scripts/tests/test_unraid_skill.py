"""Keep the Rust server's `unraid` skill and its evals in step with the action catalog."""

import json
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SKILL = ROOT / "agents" / "unraid-rs" / "skills" / "unraid"
EVALS = ROOT / "unraid-rs" / "evals" / "skill"
sys.path.insert(0, str(EVALS))

import contract  # noqa: E402
import run  # noqa: E402

SPEC = contract.load()
ROW = re.compile(r"^\| `(\w+)` \| (R|W!?|H) \| (.*?) \| .+ \|$", re.MULTILINE)


class SkillTests(unittest.TestCase):
    def rows(self):
        return ROW.findall((SKILL / "references" / "actions.md").read_text(encoding="utf-8"))

    def test_reference_lists_every_action_once(self):
        self.assertEqual(sorted(name for name, _, _ in self.rows()), sorted(SPEC.actions))

    def test_reference_marks_writes_and_server_prompts(self):
        for name, mark, _ in self.rows():
            expected = "W!" if name in SPEC.destructive else {"Write": "W", "Host": "H"}.get(SPEC.scopes[name], "R")
            self.assertEqual(mark, expected, name)

    def test_reference_parameters_match_the_server(self):
        for name, _, cell in self.rows():
            self.assertEqual(sorted(re.findall(r"`(\w+)`", cell)), sorted(SPEC.parameters.get(name, [])), name)
            self.assertEqual(sorted(re.findall(r"\*\*`(\w+)`\*\*", cell)), sorted(SPEC.required.get(name, [])), name)

    def test_skill_calls_use_real_actions_and_parameters(self):
        text = (SKILL / "SKILL.md").read_text(encoding="utf-8")
        for name, arguments in re.findall(r"`(\w+)\((\w+=.*?)\)`", text):
            name = name if name in SPEC.scopes else name.removeprefix("unraid_")  # atomic tool names
            self.assertTrue(name in SPEC.scopes, name)
            unknown = set(re.findall(r"(\w+)=", arguments)) - set(SPEC.parameters.get(name, []))
            self.assertEqual(unknown, set(), name)

    def test_skill_warns_about_unprompted_writes_only(self):
        text = (SKILL / "SKILL.md").read_text(encoding="utf-8")
        listed = re.findall(r"`(\w+)`", text.split("no** server prompt", 1)[1].split("\n\n", 1)[0])
        self.assertTrue(listed)
        for name in listed:
            self.assertTrue(SPEC.is_write(name) and name not in SPEC.destructive, name)


class EvalTests(unittest.TestCase):
    def test_cases_are_complete_and_gradable(self):
        for name, case in run.cases().items():
            self.assertTrue(case["prompt"] and case["checks"], name)
            for rule in case["checks"]:
                run.check(rule, [], "answer", SPEC)  # raises on a check the grader doesn't know

    def test_cases_name_real_actions(self):
        for name, case in run.cases().items():
            for rule in case["checks"]:
                wanted = next(value for key, value in rule.items() if key != "text")
                if isinstance(wanted, dict) and "action" in wanted:
                    self.assertTrue(any(run.same(wanted["action"], action) for action in SPEC.actions), wanted)

    def test_trigger_queries_cover_both_answers(self):
        queries = json.loads((EVALS / "triggers.json").read_text(encoding="utf-8"))
        self.assertEqual({query["expected"] for query in queries}, {True, False})


if __name__ == "__main__":
    unittest.main()
