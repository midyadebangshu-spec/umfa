# Umfa Quick Look

A look at a file without opening it: pictures, PDF pages, text, folders, music
and video. Right-click a file, then **Quick Look**. In the window, Space or
Escape closes it, the Left and Right arrows go through the folder, Up and Down
scroll, and Enter opens the file in its app. Files are only read.

PDF pages are drawn by `pdftoppm`; music and video need
`qml6-module-qtmultimedia`. Office documents and archives show only their name
and details so far.

**Space in Dolphin is not hooked up.** The image's Dolphin (25.12) cannot give a
key to a right-click menu entry; Dolphin 26.04 can.

`preview.sh [light|dark] [file]` shows the window on this PC. Music (WAV) and
video (WebM) play here; MP4 needs a decoder this PC lacks. Not yet tried in
Plasma.
