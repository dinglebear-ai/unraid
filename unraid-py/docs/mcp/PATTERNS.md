# Common MCP Code Patterns

How the code of this server is written, so new code fits in.

## Picking the right handler

The `unraid` tool takes flat parameters. It puts them in an `UnraidInput` model and looks up
the action's handler in a table:

```python
async def _dispatch_system(inp: UnraidInput, ctx: Context | None):
    return await _handle_system(inp.subaction, device_id=inp.device_id, limit=inp.limit)


handler = dispatch.get(action)
if handler is None:
    raise ToolError(f"Invalid action '{action}'. ...")
return await handler(inp, ctx)
```

Each area's `_handle_<domain>()` is in its own `_<domain>.py` file.

## Query dict pattern

Each area keeps its GraphQL requests in dicts:

```python
_DOCKER_QUERIES = {
    "list": """{ docker { containers { names state status image } } }""",
    "details": """query ($id: String!) { docker { container(id: $id) { ... } } }""",
}

_DOCKER_MUTATIONS = {
    "start": """mutation ($id: String!) { dockerContainerStart(id: $id) { ... } }""",
}
```

### Important: mutations first

A mutation (a request that changes something) MUST return before the lookup in the query dict. Mutations are not in the `_*_QUERIES` dicts, so one that gets to that line fails with a `KeyError`:

```python
async def _handle_docker(subaction, container_id, ...):
    # Mutations first: they return before the lookup below
    if subaction == "start":
        return await _client.make_graphql_request(
            _DOCKER_MUTATIONS["start"], {"id": container_id}
        )

    # Only requests that read get here
    query = _DOCKER_QUERIES.get(subaction)
    if query is None:
        raise ToolError(f"Invalid subaction '{subaction}'")
    return await _client.make_graphql_request(query, variables)
```

## Asking before risky actions

```python
_VM_DESTRUCTIVE = {"force_stop", "reset"}


async def _handle_vm(subaction, vm_id, ctx, confirm):
    await gate_destructive_action(
        ctx,
        subaction,
        _VM_DESTRUCTIVE,
        confirm,
        description={
            "force_stop": "Force stop VM without graceful shutdown",
            "reset": "Hard reset VM, may cause data loss",
        },
    )
    # Here, the action is either harmless or someone said yes
```

## Error handling pattern

Every handler runs inside `tool_error_handler`:

```python
async def _handle_system(subaction, device_id):
    with tool_error_handler("system", subaction, logger):
        # ToolError: passed on as it is
        # CredentialsNotConfiguredError: becomes steps to set it up
        # TimeoutError: becomes a clear message
        # Anything else: logged, and passed on as a ToolError
        ...
```

## GraphQL client pattern

```python
from ..core import client as _client

# A simple query
data = await _client.make_graphql_request(query_string)

# A query with variables
data = await _client.make_graphql_request(query_string, {"id": item_id})

# More time, for slow disk requests
data = await _client.make_graphql_request(query_string, custom_timeout=httpx.Timeout(90))
```

## Subscription resource pattern

Every entry in `SNAPSHOT_ACTIONS` becomes a resource:

```python
for _action in SNAPSHOT_ACTIONS:
    mcp.resource(f"unraid://live/{_action}")(_make_resource_fn(_action))
```

That function:
- Makes sure the subscriptions are running
- Gives the latest reading with a `_fetched_at` time
- Asks once with `subscribe_once` when automatic start is off
- Says so when a subscription failed for good

## Elicitation pattern (only before risky actions)

The server asks a question only before an action that can lose data or stop things (`core/guards.py`).
Your address and key are **not** set this way. See [../SETUP.md](../SETUP.md).

```python
# A yes or no before a risky action
result = await ctx.elicit(
    message="Are you sure?",
    response_type=_ConfirmAction,  # a model with a `confirmed: bool` field
)
if result.action != "accept":
    return  # They said no
```

## See Also

- [SCHEMA.md](SCHEMA.md): the tool's parameters
- [TOOLS.md](TOOLS.md): every action and subaction
- [DEV.md](DEV.md): adding a new area
