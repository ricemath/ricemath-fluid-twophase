function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave binary package outside the source checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    mex_file = canonicalize_file_name(mex_file);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'A built MEX file is required');
    % Resolve the existing ancestor before creating anything, including symlinks.
    candidate = make_absolute_filename(out_dir);
    ancestor = candidate;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    resolved = canonicalize_file_name(ancestor);
    assert(~strcmp(resolved, root) && ...
           ~strncmp(resolved, [root, filesep()], length(root) + 1), ...
           'Package output must be outside the checkout');
    mkdir(candidate);
    stage = tempname(candidate);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    package = ['ricemath-fluidtwophase-', strtrim(version{1})];
    folder = fullfile(stage, package);
    mkdir(folder);
    inst = fullfile(folder, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), folder);
    for licence = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, licence{1}), folder);
    end
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(folder, 'COPYING'));
    old = pwd();
    restore = onCleanup(@() cd(old));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'Cannot list the generated API');
    index = fopen(fullfile(folder, 'INDEX'), 'w');
    assert(index >= 0, 'Cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-fluidtwophase >> Gas-liquid two-phase pipe flow\n');
    fprintf(index, 'Fluid flow\n');
    for name = strsplit(strtrim(names))
        fprintf(index, '  ricemath.fluidtwophase.%s\n', name{1});
    end
    clear close_index;
    archive = fullfile(candidate, [package, '.tar.gz']);
    tar(archive, {package}, stage);
end
