# Code, media and data

See [Seoul data and reference credits](native/assets/licenses/seoul.md) for the Korean routes, schedules and satellite scenery.

The MIT license in the repository root covers the original source code and accompanying software documentation. This includes the game logic, rendering code, procedural geometry, audio engine, tests and tools. Third-party software and the data and artwork described below have separate terms. Any rights already available under the original licenses remain in effect.

## Project media

The game includes original artwork and AI-assisted visuals. The fictional advertisers, railway identities and symbols are part of the simulation. There is no affiliation with or endorsement by a railway operator.

- Game artwork and rendered train pictures in `native/assets/art/`
- The game icon in `native/assets/icons/seoul.svg` and the graphic designs of fictional logos and marks, including the designs drawn by the renderer
- Screenshots in `docs/images/`
- The project's edits and arrangement of the sound bank in `native/assets/audio/field.wav` and `native/assets/audio/regions.json`

These items accompany the project so you can run it, inspect it and develop contributions. The MIT license on the code does not grant permission to reuse or redistribute these items as standalone assets or in a separate product. Please seek permission or supply replacements for those uses. This reservation applies only to rights held by the project authors. In particular it places no restrictions on the original CC0 recordings, public domain material or other third-party rights. The audio engine in `native/metal/src/audio/` is MIT licensed.

## Data and materials

`docs/images/seoul/metal/lerk-hanyang-2018.jpg` is a resized, re-encoded
copy of [LERK's 16 September 2018 photograph of Hanyang University Station](https://commons.wikimedia.org/wiki/File:Seoul-metro-209-Hanyang-university-station-platform-20180916-095226.jpg),
under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
The photograph is for visual comparison only, not a screenshot or an
in-game texture. It is not subject to the project media terms above.

| Files | Source and terms |
| --- | --- |
| Korean map, terrain, timetable and satellite data in `native/assets/data/` | See the [Seoul data and reference credits](native/assets/licenses/seoul.md). |
| `native/assets/materials/` | [Poly Haven](https://polyhaven.com/license) CC0 textures and HDR environments. The Seoul track and terrain also use [Gravel Floor 02](https://polyhaven.com/a/gravel_floor_02) and [Sparse Grass](https://polyhaven.com/a/sparse_grass). Individual credits and source links in `native/assets/licenses/data.md`. |
| Original audio recordings | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) by [manuke](https://freesound.org/people/manuke/sounds/315896/), [RutgerMuller](https://freesound.org/people/RutgerMuller/sounds/364894/) ([second recording](https://freesound.org/people/RutgerMuller/sounds/364883/)) and [LamaMakesMusic](https://freesound.org/people/LamaMakesMusic/sounds/420655/). The project selected, filtered, looped and mixed excerpts. |

## Dependencies

The distribution includes notices under `native/assets/licenses/` in source and `licenses/` in the app. Three.js, from which some of the math and rendering code was ported, uses MIT. Lucide includes ISC and MIT notices. Inter, Noto Sans JP and Barlow Condensed use the SIL Open Font License. Additional references, model limitations and processing details are recorded in the Japanese data, train, art, live and audio notes there.

The Tokyo network, its scenery data and the services used by the web edition are described in `ASSETS.md` on the `feature/web` branch.
