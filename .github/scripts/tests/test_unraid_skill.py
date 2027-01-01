"""Keep the Rust server's `unraid` skill and its evals in step with the action catalog."""

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SKILL = ROOT / "agents" / "unraid-rs" / "skills" / "unraid"
EVALS = ROOT / "unraid-rs" / "evals" / "skill"
sys.path.insert(0, str(EVALS))

import contract  # noqa: E402
import run  # noqa: E402
import stub  # noqa: E402

SPEC = contract.load()
ROW = re.compile(r"^\| `(\w+)` \| (R|W!?|H!?) \| (.*?) \| .+ \|$", re.MULTILINE)


class SkillTests(unittest.TestCase):
    def rows(self):
        return ROW.findall((SKILL / "references" / "actions.md").read_text(encoding="utf-8"))

    def test_reference_lists_every_action_once(self):
        self.assertEqual(sorted(name for name, _, _ in self.rows()), sorted(SPEC.actions))

    def test_reference_marks_writes_and_server_prompts(self):
        for name, mark, _ in self.rows():
            expected = {"Write": "W", "Host": "H"}.get(SPEC.scopes[name], "R") + "!" * (name in SPEC.destructive)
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

    def answer(self, config, action, **arguments):
        with tempfile.TemporaryDirectory() as folder:
            (Path(folder) / "config.json").write_text(json.dumps(config), encoding="utf-8")
            return stub.Stub(Path(folder)).call("unraid", {"action": action, **arguments})

    def test_stub_errors_name_the_right_server(self):
        servers = {"servers": {"tower": [], "backup": []}, "unreachable": ["backup"]}
        failed, text = self.answer(servers, "array", server="backup")
        self.assertTrue(failed and "UNRAID_SERVER_BACKUP_API_URL" in text, text)
        self.assertFalse(self.answer(servers, "array")[0])
        failed, text = self.answer({"faults": {"array": {"then_containers": []}}}, "array")
        self.assertTrue(failed and "\nUNRAID_API_TIMEOUT_SECS" in text, text)

    def test_stub_answers_helper_actions(self):
        for action in ("security_check", "cleanup_find", "task_status", *stub.HOST):
            values = dict.fromkeys(SPEC.required.get(action, []), "x")
            failed, text = self.answer({"host_helper": True}, action, **values)
            self.assertFalse(failed, text)

    def test_stub_local_actions_survive_a_server_that_is_down(self):
        with tempfile.TemporaryDirectory() as folder:
            config = {"servers": {"tower": [], "backup": []}, "unreachable": ["backup"]}
            (Path(folder) / "config.json").write_text(json.dumps(config), encoding="utf-8")
            session = stub.Stub(Path(folder))
            self.assertTrue(session.call("unraid", {"action": "array", "server": "backup"})[0])
            for action in ("servers_configured", "status", "help"):
                failed, text = session.call("unraid", {"action": action})
                self.assertFalse(failed or '"_server"' in text, text)

    def test_stub_refuses_a_change_without_a_server(self):
        servers = {"servers": {"tower": [], "backup": []}}
        for arguments in ({}, {"server": "bakup"}):
            failed, text = self.answer(servers, "docker_restart", id="a1b2c3d4e5f6", **arguments)
            self.assertTrue(failed and "Configured servers: tower, backup" in text, text)

    def test_trigger_queries_cover_both_answers(self):
        queries = json.loads((EVALS / "triggers.json").read_text(encoding="utf-8"))
        self.assertEqual({query["expected"] for query in queries}, {True, False})


if __name__ == "__main__":
    unittest.main()
