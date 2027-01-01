# Direct GraphQL reads and connection problems

Use these only when both the MCP tool and the CLI are unavailable. They are
hand-written and can drift from the Unraid API's schema.

```bash
unraid_query() {
  curl -s -X POST "$UNRAID_API_URL" \
    -H "x-api-key: $UNRAID_API_KEY" \
    -H "Content-Type: application/json" \
    -d "{\"query\":\"$1\"}"
}

unraid_query 'query { server { id name status lanip wanip localurl remoteurl } }'
unraid_query 'query { array { state capacity { kilobytes { free used total } } parities { name status temp } disks { name status temp numErrors } caches { name status } } }'
unraid_query 'query { docker { containers { id names image state status autoStart isUpdateAvailable } } }'
unraid_query 'query { metrics { cpu { percentTotal } memory { total used available percentTotal } temperature { summary { average warningCount criticalCount } } } }'
unraid_query 'query { notifications { overview { unread { warning alert info total } } warningsAndAlerts { id title subject description importance timestamp } } }'
unraid_query 'query { disks { id device type name vendor size serialNum interfaceType smartStatus temperature isSpinning } }'
```

Don't send mutations this way. They skip the server's scopes, action policy and
confirmation prompts.

## Nothing connects

Work through these in order, and never print the key while you do:

1. `status` answers without contacting Unraid. If it works and `online` fails, the MCP
   server is fine and the link to Unraid is the problem.
2. `runraid doctor` checks the configuration and the connection.
3. "Upstream unreachable": check that `UNRAID_API_URL` is the full GraphQL address,
   ending in `/graphql`, and that the box answers on it. For a self-signed certificate,
   `UNRAID_API_CA_BUNDLE` is safer than `UNRAID_API_SKIP_TLS_VERIFY`.
4. "API key rejected": create a key in the Unraid web page under Settings, Management
   Access, API Keys. `VIEWER` is enough for reads.
5. "requires scope: unraid:admin": the MCP token is read-only. The owner has to grant
   the scope.

Settings are read from the environment first and then from `~/.unraid/.env`, or
`/data/.env` in a container. Restart the server after changing them.
`UNRAID_API_TIMEOUT_SECS` sets how long the server waits for Unraid, 30 seconds by
default.

With several servers, each has its own settings, such as `UNRAID_SERVER_BACKUP_API_URL` for
one named `backup`. The error names the setting to check, and the other servers keep working.
