.pragma library
// The batteries, and the disk that holds the user's files. The command is fixed:
// nothing is put into it. A mouse's or keyboard's battery is not the computer's
// (its "scope" is Device), so it is left out.
var command = "for b in /sys/class/power_supply/*; do "
    + "[ \"$(cat \"$b/type\" 2>/dev/null)\" = Battery ] || continue; "
    + "[ \"$(cat \"$b/scope\" 2>/dev/null)\" = Device ] && continue; "
    + "echo \"battery $(cat \"$b/capacity\" 2>/dev/null) $(cat \"$b/status\" 2>/dev/null)\"; "
    + "done; df -B1 --output=size,avail \"$HOME\" | tail -n 1"

// What the command printed, as the view takes it: `battery` in percent (-1 when
// there is none), `free` and `size` in bytes (0 when they could not be read)
function parse(text) {
    const found = { battery: -1, charging: false, free: 0, size: 0 }
    let batteries = 0, sum = 0
    for (const line of String(text).split("\n")) {
        const words = line.trim().split(/\s+/)
        if (words[0] === "battery" && /^\d+$/.test(words[1])) {
            batteries++
            sum += Math.min(100, Number(words[1]))
            if (words[2] === "Charging") found.charging = true
        } else if (words.length === 2 && /^\d+$/.test(words[0]) && /^\d+$/.test(words[1])) {
            found.size = Number(words[0])
            found.free = Number(words[1])
        }
    }
    // A laptop with two batteries shows them as one
    if (batteries > 0) found.battery = Math.round(sum / batteries)
    return found
}
