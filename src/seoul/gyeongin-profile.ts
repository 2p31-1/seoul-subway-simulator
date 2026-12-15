import type {Line} from '../lines.ts'
import type {Track} from '../course.ts'

// Estimated ground and rail heights in game metres. Compare the lower
// quartile of the 320 × 160 m station neighbourhood in Copernicus GLO-30
// (N37 E126) and Mapzen with the open approaches on both sides. Exclude
// station roofs and the covered cut at Baegun. See docs/seoul-gradients.md.
const levels:Record<string,[ground:number,rail:number]>={
  '143':[15.2,17.8], // Gaebong
  '144':[15.4,16.9],
  '145':[28.1,29.8],
  '146':[27.2,28.5],
  '147':[26.3,28.8], // Sosa bridge, OSM 310361938 / 311595621
  '148':[26.4,28.1],
  '149':[20.6,22],
  '150':[15.2,16.5],
  '151':[18.6,19.8],
  '152':[23.2,24.6],
  '153':[36.7,34.2], // Baegun, OSM 966136426–428
  '154':[19.4,21],
  '155':[10.2,11.8],
  '156':[9.3,10.9],
  '157':[11.1,13],
  '158':[15.7,17],
  '159':[18.6,20.3],
  '160':[11.1,13.2],
  '161':[7.8,9.2],
}

// Distances are fractions of each physical leg from east to west. Avoid
// sampling roof crests as hills or forcing a vertical kink at a bridge.
const intermediate:Record<string,[fraction:number,height:number][]>={
  '144':[[.27,17.5]], // Oryu-dong yard before the climb to Onsu
  '145':[[.43,32]],
  '146':[[.64,31.2]], // ridge between Yeokgok and Sosa
  '148':[[.36,27]],
  '150':[[.32,15.3]], // low ground below the ring road
  '151':[[.68,23.3]], // OSM 310361898/900/901
  '154':[[.8,12]],
  '158':[[.74,21.3]], // OSM 315514099/100/103
  '159':[[.48,15.2],[.71,14.8]], // 528694313 and 315514059
  '160':[[.44,13]], // level approach before the descent to Incheon
}

export function fitGyeonginProfile(line:Line,stops:Track['stops'],profile:Track['profile']){
  if(line.code!=='K1')return
  const byCode=new Map(stops.map(s=>[line.stops[s.i].code,s]))
  const anchors=new Map(profile.map(p=>[p[0],p]))
  for(const [code,[ground,rail]] of Object.entries(levels)){
    const station=byCode.get(code)
    if(!station||station.railZ!=null)continue
    station.ground=ground
    station.elevationSource='model'
    anchors.get(station.d)![1]=rail
    const next=byCode.get(String(Number(code)+1))
    if(!next)continue
    for(const [fraction,y] of intermediate[code]??[]){
      profile.push([station.d+(next.d-station.d)*fraction,y,0])
    }
  }
  profile.sort((a,b)=>a[0]-b[0])
}
