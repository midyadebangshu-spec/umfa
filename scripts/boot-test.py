#!/usr/bin/env python3
"""Boot an ISO in QEMU (UEFI, no disk) and save a screenshot every minute.
Usage: boot-test.py ISO OUTDIR [MINUTES]"""
import json, os, shutil, socket, subprocess, sys, time

iso, out = sys.argv[1], os.path.abspath(sys.argv[2])
minutes = int(sys.argv[3]) if len(sys.argv) > 3 else 10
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
try:
    for minute in range(1, minutes + 1):
        time.sleep(60)
        if vm.poll() is not None:
            sys.exit(f"QEMU exited early with code {vm.returncode}")
        print(minute, qmp("screendump", filename=f"{out}/minute-{minute:02d}.png", format="png"), flush=True)
finally:
    vm.kill()
