"""The tests that try to refute a conjecture on the recorded data, one file per branch.

    exactness       same tokens as the references
    browser_speed   WebGPU against BitGPU
    browser_levers  KV sharing, calibration, fused passes
    native          processor kernels
    memory          KV cache and byte counts
    hybrid          4B, 9B and 27B on the phone and the desktop
    method          what every comparison takes for granted
    phone           native kernels measured on the phone, read in their validation records
    trials          measurements made for the tree after its first pass
"""
REGISTRY = {}


def check(name):
    def bind(function):
        if name in REGISTRY:
            raise KeyError(f"two tests are named {name}")
        REGISTRY[name] = function
        return function
    return bind


from . import (browser_levers, browser_speed, exactness, hybrid, memory,  # noqa: E402,F401
               method, native, phone, trials)
