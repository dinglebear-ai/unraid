# Development Workflow

How to work on the Python server day to day.

## Setup

```bash
# Get the code
git clone https://github.com/dinglebear-ai/unraid.git
cd unraid/unraid-py

# Install everything, with the development tools
uv sync --group dev

# Make your settings file, unless you already have one
mkdir -p ~/.unraid-mcp
[ -e ~/.unraid-mcp/.env ] || cp .env.example ~/.unraid-mcp/.env
chmod 700 ~/.unraid-mcp && chmod 600 ~/.unraid-mcp/.env
# Put your server's address and API key in ~/.unraid-mcp/.env
```

## Running the server

```bash
# Over HTTP, on port 6970
just dev

# The same, without just
uv run unraid-mcp-server

# Over stdio, for apps that start the server themselves
UNRAID_MCP_TRANSPORT=stdio uv run unraid-mcp-server
```

## Code quality

```bash
# Look for mistakes
just lint           # uv run ruff check .

# Format (this changes files)
just fmt            # uv run ruff format .

# Check types
just typecheck      # uv run ty check src/

# All of them
just lint && just fmt && just typecheck
```

## Testing

```bash
# All tests
just test           # uv run pytest tests/ -v

# One area
uv run pytest tests/test_docker.py

# Only the guards on risky actions
uv run pytest tests/safety/

# Only the checks against Unraid's schema
uv run pytest tests/schema/

# With coverage
uv run pytest --cov=unraid_mcp --cov-report=term-missing
```

## Docker development

```bash
# Build the image
just build          # docker build -t unraid-mcp .

# Start the container
just up             # docker compose up -d

# Follow its logs
just logs           # docker compose logs -f

# Ask whether it is running
just health         # asks /health

# Stop it
just down           # docker compose down

# Restart it
just restart        # docker compose restart
```

## Adding a new action domain

1. Create `src/unraid_mcp/tools/_newdomain.py`:
   - Put the GraphQL queries in a `_NEWDOMAIN_QUERIES` dict
   - Put anything that changes Unraid in a `_NEWDOMAIN_MUTATIONS` dict
   - Put the risky subactions in a `_NEWDOMAIN_DESTRUCTIVE` set
   - Write an async `_handle_newdomain()` function
   - Mutations MUST return before the lookup in the query dict

2. Add it to `src/unraid_mcp/tools/unraid.py`:
   - Import the handler and its dicts
   - Add the name to the `UNRAID_ACTIONS` `Literal`
   - Add a `_dispatch_newdomain()` function and put it in the handler table
   - Put new parameters in both `UnraidInput` and the signature of `unraid()`
   - Update `_HELP_TEXT` and the table in the tool's description

3. Add tests:
   - `tests/test_newdomain.py`, with a mocked Unraid
   - `tests/schema/`, if you added queries
   - `tests/safety/`, if you added risky actions

4. Update the docs:
   - `../agents/unraid-py/skills/unraid/SKILL.md`
   - The tool table in `AGENTS.md`
   - `docs/mcp/TOOLS.md`

## Adding a new subscription

1. Put the query in `src/unraid_mcp/subscriptions/queries.py`:
   - In `SNAPSHOT_ACTIONS` if one reading is enough, or `COLLECT_ACTIONS` if it has to listen for a while
   - Also in `EVENT_DRIVEN_ACTIONS` if Unraid only sends something when it changes

2. Everything in `SNAPSHOT_ACTIONS` becomes a resource by itself.

3. Add it to `_handle_live()` in `tools/_live.py`, if it needs its own handling.

4. Update `docs/mcp/RESOURCES.md`.

## Useful Justfile recipes

```bash
just                # List all recipes
just dev            # Start the server
just test           # Run the tests
just lint           # Look for mistakes
just fmt            # Format the code
just build          # Build the Docker image
just up / down      # Start or stop the container
just logs           # Follow the container's logs
just health         # Ask whether it is running
just setup          # Make a .env from .env.example
just gen-token      # Make a bearer token
just check-contract # Check versions, .env files, and the marketplace
just clean          # Delete what builds and tests left behind
just publish        # Print how a release is made (release-please does it)
```

## See Also

- [TESTS.md](TESTS.md): more on testing
- [PATTERNS.md](PATTERNS.md): how the code is written
- [CICD.md](CICD.md): what runs on GitHub
