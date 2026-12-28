# Phone: trying what is there (ROADMAP 5.1)

Not yet run on Umfa. It needs a computer running Umfa (a live USB stick is enough), an
Android phone with the KDE Connect app (Google Play or F-Droid), and both on the
same Wi-Fi. A guest network often stops two devices from seeing each other.

## Tried on the development PC (27 December 2026)

Not Umfa: Ubuntu 24.04 with GNOME and KDE Connect 23.08, with the Phone page in
its preview and a Galaxy M14 5G.

- Pairing worked, and so did the phone as a mouse and sending files.
- The two take a while to find each other. The page now asks for a search by
  itself while no paired phone is in reach; whether that helps is not measured.

## The firewall

Umfa's firewall shut phones out. This is fixed in the code, not yet in an image.
Builds up to 17 need these two commands first (and have no Phone page: pair
from Quick Settings, which opens KDE's):

```bash
sudo ufw allow 1714:1764/tcp
```

```bash
sudo ufw allow 1714:1764/udp
```

## What to try

Write what happened next to each, with anything that was hard to understand.

| # | Try | Works? | Notes |
|---|---|---|---|
| 1 | Pair: Settings, Phone (or the Phone button in Quick Settings), press Pair, accept on the phone. How long did it take? Did both show the same code? | | |
| 2 | Does Quick Settings show the phone's name? | | |
| 3 | Files: right-click a file and send it to the phone. Is the entry there? Where does the file land? | | |
| 4 | Photos: open a photo, press "Send to phone" (images after build 17) | | |
| 5 | Phone to computer: share a photo to KDE Connect. Where does it land? | | |
| 6 | Ring the phone: Settings, Phone, Ring. Send it two files from the same page | | |
| 7 | Ring the computer from the phone app | | |
| 8 | Restart both, leave them a while: still connected without pairing again? | | |
| 9 | With the computer asleep, then awake: does it come back by itself? | | |
