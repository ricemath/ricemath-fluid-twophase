Implement the assigned CPAN loader and standalone distribution work within the authorized file set.
Read the plan, provenance, gate, and Perl package before changing behavior.
Start with loader and distribution regression tests, then implement discovery and metadata.
Validate focused Perl checks and the declared full gate without network or publishing.
Found discovery in FFI.pm and the legacy override spelling; preserve that spelling while adding the requested name. Replay tests 02 and 03 also need standalone skips before module loading.
