"""The tabs that the bench opens in the browser of the phone, and how it closes them.

The browser answers its debugging port through adb. A tab is closed there by its address,
which holds the secret of a session: nothing that the bench did not open can match."""
import json
import shlex
import urllib.request

OPEN = "am start -a android.intent.action.VIEW -d {address} -p {browser} > /dev/null"
SOCKET, ANY = "localabstract:{name}", "tcp:0"
LIST, CLOSE = "http://127.0.0.1:{port}/json/list", "http://127.0.0.1:{port}/json/close/{tab}"


def named(socket, address):
    """What the bench records for a tab: the debugging socket of its browser, its address."""
    return f"{socket} {address}"


def show(phone, address):
    """Open an address in the browser of the phone, in front."""
    phone.shell(OPEN.format(address=shlex.quote(address), browser=shlex.quote(phone.device["browser"])))


def close(phone, recorded):
    """Close every tab whose address starts with the recorded one. A browser that no longer
    runs has no tab; the debugging port is given back whatever happens."""
    socket, _, address = recorded.partition(" ")
    if not phone.shell(f"pidof {shlex.quote(phone.device['browser'])} || true"):
        return
    port, patience = phone.call("forward", ANY, SOCKET.format(name=socket)), phone.device["command_seconds"]
    try:
        with urllib.request.urlopen(LIST.format(port=port), timeout=patience) as answer:
            shown = json.load(answer)
        for tab in shown:
            if str(tab.get("url", "")).startswith(address):
                urllib.request.urlopen(CLOSE.format(port=port, tab=tab["id"]), timeout=patience).close()
    finally:
        phone.call("forward", "--remove", f"tcp:{port}")
