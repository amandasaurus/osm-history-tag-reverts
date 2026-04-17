This was an attempt to detect vandalism in OSM

It detects cases where the `name` tag for an object has a certain value (incl.
being not set) at version `i`, it changes to a different value at version `j`,
and then changed back to the first version by version `k`. The hypothosis was
that this was highly likely to be vandalism, that was repaired, and we could
see how fast the OSM community was with fighting vandalism.

Some spot checking, shows lots of results, which do not look like vandalism.

Ireland alone has 700 cases in the last 2 years, and it looks mostly like
typographic changes (e.g. “Aldi” → “ALDI” → “Aldi”, or “Main Road” → “Old
Blessington Road / Main Road / Tallaght Road” → “Main Road”). These do not look
like vandalism that is being repaired.

This prototype is released publically in case it's useful for others.

## Usage

    osm-history-tag-reverts -i ireland-and-northern-ireland-internal.osh.pbf -o ireland.csv

Output will be written to a CSV file with the tag changes. cf. CSV header.

## External Mentions


## Copyright / Licence

Copyright 2026 Amanda McCann, released under MIT/Apache2 licence.
