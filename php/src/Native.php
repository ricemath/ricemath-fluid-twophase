<?php

declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** The link to the C library: the loader, the type conversion and the error check. */
final class Native
{
    public const LIB_ENV = 'RICEMATH_FLUID_TWOPHASE_LIB';

    private static ?\FFI $ffi = null;

    /** Return the FFI object. The first call loads the C library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    /** Return the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_fluid_twophase_capi.dll',
            'Darwin' => 'libricemath_fluid_twophase_capi.dylib',
            default => 'libricemath_fluid_twophase_capi.so',
        };
    }

    /** Return the places that the loader tries, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv(self::LIB_ENV);
        if (is_string($env) && $env !== '') {
            $list[self::LIB_ENV . '=' . $env] = $env;
        }
        $local = dirname(__DIR__) . '/lib/' . self::fileName();
        $list['php/lib: ' . $local] = $local;
        $list['system search: ' . self::fileName()] = self::fileName();
        return $list;
    }

    private static function load(): \FFI
    {
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new FluidTwophaseException(ErrorKind::Library, 'cannot read declarations.h');
        }
        $tried = [];
        foreach (self::candidates() as $label => $path) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $label . ' (' . $e->getMessage() . ')';
            }
        }
        $text = 'cannot load the C library ricemath-fluid-twophase-capi. Tried: ' . implode('; ', $tried)
            . '. Set ' . self::LIB_ENV . ' to the full path of ' . self::fileName()
            . ', and set ffi.enable to 1 or preload.';
        throw new FluidTwophaseException(ErrorKind::Library, $text);
    }

    /** Return the version text of the C library. */
    public static function version(): string
    {
        return self::text(self::ffi()->{'rm_fluidtwophase_version'}());
    }

    private static function text(mixed $value): string
    {
        return is_string($value) ? $value : \FFI::string($value);
    }

