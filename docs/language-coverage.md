# Language coverage

Each language folder of this library should have each function of the C header. The check `tools/check_language_functions.py` compares the names. A function that a language cannot have, or has under a name that the check cannot see, is in the table below with its reason. Functions that are not written yet are in `tools/language_gaps/LANGUAGE.txt` (one file for each language); other tasks write them, and that list only becomes shorter.

| language | function | reason |
| --- | --- | --- |
| ada | phases_new | the name is Properties.New_Phases |
| excel | phases_new | The worksheet API takes four numeric cells as a phase range; a cell cannot hold the C phases record. Each calculation validates the supplied properties. |
| excel-xll | phases_new | The worksheet API takes four numeric cells as a phase range; a cell cannot hold the C phases record. Each calculation validates the supplied properties. |
| r | phases_new | the name is phases |
