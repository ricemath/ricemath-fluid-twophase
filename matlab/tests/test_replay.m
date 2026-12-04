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
    text = strtrim(fileread(path));
    [ending, start] = regexp(text, 'END ([0-9]+)$', 'tokens', 'start', 'once');
    assert(~isempty(ending), 'Missing final END count');
    columns = textscan(text(1:start - 1), '%s%s%f%s%s%s%f%s', ...
                       'Delimiter', char(9), 'Whitespace', '', 'EndOfLine', '\n');
    count = numel(columns{1});
    assert(count, str2double(ending{1}), 'Row count must equal END');
    assert(all(strcmp(columns{1}, 'R')), 'Expected R records');
    assert(all(ismember(columns{2}, {'f64', 'f32'})), 'Unknown precision');
    assert(all(ismember(columns{3}, 0:numel(names) - 1)), 'Unknown function id');
    differences = [];
    for precision = {'f64', 'f32'}
        for index = 1:numel(names)
            rows = find(strcmp(columns{2}, precision{1}) & columns{3} == index - 1);
            assert(~isempty(rows), 'Every function and precision must have a reference row');
            failed = replay_group(columns, rows, calls{index}, parameters{index}, precision{1});
            differences = [differences; failed(:)];
        end
    end
    differences = sort(differences);
    for line = differences(1:min(10, numel(differences)))'
        fprintf('difference: line %d %s (%s)\n', ...
                line, names{columns{3}(line) + 1}, columns{4}{line});
    end
    fprintf('Octave replay: %d rows, %d functions, %d differences\n', ...
            count, numel(names), numel(differences));
    assert(isempty(differences), 'Fixture differences (first ten shown above)');
end

function failed = replay_group(columns, rows, call, parameters, precision)
    % Batch successful scalar cases, keeping each error call independent.
    failed = [];
    success = rows(columns{7}(rows) == 0);
    individual = rows(columns{7}(rows) ~= 0);
    if ~isempty(success)
        values = input_values(columns{5}(success), precision);
        args = public_args(values, parameters);
        [result, err] = call(args{:});
        if isempty(err)
            assert(numel(result), numel(success), 'One result is required per reference row');
            bits = cellstr(num2hex(double(result(:))));
            failed = success(~strcmp(bits, columns{6}(success)) | ...
                             ~strcmp(columns{8}(success), '-'));
        else
            individual = rows;
        end
    end
    for row = individual(:)'
        values = input_values(columns{5}(row), precision);
        args = public_args(values, parameters);
        [result, err] = call(args{:});
        [bits, status, field] = outcome(result, err);
        if ~strcmp(bits, columns{6}{row}) || status ~= columns{7}(row) || ...
           ~strcmp(field, columns{8}{row})
            failed(end + 1) = row;
        end
    end
end

function values = input_values(inputs, precision)
    % Decode full 64-bit words, including NaNs and signed zero, without hex2dec.
    words = strsplit(strjoin(inputs, ' '), ' ');
    values = reshape(hex2num(char(words)), [], numel(inputs))';
    if strcmp(precision, 'f32')
        values = single(values);
    end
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
                phase.(fields{field}) = values(:, offset + field - 1);
            end
            args{index} = phase;
            offset = offset + 4;
        else
            args{index} = values(:, offset);
            offset = offset + 1;
        end
    end
    assert(offset, size(values, 2) + 1, 'All reference arguments must be consumed');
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
        kind = mod(status, 256);
        assert(any(kind == [1, 2]), 'Fixture kind needs an error-form test');
        names = {'invalid_input', 'no_value'};
        assert(err.kind_name, names{kind});
        assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; ...
                                            'code'; 'set'; 'field'; 'reason'}));
        assert(ischar(err.reason) && ~isempty(err.reason));
        if kind == 1
            assert(err.message, ['invalid input ', err.field, ': ', err.reason]);
        else
            assert(err.message, ['no value: ', err.reason]);
        end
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
