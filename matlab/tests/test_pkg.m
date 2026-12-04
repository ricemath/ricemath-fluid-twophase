function test_pkg()
    % TEST_PKG Build and install without using checkout paths for package calls.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    folder = tempname();
    mkdir(folder);
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    cleanup = onCleanup(@() restore_package(folder, saved_path, prefix, archprefix, list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_fluidtwophase_mex'));
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_fluidtwophase_mex')));
    clear ricemath_fluidtwophase_mex ricemath_fluidtwophase_call;
    pkg('load', 'ricemath-fluidtwophase');
    gateway = which('ricemath_fluidtwophase_mex');
    assert(strncmp(gateway, folder, length(folder)), 'Gateway must come from temporary prefix');
    phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
    assert(ricemath.fluidtwophase.homogeneous_density(0, phases), 1000);
    pkg('uninstall', '-local', 'ricemath-fluidtwophase');
end

function restore_package(folder, saved_path, prefix, archprefix, list)
    % RESTORE_PACKAGE Restore process settings even after a failed assertion.
    clear ricemath_fluidtwophase_mex ricemath_fluidtwophase_call;
    path(saved_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! test_pkg();
