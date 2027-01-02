/** Field metadata drives the whole form — one row per env var. */
export interface FieldDef {
  key: string;
  label: string;
  help: string;
  kind: "text" | "secret" | "toggle" | "select" | "number";
  options?: string[];
  mono?: boolean;
  placeholder?: string;
}

export interface Section {
  title: string;
  collapsed?: boolean;
  col: "a" | "b" | "c";
  gated?: boolean;
  fields: FieldDef[];
}

export const SECTIONS: Section[] = [
  {
    title: "Unraid API",
    col: "a",
    fields: [
      {
        key: "UNRAID_API_URL",
        label: "GraphQL URL",
        help: "The local Unraid GraphQL endpoint. Detected automatically at install.",
        kind: "text",
        mono: true,
        placeholder: "http://127.0.0.1/graphql",
      },
      {
        key: "UNRAID_API_KEY",
        label: "API key",
        help: "Unraid API key. Auto-provisioned at install when possible.",
        kind: "secret",
      },
      {
        key: "UNRAID_API_SKIP_TLS_VERIFY",
        label: "Skip TLS verification",
        help: "Disable certificate verification for the Unraid API. Use only with a trusted private endpoint.",
        kind: "toggle",
      },
      {
        key: "UNRAID_API_CA_BUNDLE",
        label: "CA bundle path",
        help: "Path to a PEM bundle to trust for the Unraid API, e.g. /boot/config/ssl/certs/ca.pem. Prefer this over skipping verification for a private CA.",
        kind: "text",
      },
    ],
  },
  {
    title: "MCP server",
    col: "b",
    fields: [
      {
        key: "UNRAID_RMCP_HOST",
        label: "Bind host",
        help: "0.0.0.0 exposes runraid on all interfaces; bearer authentication protects the endpoint.",
        kind: "text",
        mono: true,
        placeholder: "0.0.0.0",
      },
      {
        key: "UNRAID_RMCP_PORT",
        label: "Port",
        help: "TCP port for the Rust MCP HTTP endpoint.",
        kind: "number",
        placeholder: "40010",
      },
      {
        key: "UNRAID_MCP_TAILSCALE_SERVE",
        label: "Tailscale Serve",
        help: "Publish /mcp on your tailnet as HTTPS using the official Tailscale plugin daemon.",
        kind: "toggle",
      },
      {
        key: "RUST_LOG",
        label: "Log level",
        help: "runraid log verbosity. Logs land in /var/log/unraid-mcp/server.log.",
        kind: "select",
        options: ["trace", "debug", "info", "warn", "error"],
      },
    ],
  },
  {
    title: "Authentication",
    col: "a",
    fields: [
      {
        key: "UNRAID_RMCP_AUTH_MODE",
        label: "Auth mode",
        help: "Bearer uses the static token below. OAuth enables the Google-backed authorization flow.",
        kind: "select",
        options: ["bearer", "oauth"],
      },
      {
        key: "UNRAID_RMCP_TOKEN",
        label: "Bearer token",
        help: "Pre-shared token MCP clients send as Authorization: Bearer <token>. Auto-generated at install.",
        kind: "secret",
      },
      {
        key: "UNRAID_RMCP_DISABLE_HTTP_AUTH",
        label: "Disable HTTP auth",
        help: "Safe only on loopback unless the explicit non-loopback acknowledgement is also enabled.",
        kind: "toggle",
      },
      {
        key: "UNRAID_NOAUTH",
        label: "Allow unauthenticated network bind",
        help: "Explicitly acknowledges that a non-loopback endpoint has no runraid authentication. Use only behind a trusted authenticating gateway.",
        kind: "toggle",
      },
      {
        key: "UNRAID_RMCP_ALLOWED_HOSTS",
        label: "Allowed hosts",
        help: "Optional comma-separated Host header allowlist.",
        kind: "text",
        mono: true,
      },
      {
        key: "UNRAID_RMCP_ALLOWED_ORIGINS",
        label: "Allowed origins",
        help: "Optional comma-separated CORS origin allowlist.",
        kind: "text",
        mono: true,
      },
    ],
  },
  {
    title: "Tool exposure",
    col: "b",
    fields: [
      {
        key: "UNRAID_RMCP_PROJECTION",
        label: "Tool projection",
        help: "Legacy exposes one unraid(action=...) tool. Atomic exposes focused unraid_<action> tools. Both exposes both surfaces during migration.",
        kind: "select",
        options: ["legacy", "atomic", "both"],
      },
      {
        key: "UNRAID_RMCP_ENABLED_TOOLS",
        label: "Enabled tools",
        help: "Optional comma-separated allowlist of action names (for example array,docker) or *, unraid, or unraid.*. Empty exposes all actions not denied below.",
        kind: "text",
        mono: true,
        placeholder: "array,docker,status",
      },
      {
        key: "UNRAID_RMCP_DISABLED_TOOLS",
        label: "Disabled tools",
        help: "Optional comma-separated denylist. Deny selectors win when an action appears in both lists.",
        kind: "text",
        mono: true,
        placeholder: "vm_reset,array_set_state",
      },
      {
        key: "UNRAID_RMCP_HISTORY",
        label: "Keep history",
        help: "Records CPU, memory and disk readings every minute and changes to settings every hour, so MCP clients can ask what changed. It writes to this plugin's appdata folder every minute, which keeps the disk under it awake. Turning it off keeps what was recorded.",
        kind: "toggle",
      },
    ],
  },
  {
    title: "Host helper",
    col: "a",
    fields: [
      {
        key: "HOST_HELPER",
        label: "Run the host helper",
        help: "A small root process that does what the Unraid API can't. It never listens on the network, and does nothing until a switch below is on. The MCP server can't change these switches.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_DISK_USAGE",
        label: "Disk usage",
        help: "Lets the helper add up what fills your disks. It only reads, and it skips sleeping disks unless a request asks for them. Results include share names and the top two levels of folder names in each share.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_SECURITY_CHECK",
        label: "Security check",
        help: "Lets the helper report what is exposed: shares open to guests, a missing root password, remote access, and apps that are privileged, control Docker or listen on your network. It only reads, and never returns a password or its hash.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_UPGRADE_CHECK",
        label: "Upgrade check details",
        help: "Lets the helper add to the upgrade check: the Unraid versions each plugin allows, free space on the boot drive, and whether its start-up file and driver settings were changed. It only reads, and never returns what is in those files.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_CHANGE_LOG",
        label: "Change log of files",
        help: "Lets the helper add the boot drive's settings files to the change log, which needs Keep history too. Values that could be secret are left out. For app templates, passwords and the start-up file it only notes that they were edited.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_MOVER",
        label: "Mover",
        help: "Lets the helper show whether the mover runs, and start and stop it. Starting it is refused while a parity check runs, and while a disk is marked to be emptied.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_SMART",
        label: "Disk self-tests",
        help: "Lets the helper read a disk's SMART report and have a disk test itself. It gives the helper the right to send commands straight to disks.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_SNAPSHOTS",
        label: "Snapshots",
        help: "Lets the helper take snapshots of shares on ZFS and Btrfs, and delete the ones it took. It can't go back to a snapshot.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_BACKUPS",
        label: "App backups",
        help: "Lets the helper back up one app's appdata and template to a share, test backups, and put one back. The app is stopped meanwhile. Backups can hold passwords, so choose a share that no app was given.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_CLEANUP",
        label: "Clean up after removed apps",
        help: "Lets the helper look for appdata folders that nothing uses. It can set one aside, and delete it a day later. In doubt it only reports a folder.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_USER_SCRIPTS",
        label: "Run user scripts",
        help: "Lets the helper run scripts of the User Scripts plugin that you allow one by one below. They run as root.",
        kind: "toggle",
      },
      {
        key: "HOST_HELPER_CREATE_SHARES",
        label: "Create shares",
        help: "Lets the helper make a new share with Unraid's default settings. It can't change or delete a share.",
        kind: "toggle",
      },
      {
        key: "UNRAID_RMCP_ALLOW_HOST_ACTIONS",
        label: "Let MCP clients use it",
        help: "Adds the unraid:host scope to the bearer token above and lets OAuth clients ask for it. Off, no client can reach the helper. It has no effect while HTTP auth is disabled or the server is bound to loopback.",
        kind: "toggle",
      },
    ],
  },
  {
    title: "Google OAuth",
    col: "c",
    gated: true,
    fields: [
      {
        key: "UNRAID_RMCP_PUBLIC_URL",
        label: "Public URL",
        help: "The external HTTPS base URL used for OAuth metadata and callbacks.",
        kind: "text",
        mono: true,
        placeholder: "https://mcp.example.com",
      },
      {
        key: "UNRAID_RMCP_GOOGLE_CLIENT_ID",
        label: "Google client ID",
        help: "OAuth Web application client ID.",
        kind: "text",
        mono: true,
        placeholder: "1234.apps.googleusercontent.com",
      },
      {
        key: "UNRAID_RMCP_GOOGLE_CLIENT_SECRET",
        label: "Google client secret",
        help: "OAuth client secret.",
        kind: "secret",
      },
      {
        key: "UNRAID_RMCP_AUTH_ADMIN_EMAIL",
        label: "Admin email",
        help: "Google account granted the unraid:admin scope. Required in OAuth mode.",
        kind: "text",
        mono: true,
      },
      {
        key: "UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS",
        label: "Hosted client redirect URIs",
        help: "Comma-separated HTTPS redirect URI patterns accepted during dynamic client registration. Exact callback URLs are safest; use wildcards only when a client requires variable paths.",
        kind: "text",
        mono: true,
        placeholder: "https://grok.com/connectors/oauth/callback",
      },
    ],
  },
];
