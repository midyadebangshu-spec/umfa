# Weather

The program behind the weather widget
(`overlay/usr/share/plasma/plasmoids/org.umfa.weather/`). No window of its own.

    umfa-weather show          # the forecast as JSON
    umfa-weather cities        # the list of cities, for the widget's search
    umfa-weather set <number>  # choose one

It asks Open-Meteo with `curl`, at most once an hour, and keeps the last reply
in `~/.cache/umfa/`. The chosen city is in `~/.config/umfa/weather.json`. See
`docs/WEATHER.md` and, for Open-Meteo's conditions, the main `README.md`.

The data is Open-Meteo's and the city list GeoNames', both
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/); Umfa cuts the list
down and rounds the temperatures. `scripts/make-cities.py` makes the list.

Not yet tried in Plasma.
