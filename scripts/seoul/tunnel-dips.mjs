// node scripts/seoul/tunnel-dips.mjs
// Station depths are known, or estimated from the ground above. A straight
// line between two of them leaves the bore above ground where the railway
// passes under a valley. Add low points between the stations, as far as the
// ruling grade allows, from the 64 m elevation grid. Writes
// src/seoul/tunnel-dips.json: 'line from to' -> [fraction of the leg, height].
import {writeFileSync} from 'node:fs'
import dips from '../../src/seoul/tunnel-dips.json' with {type:'json'}
import {routes} from '../../src/seoul/network.ts'
import {isTube,proportions} from '../../src/scene/way.ts'

for(const key of Object.keys(dips))delete dips[key]
const {scenery}=await import('./audit-sidetracks.mjs')
const step=20,cover=1.2,out={}
// The line climbs out of the Chowol cutting onto a two kilometre viaduct
// (cab view y1SC3C0GhiI, 1110-1212 s). Heights are estimates against the
// river plain, with the climb as steep as the ruling grade allows. Between
// Bubal and Yeoju the line follows the low hills (2360-3040 s), where a
// straight grade ran up to 18 m below the fields.
// West of the Omokcheon tunnel the line is on a bank and bridges, not in a cut.
const surveyed={
  'Kd K247 K248':[[.247,24.3],[.325,26],[.473,25.5],[.67,20.5]],
  'Kh K414 K415':[[.0986,69.6],[.47,73],[.615,74.5],[.8,80]],
  'Kh K418 K419':[[.181,72.5],[.314,74],[.398,75.5],[.519,71.5],[.663,69],[.76,65.5],[.823,61.5],[.913,57.5]],
  'Kh K419 K420':[[.149,59],[.33,62],[.593,66],[.725,65],[.855,62]]
}
for(const key of Object.keys(routes)){
  const land=scenery(key,1),c=land.c,code=c.line.code==='K9X'?'K9':c.line.code
  const slope=(/^K[14c-io]/.test(code)?.02998:.03498)*.82
  const {roof,tubeR,cy}=proportions(c)
  const mouths=c.track.zones.filter((z,i,all)=>i&&z[1]!==all[i-1][1]).map(z=>z[0])
  const ground=(x,z)=>{
    const i=Math.floor(x/64),j=Math.floor(z/64),u=x/64-i,v=z/64-j
    return (land.raw(i,j)*(1-u)+land.raw(i+1,j)*u)*(1-v)+(land.raw(i,j+1)*(1-u)+land.raw(i+1,j+1)*u)*v
  }
  for(let n=0;n+1<c.stations.length;n++){
    const p=c.stations[n],q=c.stations[n+1],id=[code,p.stop.code,q.stop.code].join(' ')
    if(surveyed[id]){
      out[id]=surveyed[id]
      out[[code,q.stop.code,p.stop.code].join(' ')]=surveyed[id].toReversed().map(([u,y])=>[+(1-u).toFixed(4),y])
    }
    if(out[id]||c.track.profile.some(o=>o[0]>p.d+1&&o[0]<q.d-1))continue
    const half=o=>c.track.profile.find(r=>Math.abs(r[0]-o.d)<.01)[2]
    const a=p.d+half(p),z=q.d-half(q),count=Math.floor((z-a)/step)
    if(count<8)continue
    const ds=Array.from({length:count+1},(_,i)=>a+(z-a)*i/count),h=(z-a)/count
    const base=ds.map(d=>c.frame(d).y)
    const aim=[],least=[]
    // Smaller rivers are only in the land cover, not in the list of bridges.
    const wet=d=>c.track.water?.some(([u,v])=>d>u-30&&d<v+30)||[-45,-30,-15,0,15,30,45].some(e=>{
      const f=c.frame(d+e)
      return land.water(f.x,f.z)
    })
    for(const [i,d] of ds.entries()){
      const f=c.frame(d),s=c.layoutSign(d)
      const surface=Math.min(...[-4,0,4,8].map(x=>{
        const u=f.x-f.dz*x*s,v=f.z+f.dx*x*s
        // Under a river the bed counts.
        return land.water(u,v)?Math.min(ground(u,v),land.ground(u,v)):ground(u,v)
      }))
      const under=c.tunnel(d)
      aim[i]=under?surface-cover-(isTube(c,d)?tubeR+cy+.3:roof+.4):Infinity
      // In daylight the railway keeps its height above roads and rivers. It
      // only comes down to the ground right in front of a mouth.
      least[i]=under?-Infinity:wet(d)||!mouths.some(p=>Math.abs(p-d)<150)?base[i]:Math.min(base[i],surface+.8)
    }
    if(!aim.some((y,i)=>base[i]-y>1.5))continue
    least[0]=base[0];least[count]=base[count]
    for(const [list,pick,sign] of [[aim,Math.min,1],[least,Math.max,-1]]){
      for(let i=1;i<=count;i++)list[i]=pick(list[i],list[i-1]+sign*slope*h)
      for(let i=count-1;i>=0;i--)list[i]=pick(list[i],list[i+1]+sign*slope*h)
    }
    const y=base.map((b,i)=>Math.max(Math.min(b,aim[i]),least[i]))
    // Keep few nodes: every one of them levels out.
    const nodes=[]
    const split=(i,j)=>{
      if(j-i<8)return
      let worst=0,at=0
      for(let k=i+4;k<=j-4;k++){
        const e=Math.abs(y[k]-(y[i]+(y[j]-y[i])*(k-i)/(j-i)))
        if(e>worst){worst=e;at=k}
      }
      if(worst<1.5)return
      split(i,at);nodes.push(at);split(at,j)
    }
    split(0,count)
    // Pass under a low rise between two valleys without climbing into it.
    for(let i=0;i<nodes.length;){
      const v=y[nodes[i]],l=y[nodes[i-1]??0],r=y[nodes[i+1]??count]
      if(v>l&&v>r&&v-Math.max(l,r)<8){nodes.splice(i,1);i=0}else i++
    }
    // The straight runs between the nodes must not sink the open line.
    for(let more=true;more;){
      more=false
      const at=[0,...nodes,count]
      let worst=1,add=0
      for(let i=1;i<at.length;i++)for(let k=at[i-1]+4;k<=at[i]-4;k++){
        const under=y[k]-(y[at[i-1]]+(y[at[i]]-y[at[i-1]])*(k-at[i-1])/(at[i]-at[i-1]))
        if(!c.tunnel(ds[k])&&under>worst){worst=under;add=k}
      }
      if(add){nodes.push(add);nodes.sort((p,q)=>p-q);more=true}
    }
    if(!nodes.length)continue
    const row=nodes.map(i=>[+((ds[i]-p.d)/(q.d-p.d)).toFixed(4),+y[i].toFixed(1)])
    out[id]=row
    out[[code,q.stop.code,p.stop.code].join(' ')]=row.toReversed().map(([u,y])=>[+(1-u).toFixed(4),y])
  }
}
writeFileSync(new URL('../../src/seoul/tunnel-dips.json',import.meta.url),'{\n'+Object.entries(out).map(([k,v])=>JSON.stringify(k)+': '+JSON.stringify(v)).join(',\n')+'\n}\n')
console.error(Object.keys(out).length/2+' legs')
