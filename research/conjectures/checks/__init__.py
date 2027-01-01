"""The tests that try to refute a conjecture on the recorded data, one file per branch.

A test returns what it read, as evidence.found: every reading with its labels and whether it holds
what the conjecture forbids. It never returns a verdict: evidence.judge weighs the readings.

    exactness       same tokens as the references
    witness         the WebGPU witness of the 4B and the 9B, read in the tables of its page
    executor        the WebGPU executor of the engine on the same requests, read in the same way
    browser_speed   WebGPU against BitGPU
    browser_levers  KV sharing, calibration, fused passes
    native          processor kernels
    memory          KV cache and byte counts
    horizonkv       the KV caches of HorizonKV on the real weights
    hybrid          4B, 9B and 27B on the phone and the desktop
    method          what every comparison takes for granted
    native_card     the engine on a graphics card without a browser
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


from . import (browser_levers, browser_speed, exactness, executor, horizonkv,  # noqa: E402,F401
               hybrid, memory, method, native, native_card, phone, trials, witness)
