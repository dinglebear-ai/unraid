# Slash Commands: unraid-mcp

## Status

unraid-mcp has no slash commands. You ask your AI app in your own words, and it uses the `unraid` tool.

## Ideas for later

Slash commands would go in a `commands/` folder and in the plugin's manifest. These could be useful:

- `/unraid:setup` for `unraid(action="health", subaction="setup")`
- `/unraid:health` for `unraid(action="health", subaction="check")`
- `/unraid:overview` for `unraid(action="system", subaction="overview")`

For now, the `unraid` skill in `skills/unraid/SKILL.md` teaches Claude Code all of this, so slash commands aren't needed.

## See Also

- [SKILLS.md](SKILLS.md): the skill
- [../mcp/TOOLS.md](../mcp/TOOLS.md): the tool
