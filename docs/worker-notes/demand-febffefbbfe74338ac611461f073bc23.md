Continue the existing X39 bindings and preserve the accepted API and fixture coverage.
Read repository rules and expansion status, then reproduce the retained Python replay and thread failures.
Repair only the affected bindings or tests and run focused checks followed by tools/gate.sh.
Reproduced all three retained failures: replay lacks numbers 47–59; added the 13 scalar bindings to both Python backends, stubs and replay coverage.
