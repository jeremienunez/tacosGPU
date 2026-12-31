# One order of checks, one read

`536d7b6` holds the scenarios and four tests, all seen failing on the code of `495a934`;
`3354311` is the correction.

- `command.rs`: the settings that the file does not bound, then the budget, are judged before
  the file is opened. The bound of the context, then the plan, come from one directory.
- `budget.rs`: `Directory` holds the bytes that were read and checked. It is dropped before the
  loader takes the whole file.

What changes for a caller: a context longer than the file declares, given with a second fault,
is now reported by that second fault, since the first one takes a read of the file. With a
budget that is too small, the code is 1 and no longer 2. The hybrid path already did so.
A context that is absent or zero is still refused after one read: the message quotes the length
of the file.
