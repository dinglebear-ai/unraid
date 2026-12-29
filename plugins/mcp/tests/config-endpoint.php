<?php

declare(strict_types=1);

define('UNRAID_MCP_CONFIG_LIBRARY_ONLY', true);
require __DIR__ . '/../source/usr/local/emhttp/plugins/unraid-mcp/include/config.php';

$case = $argv[1] ?? '';
if ($case === 'unsafe-noauth') {
    validate_env([
        'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
        'UNRAID_RMCP_HOST' => '0.0.0.0',
        'UNRAID_RMCP_PORT' => '40010',
        'UNRAID_RMCP_AUTH_MODE' => 'bearer',
        'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'true',
        'UNRAID_NOAUTH' => 'false',
    ]);
    fwrite(STDERR, "unsafe no-auth configuration was accepted
");
    exit(1);
}
if ($case === 'missing-api-key') {
    validate_startable_env([
        'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
        'UNRAID_RMCP_HOST' => '127.0.0.1',
        'UNRAID_RMCP_PORT' => '40010',
        'UNRAID_RMCP_AUTH_MODE' => 'bearer',
        'UNRAID_RMCP_TOKEN' => 'test-token',
        'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'false',
    ]);
    fwrite(STDERR, "startable config accepted a missing API key" . PHP_EOL);
    exit(1);
}
if ($case === 'invalid-projection') {
    validate_env([
        'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
        'UNRAID_RMCP_HOST' => '127.0.0.1',
        'UNRAID_RMCP_PORT' => '40010',
        'UNRAID_RMCP_PROJECTION' => 'split',
        'UNRAID_RMCP_AUTH_MODE' => 'bearer',
        'UNRAID_RMCP_TOKEN' => 'test-token',
        'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'false',
    ]);
    fwrite(STDERR, "invalid projection was accepted" . PHP_EOL);
    exit(1);
}
if ($case === 'incomplete-oauth') {
    validate_env([
        'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
        'UNRAID_RMCP_HOST' => '127.0.0.1',
        'UNRAID_RMCP_PORT' => '40010',
        'UNRAID_RMCP_AUTH_MODE' => 'oauth',
        'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'false',
        'UNRAID_NOAUTH' => 'false',
        'UNRAID_RMCP_PUBLIC_URL' => 'http://mcp.example.com',
    ]);
    fwrite(STDERR, "incomplete OAuth configuration was accepted
");
    exit(1);
}
if ($case === 'invalid-host-wildcard') {
    validate_redirect_uri_patterns('https://foo*bar.example.com/oauth/callback');
    fwrite(STDERR, "partial host wildcard was accepted
");
    exit(1);
}
if ($case === 'invalid-switch') {
    split_changes(['HOST_HELPER' => 'enabled"; id']);
    fwrite(STDERR, "invalid helper switch was accepted" . PHP_EOL);
    exit(1);
}
if ($case === 'invalid-redirect') {
    validate_env([
        'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
        'UNRAID_RMCP_HOST' => '127.0.0.1',
        'UNRAID_RMCP_PORT' => '40010',
        'UNRAID_RMCP_AUTH_MODE' => 'oauth',
        'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'false',
        'UNRAID_RMCP_PUBLIC_URL' => 'https://mcp.example.com',
        'UNRAID_RMCP_GOOGLE_CLIENT_ID' => 'client-id',
        'UNRAID_RMCP_GOOGLE_CLIENT_SECRET' => 'client-secret',
        'UNRAID_RMCP_AUTH_ADMIN_EMAIL' => 'admin@example.com',
        'UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS' => 'http://grok.com/connectors/oauth/callback',
    ]);
    fwrite(STDERR, "insecure hosted OAuth redirect was accepted
");
    exit(1);
}

function expect_same(mixed $expected, mixed $actual, string $message): void
{
    if ($expected !== $actual) {
        fwrite(STDERR, $message . PHP_EOL);
        fwrite(STDERR, 'expected: ' . var_export($expected, true) . PHP_EOL);
        fwrite(STDERR, 'actual:   ' . var_export($actual, true) . PHP_EOL);
        exit(1);
    }
}

$tmp = tempnam(sys_get_temp_dir(), 'unraid-mcp-env-');
if ($tmp === false) {
    throw new RuntimeException('could not create temp env file');
}

$values = [
    'PLAIN' => 'hello world',
    'APOSTROPHE' => "Jake's server",
    'BACKSLASH' => 'C:\server\path',
    'SHELL_TEXT' => '$(not-a-command) still-text',
];
write_env($tmp, $values);
expect_same($values, read_env($tmp), 'dotenv values did not round-trip');
$serialized = (string) file_get_contents($tmp);
if (!str_contains($serialized, "APOSTROPHE='Jake'\\''s server'")) {
    fwrite(STDERR, 'apostrophe was not serialized with POSIX shell quoting' . PHP_EOL);
    exit(1);
}
file_put_contents($tmp, "BAD;KEY='must-not-survive'" . PHP_EOL, FILE_APPEND);
expect_same(false, array_key_exists('BAD;KEY', read_env($tmp)), 'invalid dotenv key was preserved');
@unlink($tmp);

$valid = [
    'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
    'UNRAID_RMCP_HOST' => '127.0.0.1',
    'UNRAID_RMCP_PORT' => '40010',
    'UNRAID_RMCP_PROJECTION' => 'atomic',
    'UNRAID_RMCP_AUTH_MODE' => 'bearer',
    'UNRAID_RMCP_TOKEN' => 'test-token',
    'UNRAID_API_SKIP_TLS_VERIFY' => 'false',
    'UNRAID_MCP_TAILSCALE_SERVE' => 'false',
    'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'false',
    'UNRAID_NOAUTH' => 'false',
    'RUST_LOG' => 'info',
    'UNRAID_RMCP_ENABLED_TOOLS' => 'array,docker',
];
validate_env($valid);
$validOauth = [
    'UNRAID_API_URL' => 'http://127.0.0.1/graphql',
    'UNRAID_RMCP_HOST' => '127.0.0.1',
    'UNRAID_RMCP_PORT' => '40010',
    'UNRAID_RMCP_AUTH_MODE' => 'oauth',
    'UNRAID_RMCP_DISABLE_HTTP_AUTH' => 'false',
    'UNRAID_RMCP_PUBLIC_URL' => 'https://mcp.example.com',
    'UNRAID_RMCP_GOOGLE_CLIENT_ID' => 'client-id',
    'UNRAID_RMCP_GOOGLE_CLIENT_SECRET' => 'client-secret',
    'UNRAID_RMCP_AUTH_ADMIN_EMAIL' => 'admin@example.com',
    'UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS' => 'https://grok.com/connectors/oauth/callback,https://*.example.com/oauth/*',
];
validate_env($validOauth);
validate_redirect_uri_patterns('https://[::1]/oauth/callback');
expect_same(true, is_valid_bind_host('tower.local'), 'valid hostname was rejected');
expect_same(false, is_valid_bind_host('127.999.1.1'), 'invalid dotted numeric address was accepted');
expect_same(true, is_loopback_host('127.42.1.9'), '127/8 loopback was not recognized');
expect_same(true, is_loopback_host('[::1]'), 'IPv6 loopback was not recognized');
expect_same(false, process_is_runraid_server(getmypid()), 'PHP test process was mistaken for runraid serve');
expect_same(false, in_array('UNRAID_MCP_GOOGLE_JWT_SIGNING_KEY', REVEALABLE_SECRET_KEYS, true), 'legacy JWT key became browser-revealable');
expect_same(true, in_array('UNRAID_RMCP_TOKEN', REVEALABLE_SECRET_KEYS, true), 'bearer token must remain copyable');
expect_same(
    true,
    in_array('UNRAID_RMCP_AUTH_ALLOWED_REDIRECT_URIS', ALLOWED_KEYS, true),
    'OAuth redirect allowlist must be configurable from the settings endpoint',
);
expect_same(true, in_array('UNRAID_RMCP_PROJECTION', ALLOWED_KEYS, true), 'projection must be persistable by the settings UI');

// The settings UI posts form fields so local_prepend.php sees csrf_token (#497).
expect_same(
    '{"action":"stats"}',
    request_body_json(['payload' => '{"action":"stats"}'], ''),
    'form payload field must carry the JSON action',
);
expect_same('{"action":"save"}', request_body_json([], '{"action":"save"}'), 'raw JSON body must remain accepted');
expect_same('raw', request_body_json(['payload' => ['nested']], 'raw'), 'non-string payload must fall back to the raw body');

// The host helper's switches live in a file of their own.
$switchFile = tempnam(sys_get_temp_dir(), 'unraid-mcp-switches-');
if ($switchFile === false) {
    throw new RuntimeException('could not create temp switches file');
}
$allOff = ['HOST_HELPER' => 'false', 'HOST_HELPER_DISK_USAGE' => 'false'];
expect_same($allOff, read_switches($switchFile . '.missing'), 'missing switches must read as off');
write_switches($switchFile, ['HOST_HELPER' => 'true', 'HOST_HELPER_DISK_USAGE' => 'false']);
expect_same("HELPER=\"enabled\"\nDISK_USAGE=\"disabled\"\n", file_get_contents($switchFile), 'switches were not written as the helper reads them');
expect_same(['HOST_HELPER' => 'true', 'HOST_HELPER_DISK_USAGE' => 'false'], read_switches($switchFile), 'switches did not round-trip');
expect_same('0600', substr(sprintf('%o', fileperms($switchFile)), -4), 'switches must be private to root');
file_put_contents($switchFile, 'HELPER="yes"' . PHP_EOL . 'DISK_USAGE="true"' . PHP_EOL);
expect_same($allOff, read_switches($switchFile), 'only the exact word may switch something on');
@unlink($switchFile);
expect_same(
    [['UNRAID_RMCP_ALLOW_HOST_ACTIONS' => 'true'], ['HOST_HELPER' => 'true']],
    split_changes(['UNRAID_RMCP_ALLOW_HOST_ACTIONS' => 'true', 'HOST_HELPER' => 'true']),
    'helper switches must never reach the MCP server settings',
);
expect_same([], array_intersect(array_keys(SWITCHES), ALLOWED_KEYS), 'a helper switch is also an MCP server setting');

echo "Unraid MCP config endpoint tests passed\n";
