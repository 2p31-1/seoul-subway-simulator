// node scripts/seoul/audit-cuts.mjs [--runs] [K1 K4 …]
// Open cuts between retaining walls (way.ts), every 8 m in one direction:
//   bare    the wall stands more than 3 m clear of the land behind it (metres of line)
//   roads   a street or its pavement reaches into the train's way (metres of street)
//   buried  land lies on the rails or in the train's way inside the walls
// One JSON line per route, with --runs one per stretch. Terrain comes from the
// 64 m elevation grid, so this checks the model only.
import {routes} from '../../src/seoul/network.ts'
import {gapAt,outerAxis} from '../../src/scene/way.ts'
import {walledCut} from '../../src/scene/stations/sindun.ts'
import {joinOpenings} from '../../src/scene/yard-joins.ts'
import {arexWestAt} from '../../src/scene/arex-west.ts'
import {corrected} from '../../src/scene/road-grade.ts'
import {vergeLand} from '../../src/scene/verge.ts'
import {scenery} from './audit-sidetracks.mjs'

const options=process.argv.slice(2),keys=options.filter(k=>!k.startsWith('--')),step=8
const seen=new Set(),sum={walls:0,bare:0,buried:0,roads:0}
for(const key of Object.keys(routes).filter(k=>!keys.length||keys.includes(k))){
  const land=scenery(key,1),c=land.c,out={key,walls:0,bare:0,buried:0,roads:0,most:0},runs=[]
  vergeLand.set(c,land)
  // As in audit-tunnel-cover: the ground shader interpolates these.
  const masked=(x,z,ground)=>{
    const i=Math.floor(x/32),j=Math.floor(z/32),u=x/32-i,v=z/32-j,at=(i,j)=>land.tunnelNodes.get(i*65536+j)??{x:0,y:0,inside:-10}
    const three=u+v<=1?[[1-u-v,at(i,j)],[u,at(i+1,j)],[v,at(i,j+1)]]:[[u+v-1,at(i+1,j+1)],[1-v,at(i+1,j)],[1-u,at(i,j+1)]]
    const [across,y,inside]=['x','y','inside'].map(k=>three.reduce((t,[w,n])=>t+w*n[k],0))
    return inside>0&&Math.abs(across)<6.4&&ground-y>-.64&&ground-y<7.32
  }
  let last
  const note=(kind,d,size)=>{
    out[kind]+=step
    const run=runs.findLast(r=>r.kind===kind)
    if(run&&d-run.to<=step*3){run.to=d;run.size=Math.max(run.size,size)}else runs.push({kind,from:d,to:d,size})
  }
  for(let d=0;d<c.length;d+=step){
    if(c.tunnel(d)||arexWestAt(c,d)||c.track.water?.some(([a,b])=>d>a-10&&d<b+10))continue
    const p=c.frame(d),top=c.surfaceLevel(d)-p.y
    if(top<.8||walledCut(c,d)||c.line.code.startsWith('K1')&&c.before(d).stop.code==='139')continue
    const id=Math.round(p.x/12)+','+Math.round(p.z/12)
    if(seen.has(id))continue
    seen.add(id)
    out.walls+=step
    const s=c.layoutSign(d),at=q=>[p.x-p.dz*q*s,p.z+p.dx*q*s],gap=gapAt(c,d)
    const back=Math.max(...[-1,1].map(e=>joinOpenings(c,d,d+.01,e).length?0:top-(land.ground(...at(outerAxis(c,d,e)+e*4.5))-p.y)))
    if(back>3){note('bare',d,back);out.most=Math.max(out.most,back)}
    const deep=Math.max(...[-1.5,0,1.5,gap-1.5,gap,gap+1.5].map(q=>{
      const [x,z]=at(q),ground=land.ground(x,z)
      return ground>p.y-.3&&ground<p.y+5&&!masked(x,z,ground)?ground-p.y:-1
    }))
    if(deep>-1)note('buried',d,deep)
  }
  const tiles=new Set(),near=new Map()
  for(let d=0;d<c.length;d+=4){
    const p=c.frame(d)
    if(c.tunnel(d)||c.surfaceLevel(d)-p.y<.8)continue
    const k=Math.floor(p.x/16)+','+Math.floor(p.z/16)
    if(!near.has(k))near.set(k,[])
    near.get(k).push({d,p})
    for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++)tiles.add((Math.floor(p.x/250)+i)+','+(Math.floor(p.z/250)+j))
  }
  for(const tile of tiles)for(const row of corrected(land.roads[tile]??[])){
    const [x,z,u,v,w]=row,length=Math.hypot(u-x,v-z)
    if(length<1)continue
    const {a,b}=land.roadSurface.profile(row),reach=w/2+(row[5]||row[8]?0:w>=10?2.56:1.64),count=Math.ceil(length/4)
    for(let i=0;i<count;i++){
      const t=(i+.5)/count,y=a+(b-a)*t
      const hit=[-1,-.5,0,.5,1].some(e=>{
        const px=x+(u-x)*t-(v-z)/length*reach*e,pz=z+(v-z)*t+(u-x)/length*reach*e
        const i=Math.floor(px/16),j=Math.floor(pz/16)
        for(let m=i-1;m<=i+1;m++)for(let n=j-1;n<=j+1;n++)for(const {d,p} of near.get(m+','+n)??[]){
          if(Math.abs((px-p.x)*p.dx+(pz-p.z)*p.dz)>2.1||y<p.y+.4||y>p.y+4.5)continue
          const q=((pz-p.z)*p.dx-(px-p.x)*p.dz)*c.layoutSign(d)
          if(q>outerAxis(c,d,-1)-1.7&&q<outerAxis(c,d,1)+1.7){last={d,h:y-p.y};return true}
        }
      })
      if(!hit)continue
      out.roads+=length/count
      runs.push({kind:'roads',from:last.d,to:last.d,size:last.h})
    }
  }
  out.roads=Math.round(out.roads)
  for(const k of ['walls','bare','buried','roads'])sum[k]+=out[k]
  if(!options.includes('--runs'))console.log(JSON.stringify({...out,most:+out.most.toFixed(1)}))
  else for(const r of runs)console.log(JSON.stringify({key,kind:r.kind,near:c.before(r.from).stop.name,after:Math.round(r.from-c.before(r.from).d),length:r.to-r.from+step,size:+r.size.toFixed(1)}))
}
console.error(JSON.stringify(sum))
