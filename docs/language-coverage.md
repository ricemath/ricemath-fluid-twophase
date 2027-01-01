# Language coverage

Each language folder of this library should have each function of the C header. The check `tools/check_language_functions.py` compares the names. A function that a language cannot have, or has under a name that the check cannot see, is in the table below with its reason. Functions that are not written yet are in `tools/language_gaps/LANGUAGE.txt` (one file for each language); other tasks write them, and that list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
<<<<<<< HEAD
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
=======
| ada | phases_new | the name is Properties.New_Phases |
| excel | phases_new | The worksheet API takes four numeric cells as a phase range; a cell cannot hold the C phases record. Each calculation validates the supplied properties. |
| excel-xll | phases_new | The worksheet API takes four numeric cells as a phase range; a cell cannot hold the C phases record. Each calculation validates the supplied properties. |
>>>>>>> a79f5e66ba4af210ee0d3f146607bd352e1eb658
| r | phases_new | the name is phases |
