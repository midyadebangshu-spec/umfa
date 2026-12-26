#!/usr/bin/env python3
"""Make the weather widget's list of cities from GeoNames' files (CC BY 4.0).

Usage: python3 -I scripts/make-cities.py <folder>

The folder holds cities15000.zip, admin1CodesASCII.txt and countryInfo.txt from
https://download.geonames.org/export/dump/. The list is written to
overlay/usr/share/umfa/cities.tsv, biggest city first: number, name, name
without accents (if different), region, country, latitude, longitude.
"""
import io
import pathlib
import sys
import zipfile

if len(sys.argv) != 2:
    sys.exit(__doc__)
folder = pathlib.Path(sys.argv[1])


def rows(text):
    return (line.split("\t") for line in text.split("\n") if line and not line.startswith("#"))


countries = {r[0]: r[4] for r in rows((folder / "countryInfo.txt").read_text("utf-8"))}
regions = {r[0]: r[1] for r in rows((folder / "admin1CodesASCII.txt").read_text("utf-8"))}
with zipfile.ZipFile(folder / "cities15000.zip") as archive:
    cities = list(rows(io.TextIOWrapper(archive.open("cities15000.txt"), "utf-8").read()))

cities.sort(key=lambda r: (-int(r[14] or 0), r[1]))
lines = []
for r in cities:
    number, name, plain, latitude, longitude, country, region = r[0], r[1], r[2], r[4], r[5], r[8], r[10]
    lines.append("\t".join([
        number, name, plain if plain != name else "",
        regions.get(f"{country}.{region}", ""), countries.get(country, country),
        f"{float(latitude):.4f}", f"{float(longitude):.4f}",
    ]))

out = pathlib.Path(__file__).resolve().parent.parent / "overlay/usr/share/umfa/cities.tsv"
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text("\n".join(lines) + "\n", "utf-8")
print(f"{len(lines)} cities, {out.stat().st_size // 1024} KB: {out}")
