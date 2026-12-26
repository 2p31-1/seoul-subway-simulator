// node scripts/seoul/surface-levels.mjs
// Retaining walls beside an open cut rise to the ground around them. Course
// takes that from the two stations or the few points of line1-profile.ts, which
// is far off where the line enters a hill or crosses a
// valley or a plain in between: walls stood up to 18 m above the land. Read
// the 64 m elevation grid along such legs instead. Only ever lowers the level.
// Writes src/seoul/surface-levels.json: 'line from to' -> [fraction of the leg, height].
import {writeFileSync} from 'node:fs'
import levels from '../../native/metal/src/port/data/surface-levels.json' with {type:'json'}
import {routes} from '../../src/seoul/network.ts'
import {outerAxis} from '../../src/scene/way.ts'
import {mix} from '../../src/lines.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {joinOpenings} from '../../src/scene/yard-joins.ts'

for(const key of Object.keys(levels))delete levels[key]
const {scenery}=await import('./audit-sidetracks.mjs')
const step=40,out={}
// Legs read from cab views instead of the grid: Baekseok - Daegok climbs out of
// a cutting and under the expressway, Daegok - Hwajeong runs on a
// bank through greenhouse fields, Hwajeong - Wondang between a low wall and a
// wood, Wondang - Wonheung between low walls and grass up to the hill. Estimates, from station to station.
const seen={
  'K3 313 314':[[0,17],[.45,12],[.54,9.5],[.6,8.7],[.69,8.7],[.73,9.4],[.8,12.6],[.95,16],[1,17]],
  'K3 316 317':[[0,25],[.13,26.5],[.155,27.2],[.2,27.1],[.222,27.4],[.236,30],[.249,34.5],[.3,36],[.75,33],[.9,26],[1,23.2]],
  'K3 314 315':[[0,17],[0.06,16],[0.2,12],[0.45,11],[0.5,11.5],[0.6,11],[0.64,12],[0.68,14],[1,17]],
  'K3 315 316':[[0,17],[0.53,20.5],[0.56,15.5],[0.625,18],[0.655,23.5],[0.69,24.5],[0.715,20.8],[0.79,22.5],[0.81,30],[0.868,31],[0.89,24],[1,25]],
  // Incheon Grand Park - Unyeon: walls about as high as the eye between two
  // tunnels, with wooded slopes behind (D0nF5q4J4-s, frames past the first tunnel).
  // 인천 2호선의 어귀 다섯은 같은 영상의 옹벽 높이(어귀에서 3~5 m)와 64 m 지형 격자를 따른다.
  'Kb I202 I203':[[0,13],[.1023,14.2],[.1841,13.3],[.225,13.4],[.2659,14.3],[.2864,15.6],[.3068,17],[.3273,17.8],[.3682,18],[.4295,17.2],[.5,18],[1,18]],
  'Kb I206 I207':[[0,26],[.228,18],[.3908,17.9],[.4234,15.2],[.4723,12.7],[.4886,11.9],[.5048,11.3],[.5211,10.8],[.5374,10.3],[.5537,9.7],[.57,9.2],[.5863,8.8],[.6026,8.2],[.6188,7.5],[.6351,7],[.6514,6.4],[.684,5.7],[.7491,6.1],[.798,5.3],[.8468,5],[.8794,7],[.912,8.5],[1,10]],
  'Kb I208 I209':[[0,32],[.1105,32.4],[.1381,31],[.1933,28],[.2485,25.3],[.3037,24.3],[.3866,23.7],[.4418,22.3],[.497,20.5],[.5523,19.3],[.6075,18.7],[.6627,18.8],[.718,19.2],[.7732,19.6],[.8008,20.2],[.8836,22.9],[.9389,24.1],[1,28]],
  'Kb I225 I226':[[0,22],[.1619,24.2],[.2226,21.4],[.263,17.5],[.3035,14.5],[.344,12.4],[.3844,11.2],[.4451,11.1],[.5261,12.1],[.5463,12.6],[.5665,13.2],[.6272,14],[.6879,15.3],[.7486,15.7],[.7891,15.6],[.8296,18.4],[.8498,21.3],[.8903,25.1],[1,36]],
  'Kb I226 I227':[[0,36],[0.0552,38],[0.1142,35.5],[0.1599,34],[0.1828,34.8],[0.2056,36.2],[0.2285,37],[0.2513,38.8],[0.2742,39.9],[0.297,39.9],[0.6061,29.3],[0.6581,25.2],[0.6733,21],[0.7312,18.8],[0.7769,16.8],[0.8074,14.1],[0.8607,12.2],[0.8759,13.3],[0.8904,16.4],[0.93,25.8],[0.9394,25.7],[0.9697,25.3],[1,25]]
}
for(const [id,rows] of Object.entries(seen)){
  const [code,p,q]=id.split(' ')
  out[id]=rows;out[[code,q,p].join(' ')]=rows.toReversed().map(([u,v])=>[+(1-u).toFixed(4),v])
}
for(const key of Object.keys(routes)){
  const land=scenery(key,1,undefined,false),c=land.c,code=c.line.code==='K9X'?'K9':c.line.code
  vergeLand.set(c,land)
  const raw=(x,z)=>{
    const i=Math.floor(x/64),j=Math.floor(z/64),u=x/64-i,v=z/64-j
    return (land.raw(i,j)*(1-u)+land.raw(i+1,j)*u)*(1-v)+(land.raw(i,j+1)*(1-u)+land.raw(i+1,j+1)*u)*v
  }
  for(let n=0;n+1<c.stations.length;n++){
    const p=c.stations[n],q=c.stations[n+1],id=[code,p.stop.code,q.stop.code].join(' ')
    // Yeongdeungpo has no walls, see way.ts.
    if(out[id]||code.startsWith('K1')&&[p,q].some(s=>s.stop.code==='139'))continue
    const count=Math.ceil((q.d-p.d)/step),ds=Array.from({length:count+1},(_,i)=>mix(p.d,q.d,i/count))
    const line=ds.map(d=>c.surfaceLevel(d))
    const cut=ds.map((d,i)=>!c.tunnel(d)&&line[i]>c.frame(d).y-.8&&d>p.d+p.half+20&&d<q.d-q.half-20)
    let land0=ds.map((d,i)=>{
      const f=c.frame(d),s=c.layoutSign(d)
      // On a hillside follow the lower edge, so neither wall stands clear.
      return Math.min(...[-1,1].map(e=>{
        const x=outerAxis(c,d,e)+e*9
        return raw(f.x-f.dz*x*s,f.z+f.dx*x*s)
      }))
    })
    for(let k=0;k<2;k++)land0=land0.map((y,i,all)=>(all[i-1]??y)*.25+y*.5+(all[i+1]??y)*.25)
    // The first samples inside a mouth decide the height of the walls in front of it.
    const reach=Math.ceil(120/((q.d-p.d)/count)),near=ds.map((d,i)=>cut[i]||c.tunnel(d)&&cut.slice(Math.max(0,i-reach),i+reach+1).includes(true))
    const y=ds.map((d,i)=>near[i]?Math.min(line[i],Math.max(land0[i],c.frame(d).y-1)):line[i])
    // Run level into the ground of a station whose platform begins in the cut.
    for(const [from,to] of [[cut.indexOf(true),0],[cut.lastIndexOf(true),count]]){
      const by=Math.sign(to-from)
      if(from<0||!by||Math.abs(ds[to]-ds[from])>(to?q:p).half+20+2*step)continue
      for(let i=from+by;i!==to;i+=by)y[i]=Math.min(line[i],mix(y[from],line[to],(i-from)/(to-from)))
    }
    // A siding cannot run in through a wall, so land over 1 m high comes down to the rails there.
    const joined=ds.map((d,i)=>cut[i]&&y[i]>c.frame(d).y+1&&[-1,1].some(e=>joinOpenings(c,Math.max(0,d-step),Math.min(c.length,d+step),e).length))
    ds.forEach((d,i)=>{if(joined[i])y[i]=c.frame(d).y-1})
    if(!y.some((v,i)=>line[i]-v>1))continue
    // Leave out the points on a straight line between their neighbours.
    const rows=y.map((v,i)=>[+(i/count).toFixed(4),+v.toFixed(1)])
      .filter(([,v],i,all)=>!i||i===count||Math.abs(all[i-1][1]+all[i+1][1]-2*v)>.05)
    out[id]=rows
    out[[code,q.stop.code,p.stop.code].join(' ')]=rows.toReversed().map(([u,v])=>[+(1-u).toFixed(4),v])
  }
}
writeFileSync(new URL('../../native/metal/src/port/data/surface-levels.json',import.meta.url),'{\n'+Object.entries(out).map(([k,v])=>JSON.stringify(k)+': '+JSON.stringify(v)).join(',\n')+'\n}\n')
console.error(Object.keys(out).length/2+' legs')
