// node scripts/seoul/station-survey.mjs > stations.json
import {pathToFileURL} from 'node:url'
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {departure, routes, boardable} from '../../src/seoul/network.ts'

/** Inventory keys are (route, index). Keep both occurrences of a loop closure,
 * and keep express pass-throughs so their scenery can also be checked.
 * x/z and the approximate lat/lon refer to the game's map pin, not a survey. */
export function stationInventory() {
  const lines = Object.keys(routes).map(route => departure(db, route, 0, 1).plan.line)
  const names = new Map(lines.map(line => [line.code.slice(0, 2), line.name]))
  return lines.flatMap(({code:route, name:routeName, stops}) =>
    stops.map(({code:id, name, en, x, y, d, transfers}, index) => ({
      route, routeName, service:routes[route][0], index, id, name, en,
      lat:+(37.566-y/110990).toFixed(6), lon:+(126.978+x/88400).toFixed(6),
      x, z:y, d, boardable:boardable(route, name),
      transfers:transfers.map(key => names.get(key)),
      // Record each directed leg once. Trains from Sinnae also run the
      // Eungam loop in ascending order, so there is no reverse leg there.
      forward:index+1 < stops.length ? index+1 : null,
      reverse:index === 0 || (route === 'K6' && index <= 6) ? null : index-1
    })))
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  console.log(JSON.stringify(stationInventory(), null, 2))
}
