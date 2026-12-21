// node scripts/seoul/audit-loose-ends.mjs [K1 Kc …]
// Mapped sidings (seoul-yards.bin) are left out where a dedicated model or
// the player's own clearance takes over; yard-joins.ts runs some of them on
// into the running roads. Find rails that simply stop there:
// a drawn piece whose neighbour in the map is not drawn, further than reach
// metres from the centre of every other drawn road. One JSON line per end.
import {roadAxes} from '../../src/scene/wayside.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {joinOffset,joinsBetween} from '../../src/scene/yard-joins.ts'
import {routes} from '../../src/seoul/network.ts'
import {scenery} from './audit-sidetracks.mjs'

const reach=6.2,node=(x,z)=>x+','+z
export function looseEnds(land){
  vergeLand.set(land.c,land)
  const c=land.c,tiles=new Set(),seen=new Set()
  for(let d=0;d<c.length;d+=50){
    if(c.tunnel(d)&&c.tunnel(d+335)&&c.tunnel(d-335))continue
    const p=c.frame(d),i=Math.floor(p.x/250),j=Math.floor(p.z/250)
    for(let a=i-1;a<=i+1;a++)for(let b=j-1;b<=j+1;b++)tiles.add(a+','+b)
  }
  const mapped=new Map(),drawn=new Map(),bump=(m,k)=>m.set(k,(m.get(k)??0)+1)
  const ends=[]
  for(const tile of tiles){
    const [i,j]=tile.split(',').map(Number)
    for(const [x,z,u,v] of land.yards[tile]??[]){bump(mapped,node(x,z));bump(mapped,node(u,v))}
    for(const {x,z,u,v,y,h} of land.backgroundTracks(i,j)){
      bump(drawn,node(x,z));bump(drawn,node(u,v))
      ends.push([x,z,y],[u,v,h])
    }
  }
  const out=[]
  let near=0
  for(const [x,z,y] of ends){
    const k=node(x,z)
    if(drawn.get(k)!==1||mapped.get(k)<2||seen.has(k))continue
    seen.add(k)
    // Tiles at the rim of the search have neighbours outside of it.
    let best=Infinity,at=0
    for(let d=0;d<c.length;d+=40){const p=c.frame(d),r=Math.hypot(p.x-x,p.z-z);if(r<best){best=r;at=d}}
    if(best>220)continue
    for(let n=0;n<4;n++){const p=c.frame(at);at=Math.max(0,Math.min(c.length,at+(x-p.x)*p.dx+(z-p.z)*p.dz))}
    const p=c.frame(at),q=((z-p.z)*p.dx-(x-p.x)*p.dz)*c.layoutSign(at)
    if(joinsBetween(c,at-1,at+1).some(j=>[j.points[0],j.points.at(-1)].some(([d,x])=>Math.abs(d-at)<1&&Math.abs(x-q)<.5))){near++;continue}
    const gap=Math.min(...roadAxes(c,at).map(a=>Math.abs(a-q)))
    if(gap<=reach&&Math.abs(y+.58-p.y)<1.5){near++;continue}
    const s=c.before(at)
    out.push({key:c.line.code,dir:c.dir,where:s.stop.name+' '+Math.round(at-s.d),lateral:+q.toFixed(1),gap:+gap.toFixed(1),level:+(y+.58-p.y).toFixed(1),x,z})
  }
  return {ends:out,near}
}
if(import.meta.main){
  const keys=process.argv.slice(2),total={routes:0,loose:0,joined:0}
  for(const key of keys.length?keys:Object.keys(routes))for(const dir of [1,-1]){
    const {ends,near}=looseEnds(scenery(key,dir))
    total.routes++;total.loose+=ends.length;total.joined+=near
    for(const e of ends)console.log(JSON.stringify(e))
  }
  console.error(JSON.stringify(total))
  if(total.loose)process.exitCode=1
}
