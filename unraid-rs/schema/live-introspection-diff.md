# Unraid's published schema and a real server

- Saved: 2026-07-23T20:14:58Z
- From: the real Unraid server that `runraid` works with
- Saved in: `schema/live-introspection.json`
- Compared with: `schema/unraid-schema.graphql`
- Compared: what each part is called, takes, and gives back
- Result: the published schema still fits. The real server has 17
  more types, and fields that plugins added

The comparison covers the top-level operations, types, what fields give back,
their arguments, input fields, enum values, interfaces, and
unions. Everything in the published schema is in the real server's schema, unchanged.
Descriptions, order, default values, and directives
are left out, because a server can't be asked for all of those.

What only the real server has comes from the Incus plugin: starting, stopping, and running commands in
jails, building images, builder presets, package
search, whether Homebrew is installed, and Incus settings. It stays
in the saved copy, so later changes still show up. It isn't
added to `schema/unraid-schema.graphql`. That file must stay an
exact copy of Unraid's published schema, or comparing it with new versions would
mean nothing.

Unraid plans to remove 4 `skipCache` arguments for Docker, on `containers`, `networks`,
`organizer`, and `portConflicts`. They are in both schemas. An earlier
comparison said they were gone, because it
didn't ask for arguments that are going away. The saved copy
was made with `includeDeprecated: true`.

To save it again and compare:

```bash
just schema-live-capture
just schema-live-diff
```

The daily `.github/workflows/schema-drift.yml` job does the same when
the repo has its own `UNRAID_API_URL` and `UNRAID_API_KEY` secrets.
Without them, it gives a warning and only checks the published schema.
Do not use a real server's admin key for CI.
