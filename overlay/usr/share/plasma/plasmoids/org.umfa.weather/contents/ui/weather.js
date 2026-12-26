.pragma library
// What the weather view needs besides drawing: the words and pictures for a
// weather code, temperatures, and the search through the list of cities.

// Open-Meteo gives the sky as a WMO weather code
function kind(code) {
    if (code === 0 || code === 1) return "clear"
    if (code === 2) return "partly"
    if (code === 45 || code === 48) return "fog"
    if (code >= 51 && code <= 57) return "drizzle"
    if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return "rain"
    if ((code >= 71 && code <= 77) || code === 85 || code === 86) return "snow"
    if (code >= 95) return "storm"
    return "cloud"
}

function words(code, day) {
    const said = {
        0: day ? "Clear sky" : "Clear night", 1: "Mostly clear", 2: "Partly cloudy", 3: "Cloudy",
        45: "Fog", 48: "Freezing fog",
        51: "Light drizzle", 53: "Drizzle", 55: "Heavy drizzle", 56: "Freezing drizzle", 57: "Freezing drizzle",
        61: "Light rain", 63: "Rain", 65: "Heavy rain", 66: "Freezing rain", 67: "Freezing rain",
        71: "Light snow", 73: "Snow", 75: "Heavy snow", 77: "Snow",
        80: "Light showers", 81: "Showers", 82: "Heavy showers", 85: "Snow showers", 86: "Snow showers",
        95: "Thunderstorm", 96: "Storm with hail", 97: "Heavy thunderstorm", 99: "Storm with hail"
    }
    return said[code] || "Cloudy"
}

function degrees(celsius, fahrenheit) {
    // Adding nothing turns a -0 into 0
    return (Math.round(fahrenheit ? celsius * 9 / 5 + 32 : celsius) + 0) + "°"
}

// The list as `umfa-weather cities` prints it, biggest city first: number, name,
// name without accents, region, country, latitude, longitude; tabs between
function cities(text) {
    const list = []
    for (const line of String(text).split("\n")) {
        const part = line.split("\t")
        if (part.length < 7 || !part[1]) continue
        list.push({
            id: Number(part[0]), name: part[1],
            find: (part[2] ? part[1] + "\n" + part[2] : part[1]).toLowerCase(),
            where: [part[3], part[4]].filter(p => p).join(", ")
        })
    }
    return list
}

// Cities whose name starts with what was typed, then those with a later word that does
function search(list, typed, limit) {
    const wanted = String(typed).trim().toLowerCase()
    if (!wanted) return []
    const first = [], later = []
    for (const city of list) {
        const at = city.find.indexOf(wanted)
        if (at < 0) continue
        const before = at === 0 ? "\n" : city.find[at - 1]
        if (before === "\n") first.push(city)
        else if (before === " " || before === "-") later.push(city)
        if (first.length >= limit) break
    }
    return first.concat(later).slice(0, limit)
}

// An example, shown by the Widgets app and the preview
const sample = {
    state: "ok", city: "Kolkata", fetched: 0,
    now: { temp: 24, code: 0, day: true },
    hours: [
        { hour: 13, temp: 25, code: 0, day: true }, { hour: 14, temp: 26, code: 1, day: true },
        { hour: 15, temp: 26, code: 2, day: true }, { hour: 16, temp: 25, code: 2, day: true },
        { hour: 17, temp: 23, code: 3, day: true }
    ],
    days: [
        { weekday: 2, code: 0, high: 25, low: 16 }, { weekday: 3, code: 2, high: 26, low: 17 },
        { weekday: 4, code: 61, high: 23, low: 17 }, { weekday: 5, code: 3, high: 22, low: 15 }
    ]
}
