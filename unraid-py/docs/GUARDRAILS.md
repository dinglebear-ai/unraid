# How it stays safe

What the server does to protect your keys and your Unraid server, and what is up to you.

## Your part

- Give the server an API key with only the permissions you need.
- Keep `~/.unraid-mcp/.env` private (`chmod 600`).
- Don't open the server to a network without a token, Google sign-in or a proxy that checks people.
- Keep certificate checks on. See [A certificate error](SETUP.md#a-certificate-error).
- Leave the log level at `INFO`. `DEBUG` can write private data to the log.

## Your keys

- They live in `~/.unraid-mcp/.env`. When the server makes that file, only you can read it.
- The server takes the token it makes out of its environment, so programs it starts can't read it there.
- It skips a settings file that is a symbolic link.
- If you turn certificate checks off, it makes you confirm with a second setting.

### What it hides in the log

Before the server logs something, it hides values whose name is `key` or `pin`, or contains `password`, `secret`,
`clientsecret`, `token`, `apikey`, `authorization`, `credential`, `passphrase`, `jwt`, `cookie`, `session`,
`activationcode` or `privatekey`.

It also hides values that look like a secret under any name: sign-in tokens that start with `eyJ`, keys that start with
`sk-`, and long random strings of 20 characters or more.

This catches most secrets, not all.

## Risky actions

26 subactions across 11 topics don't run without a yes:

| Topic | Subactions |
| --- | --- |
| `array` | `stop_array`, `remove_disk`, `clear_disk_stats` |
| `vm` | `force_stop`, `reset` |
| `notification` | `delete`, `delete_archived` |
| `rclone` | `delete_remote` |
| `key` | `delete` |
| `disk` | `flash_backup` |
| `setting` | `configure_ups`, `update_ssh`, `update_system_time` |
| `plugin` | `remove`, `install`, `install_language` |
| `docker` | `remove_container`, `reset_template_mappings`, `delete_entries` |
| `connect` | `sign_in`, `sign_out`, `update_api_settings`, `setup_remote_access`, `enable_dynamic_remote_access` |
| `onboarding` | `reset`, `create_internal_boot_pool` |

The yes comes from you, when your app shows the question, or from `confirm=True` in the request. If the app can't show
the question and `confirm=True` is missing, the request stops and nothing is sent.

Your AI app can add `confirm=True` on its own. There is no setting that turns these off.

**Installing a plugin is the riskiest.** `plugin/install` and `plugin/install_language` make your Unraid server download
a file and run it with full control. The server turns down addresses inside your own network, but that isn't full
protection. If several people use your server, block both in front of it.

[Risky actions](DESTRUCTIVE_ACTIONS.md) says what each one can do.

## Who gets in

Over the network, every request needs a token or a Google sign-in, unless you turn that off for your own proxy.

- Comparing a token takes the same time whether it is almost right or completely wrong, so nobody can guess it bit by
  bit.
- After 60 wrong tries in 60 seconds, an address is turned away with `429`. The server remembers up to 10,000
  addresses, so a flood of them can't fill its memory.
- It writes at most one warning about an address every 30 seconds.
- It refuses to start with the check off on an address others can reach, unless you confirm that a proxy checks people.

[Who can use it](AUTHENTICATION.md) explains how to set this up.

## What your app can send

- **Log files** must be under `/var/log/` or `/boot/logs/`. Flash backups must come from under `/boot`.
- **Requests to Unraid** are written in the code. What your app sends goes in as separate values, never as part of the
  query text.
- **`subscriptions/test_query`** is the exception, because it sends a query you write. It takes only one live
  subscription, with one field from [a fixed list](mcp/TOOLS.md#subscriptions). It can't change anything.
- **The port** must be from 1 to 65535, or the server doesn't start.

## How much it sends and keeps

- It stays under Unraid's limit of 100 requests in 10 seconds.
- It takes at most 540 requests in 60 seconds from your apps.
- An answer over 40,000 bytes is replaced with a short message, so it can't fill your AI app's memory.
- Live log readings keep at most 1 MB or 5,000 lines.

[Configuration](CONFIG.md#built-in-limits) has the details.

## For people who change the code

| What | Where |
|---|---|
| The check before a risky action | `gate_destructive_action()` in `core/guards.py` |
| Which subactions are risky | A set in each topic's file, such as `_ARRAY_DESTRUCTIVE` in `tools/_array.py` |
| The address check for plugins | `_validate_plugin_url()` in `tools/_plugin.py` |
| Hiding secrets in the log | `redact_sensitive()` in `core/client.py` |
| Checking tokens | `BearerAuthMiddleware` in `core/auth.py` |
| Staying under Unraid's limit | `_RateLimiter` in `core/client.py` |
| Cutting long answers | `StructuredResponseLimitingMiddleware` in `core/response_limit.py` |
| Fields that `test_query` allows | `_ALLOWED_SUBSCRIPTION_FIELDS` in `subscriptions/diagnostics.py` |

`tests/safety/test_destructive_guards.py` checks the sets of risky subactions against its own list. It doesn't read this
page, so update the table above by hand.

The plugin has no Claude Code hooks, and none of this needs them. Checks before a commit run through `lefthook.yml` in
the repo root. See [Hooks](plugin/HOOKS.md) and [Before a commit](mcp/PRE-COMMIT.md).
