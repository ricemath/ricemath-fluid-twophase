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
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), ...
                        fullfile(root, 'target', 'matlab', 'ricemath_fluidtwophase_mex.mex'));
    assert(exist(archive, 'file'), 2);
    contents = fullfile(folder, 'contents');
    untar(archive, contents);
    metadata = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(metadata, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    assert(~isempty(strfind(cargo, ['version = "', version{1}, '"'])));
    licence = fileread(fullfile(root, 'LICENSE-MIT'));
    copyright = regexp(licence, 'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(metadata, ['Author: ', copyright])));
    assert(~isempty(strfind(metadata, ['Maintainer: ', copyright])));
    package = fullfile(contents, ['ricemath-fluidtwophase-', version{1}]);
    for name = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, name{1})), fileread(fullfile(root, name{1})));
    end
    index = fileread(fullfile(package, 'INDEX'));
    generated = dir(fullfile(package, 'inst', '+ricemath', '+fluidtwophase', '*.m'));
    for entry = generated'
        assert(~isempty(strfind(index, ['ricemath.fluidtwophase.', entry.name(1:end - 2)])));
    end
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

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! original = path();
%! cleanup = onCleanup(@() path(original));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! caught = false;
%! try
%!     build_pkg(fullfile(root, 'matlab', 'pkg', 'forbidden-output'), ...
%!               which('ricemath_fluidtwophase_mex'));
%! catch err
%!     caught = ~isempty(strfind(err.message, 'outside the checkout'));
%! end
%! assert(caught);
%! assert(~exist(fullfile(root, 'matlab', 'pkg', 'forbidden-output'), 'dir'));
