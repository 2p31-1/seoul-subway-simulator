// Shared pose list for the WebGL and Metal captures. A pose is resolved to
// one position along the track before either renderer starts.
import {readFile} from 'node:fs/promises'
import assert from 'node:assert/strict'
import {boardable,routes,seoulNetwork} from '../../src/seoul/network.ts'
import {lineOneCars} from '../../src/train/fleet.ts'

export const views=['cab','front','passenger','window','exterior','drone','free','glide','side','top','scene']
export const screens=['select','help','settings','pause','stops','schedule','search','chart']
const weathers=['clear','cloudy','rain','snow','fog']
const keys=new Set(['id','tags','note','route','dir','station','offset','view','yaw','pitch','fov','spot','world','orbit',
  'time','date','weather','fall','trains','intercity','speed','notch','doors','hud','screen','size','elapsed','metal','headlight','foglight','vehicle','prefs','service','train','then','derail','car','seated','lap'])
const settings={quality:['high','low'],terrain:[true,false],roads:[true,false],cars:[true,false],passengers:[true,false]}
const root=new URL('../../',import.meta.url)
settings.wipers=[true,false]

/** Fill the defaults and find the web departure station. The web trip
 * begins at a platform, so a negative offset needs an earlier station. */
export async function loadPoses(file=process.env.PARITY_POSES||new URL('poses.json',import.meta.url)){
  const {defaults,poses}=JSON.parse(await readFile(file,'utf8'))
  const net=seoulNetwork(JSON.parse(await readFile(new URL('public/data/seoul.json',root),'utf8')))
  const ids=new Set()
  return poses.map(raw=>{
    const p={...defaults,...raw}
    const fail=s=>p.id+': '+s
    for(const key of Object.keys(p))assert.ok(keys.has(key),fail('unknown field '+key))
    assert.match(p.id??'',/^[a-z0-9-]+$/,'bad id '+p.id)
    assert.ok(!ids.has(p.id),fail('duplicate id'));ids.add(p.id)
    assert.ok(Object.hasOwn(routes,p.route),fail('route '+p.route))
    assert.ok(p.dir===1||p.dir===-1,fail('dir'))
    assert.ok(views.includes(p.view),fail('view '+p.view))
    assert.ok(weathers.includes(p.weather),fail('weather '+p.weather))
    assert.ok(!p.vehicle||p.route==='K1'&&lineOneCars.includes(p.vehicle),fail('vehicle '+p.vehicle))
    assert.ok(!p.screen||screens.includes(p.screen),fail('screen '+p.screen))
    assert.ok(!p.world||p.view==='free'&&p.world.length===6&&p.world.every(Number.isFinite),fail('world needs six numbers and the free view'))
    assert.ok(!['side','top','scene'].includes(p.view)||p.derail,fail('view '+p.view+' needs a derailment'))
    assert.ok(!p.derail||p.speed>0&&p.derail.t>=0&&['overspeed','collision','buffer'].includes(p.derail.cause??'overspeed'),fail('derail'))
    assert.ok(!p.lap||p.route==='K2'&&['before','after'].includes(p.lap),fail('lap '+p.lap))
    assert.match(p.time,/^([01]\d|2[0-3]):[0-5]\d$/,fail('time'))
    assert.match(p.service??p.time,/^([01]\d|2[0-3]):[0-5]\d$/,fail('service'))
    const {time,weather,...then}=p.then??{}
    for(const [key,value] of Object.entries({...p.prefs}).concat(Object.entries(then)))assert.ok(settings[key]?.includes(value),fail('setting '+key))
    assert.match(time??p.time,/^([01]\d|2[0-3]):[0-5]\d$/,fail('then.time'))
    assert.ok(weathers.includes(weather??p.weather),fail('then.weather'))
    assert.match(p.date,/^\d{4}-\d\d-\d\d$/,fail('date'))
    const stops=net[p.route].stops,last=p.route==='K2'?stops.length-1:stops.length
    const at=stops.findIndex(s=>(s.name===p.station||s.code===p.station)&&boardable(p.route,s.name))
    assert.ok(at>=0,fail('station '+p.station))
    const wrap=i=>p.route==='K2'?(i+last)%last:i
    let from=at
    // Stop tolerance of both simulators is 1.25 m. The web cuts the Line 2
    // circle at the departure station, where the marker can lie 97 m away
    // from its usual place. Arrive there from the previous stop instead.
    if(p.offset<-1.25||p.route==='K2'||at===(p.dir===1?stops.length-1:0)){
      do from=wrap(from-p.dir);while(stops[from]&&!boardable(p.route,stops[from].name))
      assert.ok(stops[from],fail('no departure station before '+p.station))
    }
    return {...p,from:{index:from,name:stops[from].name},code:stops[at].code,station:stops[at].name}
  })
}

/** Select by pose id, id prefix ending in *, #tag, or everything. */
export function selectPoses(all,terms){
  if(!terms.length)return all
  const chosen=new Set()
  for(const term of terms){
    const match=all.filter(p=>term.startsWith('#')||term.startsWith('@')?p.tags.includes(term.slice(1)):
      term.endsWith('*')?p.id.startsWith(term.slice(0,-1)):p.id===term)
    assert.ok(match.length,'No pose matches '+term)
    for(const p of match)chosen.add(p)
  }
  return all.filter(p=>chosen.has(p))
}