    /** Check a status. Throw the exception when it is not 0. */
    public static function check(int $status, mixed $detail): void
    {
        if ($status === 0) {
            return;
        }
        $kind = ErrorKind::fromStatus($status);
        $position = ($status >> 8) - 1;
        $set = $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $message = $kind->name . ($position >= 0 ? " at input $position" : '')
            . ($field !== '' ? " (field $field)" : '') . ($reason !== '' ? ": $reason" : '');
        throw new FluidTwophaseException(
            $kind,
            $message,
            $position,
            $field,
            $reason,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }

    private static function fail(string $message): never
    {
        throw new FluidTwophaseException(ErrorKind::InvalidInput, $message);
    }

    private static function convert(\FFI $ffi, bool $f32, array $args): array
    {
        $out = [];
        foreach ($args as $arg) {
            $out[] = match (true) {
                $arg instanceof Phases => self::phases($ffi, $arg, $f32),
                $arg instanceof Measured => self::measuredIn($ffi, $arg, $f32),
                $arg instanceof MeasuredPhases => self::measuredPhases($ffi, $arg, $f32),
                default => $arg,
            };
        }
        return $out;
    }

    private static function phases(\FFI $ffi, Phases $p, bool $f32): mixed
    {
        $c = $ffi->new($f32 ? 'rm_fluidtwophase_phases_f32[1]' : 'rm_fluidtwophase_phases[1]');
        $c[0]->rho_liquid = $p->rhoLiquid;
        $c[0]->rho_gas = $p->rhoGas;
        $c[0]->mu_liquid = $p->muLiquid;
        $c[0]->mu_gas = $p->muGas;
        return $c;
    }

    private static function measuredIn(\FFI $ffi, Measured $m, bool $f32): mixed
    {
        $c = $ffi->new($f32 ? 'rm_measured_f32' : 'rm_measured');
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    private static function measuredPhases(\FFI $ffi, MeasuredPhases $p, bool $f32): mixed
    {
        $c = $ffi->new($f32 ? 'rm_fluid_twophase_phases_f32_u[1]' : 'rm_fluid_twophase_phases_u[1]');
        foreach (['rho_liquid' => $p->rhoLiquid, 'rho_gas' => $p->rhoGas,
            'mu_liquid' => $p->muLiquid, 'mu_gas' => $p->muGas] as $name => $m) {
            $c[0]->$name->value = $m->value;
            $c[0]->$name->std_dev = $m->stdDev;
        }
        return $c;
    }

    private static function invoke(string $fn, bool $f32, string $outType, array $args): mixed
    {
        $ffi = self::ffi();
        $out = $ffi->new($outType . '[1]');
        $detail = $ffi->new('rm_fluidtwophase_error_detail[1]');
        $all = [...self::convert($ffi, $f32, $args), $out, $detail];
        $status = $ffi->$fn(...$all);
        self::check($status, $detail[0]);
        return $out;
    }

    /** Call a function with a real result. */
    public static function real(string $fn, bool $f32, array $args): float
    {
        return (float) self::invoke($fn, $f32, $f32 ? 'float' : 'double', $args)[0];
    }

    /** Call phases_new. */
    public static function phasesOut(string $fn, bool $f32, array $args): Phases
    {
        $o = self::invoke($fn, $f32, 'rm_fluidtwophase_phases' . ($f32 ? '_f32' : ''), $args);
        $r = $o[0];
        return new Phases($r->rho_liquid, $r->rho_gas, $r->mu_liquid, $r->mu_gas);
    }

    /** Call a measured function. */
    public static function measured(string $fn, bool $f32, array $args): MeasuredResult
    {
        $o = self::invoke($fn, $f32, 'rm_measured_out' . ($f32 ? '_f32' : ''), $args);
        $r = $o[0];
        return self::result($r->value, $r->std_dev, (int) $r->note, null);
    }

    private static function result(float $value, float $stdDev, int $note, ?array $gradient): MeasuredResult
    {
        $text = $note === 0 ? null : self::text(self::ffi()->{'rm_fluidtwophase_note_text'}($note));
        return new MeasuredResult($value, $stdDev, $note, $text, $gradient);
    }

    /** Call a propagate function with arrays of inputs. */
    public static function propagate(
        string $fn,
        bool $f32,
        int $n,
        array $values,
        array $stdDevs,
        ?array $corr,
        bool $gradient,
    ): MeasuredResult {
        if (count($values) !== $n || count($stdDevs) !== $n) {
            self::fail("$fn needs $n values and $n standard deviations");
        }
        $flat = $corr === null ? null : self::flatten($corr);
        if ($flat !== null && count($flat) !== $n * $n) {
            self::fail("$fn needs a correlation matrix of $n by $n numbers");
        }
        $ffi = self::ffi();
        $t = $f32 ? 'float' : 'double';
        $cv = self::vector($ffi, $t, $values);
        $cs = self::vector($ffi, $t, $stdDevs);
        $cc = $flat === null ? null : self::vector($ffi, $t, $flat);
        $ov = $ffi->new("{$t}[1]");
        $os = $ffi->new("{$t}[1]");
        $on = $ffi->new('int32_t[1]');
        $og = $gradient ? $ffi->new("{$t}[$n]") : null;
        $detail = $ffi->new('rm_fluidtwophase_error_detail[1]');
        $status = $ffi->$fn($cv, $cs, $cc, $ov, $os, $on, $og, $detail);
        self::check($status, $detail[0]);
        $grad = null;
        if ($og !== null) {
            $grad = [];
            for ($i = 0; $i < $n; $i++) {
                $grad[] = (float) $og[$i];
            }
        }
        return self::result((float) $ov[0], (float) $os[0], (int) $on[0], $grad);
    }

    private static function flatten(array $matrix): array
    {
        $flat = [];
        array_walk_recursive($matrix, static function (mixed $v) use (&$flat): void {
            $flat[] = $v;
        });
        return $flat;
    }

    private static function vector(\FFI $ffi, string $type, array $numbers): mixed
    {
        $c = $ffi->new($type . '[' . count($numbers) . ']');
        $i = 0;
        foreach ($numbers as $number) {
            $c[$i++] = (float) $number;
        }
        return $c;
    }
}
