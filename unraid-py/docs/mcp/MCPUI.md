# What People See in Their App

How the `unraid` tool, its questions, and its answers show up in an AI app.

## Tool descriptions

The tool's description has a table of every action. Apps show it with the tool:

```
+-------------------+----------------------------------------------------------------------+
| action            | subactions                                                           |
+-------------------+----------------------------------------------------------------------+
| system            | overview, array, network, registration, variables, metrics, ...      |
| health            | check, test_connection, diagnose, setup                              |
| ...               | ...                                                                  |
+-------------------+----------------------------------------------------------------------+
```

So an app knows all actions without first calling `unraid(action="help")`.

## Help action

`unraid(action="help")` gives a whole Markdown page with:
- A table of all actions and subactions
- A star (`*`) on the ones that can lose data or stop things
- A table of parameters
- Examples

Apps that can show Markdown show it as a normal page.

## Questions before risky actions

The server only asks a question before an action that can lose data or stop things. MCP calls this
elicitation. Your Unraid address and key are set in the plugin's form, not
with a question. See [../SETUP.md](../SETUP.md).

### The form

The `_ConfirmAction` model makes one check box:
- `confirmed` (off at first): "Check the box to confirm and proceed"

The message above it has:
- The action's name, in bold
- What it will do, in words
- "Are you sure you want to proceed?"

## Answers

Answers are made so that an AI model can read them easily:

- **Health check**: a dict with a status, the problems it found, and how bad they are
- **System overview**: a dict with the server, its resources, and the array
- **Docker list**: a list of containers with names, states, and images
- **Live data**: JSON with a `_fetched_at` time, so you can tell how old a reading is

## Error messages

A `ToolError` message is for people and AI models:
- It names the action and subaction
- It says what to do next, such as "Run unraid(action='health', subaction='setup')"
- It names settings and files where that helps

## See Also

- [TOOLS.md](TOOLS.md): the tool
- [ELICITATION.md](ELICITATION.md): the question before risky actions
- [RESOURCES.md](RESOURCES.md): what live data looks like
