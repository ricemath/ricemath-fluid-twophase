function test_replay()
    % TEST_REPLAY Compare every native reference row through a public wrapper.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FLUID_TWOPHASE_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_TWOPHASE_RESULTS must name the native results file');
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    source = fileread(fullfile(root, 'wasm', 'src', 'lib.rs'));
    catalog = regexp(source, 'FUNCTION_NAMES[^=]*= \[([^;]+)\];', 'tokens', 'once');
    names = regexp(catalog{1}, 'c"([a-z_0-9]+)"', 'tokens');
    names = cellfun(@(name) name{1}, names, 'UniformOutput', false);
    bound = setdiff(ricemath.fluidtwophase.functions(), {'version', 'functions', 'phases_new'});
    assert(sort(names(:)), sort(bound(:)));
    calls = cell(size(names));
    parameters = cell(size(names));
    for index = 1:numel(names)
        calls{index} = str2func(['ricemath.fluidtwophase.', names{index}]);
        wrapper = fileread(fullfile(root, 'matlab', 'generated', '+ricemath', ...
                                    '+fluidtwophase', [names{index}, '.m']));
        signature = regexp(wrapper, '\(([^)]*)\)', 'tokens', 'once');
        parameters{index} = strsplit(signature{1}, ', ');
    end
    lines = strsplit(strtrim(fileread(path)), '\n');
    [count, differences, seen] = replay_lines(lines, calls, parameters, names);
    assert(all(seen(:)), 'Every function and precision must have a reference row');
    fprintf('Octave replay: %d rows, %d functions, %d differences\n', ...
            count, numel(names), differences);
    assert(differences, 0, 'Fixture differences (first ten shown above)');
end

function [count, differences, seen] = replay_lines(lines, calls, parameters, names)
    % The END record must be last and must count all R records.
    count = 0;
    differences = 0;
    seen = false(2, numel(names));
    for line = 1:numel(lines) - 1
        columns = strsplit(lines{line}, char(9));
        assert(numel(columns), 8, 'R line must have eight columns');
        assert(columns{1}, 'R');
        precision = find(strcmp(columns{2}, {'f64', 'f32'}));
        assert(isscalar(precision), 'Unknown precision');
        index = str2double(columns{3}) + 1;
        assert(index >= 1 && index <= numel(names) && index == fix(index));
        seen(precision, index) = true;
        values = hex2num(char(strsplit(columns{5}, ' ')));
        if precision == 2
            values = single(values);
        end
        args = public_args(values, parameters{index});
        [result, err] = calls{index}(args{:});
        [bits, status, field] = outcome(result, err);
        if ~strcmp(bits, columns{6}) || status ~= str2double(columns{7}) || ...
           ~strcmp(field, columns{8})
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s (%s): expected %s/%s/%s, got %d/%s/%s\n', ...
                        line, names{index}, columns{4}, columns{7}, columns{6}, ...
                        columns{8}, status, bits, field);
            end
        end
        count = count + 1;
    end
    ending = regexp(lines{end}, '^END ([0-9]+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing final END count');
    assert(count, str2double(ending{1}), 'Row count must equal END');
end

function args = public_args(values, parameters)
    % Pack raw phase properties without validating them before the wrapper call.
    args = cell(size(parameters));
    fields = {'rho_liquid', 'rho_gas', 'mu_liquid', 'mu_gas'};
    offset = 1;
    for index = 1:numel(parameters)
        if strncmp(parameters{index}, 'phases', 6)
            phase = struct();
            for field = 1:numel(fields)
                phase.(fields{field}) = values(offset + field - 1);
            end
            args{index} = phase;
            offset = offset + 4;
        else
            args{index} = values(offset);
            offset = offset + 1;
        end
    end
    assert(offset, numel(values) + 1, 'All reference arguments must be consumed');
end

function [bits, status, field] = outcome(result, err)
    % A dash denotes an absent value, including the field on no_value errors.
    bits = '-';
    status = 0;
    field = '-';
    if isempty(err)
        bits = strjoin(cellstr(num2hex(double(result(:)))), ' ');
    else
        assert(isempty(result));
        status = err.status;
        assert(err.code, status);
        assert(err.set, 0);
        assert(any(mod(status, 256) == [1, 2]), 'Fixture kind needs an error-form test');
        assert(ischar(err.reason) && ~isempty(err.reason));
        if ~isempty(err.field)
            field = err.field;
        end
    end
end

%!test
%! test_replay();

%!test
%! variable = 'RICEMATH_FLUID_TWOPHASE_RESULTS';
%! original = getenv(variable);
%! restore = onCleanup(@() setenv(variable, original));
%! setenv(variable, '');
%! try
%!     test_replay();
%!     error('Expected an unset-variable failure');
%! catch caught
%!     assert(~isempty(strfind(caught.message, variable)));
%! end
