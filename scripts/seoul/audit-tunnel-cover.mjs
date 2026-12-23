// node scripts/seoul/audit-tunnel-cover.mjs [--runs] [K1 K4 …]
// Find bores that stand above the ground drawn over them. The top of the
// lining is compared with the terrain on both edges and in the middle of the
// bore every 4 m, then with the earth and concrete drawn on it by
// tunnel-cover.ts and mountain-tunnel.ts. One JSON line per route (--runs: per exposed stretch).
// Terrain comes from the 64 m elevation grid, so this checks the model only.
import {routes} from '../../src/seoul/network.ts'
import {gapAt,isTube,proportions,sidingAt} from '../../src/scene/way.ts'
import {Batch} from '../../src/scene/geometry.ts'
import {mountainSection} from '../../src/scene/mountain-tunnel.ts'
import {tunnelCover} from '../../src/scene/tunnel-cover.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {scenery} from './audit-sidetracks.mjs'

const options=process.argv.slice(2),keys=options.filter(k=>!k.startsWith('--')),step=4
const sum={above:0,covered:0,mountain:0,exposed:0,bins:{36:0,64:0,100:0,200:0,far:0},buried:0},seen=new Set()
for(const key of Object.keys(routes).filter(k=>!keys.length||keys.includes(k))){
  const land=scenery(key,1),c=land.c,{roof,side,tubeR,cy}=proportions(c)
  const mouths=c.track.zones.filter((z,i,all)=>i&&z[1]!==all[i-1][1]).map(z=>z[0])
  vergeLand.set(c,land)
  // Tops of the roofs drawn around a distance: [from, to, height at d].
  const cells=new Map(),lids=d=>{
    const n=Math.floor(d/60)
    if(!cells.has(n)){
      const list=[],b=new Batch(c,{},'')
      b.box=b.quad=()=>{}
      b.sweep=(key,a,z,points,...rest)=>{const height=rest[8];if(points.length===5&&height&&points[2][0]===0)list.push([a,z,height])}
      const at=Math.max(0,n*60),to=Math.min(c.length,n*60+60),cuts=[at,...mouths.filter(m=>m>at&&m<to),to]
      for(let i=1;i<cuts.length;i++){
        const mid=(cuts[i-1]+cuts[i])/2
        if(c.tunnel(mid))tunnelCover(b,cuts[i-1],cuts[i],isTube(c,mid),()=>0,d=>gapAt(c,d))
      }
      cells.set(n,list)
    }
    return cells.get(n)
  }
  const runs=[],buried=[]
  // The ground shader leaves out what is inside the bore. Read the same
  // attributes over the same triangles (see SeoulLand.mesh).
  const masked=(x,z,ground)=>{
    const i=Math.floor(x/32),j=Math.floor(z/32),u=x/32-i,v=z/32-j,at=(i,j)=>land.tunnelNodes.get(i*65536+j)??{x:0,y:0,inside:-10}
    const three=u+v<=1?[[1-u-v,at(i,j)],[u,at(i+1,j)],[v,at(i,j+1)]]:[[u+v-1,at(i+1,j+1)],[1-v,at(i+1,j)],[1-u,at(i,j+1)]]
    const [across,y,inside]=['x','y','inside'].map(k=>three.reduce((t,[w,n])=>t+w*n[k],0))
    return inside>0&&Math.abs(across)<6.4&&ground-y>-.64&&(ground-y<7.32||inside>100)
  }
  let last
  for(let d=0;d<c.length;d+=step){
    if(!c.tunnel(d))continue
    const p=c.frame(d),s=c.layoutSign(d),tube=isTube(c,d),gap=tube?0:gapAt(c,d)
    // The same railway belongs to several routes.
    const id=Math.round(p.x/6)+','+Math.round(p.z/6)
    if(seen.has(id))continue
    seen.add(id)
    const top=p.y+(tube?tubeR+cy:roof)+.3,w=tube?tubeR*.7:side
    const over=Math.max(...[-w,gap/2,gap+w].map(x=>top-land.ground(p.x-p.dz*x*s,p.z+p.dx*x*s)))
    // Ground over the rails of any road in the same bore.
    const deep=Math.max(...(tube?[0]:[0,sidingAt(c,d),gap-sidingAt(c,d),gap]).flatMap(o=>[-1.3,0,1.3].map(q=>{
      const x=p.x-p.dz*(o+q)*s,z=p.z+p.dx*(o+q)*s,ground=land.ground(x,z)
      return ground>p.y+.1&&ground<p.y+(tube?tubeR+cy:roof)-.8&&!masked(x,z,ground)?ground-p.y:-1
    })))
    if(deep>0){
      sum.buried+=step
      const run=buried.at(-1)
      if(run&&d-run.to<=step*2){run.to=d;run.most=Math.max(run.most,deep)}else buried.push({from:d,to:d,most:deep})
    }
    if(over<=.05)continue
    sum.above+=step
    const mouth=Math.min(...mouths.map(q=>Math.abs(q-d)))
    // The banks of mountain portals reach at most 240 m in.
    if(mountainSection(c,d)&&mouth<240){sum.mountain+=step;continue}
    // The halls of stations are drawn elsewhere, without a roof outside.
    const st=c.nearest(d),hall=!st.absent&&Math.abs(st.d-d)<st.half
    if(!hall&&lids(d).some(([a,z,h])=>d>=a-.01&&d<=z+.01&&p.y+h(d,0,0)>=top)){sum.covered+=step;continue}
    sum.exposed+=step
    const bin=[36,64,100,200].find(v=>mouth<v)??'far'
    sum.bins[bin]+=step
    if(last&&d-last.to<=step*2)Object.assign(last,{to:d,most:Math.max(last.most,over),mouth:Math.min(last.mouth,mouth)})
    else runs.push(last={from:d,to:d,most:over,mouth})
  }
  const place=d=>{const st=c.before(d);return st.stop.name+' '+Math.round(d-st.d)}
  if(options.includes('--runs'))for(const r of runs)console.log(JSON.stringify({key,at:place(r.from),d:r.from,length:r.to-r.from+step,most:+r.most.toFixed(1),mouth:Math.round(r.mouth)}))
  if(options.includes('--runs'))for(const r of buried)console.log(JSON.stringify({key,at:place(r.from),buried:r.to-r.from+step,most:+r.most.toFixed(1)}))
  else console.log(JSON.stringify({key,exposed:runs.reduce((t,r)=>t+r.to-r.from+step,0),runs:runs.length}))
}
console.error(JSON.stringify(sum))
