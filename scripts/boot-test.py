#!/usr/bin/env python3
"""Boot an ISO in QEMU (UEFI, no disk) and save a screenshot every minute.
After minute 3 it clicks "Try" on the welcome screen to reach the live desktop, and at the
end it opens the app menu. With --diagnose it plugs in an empty USB stick, runs four scripts
inside the desktop and saves what they report as serial.log: boot-screens.sh, which opens the
login and lock screens, Documents with a small PDF, Photos with a few wallpapers and Bring my
files with a made-up Windows drive to be pictured, boot-private.sh, which checks Private DNS and private Wi-Fi addresses, boot-backup.sh, which backs up to the stick, and boot-diagnose.sh.
Usage: boot-test.py ISO OUTDIR [MINUTES] [--diagnose]"""
import json, os, shutil, socket, subprocess, sys, time

diagnose = "--diagnose" in sys.argv
args = [a for a in sys.argv[1:] if a != "--diagnose"]
iso, out = args[0], os.path.abspath(args[1])
minutes = int(args[2]) if len(args) > 2 else 10
TRY_AFTER = 3
# Centre of the "Try" button on the 1280x800 welcome screen
TRY_BUTTON = (546, 555)
os.makedirs(out, exist_ok=True)
kvm = os.access("/dev/kvm", os.R_OK | os.W_OK)
print("hardware acceleration:", "yes" if kvm else "NO (expect a very slow boot)", flush=True)
shutil.copy("/usr/share/OVMF/OVMF_VARS_4M.fd", "/tmp/vars.fd")
sock = "/tmp/qmp.sock"
extra = []

def sample_pdf(path):
    """One page of words, for Documents to open"""
    words = b"BT /F1 24 Tf 72 740 Td (Umfa Documents opens this file.) Tj ET"
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>",
               b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R"
               b" /Resources << /Font << /F1 5 0 R >> >> >>",
               b"<< /Length %d >>\nstream\n%s\nendstream" % (len(words), words),
               b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    pdf, starts = b"%PDF-1.7\n", []
    for number, body in enumerate(objects, 1):
        starts.append(len(pdf))
        pdf += b"%d 0 obj\n%s\nendobj\n" % (number, body)
    table = len(pdf)
    pdf += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1)
    pdf += b"".join(b"%010d 00000 n \n" % start for start in starts)
    pdf += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objects) + 1, table)
    with open(path, "wb") as file:
        file.write(pdf)

if diagnose:
    # A small FAT disk holding the script and this checkout's copy of the deck's widgets
    here = os.path.dirname(os.path.abspath(__file__))
    disk = "/tmp/diag"
    shutil.rmtree(disk, ignore_errors=True)
    for widget in ("deckglass", "quick"):
        shutil.copytree(f"{here}/../overlay/usr/share/plasma/plasmoids/org.umfa.{widget}/contents/ui", f"{disk}/{widget}")
    shutil.copytree(f"{here}/../overlay/usr/share/plasma/look-and-feel/org.umfa.dark/contents/layouts", f"{disk}/layouts")
    shutil.copy(f"{here}/boot-diagnose.sh", f"{disk}/d.sh")
    shutil.copy(f"{here}/boot-screens.sh", f"{disk}/s.sh")
    shutil.copy(f"{here}/boot-private.sh", f"{disk}/p.sh")
    shutil.copy(f"{here}/boot-backup.sh", f"{disk}/b.sh")
    sample_pdf(f"{disk}/sample.pdf")
    with open("/tmp/stick.img", "wb") as stick:
        stick.truncate(4 << 30)  # 4 GB, taking no room until written to
    extra = ["-drive", f"file=fat:{disk},format=raw,if=virtio,readonly=on", "-serial", f"file:{out}/serial.log",
             "-drive", "if=none,id=stick,file=/tmp/stick.img,format=raw",
             "-device", "usb-storage,drive=stick,removable=on"]
