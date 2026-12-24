function [result, err] = ricemath_fluidtwophase_call(name, varargin)
    % RICEMATH_FLUIDTWOPHASE_CALL Expand phases and broadcast real numeric arrays.
    % Copyright (c) 2026 Kevin J. Rice
    args = expand_phases(varargin);
    if ~all(cellfun(@isnumeric, args))
        % A nonnumeric argument: pass structs on to the gateway, which checks them.
        [result, err] = ricemath_fluidtwophase_mex(name, args{:});
        if nargout < 2 && ~isempty(err)
            error(['ricemath:fluidtwophase:', err.kind_name], '%s', err.message);
        end
        return
    end
    shape = 0;
    precision = 'double';
    for index = 1:numel(args)
        value = args{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            error('ricemath:fluidtwophase:invalid_input', ...
                  'Inputs must be full real floating arrays');
        end
        if isa(value, 'single')
            precision = 'single';
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(args)
        args{index} = cast(bsxfun(@times, args{index}, ones(size(shape))), precision);
    end
    [result, err] = ricemath_fluidtwophase_mex(name, args{:});
    if nargout < 2 && ~isempty(err)
        error(['ricemath:fluidtwophase:', err.kind_name], '%s', err.message);
    end
end

function args = expand_phases(inputs)
    % Replace each phases struct by its four fields.
    args = {};
    fields = {'rho_liquid', 'rho_gas', 'mu_liquid', 'mu_gas'};
    for index = 1:numel(inputs)
        value = inputs{index};
        if isstruct(value) && isscalar(value) && all(isfield(value, fields))
            for field = 1:numel(fields)
                args{end + 1} = value.(fields{field});
            end
        else
            args{end + 1} = value;
        end
    end
end
