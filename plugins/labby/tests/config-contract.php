<?php
declare(strict_types=1);
define('LABBY_CONFIG_LIBRARY_ONLY', true);
require __DIR__.'/../source/usr/local/emhttp/plugins/labby/include/config.php';
function check(bool $condition): void {
    if (!$condition) throw new RuntimeException('Fixture assertion failed');
}
function rejected(callable $callback): void {
    try { $callback(); } catch (InvalidArgumentException|RuntimeException $error) { return; }
    throw new LogicException('Expected rejection');
}
$dir = sys_get_temp_dir().'/labby-config-'.bin2hex(random_bytes(8));
mkdir($dir, 0700);
try {
    $path = $dir.'/labby.cfg';
    check(labby_read($path) === labby_defaults());
    labby_save($dir, ['SERVICE'=>'enabled','HTTP_PORT'=>'9000']);
    check(labby_read($path)['HTTP_PORT'] === '9000');
    rejected(fn()=>labby_save($dir, ['HTTP_PORT'=>'0']));
    rejected(fn()=>labby_save($dir, ['HTTP_HOST'=>'0.0.0.0']));
    rejected(fn()=>labby_save($dir, ['EXTRA'=>'value']));
    rejected(fn()=>labby_save($dir, ['SERVICE'=>true]));
    touch($dir.'/owner-id');
    rejected(fn()=>labby_save($dir, ['RUNTIME'=>'external']));
    check(labby_read($path)['RUNTIME'] === 'managed');
    file_put_contents($path, "SERVICE=enabled\nSERVICE=disabled\n");
    rejected(fn()=>labby_read($path));
    file_put_contents($dir.'/var.ini', "csrf_token=abc123\n");
    check(labby_csrf_valid('abc123',$dir.'/var.ini'));
    check(!labby_csrf_valid('wrong',$dir.'/var.ini'));
    check(!labby_csrf_valid([], $dir.'/var.ini'));
    echo "Config fixtures passed\n";
} finally {
    foreach (glob($dir.'/*') as $file) unlink($file);
    rmdir($dir);
}