vm = subprocess.Popen([
    "qemu-system-x86_64", "-machine", "q35", "-m", "4096", "-smp", "2",
    *(["-enable-kvm", "-cpu", "host"] if kvm else ["-cpu", "max"]),
    "-drive", "if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd",
    "-drive", "if=pflash,format=raw,file=/tmp/vars.fd",
    "-cdrom", iso, "-vga", "virtio", "-display", "none",
    "-device", "qemu-xhci", "-device", "usb-tablet",  # absolute pointer for clicking
    "-audiodev", "none,id=sound", "-device", "intel-hda", "-device", "hda-duplex,audiodev=sound",
    "-qmp", f"unix:{sock},server=on,wait=off", *extra,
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

def move(x, y):
    axes = [{"type": "abs", "data": {"axis": a, "value": int(v * 32767 / size)}}
            for a, v, size in (("x", x, 1280), ("y", y, 800))]
    print("move", qmp("input-send-event", events=axes), flush=True)

def click(x, y):
    move(x, y)
    time.sleep(1)
    for down in (True, False):
        qmp("input-send-event", events=[{"type": "btn", "data": {"button": "left", "down": down}}])
        time.sleep(0.2)

def shot(name):
    print(name, qmp("screendump", filename=f"{out}/{name}.png", format="png"), flush=True)

def call_deck(edge_shot, hover_shot):
    """The deck hides while a window needs its space. KWin brings it back when the pointer goes on pushing at
    the screen's edge: one jump there is not enough. y=800 is the last row of pixels"""
    for i in range(15):
        move(412 + 3 * (i % 2), 800)
        time.sleep(0.1)
    time.sleep(2)
    shot(edge_shot)
    move(412, 785)
    move(412, 768)  # over the second app, for the water drop
    time.sleep(8)
    shot(hover_shot)

def button_in(width, height, pixels):
    """The middle of the lowest of Umfa's main buttons in a picture of the dark desktop:
    a run of the accent yellow with the window's dark on both sides of it. The wallpaper
    is yellow too, so the colour alone does not tell a button"""
    def at(x, y):
        return pixels[3 * (y * width + x):3 * (y * width + x) + 3]

    def accent(x, y):
        r, g, b = at(x, y)
        return r >= 250 and 196 <= g <= 212 and b <= 12

    found = []  # (row, first, last) of each such run
    for y in range(height - 70):  # not the deck
        x = 4
        while x < width - 4:
            if not accent(x, y):
                x += 1
                continue
            first = x
            while x < width - 4 and accent(x, y):
                x += 1
            if 60 <= x - first <= 240 and max(at(first - 4, y)) < 80 and max(at(x + 3, y)) < 80:
                found.append((y, first, x - 1))
    if not found:
        return None
    button = [f for f in found if f[0] > found[-1][0] - 36]
    return ((min(f[1] for f in button) + max(f[2] for f in button)) // 2,
            (button[0][0] + button[-1][0]) // 2)

def yellow_button():
    qmp("screendump", filename="/tmp/screen.ppm")
    with open("/tmp/screen.ppm", "rb") as file:
        file.readline()  # P6
        width, height = map(int, file.readline().split())
        file.readline()
        return button_in(width, height, file.read())

def press(*keys):
    qmp("send-key", keys=[{"type": "qcode", "data": k} for k in keys])
    time.sleep(0.15)

def type_line(text):
    names = {" ": ["spc"], "/": ["slash"], ".": ["dot"], "-": ["minus"], "&": ["shift", "7"]}
    for c in text:
        press(*names.get(c, [c]))
    press("ret")

def reported(report, marker, tries):
    """Wait, five seconds at a time, for the script inside to report `marker`"""
    for _ in range(tries):
        if os.path.exists(report) and marker in open(report, errors="replace").read():
            return True
        time.sleep(5)
    print(f"{marker} was not reported", flush=True)
    return False

def picture_screens(report):
    if reported(report, "UMFA-SHOW login", 24):
        time.sleep(15)
        press("meta_l", "pgup")  # maximise: the test window is an ordinary one
        time.sleep(5)
        shot("login-screen")
        press("ret")  # the first user in the list
        time.sleep(5)
        shot("login-password")
    if reported(report, "UMFA-SHOW lock", 24):
        time.sleep(15)
        press("meta_l", "pgup")
        time.sleep(5)
        shot("lock-screen")
    if reported(report, "UMFA-SHOW documents", 24):
        time.sleep(15)
        press("meta_l", "pgup")
        time.sleep(5)
        shot("documents")
    if reported(report, "UMFA-SHOW photos", 24):
        time.sleep(15)
        press("meta_l", "pgup")
        time.sleep(8)
        shot("photos")
        press("e")
        time.sleep(8)
        shot("photos-edit")
    if reported(report, "UMFA-SHOW files", 24):
        time.sleep(15)
        press("meta_l", "pgup")
        time.sleep(5)
        shot("files")
    if reported(report, "UMFA-SHOW gtk", 24):
        time.sleep(12)
        shot("gtk-buttons")
    if reported(report, "UMFA-SHOW office", 24):
        time.sleep(45)
        press("meta_l", "pgup")
        time.sleep(8)
        shot("office")
    # Firefox is opened once first, to make its profile
    if reported(report, "UMFA-SHOW bring", 36):
        time.sleep(15)
        # The new drive opens Plasma's list of devices over the window, which takes the
        # keys: a press on the window's heading puts it away first
        click(640, 100)
        time.sleep(3)
        press("meta_l", "pgup")
        time.sleep(5)
        shot("bring-found")
        for name in ("bring-choose", "bring-done"):
            where = yellow_button()
            if not where:
                print(f"no button to press before {name}", flush=True)
                break
            click(*where)
            time.sleep(12)
            shot(name)
    if reported(report, "UMFA-SHOW help", 60):
        time.sleep(10)
        shot("help")
    # A backup is made first, which a slow machine takes minutes over
    if reported(report, "UMFA-SHOW notice", 72):
        time.sleep(8)
        shot("backup-notice")
        # The card and the deck in one picture: does the card start at the bell?
        call_deck("notice-and-deck", "notice-and-deck-hover")
        move(640, 400)
    if reported(report, "UMFA-SHOW backup", 24):
        time.sleep(20)
        shot("backup-screen")

def run_diagnosis():
    press("ctrl", "alt", "t")  # Konsole
    time.sleep(30)
    shot("terminal")
    type_line("sudo mount /dev/vda1 /mnt && sudo sh /mnt/s.sh && sudo sh /mnt/p.sh && sudo sh /mnt/b.sh && sudo sh /mnt/d.sh")
    report = f"{out}/serial.log"
    picture_screens(report)
    for _ in range(132):
        time.sleep(5)
        if os.path.exists(report) and "UMFA-DONE" in open(report, errors="replace").read():
            break
    else:
        print("the diagnosis did not finish", flush=True)
    shot("after-diagnosis")
    call_deck("deck-edge-after", "hover-after")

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
    shot("deck-desktop")  # nothing is in its space: it should be there
    move(412, 768)  # over the second app, for the water drop
    time.sleep(8)
    shot("hover")
    move(640, 400)
    press("ctrl", "alt", "t")  # a window over the deck's space: it should hide
    time.sleep(30)
    press("meta_l", "pgup")
    time.sleep(5)
    shot("deck-covered")
    call_deck("deck-over-window", "deck-over-hover")
    move(640, 400)
    press("alt", "f4")
    time.sleep(5)
    qmp("send-key", keys=[{"type": "qcode", "data": "meta_l"}])
    time.sleep(20)
    shot("app-menu")
    if diagnose:
        press("esc")
        run_diagnosis()
finally:
    vm.kill()

# The screenshots are kept either way (boot-test.yml)
if diagnose:
    said = open(f"{out}/serial.log", errors="replace").read().splitlines()
    wrong = [line for line in said if line.startswith(("PRIVATE FAIL", "PRIVATE SKIP", "RESTORE FAIL", "BACKUP-FAILED"))]
    # A check that never ran says nothing, so each must also say it got to its end
    wrong += [f"never reported: {end}" for end in ("PRIVATE DONE", "RESTORE PASS", "BACKUP-OK", "UMFA-DONE")
              if not any(line.startswith(end) for line in said) and not (end == "RESTORE PASS" and "RESTORE FAIL" in said)]
    if wrong:
        sys.exit("Checks failed:\n  " + "\n  ".join(wrong))
