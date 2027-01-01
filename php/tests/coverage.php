<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

$names = array_unique(headerFunctions());
check(count($names) > 0, 'the headers list functions; found none');

$wrapper = '';
foreach (glob(__DIR__ . '/../src/*.php') as $file) {
    $wrapper .= file_get_contents($file);
}
$reasons = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) as $line) {
    [$name, $reason] = array_pad(explode("\t", $line, 2), 2, '');
    check(trim($reason) !== '', "not-in-this-package.tsv: no reason for $name");
    check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
    $reasons[$name] = $reason;
}
// A suffix alone must not hide a function that has no plain counterpart.
check(!deferredNumberForm('rm_fluidtwophase_slip_ratio', $names),
    'slip_ratio is a plain function, not a deferred ratio form');
check(!deferredNumberForm('rm_fluidtwophase_unbound_i64', $names),
    'an unbound integer form is not excluded by its suffix');
check(!deferredNumberForm('rm_fluidtwophase_slip_ratio_i64', []),
    'an integer form needs its plain function in the header');
$called = 0;
foreach ($names as $name) {
    deferredNumberForm($name, $names);
    if (str_contains($wrapper, "'$name'")) {
        $called++;
    } else {
        check(isset($reasons[$name]), "function $name has no PHP call and no line in not-in-this-package.tsv");
    }
}
check($called > 0, 'the wrapper calls no function');
echo 'functions in the headers: ', count($names), ', called by the wrapper: ', $called,
    ', left out with a reason: ', count($reasons), "\n";
finish('coverage');
