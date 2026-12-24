function test_uncertain()
    % TEST_UNCERTAIN Scalar structs with value and std_dev through the same-name wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function args = reference_arguments(name, flat, fraction)
%!    % Build the argument list of a reference row: measured numbers, phases as one struct.
%!    text = fileread(fullfile(fileparts(fileparts(fileparts(mfilename('fullpath')))), ...
%!        'matlab', 'generated', '+ricemath', '+fluidtwophase', [name, '.m']));
%!    names = strsplit(regexp(text, '\(([^)]*)\)', 'tokens', 'once'){1}, ', ');
%!    args = {};
%!    phase_fields = {'rho_liquid', 'rho_gas', 'mu_liquid', 'mu_gas'};
%!    for index = 1:numel(names)
%!        if strncmp(names{index}, 'phases', 6)
%!            phases = struct();
%!            for field = 1:4
%!                phases.(phase_fields{field}) = struct('value', flat(field), ...
%!                    'std_dev', fraction * abs(flat(field)));
%!            end
%!            flat = flat(5:end);
%!            args{end + 1} = phases;
%!        else
%!            args{end + 1} = struct('value', flat(1), 'std_dev', fraction * abs(flat(1)));
%!            flat = flat(2:end);
%!        end
%!    end
%!endfunction

%!test
%! % Reference rows: value, independent std_dev and gradient in argument order.
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! path = fullfile(root, 'tests', 'data', 'uncertain_reference.tsv');
%! lines = strsplit(strtrim(fileread(path)), "\n");
%! warning('off', 'ricemath:fluidtwophase:near_limit');
%! seen = {};
%! for index = 1:numel(lines)
%!     if lines{index}(1) == '#', continue; end
%!     cells = strsplit(lines{index}, "\t");
%!     name = cells{1};
%!     count = str2double(cells{2});
%!     numbers = str2double(cells(3:end));
%!     inputs = numbers(1:count);
%!     expected_value = numbers(count + 1);
%!     expected_grad = numbers(count + 2:2 * count + 1);
%!     fraction = 1e-6;
%!     args = reference_arguments(name, inputs, fraction);
%!     result = ricemath.fluidtwophase.(name)(args{:});
%!     assert(isempty(result.unavailable));
%!     assert(result.value, expected_value, 1e-9 * max(1, abs(expected_value)));
%!     assert(result.gradient, expected_grad, 1e-6 * max(abs(expected_grad)) + 1e-12);
%!     sigma = sqrt(sum((expected_grad .* fraction .* abs(inputs)) .^ 2));
%!     assert(result.std_dev, sigma, 1e-5 * sigma + 1e-300);
%!     seen{end + 1} = name;
%! end
%! bound = setdiff(ricemath.fluidtwophase.functions(), {'version', 'functions', 'phases_new'});
%! assert(isempty(setdiff(unique(seen), bound)));
%! assert(numel(unique(seen)) > 40);

%!test
%! % Zero deviations and all-exact inputs: nominal bits equal the plain call, std_dev 0.
%! exact = ricemath.fluidtwophase.thom_void_fraction(0.3, 20.0);
%! zero = ricemath.fluidtwophase.thom_void_fraction(struct('value', 0.3, 'std_dev', 0), 20.0);
%! assert(typecast(zero.value, 'uint64'), typecast(exact, 'uint64'));
%! assert(zero.std_dev, 0);
%! assert(numel(zero.gradient), 2);

%!test
%! % Invalid inputs name std_dev; struct arrays and out-of-range nominals are rejected.
%! bad = {-1, Inf, NaN};
%! for index = 1:numel(bad)
%!     try
%!         wrong = struct('value', 0.3, 'std_dev', bad{index});
%!         ricemath.fluidtwophase.thom_void_fraction(wrong, 20.0);
%!         error('test:missing_error', 'Expected an invalid input');
%!     catch err
%!         assert(strcmp(err.identifier, 'ricemath:fluidtwophase:invalid_input'));
%!         assert(~isempty(strfind(err.message, 'std_dev')));
%!     end
%! end
%! one = struct('value', 0.3, 'std_dev', 0.01);
%! try
%!     ricemath.fluidtwophase.thom_void_fraction([one, one], 20.0);
%!     error('test:missing_error', 'Expected an invalid input');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:fluidtwophase:invalid_input'));
%! end
%! try
%!     ricemath.fluidtwophase.thom_void_fraction(struct('value', 1.5, 'std_dev', 0.01), 20.0);
%!     error('test:missing_error', 'Expected an invalid input');
%! catch err
%!     assert(strcmp(err.identifier, 'ricemath:fluidtwophase:invalid_input'));
%!     assert(~isempty(strfind(err.message, 'x')));
%! end

%!test
%! % A nominal value inside two std_dev of its limit returns the result and warns near_limit.
%! lastwarn('');
%! warning('on', 'ricemath:fluidtwophase:near_limit');
%! near = struct('value', 0.995, 'std_dev', 0.01);
%! result = ricemath.fluidtwophase.thom_void_fraction(near, 20.0);
%! [~, identifier] = lastwarn();
%! assert(strcmp(identifier, 'ricemath:fluidtwophase:near_limit'));
%! assert(isfinite(result.value) && isfinite(result.std_dev));
