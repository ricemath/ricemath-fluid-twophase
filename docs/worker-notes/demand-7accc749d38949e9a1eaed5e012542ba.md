Will update the release workflow to use the organization registry token within the publish step.
Will strengthen the release-workflow checker and prove misplaced tokens fail before changing the workflow.
Will preserve all other workflow checks and run the focused Node test plus tools/gate.sh.
The merged change already supplies the requested token workflow and negative tests; a new cross-job regression failed as expected, and the checker now bounds each job separately. Next run all prerequisite tests and the gate.
All 60 prerequisite tests pass, including existing job-level/second-step token rejection and the new different-job regression; the full offline gate is progressing through repository checks.
