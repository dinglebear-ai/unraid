# Live readings as resources

Besides the `unraid` tool, the server offers live readings as MCP resources. A resource has an address, such as
`unraid://live/cpu`, that your app can read at any time. Resources never change anything.

The server keeps a connection to Unraid open for each one and hands out the latest reading, so they are quick.

| Use | When |
|---|---|
| A resource | Your app supports them and you want the latest reading |
| [`unraid(action="live", ...)`](TOOLS.md#live) | You want to collect for a set time, or the resource keeps saying `connecting` |

## The list

These send new readings all the time:

| Address | What you get |
|---|---|
| `unraid://live/cpu` | CPU use, in total and for each core |
| `unraid://live/memory` | Memory and swap in use and free |
| `unraid://live/cpu_telemetry` | CPU power and temperature |
| `unraid://live/array_state` | Array state, space and parity check |
| `unraid://live/docker_container_stats` | CPU, memory, network and disk use of each container |
| `unraid://live/temperature` | Temperature sensors |
| `unraid://live/network_metrics` | Data going over the network. This one doesn't stay open unless you [ask for it](ENV.md#live-readings) |

These only send something when it changes, so an empty answer isn't an error:

| Address | What you get |
|---|---|
| `unraid://live/parity_progress` | How far a parity check is, its speed and its errors |
| `unraid://live/ups_status` | UPS battery, power, model and status |
| `unraid://live/notifications_overview` | Notification counts by type |
| `unraid://live/notifications_warnings` | Warnings and alerts |
| `unraid://live/owner` | The owner's name, address and picture |
| `unraid://live/server_status` | The server's name, status, ID and IP addresses |
| `unraid://live/display` | Changes to the theme and display |

And one follows a log file:

| Address | What you get |
|---|---|
| `unraid://logs/stream` | The file's path, number of lines and latest lines |

It follows the file in `UNRAID_AUTOSTART_LOG_PATH`. Without that setting it follows `/var/log/syslog`, but only if the
computer that runs this server has that file too.

## What an answer looks like

```json
{
  "systemMetricsCpu": {
    "id": "...",
    "percentTotal": 12.5,
    "cpus": [
      {"percentTotal": 15.0, "percentUser": 10.0, "percentSystem": 5.0, "percentIdle": 85.0}
    ]
  },
  "_fetched_at": "2026-04-04T12:00:00.000000+00:00",
  "_subscription": {
    "state": "subscribed",
    "active": true,
    "fresh": true,
    "stale": false,
    "age_seconds": 1.25
  }
}
```

- `_fetched_at` is when the reading came in.
- `_subscription` says whether you can trust it. `state` and `active` describe the connection, `fresh` and `stale` say
  whether the reading still counts, and `age_seconds` is how old it is.

A reading counts for 300 seconds, as long as its connection is open. Change that with
`UNRAID_SUBSCRIPTION_CACHE_MAX_AGE_SECONDS`.

An old reading is never returned as successful live data. When one is too old, or its connection stopped or failed, the server
tries to get a new one. If that doesn't work, you get an error without the old reading in it.

The `live` action gives the same details under `cache`, as `fetched_at`, `age_seconds`, `state`, `fresh` and `stale`.

### It says `connecting`

```json
{
  "status": "connecting",
  "message": "Subscription 'cpu' is starting. Retry in a moment."
}
```

The connections open when something first asks for a live reading, not when the server starts. Ask again in a moment.

### It says `error`

```json
{
  "status": "error",
  "message": "Subscription 'cpu' failed: WebSocket authentication error"
}
```

Either the server has given up on this one, or a single try failed. After giving up, its state is `failed`, `auth_failed` or `max_retries_exceeded`. Look at
[When readings don't come in](#when-readings-dont-come-in), fix the cause and restart the server.

## How the connections work

- There is one connection for each kind of reading.
- When one drops, the server tries again, waiting longer each time, up to `UNRAID_MAX_RECONNECT_ATTEMPTS` times. After
  30 seconds without trouble, it starts counting from zero.
- Log readings keep at most 1 MB or 5,000 lines.

With `UNRAID_AUTO_START_SUBSCRIPTIONS=false`, none stay open. Each time something asks, the server connects, takes one
reading and closes again. That uses less, but each answer takes longer.

## When readings don't come in

```python
# The state of every connection, its last error and what to try
unraid(action="subscriptions", subaction="diagnose")

# One reading straight from Unraid
unraid(action="subscriptions", subaction="test_query", subscription_query="subscription { cpu { used idle system } }")
```

[The tool guide](TOOLS.md#subscriptions) lists what `test_query` allows.

## More

- [All settings for live readings](ENV.md#live-readings)
- [Unraid's API](SCHEMA.md)
