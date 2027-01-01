<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

$page = file_get_contents(__DIR__ . '/../README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page has no in-preparation line');
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $word) {
    check(!str_contains($page, $word), "the page does not name $word");
}
check(str_contains($page, '## Release notes'), 'the page has Release notes');

// One table line for each supported function, also bulk and batch calls.
$names = array_unique(headerFunctions());
foreach ($names as $name) {
    if (deferredNumberForm($name, $names)) {
        continue;
    }
    [$base] = classify($name);
    if (in_array($base, ['error_kind', 'error_kind_name', 'version', 'note_text'], true)) {
        continue;
    }
    check(str_contains($page, '| `' . camel($base) . '` |'), "the page table has no line for $name");
}

// The example and its output.
check(preg_match('/## Example\s+```php\n(.*?)```\s+Output:\s+```\n(.*?)```/s', $page, $m) === 1,
    'the page has an example with its output');
if (isset($m[1])) {
    $line = "require __DIR__ . '/vendor/autoload.php';";
    check(str_contains($m[1], $line), 'the example loads the Composer autoloader');
    $dir = repoRoot() . '/target/php';
    is_dir($dir) || mkdir($dir, 0777, true);
    $file = $dir . '/example.php';
    file_put_contents($file, str_replace($line, "require '" . repoRoot() . "/php/src/autoload.php';", $m[1]));
    [$exit, $out] = runPhp([$file], ['RICEMATH_FLUID_TWOPHASE_LIB' => libraryPath()]);
    check($exit === 0, "the example exits with 0: $out");
    check(trim($out) === trim($m[2]), 'the example prints the output of the page, got: ' . trim($out));
}
finish('page');
