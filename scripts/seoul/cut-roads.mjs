// node scripts/seoul/cut-roads.mjs
// Streets on both sides of a ramp reach over its retaining walls: the map has
// centre lines only, and widths follow the class of the road. Take the excess
// off the side of the railway and keep the far kerb. Move the centre only
// where less than 60 % of the width would remain. Decks across the line stay.
// A street the map draws across the cut without a bridge, lower than a train
// is high, goes: width 0.
// Writes src/seoul/cut-roads.json: line -> [x, z, u, v of the map, then of the model, width].
// Run surface-levels.mjs first.
import {writeFileSync} from 'node:fs'
import table from '../../native/metal/src/port/data/cut-roads.json' with {type:'json'}
import {routes} from '../../src/seoul/network.ts'
import {arexWestAt} from '../../src/scene/arex-west.ts'
import {outerAxis} from '../../src/scene/way.ts'
import {cutRise} from '../../src/scene/seoul-land.ts'

for(const key of Object.keys(table))delete table[key]
const {scenery}=await import('./audit-sidetracks.mjs')
const wall=2.83+.3,out={},pavement=w=>w>=10?2.66:1.74
for(const key of Object.keys(routes)){
  const land=scenery(key,1,undefined,false),c=land.c,code=c.line.code
  if(out[code])continue
  const cells=new Set(),spots=new Map()
  for(let d=0;d<c.length;d+=4){
    if(c.tunnel(d)||arexWestAt(c,d)||cutRise(c,d)<=.8||c.track.water?.some(([a,b])=>d>a-10&&d<b+10))continue
    const p=c.frame(d),i=Math.floor(p.x/250),j=Math.floor(p.z/250)
    for(let u=i-1;u<=i+1;u++)for(let v=j-1;v<=j+1;v++)cells.add(u+','+v)
    const k=Math.floor(p.x/32)+','+Math.floor(p.z/32)
    if(!spots.has(k))spots.set(k,[])
    spots.get(k).push({d,p})
  }
  // The walled stretch beside a point: side of the line and distance from its axis.
  const beside=(x,z)=>{
    let best
    const a=Math.floor(x/32),b=Math.floor(z/32)
    for(let i=a-1;i<=a+1;i++)for(let j=b-1;j<=b+1;j++)for(const s of spots.get(i+','+j)??[]){
      const r=Math.hypot(s.p.x-x,s.p.z-z)
      if(r<(best?.r??30))best={...s,r}
    }
    if(!best)return
    const {d,p}=best,s=c.layoutSign(d),along=(x-p.x)*p.dx+(z-p.z)*p.dz
    if(Math.abs(along)>4)return
    const q=((z-p.z)*p.dx-(x-p.x)*p.dz)*s,left=outerAxis(c,d,-1),right=outerAxis(c,d,1)
    const side=q<left?-1:q>right?1:0
    return {d,p,s,side,off:side<0?left-q:q-right}
  }
  const moved=new Map(),rows=[...cells].flatMap(k=>land.roads[k]??[])
  for(const row of rows){
    const [x,z,u,v,w,bridge,,,freeway]=row,length=Math.hypot(u-x,v-z)
    if(bridge||freeway||length<1)continue
    const ends=[beside(x,z),beside(u,v)]
    if(ends[0]&&ends[1]&&ends[0].side!==ends[1].side)continue
    for(const [i,[a,b]] of [[x,z],[u,v]].entries()){
      const n=ends[i]
      if(!n?.side||Math.abs((u-x)*n.p.dx+(v-z)*n.p.dz)<.94*length)continue
      const outer=n.off+w/2
      let width=w
      for(let i=0;i<3;i++)width=Math.min(w,outer-wall-pavement(width))
      if(width>w-.05)continue
      width=Math.max(width,w*.6)
      const centre=Math.max(outer-width/2,wall+pavement(width)+width/2),k=a+','+b
      if(centre<=(moved.get(k)?.centre??0))continue
      const step=(centre-n.off)*n.side*n.s
      moved.set(k,{centre,width,x:+(a-n.p.dz*step).toFixed(1),z:+(b+n.p.dx*step).toFixed(1)})
    }
  }
  let graded
  const across=row=>{
    const [x,z,u,v,,bridge]=row,length=Math.hypot(u-x,v-z)
    if(bridge||length<1)return false
    for(let s=0;s<=length;s++){
      const t=s/length,n=beside(x+(u-x)*t,z+(v-z)*t)
      if(!n||n.side&&n.off>2.83)continue
      const {a,b}=(graded??=scenery(key,1)).roadSurface.profile(row),y=a+(b-a)*t-n.p.y
      if(y>.4&&y<4.5)return true
    }
    return false
  }
  const list=[]
  for(const row of rows){
    const [x,z,u,v,w,bridge]=row
    if(across(row)){list.push([x,z,u,v,x,z,u,v,0]);continue}
    const a=moved.get(x+','+z),b=moved.get(u+','+v)
    if(!a&&!b||bridge)continue
    list.push([x,z,u,v,a?.x??x,a?.z??z,b?.x??u,b?.z??v,+Math.min(w,a?.width??w,b?.width??w).toFixed(1)])
  }
  if(list.length)out[code]=list
}
writeFileSync(new URL('../../native/metal/src/port/data/cut-roads.json',import.meta.url),'{\n'+Object.entries(out).map(([k,v])=>JSON.stringify(k)+': [\n'+v.map(r=>JSON.stringify(r)).join(',\n')+'\n]').join(',\n')+'\n}\n')
console.error(Object.entries(out).map(([k,v])=>k+' '+v.length).join(', '))
