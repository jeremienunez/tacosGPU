pass
The 18 tests of CJ01 to CJ06 and the four test files of the study pass on Linux x86-64 under
Python 3.10, 3.11 and 3.14, and the check passes on the branch. Nineteen planted faults
each made a test fail. `verdicts.csv` is the baseline's, byte for byte. No code file
passes 200 lines: `gate.py` holds 183.
Not run: the workflow on GitHub, Python 3.12, and any Rust command; no file of the
workspace changed.
