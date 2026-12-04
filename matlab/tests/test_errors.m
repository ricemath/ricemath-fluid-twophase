function test_errors()
    % TEST_ERRORS Check both public output forms and caller-owned error detail.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
%! [result, err] = ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.code, err.status);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'x');
%! assert(err.reason, 'outside its interval');
%! assert(err.message, 'invalid input x: outside its interval');
%! assert(err.set, 0);
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; ...
%!                                   'code'; 'set'; 'field'; 'reason'}));
%! try
%!     result = ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
%!     error('Expected a C status exception');
%! catch caught
%!     assert(caught.identifier, 'ricemath:fluidtwophase:invalid_input');
%!     assert(caught.message, err.message);
%! end

%!test
%! phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
%! [result, err] = ricemath.fluidtwophase.lockhart_martinelli_xtt(0, phases);
%! assert(isempty(result));
%! assert(err.status, 2);
%! assert(err.code, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.field, '');
%! assert(err.set, 0);
%! assert(err.message, ['no value: ' err.reason]);
%! try
%!     result = ricemath.fluidtwophase.lockhart_martinelli_xtt(0, phases);
%!     error('Expected a C status exception');
%! catch caught
%!     assert(caught.identifier, 'ricemath:fluidtwophase:no_value');
%!     assert(caught.message, err.message);
%! end

%!test
%! [phases, err] = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
%! assert(isempty(err));
%! [result, err] = ricemath.fluidtwophase.homogeneous_void_fraction([0, 1], phases);
%! assert(result, [0, 1]);
%! assert(isempty(err));
%! phases.mu_gas = single(NaN);
%! [result, err] = ricemath.fluidtwophase.homogeneous_void_fraction([0, 1], phases);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.field, 'mu_gas');
%! assert(err.message, 'invalid input mu_gas: must be finite');
%! [result, err] = ricemath.fluidtwophase.version();
%! assert(ischar(result) && isempty(err));

%!test
%! % Both precisions report phase validation before invalid quality input.
%! for precision = {'double', 'single'}
%!     phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
%!     phases.rho_gas = cast(Inf, precision{1});
%!     [result, err] = ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
%!     assert(isempty(result));
%!     assert(err.status, 513);
%!     assert(err.field, 'rho_gas');
%!     assert(err.reason, 'must be finite');
%!     assert(err.message, 'invalid input rho_gas: must be finite');
%!     try
%!         ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
%!         error('Expected a C status exception');
%!     catch caught
%!         assert(caught.identifier, 'ricemath:fluidtwophase:invalid_input');
%!         assert(caught.message, err.message);
%!     end
%! end

%!test
%! % A failed array call returns no partial result and does not retain error state.
%! for precision = {'double', 'single'}
%!     phases = ricemath.fluidtwophase.phases_new( ...
%!         cast(1000, precision{1}), 1, 0.001, 0.00001);
%!     [result, err] = ricemath.fluidtwophase.lockhart_martinelli_xtt([0.5, 0], phases);
%!     assert(isempty(result));
%!     assert(err.kind_name, 'no_value');
%!     assert(err.status, 2);
%!     assert(err.set, 0);
%!     assert(err.field, '');
%!     assert(err.message, ['no value: ', err.reason]);
%!     try
%!         result = ricemath.fluidtwophase.lockhart_martinelli_xtt([0.5, 0], phases);
%!         error('Expected a C status exception');
%!     catch caught
%!         assert(caught.identifier, 'ricemath:fluidtwophase:no_value');
%!         assert(caught.message, err.message);
%!     end
%!     [result, err] = ricemath.fluidtwophase.martinelli_parameter( ...
%!         cast(1, precision{1}), cast(1, precision{1}));
%!     assert(result, cast(1, precision{1}));
%!     assert(isempty(err));
%! end
