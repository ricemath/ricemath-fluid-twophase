Start: gate fails 'fpm not installed'. Investigate tools/gate.sh and fpm use.
fpm absent on this host (gate.sh:33 requires it; gate-setup.sh:14 installs via pip). Offline, cannot install; weakening gate forbidden. No code change. Stopping.
