# Log

## Attempt 1 (attempt-1.muga = solution.muga)
Commands: `./bin/muga check solution.muga` (printed nothing), then many runs on fresh copies
of `base/` (photos/ with depth 0-3, dup/ and dup2/ for conflicts), covering normal, --dry-run,
existing target, two files to same target, `to` with `/`, from == to, empty to, bad 4th arg, 2 args.
All behaved as the task describes. No compile error, no run-time error from muga in the program.

The only muga message seen came from my own test script (my mistake, I passed the directory twice in a way that
shell quoting in a script file broke; it was not a program error):

```
muga: unexpected argument `IMG_`; the arguments of the program go after `--`
```
Odd: the same command typed directly worked, and a shell function worked. I did not find the cause (probably my script);
the message did not tell me what was wrong in my script. I switched to a shell function. No fix to solution.muga was made.

Fixes used: 0.

## Guide feedback
- Nothing missing for the task. `files.walk`, `split`, `replace`, `rename` and the Err-from-main rule for exit 1 were all clear.
- Slight guesses: that building all changes before renaming is the right way to get "rename nothing" (the JSON example hints at it);
  that "A new path is the path of an existing file" should be checked against all walked paths including ones that are renamed.
- There is no string slicing, so I had to rebuild the directory part from `chars()`; the guide explains this pattern, fine.
- The "unexpected argument" message above is unexplained for the case of a script; unclear whether it comes from muga.
