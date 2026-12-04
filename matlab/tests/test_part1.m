function test_part1()
    % TEST_PART1 Gateway dispatch, Rust bits, shapes, errors and coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.fluidtwophase.version(), version{1}));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! for index = 1:numel(names)
%!     assert(exist(fullfile(root, 'matlab', 'generated', '+ricemath', ...
%!                           '+fluidtwophase', [names{index}, '.m']), 'file'), 2);
%! end

%!test
%! value = ricemath.fluidtwophase.equilibrium_quality([0; 0.5], 0, [1, 2, 4]);
%! assert(size(value), [2, 3]);
%! assert(value, [0, 0, 0; 0.5, 0.25, 0.125]);
%! value = ricemath.fluidtwophase.martinelli_parameter(single([4, 9]), single(1));
%! assert(isa(value, 'single'));
%! assert(value, single([2, 3]));
%! phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
%! assert(sort(fieldnames(phases)), sort({'rho_liquid'; 'rho_gas'; 'mu_liquid'; 'mu_gas'}));
%! assert(ricemath.fluidtwophase.homogeneous_density(0, phases), 1000);

%!test
%! try
%!     ricemath.fluidtwophase.equilibrium_quality(NaN, 0, 1);
%!     error('test:missing_error', 'Expected an invalid input');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:fluidtwophase:invalid_input'));
%!     assert(~isempty(strfind(err.message, 'enthalpy')));
%! end
