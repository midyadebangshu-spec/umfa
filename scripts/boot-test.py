#!/usr/bin/env python3
"""Boot an ISO in QEMU (UEFI, no disk) and save a screenshot every minute.
After minute 3 it clicks "Try" on the welcome screen to reach the live desktop, and at the
end it opens the app menu.
Usage: boot-test.py ISO OUTDIR [MINUTES]"""
import json, os, shutil, socket, subprocess, sys, time

iso, out = sys.argv[1], os.path.abspath(sys.argv[2])
minutes = int(sys.argv[3]) if len(sys.argv) > 3 else 10
TRY_AFTER = 3
# Centre of the "Try" button on the 1280x800 welcome screen
TRY_BUTTON = (546, 555)
os.makedirs(out, exist_ok=True)
kvm = os.access("/dev/kvm", os.R_OK | os.W_OK)
print("hardware acceleration:", "yes" if kvm else "NO (expect a very slow boot)", flush=True)
shutil.copy("/usr/share/OVMF/OVMF_VARS_4M.fd", "/tmp/vars.fd")
sock = "/tmp/qmp.sock"
vm = subprocess.Popen([
    "qemu-system-x86_64", "-machine", "q35", "-m", "4096", "-smp", "2",
    *(["-enable-kvm", "-cpu", "host"] if kvm else ["-cpu", "max"]),
    "-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd",
    "-drive", "if=pflash,format=raw,file=/tmp/vars.fd",
    "-cdrom", iso, "-vga", "virtio", "-display", "none",
    "-device", "qemu-xhci", "-device", "usb-tablet",  # absolute pointer for clicking
    "-qmp", f"unix:{sock},server=on,wait=off",
])
for _ in range(60):
    if os.path.exists(sock):
        break
    time.sleep(1)
s = socket.socket(socket.AF_UNIX)
s.connect(sock)
f = s.makefile("rw")
f.readline()  # greeting

def qmp(command, **arguments):
    f.write(json.dumps({"execute": command, "arguments": arguments}) + "\n")
    f.flush()
    while True:
        reply = json.loads(f.readline())
        if "return" in reply or "error" in reply:
            return reply

qmp("qmp_capabilities")

def click(x, y):
    axes = [{"type": "abs", "data": {"axis": a, "value": int(v * 32767 / size)}}
            for a, v, size in (("x", x, 1280), ("y", y, 800))]
    print("move", qmp("input-send-event", events=axes), flush=True)
    time.sleep(1)
    for down in (True, False):
        qmp("input-send-event", events=[{"type": "btn", "data": {"button": "left", "down": down}}])
        time.sleep(0.2)

def shot(name):
    print(name, qmp("screendump", filename=f"{out}/{name}.png", format="png"), flush=True)

try:
    for minute in range(1, minutes + 1):
        if minute == 1:  # catch the boot menu and splash, which last only seconds
            for second in range(4, 61, 4):
                time.sleep(4)
                shot(f"early-{second:02d}s")
        else:
            time.sleep(60)
        if vm.poll() is not None:
            sys.exit(f"QEMU exited early with code {vm.returncode}")
        shot(f"minute-{minute:02d}")
        if minute == TRY_AFTER:
            click(*TRY_BUTTON)
    qmp("send-key", keys=[{"type": "qcode", "data": "meta_l"}])
    time.sleep(20)
    shot("app-menu")
finally:
    vm.kill()
