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
%! assert(sort(ricemath.fluidtwophase.functions()), sort(names(:)));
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
%! value = ricemath.fluidtwophase.equilibrium_quality(-0.0, 0, 1);
%! assert(typecast(value, 'uint64'), typecast(-0.0, 'uint64'));
%! assert(size(ricemath.fluidtwophase.equilibrium_quality(zeros(0, 3), 0, 1)), [0, 3]);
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

%!test
%! % Expected bits are read from one native Rust fixture_results run by the gate.
%! native = strsplit(fileread(getenv('RICEMATH_FLUID_TWOPHASE_RESULTS')), '\n');
%! names = {'zivi_void_fraction', 'friction_gradient', 'equilibrium_quality'};
%! for index = 1:numel(names)
%!     for precision = {'f64', 'f32'}
%!         file = 'fixtures/values.tsv';
%!         if strcmp(precision{1}, 'f32')
%!             file = 'fixtures/values_f32.tsv';
%!         end
%!         fixture = strsplit(fileread(fullfile('tests', file)), '\n');
%!         rows = find(strncmp(fixture, [names{index}, char(9)], length(names{index}) + 1));
%!         row = rows(ceil(numel(rows) / 2));
%!         location = sprintf('%s:%d', file, row);
%!         found = false;
%!         for line = native
%!             columns = strsplit(line{1}, char(9));
%!             if numel(columns) ~= 8 || ~strcmp(columns{2}, precision{1}) || ...
%!                ~strcmp(columns{4}, location) || ~strcmp(columns{7}, '0')
%!                 continue;
%!             end
%!             values = hex2num(char(strsplit(columns{5})));
%!             expected = hex2num(columns{6});
%!             integer = 'uint64';
%!             if strcmp(precision{1}, 'f32')
%!                 values = single(values);
%!                 expected = single(expected);
%!                 integer = 'uint32';
%!             end
%!             args = num2cell(values);
%!             if index == 1
%!                 phases = ricemath.fluidtwophase.phases_new(args{2:5});
%!                 args = {args{1}, phases};
%!             end
%!             call = str2func(['ricemath.fluidtwophase.', names{index}]);
%!             assert(typecast(call(args{:}), integer), typecast(expected, integer));
%!             found = true;
%!             break;
%!         end
%!         assert(found);
%!     end
%! end
