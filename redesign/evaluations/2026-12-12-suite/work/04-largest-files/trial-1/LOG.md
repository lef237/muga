# LOG

## Attempt 1 (attempt-1.muga = final solution.muga)
Commands: `./bin/muga check solution.muga` (no output, exit 0); `./bin/muga run solution.muga --read input/ -- input 4` and with N = 100, 0, x, -3, 99999999999999999999, 1, and with 1 or 3 arguments.
Input: input/ with a.txt, b.txt (6 bytes each, tie), data.bin (non-UTF-8, 3 bytes), sub/c.log, sub/zero (empty), sub/deep/big.dat (5000), empty_dir.
Compile errors: none. Run-time errors: only the intended ones on stderr, exit 1, nothing on stdout:
```
error: usage: largest <dir> <n>
error: N must be 1 or more
error: N is not a whole number: `x`
```
(Messages were my own; no muga error needed a guess.) Output for N=4 was correct: big.dat 5000, a.txt 6, b.txt 6, data.bin 3.
No fixes were needed.

Note: a huge N (beyond Int) is rejected as "not a whole number" since to_int gives None; the task is silent on it.

## Guide feedback
- Nothing was missing or misleading. The guide's `files.size` note about non-text files and the sort_by/record examples covered everything.
- Minor: it is not stated whether `files.walk` lists empty files (it does, "every regular file") or skips empty directories; I assumed regular files only, which held.
- Minor: `for i in 0..n` with `if i < n` was needed since there is no slice/take; guide does say lists lack most operations, so it was clear.
