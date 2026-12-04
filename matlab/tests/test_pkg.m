function test_pkg(folder)
    % TEST_PKG Build and install without using checkout paths for package calls.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                             fullfile(root, 'matlab', 'tests'), folder);
        command = ['XDG_CONFIG_HOME=', shell_quote(fullfile(folder, 'config')), ...
                   ' XDG_DATA_HOME=', shell_quote(fullfile(folder, 'data')), ...
                   ' octave --no-gui --no-window-system --norc --quiet --eval ', ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, output);
        return;
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), ...
                        fullfile(root, 'target', 'matlab', 'ricemath_fluidtwophase_mex.mex'));
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-fluidtwophase');
    gateway = which('ricemath_fluidtwophase_mex');
    assert(strncmp(gateway, folder, length(folder)), 'Gateway must come from temporary prefix');
    phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
    assert(ricemath.fluidtwophase.homogeneous_density(0, phases), 1000);
    pkg('uninstall', '-local', 'ricemath-fluidtwophase');
end

function quoted = shell_quote(value)
    % SHELL_QUOTE Preserve literal paths and expressions in the child shell.
    quoted = ['''', strrep(value, '''', '''"''"'''), ''''];
end

%!test
%! test_pkg();
