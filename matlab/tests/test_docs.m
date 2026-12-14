function test_docs(document)
    % TEST_DOCS Check the documented script, output lines, and public names.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    blocks = regexp(document, '```matlab\n(.*?)```', 'tokens');
    assert(any(cellfun(@(block) strcmp(block{1}, script), blocks)), ...
           'Document MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s*```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing documented example output');
    actual = evalc('eval(script)');
    wanted = strsplit(expected{1}, '\n', 'collapsedelimiters', false);
    found = strsplit(actual, '\n', 'collapsedelimiters', false);
    assert(numel(found), numel(wanted), 'Example output line count differs');
    for index = 1:numel(wanted)
        assert(strcmp(found{index}, wanted{index}), ...
               sprintf('Example output line %d differs: expected "%s", got "%s"', ...
                       index, wanted{index}, found{index}));
    end
    pairs = regexp(document, ...
                   '```matlab\n((?:(?!```).)*)```\s*```text\n((?:(?!```).)*)```', 'tokens');
    assert(numel(pairs) >= 40, 'Too few example and output pairs in the document');
    for index = 1:numel(pairs)
        shown = evalc(pairs{index}{1});
        assert(strcmp(shown, pairs{index}{2}), ...
               sprintf('Example %d differs: expected "%s", got "%s"', ...
                       index, pairs{index}{2}, shown));
    end
    old = pwd();
    restore = onCleanup(@() cd(old));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(document, ['`', name{1}, '`'])), ...
               ['Document omits function ', name{1}]);
    end
end

%!test
%! test_docs();

%!test
%! root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! offset = strfind(document, marker) + length(marker);
%! mutated = [document(1:offset), strrep(document(offset + 1:end), ...
%!            'homogeneous_void_fraction:', 'changed_output:')];
%! caught = false;
%! try
%!     test_docs(mutated);
%! catch err
%!     caught = ~isempty(strfind(err.message, 'Example output line 1 differs'));
%! end
%! assert(caught, 'Changed documented output must fail and identify line 1');
