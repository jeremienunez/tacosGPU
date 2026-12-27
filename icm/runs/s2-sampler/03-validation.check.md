fail: native ARM64 execution has not yet been verified for this patch
The local x86-64, WASI, release and cross-target checks are recorded in
03-validation.md. Run the core and pinned model jobs on native ARM64
for the candidate commit before opening delivery. The passing checks of
9feb411 cover only the earlier text slice.
