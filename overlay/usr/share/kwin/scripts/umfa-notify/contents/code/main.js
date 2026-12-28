// Plasma keeps a notification card inside the deck's two ends and has no setting for
// more. This puts each card's left edge under the deck's bell, and nearer the deck.

// Plasma's distance from the lowest card to what is below it: the room it keeps for
// the deck, or the screen's edge where the deck always hides (boot test, build 29)
var PLASMA_GAP = 36;
var GAP = 12;   // ours, from the card to the deck

// What the deck's widget noted down (org.umfa.deckglass). Fixed: nothing goes into it
var ASK = "var p = panels(); for (var i = 0; i < p.length; i++) { var w = p[i].widgets('org.umfa.deckglass');"
    + " if (w.length) { w[0].currentConfigGroup = ['General'];"
    + " print(w[0].readConfig('bellX', -1) + ' ' + w[0].readConfig('deckTop', -1) + ' ' + p[i].hiding); break; } }";

function near(a, b) { return Math.abs(a - b) < 1; }

function watch(card) {
    if (!card || !(card.notification || card.criticalNotification) || card.caption === "umfa-bluetooth") return;
    var plasma = null;   // where Plasma last put it
    var ours = null;     // where we last put it

    function put() {
        callDBus("org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell", "evaluateScript", ASK, function (said) {
            var noted = String(said).trim().split(" ");
            var bell = Number(noted[0]), top = Number(noted[1]), hiding = noted[2];
            if (card.deleted || !(top >= 0)) return;
            var now = card.frameGeometry;
            var screen = workspace.clientArea(KWin.ScreenArea, card);
            var x = bell >= 0 ? Math.min(bell, screen.x + screen.width - now.width - 8) : plasma.x;
            // Moved by the same for every card, so that they stay stacked
            var below = hiding === "autohide" ? screen.y + screen.height : top;
            ours = { x: x, y: plasma.y + (top - GAP) - (below - PLASMA_GAP) };
            if (!near(now.x, ours.x) || !near(now.y, ours.y))
                card.frameGeometry = { x: ours.x, y: ours.y, width: now.width, height: now.height };
        });
    }
    function moved() {
        var now = card.frameGeometry;
        if (ours && near(now.x, ours.x) && near(now.y, ours.y)) return;   // our own move
        plasma = { x: now.x, y: now.y };
        put();
    }
    card.frameGeometryChanged.connect(moved);
    moved();
    // The bell comes onto the deck a moment after the card does
    [400, 1200].forEach(function (wait) {
        var later = new QTimer();
        later.singleShot = true;
        later.timeout.connect(function () { if (!card.deleted) put(); });
        later.start(wait);
    });
}

workspace.windowAdded.connect(watch);
