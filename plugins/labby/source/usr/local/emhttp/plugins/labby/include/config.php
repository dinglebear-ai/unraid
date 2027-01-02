<?php
// Unraid webGUI authenticates access and enforces its CSRF token on POST.
// This endpoint also validates the token and accepts only fixed operations.
declare(strict_types=1);

function labby_defaults(): array {
    return ['SERVICE'=>'disabled','RUNTIME'=>'managed','HTTP_HOST'=>'127.0.0.1','HTTP_PORT'=>'8765'];
}
function labby_validate(array $settings): void {
    if (array_diff_key($settings, labby_defaults()) || array_diff_key(labby_defaults(), $settings)) {
        throw new InvalidArgumentException('Unknown or missing setting');
    }
    foreach ($settings as $value) {
        if (!is_string($value)) throw new InvalidArgumentException('Settings must be strings');
    }
    if (!in_array($settings['SERVICE'], ['enabled','disabled'], true) ||
        !in_array($settings['RUNTIME'], ['managed','external'], true) ||
        $settings['HTTP_HOST'] !== '127.0.0.1' ||
        !preg_match('/^[1-9][0-9]{0,4}$/D', $settings['HTTP_PORT']) ||
        (int)$settings['HTTP_PORT'] > 65535) {
        throw new InvalidArgumentException('Invalid gateway settings');
    }
}
function labby_read(string $path): array {
    $settings = labby_defaults();
    if (is_link($path)) throw new RuntimeException('Unsafe settings path');
    if (!file_exists($path)) return $settings;
    if (!is_file($path) || filesize($path) > 4096) throw new RuntimeException('Invalid settings file');
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    if ($lines === false) throw new RuntimeException('Cannot read settings');
    $seen = [];
    foreach ($lines as $line) {
        if ($line === '' || str_starts_with($line, '#')) continue;
        if (!preg_match('/^([A-Z_]+)=([A-Za-z0-9.]+)$/D', $line, $match) ||
            isset($seen[$match[1]]) || !array_key_exists($match[1], $settings)) {
            throw new RuntimeException('Invalid settings file');
        }
        $seen[$match[1]] = true;
        $settings[$match[1]] = $match[2];
    }
    labby_validate($settings);
    return $settings;
}
function labby_save(string $dir, array $changes): void {
    if (is_link($dir) || (!is_dir($dir) && !mkdir($dir, 0700, true))) throw new RuntimeException('Cannot access gateway settings');
    $path = $dir.'/labby.cfg';
    $lockpath = $dir.'/settings.lock';
    if (is_link($lockpath)) throw new RuntimeException('Unsafe settings lock');
    $lock = fopen($lockpath, 'c');
    if ($lock === false) throw new RuntimeException('Cannot open settings lock');
    $tmp = null;
    try {
        if (!flock($lock, LOCK_EX)) throw new RuntimeException('Cannot lock settings');
        if (!$changes || array_diff_key($changes, labby_defaults())) throw new InvalidArgumentException('Unknown or missing setting');
        $old = labby_read($path);
        $next = array_replace($old, $changes);
        labby_validate($next);
        if ($next['RUNTIME'] !== $old['RUNTIME'] &&
            (file_exists($dir.'/owner-id') || is_link($dir.'/owner-id') ||
             file_exists(dirname($dir).'/incus-runtime/leases/labby.json'))) {
            throw new InvalidArgumentException('Cannot switch runtime while a gateway is retained');
        }
        $content = '';
        foreach ($next as $key=>$value) $content .= $key.'='.$value."\n";
        $tmp = tempnam($dir, '.settings.');
        if ($tmp === false || realpath(dirname($tmp)) !== realpath($dir) ||
            !chmod($tmp, 0600) || file_put_contents($tmp, $content) !== strlen($content) ||
            !rename($tmp, $path)) throw new RuntimeException('Cannot save gateway settings');
        $tmp = null;
    } finally {
        if (is_string($tmp) && is_file($tmp)) unlink($tmp);
        fclose($lock);
    }
}
function labby_csrf_valid(mixed $provided, string $file): bool {
    $vars = is_file($file) ? parse_ini_file($file) : false;
    $expected = is_array($vars) ? ($vars['csrf_token'] ?? '') : '';
    return is_string($expected) && $expected !== '' && is_string($provided) && hash_equals($expected, $provided);
}
function labby_service(string $operation): array {
    if (!in_array($operation, ['status','start','stop','restart'], true)) throw new InvalidArgumentException('Unknown service operation');
    $pipes = [];
    $process = proc_open(['/usr/local/emhttp/plugins/labby/scripts/rc.labby', $operation],
        [0=>['file','/dev/null','r'],1=>['pipe','w'],2=>['file','/dev/null','w']], $pipes);
    if (!is_resource($process)) throw new RuntimeException('Gateway operation unavailable');
    $stdout = stream_get_contents($pipes[1], 16385);
    fclose($pipes[1]);
    $code = proc_close($process);
    if ($code !== 0 || !is_string($stdout) || strlen($stdout)>16384) {
        throw new RuntimeException('Gateway operation failed; refresh status before retrying');
    }
    $result = json_decode($stdout, true, 16, JSON_THROW_ON_ERROR);
    if (!is_array($result) || !isset($result['health'], $result['configured'])) throw new RuntimeException('Gateway status unavailable');
    return $result;
}
if (defined('LABBY_CONFIG_LIBRARY_ONLY')) return;
header('Content-Type: application/json; charset=utf-8');
header('Cache-Control: no-store');
try {
    $method = $_SERVER['REQUEST_METHOD'] ?? '';
    if ($method === 'GET') {
        $result = labby_service('status');
    } elseif ($method === 'POST') {
        if (!labby_csrf_valid($_POST['csrf_token'] ?? null, '/usr/local/emhttp/state/var.ini')) {
            http_response_code(403);
            echo json_encode(['error'=>'Invalid CSRF token']);
            return;
        }
        $raw = $_POST['payload'] ?? null;
        if (!is_string($raw) || strlen($raw) > 4096) throw new InvalidArgumentException('Invalid payload');
        $payload = json_decode($raw, true, 8, JSON_THROW_ON_ERROR);
        if (!is_array($payload)) throw new InvalidArgumentException('Invalid payload');
        if (($payload['action'] ?? null) === 'save' && count($payload) === 2 && is_array($payload['changes'] ?? null)) {
            $operationDir = '/var/run/labby-gateway';
            if (is_link($operationDir) || (!is_dir($operationDir) && !mkdir($operationDir, 0700))) {
                throw new RuntimeException('Gateway operation state unavailable');
            }
            $operationPath = $operationDir.'/operation.lock';
            if (is_link($operationPath)) throw new RuntimeException('Unsafe operation lock');
            $operationLock = fopen($operationPath, 'c');
            if ($operationLock === false) throw new RuntimeException('Gateway operation lock unavailable');
            try {
                if (!flock($operationLock, LOCK_EX | LOCK_NB)) {
                    throw new RuntimeException('Gateway operation in progress');
                }
                labby_save('/boot/config/plugins/labby', $payload['changes']);
            } finally {
                fclose($operationLock);
            }
            $result = labby_service('status');
        } elseif (($payload['action'] ?? null) === 'service' && count($payload) === 2 &&
                  in_array($payload['op'] ?? null, ['start','stop','restart'], true)) {
            set_time_limit(0);
            $result = labby_service($payload['op']);
        } else {
            throw new InvalidArgumentException('Unknown gateway action');
        }
    } else {
        http_response_code(405);
        echo json_encode(['error'=>'Method not allowed']);
        return;
    }
    echo json_encode($result, JSON_THROW_ON_ERROR);
} catch (InvalidArgumentException|JsonException $error) {
    http_response_code(400);
    echo json_encode(['error'=>'Invalid gateway settings or action']);
} catch (Throwable $error) {
    http_response_code(503);
    echo json_encode(['error'=>'Gateway operation unavailable; refresh status before retrying']);
}
