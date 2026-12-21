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
for(const key of Object.keys(routes)){
  const land=scenery(key,1),c=land.c,code=c.line.code==='K9X'?'K9':c.line.code
  const slope=(/^K[14c-io]/.test(code)?.02998:.03498)*.82
  const {roof,tubeR,cy}=proportions(c)
  const ground=(x,z)=>{
    const i=Math.floor(x/64),j=Math.floor(z/64),u=x/64-i,v=z/64-j
    return (land.raw(i,j)*(1-u)+land.raw(i+1,j)*u)*(1-v)+(land.raw(i,j+1)*(1-u)+land.raw(i+1,j+1)*u)*v
  }
  for(let n=0;n+1<c.stations.length;n++){
    const p=c.stations[n],q=c.stations[n+1],id=[code,p.stop.code,q.stop.code].join(' ')
    if(out[id]||c.track.profile.some(o=>o[0]>p.d+1&&o[0]<q.d-1))continue
    const half=o=>c.track.profile.find(r=>Math.abs(r[0]-o.d)<.01)[2]
    const a=p.d+half(p),z=q.d-half(q),count=Math.floor((z-a)/step)
    if(count<8)continue
    const ds=Array.from({length:count+1},(_,i)=>a+(z-a)*i/count),h=(z-a)/count
    const base=ds.map(d=>c.frame(d).y)
    const aim=[],least=[]
    for(const [i,d] of ds.entries()){
      const f=c.frame(d),s=c.layoutSign(d)
      const surface=Math.min(...[-4,0,4,8].map(x=>{
        const u=f.x-f.dz*x*s,v=f.z+f.dx*x*s
        // Under a river the bed counts.
        return land.water(u,v)?Math.min(ground(u,v),land.ground(u,v)):ground(u,v)
      }))
      const under=c.tunnel(d)
      aim[i]=under?surface-cover-(isTube(c,d)?tubeR+cy+.3:roof+.4):Infinity
      // In daylight the railway stays on the ground or its bridge.
      least[i]=under?-Infinity:c.track.water?.some(([u,v])=>d>u-30&&d<v+30)?base[i]:Math.min(base[i],surface+.8)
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
    if(!nodes.length)continue
    const row=nodes.map(i=>[+((ds[i]-p.d)/(q.d-p.d)).toFixed(4),+y[i].toFixed(1)])
    out[id]=row
    out[[code,q.stop.code,p.stop.code].join(' ')]=row.toReversed().map(([u,y])=>[+(1-u).toFixed(4),y])
  }
}
writeFileSync(new URL('../../src/seoul/tunnel-dips.json',import.meta.url),'{\n'+Object.entries(out).map(([k,v])=>JSON.stringify(k)+': '+JSON.stringify(v)).join(',\n')+'\n}\n')
console.error(Object.keys(out).length/2+' legs')
