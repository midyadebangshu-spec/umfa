# Weather widget (built, not tried in Plasma)

Written 2026-12-26. Design: `branding/screens/widgets-home-dark.png` (medium).

## What it does
- Medium: city, temperature, a few words, a picture of the sky, the next four days.
- Large (not drawn yet): medium, plus the next hours.
- Not on the home screen by default, like the other widgets.

## Privacy
- Nothing is sent until the user has chosen a city. No automatic location.
- The city search works offline, so nothing is sent while typing.
- Only the city's position (2 decimals, about 1 km) goes to the forecast
  service, which also sees the IP address.
- The Widgets app says "Uses the internet". `PRIVACY.md` gets a line.

## Forecast service: Open-Meteo
The free service is for non-commercial use. Umfa stays free, with no ads or
subscriptions, and may take donations; the terms allow that. If Umfa is ever
sold, or carries ads or paid parts, this needs a paid plan or another service.

- No key and no contact address.
- Under 10,000 requests a day for each IP address. Asking once an hour is 24.
- One request gives now, the hours and each day's high, low and sky
  (`current=`, `hourly=`, `daily=`, `timezone=auto`). The sky comes as a WMO
  weather code, which the program turns into words and a picture.
- **Credit is shown in the widget:** a small "Weather data by Open-Meteo.com"
  link next to the numbers (CC BY 4.0).
- Its logs can hold the position asked for, and are deleted after 90 days.
- It may change its terms. Read them again before each release.
- Not compared yet: how good its forecasts are for India.

Sources: <https://open-meteo.com/en/terms>, <https://open-meteo.com/en/docs>,
<https://open-meteo.com/en/licence>.

MET Norway was the other choice: free for commercial use too, but it needs a
contact address in each request, limits all Umfa PCs together to 20 requests a
second, and leaves the daily high and low to us.

## City list
GeoNames `cities15000` (34,313 places of over 15,000 people and capitals,
CC BY 4.0), cut down to name, region, country and position: 1.9 MB, in
`overlay/usr/share/umfa/cities.tsv`.
<https://download.geonames.org/export/dump/readme.txt>

A smaller town that is missing means picking the nearest listed one. The search
knows only GeoNames' main spelling: Darjeeling is listed as Darjiling, and
Bangalore as Bengaluru.

## Parts
- `apps/umfa-weather/`: a small Rust program, no window. It uses `curl` as the
  Store does.
  - `umfa-weather show`: prints the forecast as JSON, from the cache when it is
    under an hour old (`~/.cache/umfa/`).
  - `umfa-weather cities`: prints the city list for the search.
  - `umfa-weather set <number>`: saves the chosen city.
- `overlay/.../org.umfa.weather/`: the view (plain QtQuick, example data for
  the Widgets app), the city picker and the link to Plasma.
- Only numbers go into commands. The widget searches the list itself.
- `build-iso.yml` and `build-iso.sh` must name the program.

## When things go wrong
- No city: "Choose your city".
- No internet: the last forecast, with the time it was fetched.
- Older than a day: "No connection" instead of old numbers.

## Still to do
- Older and other spellings of city names in the search.
- A boot test: nothing has run in Plasma.

The picture colours are a soft orange sun, grey cloud and blue rain.

Temperatures follow the system's units (°C or °F).
