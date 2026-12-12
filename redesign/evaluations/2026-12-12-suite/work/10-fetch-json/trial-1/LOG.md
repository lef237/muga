# Log

## Attempt 1
Commands: `./bin/muga check solution.muga` (no output), then `./bin/muga run solution.muga --exec curl -- file://.../api/<f>.json` for issues, empty, bad (labels[1] is a number), notjson, missing, and a run with no argument.
Compile errors: none. Run-time errors (all intended failures, exit 1):
```
error: issues[0].labels[1] is not a string
```
```
error: file:///.../api/notjson.json is not JSON
  caused by: line 1, column 1: expected a value, found `nope`; ...
  kind: InvalidData
```
```
error: cannot fetch file:///.../api/missing.json
  caused by: `curl` exited with status 37: curl: (37) Couldn't open file ...
```
```
error: usage: issues <address>
```
Changes: none needed. These messages were the expected behavior; no guessing.
Fixes used: 0.

## Guide feedback
Nothing missing. The "JSON From A Command" example and the `--` note matched this task almost exactly. Small points: it was a guess that stdout stays empty on failure only because lines are built first (the guide says so, fine); "stand-alone `Option` match on string states" needs if/else, which the guide states. Minor: the unused-variable rule makes `let mut` handling slightly fiddly, but it was clear.
