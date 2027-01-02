# The question before a risky action

Before one of the [26 risky subactions](../DESTRUCTIVE_ACTIONS.md) runs, the server asks you. This uses an MCP feature
called elicitation, which lets a server ask the person a question through their app.

## What you see

Your app shows:

- the name of the subaction
- what it will do, such as "Remove disk **disk3** from the array. The array must be stopped first."
- "Are you sure you want to proceed?"
- a box, "Check the box to confirm and proceed", which starts unchecked

It only runs if you check the box and accept. If you close the question, say no or leave the box unchecked, nothing is sent
to Unraid and the request ends with:

```text
Action 'stop_array' was not confirmed. Re-run with confirm=True to bypass elicitation.
```

## When there is no question

- **The request has `confirm=True`.** That counts as a yes, and it runs right away. AI apps can add this on their own.
- **Your app can't show questions.** The request stops with an error, such as `Elicitation not supported` or
  `Method not found`. Nothing is sent to Unraid. To go ahead, send it again with `confirm=True`.

Whether an app can show the question depends on the app and its version. Apps that run without a person, such as scripts,
can't.

## What it isn't used for

The server never asks for your address or API key this way. You give those in the plugin's form or in
[your settings file](../../README.md#keep-your-settings-in-a-file).

## In the code

`gate_destructive_action()` in `core/guards.py` does the check, in this order:

1. If the subaction isn't in its topic's risky set, such as `_ARRAY_DESTRUCTIVE`, it runs.
2. If `confirm=True` is there, it runs, and the log says the question was skipped.
3. Otherwise the server sends the question, with the text from the topic's own file.
4. If the answer isn't an accepted, checked box, it stops with a `ToolError`.

Each risky subaction must have its own text. One without it stops with an error instead of running.

## More

- [Risky actions](../DESTRUCTIVE_ACTIONS.md)
- [How it stays safe](../GUARDRAILS.md)
