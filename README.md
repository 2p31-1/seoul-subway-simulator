# Tokyo Subway Simulator

[Play in English](https://tokyo-subway-sim-13r.virtualreality602693.chatgpt.site/?lang=en) · [日本語で遊ぶ](https://tokyo-subway-sim-13r.virtualreality602693.chatgpt.site/?lang=ja) · [日本語](README.ja.md) · [Contributing](CONTRIBUTING.md) · [Propose another city](docs/adding-a-city.md)

Drive or ride Tokyo's 13 subway lines and the Hōnanchō branch in a browser. Pick a train from the map, walk through the carriage or take over in the cab. The map and controls are available in English and Japanese. The game uses real station names, fictional railway brands and one metre per 3D world unit.

![Driving on the Aoyama Line near Kyobashi](docs/images/en-cab.png)

This is an unofficial personal project built with Codex, TypeScript, Three.js and Web Audio. Track paths follow geographic data for each direction. Station interiors, rolling stock, signals, sound and gradients are approximations. For actual travel, consult the operators.

## Language in v1.1

Select **日本語** or **EN** on the map. During a trip, press **G** to open the map, switch language, then resume in the same seat or cab. The simulator remembers this choice on your device. A shared link ending in `?lang=en` or `?lang=ja` overrides it for that visit. Otherwise, the first visit follows your browser’s language preferences.

Search by English or Japanese station name, or use a station code like **AY09**. In English mode, the cab instruments, switches and stop list are in English. Station signs stay bilingual and the ads stay in Japanese. English status messages summarize service conditions.

## First ride

1. Start at **銀座 Ginza (AY09)** toward **浅草 Asakusa**. Select **Ride** to board. The doors close automatically.
2. Use **1** for the cab or **2** for the cabin. Press **C** to take over. Use **↑** for power, **N** to coast and **↓** to brake. At a stop, use **Space** for the doors.
3. For the transition from tunnel to daylight, select the **Fukagawa Line (FK)** and ride from **南砂町 Minami-sunamachi** toward **西葛西 Nishi-kasai**.

| Control | Action |
| --- | --- |
| **Drive** | Start as driver. Close the doors with Space and wait for the interlock before applying power. |
| **1–5** or **V** | Cab, Interior, Window, Exterior and Front views |
| **W A S D** | Walk while standing in the passenger area |
| **Drag** / **wheel** / **R** | Look around, zoom or reset the view |
| **G** / **L** | Map or route profile |
| **P** / **H** / **M** | Pause, toggle HUD or mute |

<p><img src="docs/images/en-map.png" width="49%" alt="English network map with the Aoyama Line selected"> <img src="docs/images/en-train.png" width="49%" alt="Fukagawa Line crossing the river"></p>

## Run locally

Use Node.js 24, npm and a WebGL 2 browser. The repository includes the map, train geometry, sound bank, textures and fallback service data. No API key is required.

```sh
git clone https://github.com/oneplus7profan-jpg/tokyo-subway-simulator.git
cd tokyo-subway-simulator
npm ci
npm test
npm run build
npm start
```

Open [127.0.0.1:5287](http://127.0.0.1:5287/). For development, run `npm run dev` instead of the build and start commands. Stop one server before starting the other. Both listen on loopback and accept a `PORT` override.

- `npm test` runs offline tests for route geometry, all train types, driving, audio and feed handling.
- `npm run test:browser` checks station search, boarding, language changes mid-trip, acceleration, driving and exiting. Leave the server running in another terminal. Set `CHROME` to a local Chrome executable or run `npx playwright install chromium` first.
- `npm run test:live` makes network requests to check the service providers. Interruptions and overnight closures can affect the result.

## What the map shows

| Map label | Interpretation |
| --- | --- |
| Live (interpolated) | Toei vehicle observations identify stations or station pairs. Movement between reports is interpolated. |
| Timetable estimate | Timetable-based position, including gaps in Toei coverage. |
| Frequency estimate | Simulated train from service counts and pooled running times. All individual Tokyo Metro positions are estimates. |

The server checks service conditions for both operators. A ride runs in the local simulation. Automatic driving at 1× can refer to a selected train's fresh observations. The hosted demo and this repository use the same routes and fictional identities. The repository pools segment times for Metro estimates, so simulated train positions may differ.

The browser loads static files from `dist/client` and requests `/api/live` from the bundled worker in `dist/server`. For local playback use the included preview server. A purely static host cannot serve the live endpoint by itself.

## Contributing

English and Japanese issues and pull requests are welcome. For New York or another network, start with [one pair of stations or a single vehicle](docs/adding-a-city.md). Tokyo is the only playable network today.

## License

The original code is under the [MIT License](LICENSE). Media, marks and data have [separate terms and credits](ASSETS.md). Adapted map databases are available under [ODbL 1.0](public/data/README.md). See the [geographic sources](public/licenses/data.md), [service data](public/licenses/live.md) and [audio credits](public/licenses/audio.md).
