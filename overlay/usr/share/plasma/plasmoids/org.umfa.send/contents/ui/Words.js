.pragma library

// A file name can hold anything: quoted so that the shell reads it as one word
function quoted(text) { return "'" + String(text).replace(/'/g, "'\\''") + "'" }

// `kdeconnect-cli -a --id-name-only`: one "id name" to a line
function phones(said) {
    return String(said).split("\n").map(function (line) {
        const found = line.match(/^([A-Za-z0-9_-]+) (.+)$/)
        return found ? { id: found[1], name: found[2] } : null
    }).filter(Boolean)
}

function send(id, url) { return "kdeconnect-cli -d " + quoted(id) + " --share " + quoted(url) }
