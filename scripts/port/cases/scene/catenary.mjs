// 전차선. 지지물, 가공선, 한강 교량, 청담 교량을 노선 전체에서 부른다.
import {Batch} from '../../../../src/scene/geometry.ts'
import * as cat from '../../../../src/scene/catenary.ts'
import {supportType} from '../../../../src/scene/catenary-types.ts'
import {rigidSection} from '../../../../src/scene/rigid-ocs.ts'
import {hanLayout,hanPosition,hanSiding} from '../../../../src/scene/han.ts'
import {sharedRoute} from '../../../../src/seoul/track-spacing.ts'
import {gapAt,sidingAt} from '../../../../src/scene/way.ts'
import {trip,surfaces} from '../../fixture.mjs'
// Rust 시험과 같은 식이다.
const gap=d=>4.3+.002*(d%97)
const run=(route,from,dir,every=1)=>async()=>{
  const {course:c,input}=await trip(route,from,dir),kit=await surfaces()
  const build=f=>{const b=new Batch(c,kit);f(b);return b.finish().group}
  const grid=[];cat.supports(0,c.length,d=>grid.push(d))
  const kinds=grid.map(d=>supportType(c,d))
  const points=[]
  for(let d=-31.7;d<c.length+40;d+=7.31*every)points.push(d)
  const supports=[]
  grid.forEach((d,i)=>{
    // 지지물 종류가 바뀌는 곳은 모두 넣고 나머지는 솎는다.
    if(i%every&&kinds[i]===kinds[i-1]&&kinds[i]===kinds[i+1])return
    const h=hanLayout(c,d),rails=sharedRoute(c,d)?[0]:h?[...h.positions,...hanSiding(c,d)]:[0,gapAt(c,d)]
    const off=h?0:sidingAt(c,d)
    if(off)rails.push(off,rails[1]-off)
    supports.push([d,Math.min(...rails)-2.41,Math.max(...rails)+2.41,...rails])
    if(i%5===0)supports.push(rails.length===1?[d,-3,3.1,0]:[d,-14.5,24.3,0,4.2,8.3,16.4,20.5])
  })
  const spans=[]
  for(const [p] of c.track.zones)spans.push([p-45,p],[p,p+31.7])
  for(const s of c.stations)spans.push([s.d-s.half-30,s.d-s.half],[s.d+s.half,s.d+s.half+60])
  const h=c.track.han
  const deck=h?grid.filter(d=>{const t=hanPosition(h,d);return t>=0&&t<=1}).map(d=>[d,...hanLayout(c,d).positions]):[]
  const hangers=c.line.code==='K7'?grid.filter((_,i)=>i%9===0):[]
  const edge=[[900,0,1,6.36,1.9],[930,3.9,-1,7.4,3.1]]
  return {input:{...input,points,supports,spans,deck,hangers,edge},output:{kinds,
    overhead:points.map(d=>{const p=cat.overhead(c,d,d%2<1?0:3.9);return [p.x,p.y,p.top,p.feed,p.height,p.returnX,p.returnY,+p.paired,+rigidSection(c,d)]}),
    supports:build(b=>{for(const [d,l,r,...rails] of supports)cat.support(b,d,rails,l,r)}),
    aerial:build(b=>{for(const [a,z] of spans){cat.aerial(b,a,z,gap);cat.aerial(b,a,z,()=>0)}}),
    han:build(b=>{for(const [d,...rails] of deck)cat.hanSupport(b,d,rails)}),
    hangers:build(b=>{for(const d of hangers)cat.cheongdamSuspension(b,d,0,-1,5.56)}),
    suspension:build(b=>{for(const [d,x,s,top,e] of edge){cat.suspension(b,d,x,s,top,e);cat.suspension(b,d,x,s,top)}})}}
}
// 지지물 종류가 다른 노선을 고르고 솎아서 본다.
export default {
  'K1+':run('K1',0,1,4),'K1-':run('K1',-1,-1,4),'K1S+':run('K1S',0,1,12),'K1G-':run('K1G',-1,-1,12),'K7+':run('K7',0,1,4),'K7-':run('K7',-1,-1,4),
  'Kc+':run('Kc',0,1,9),'Kc-':run('Kc',-1,-1,9),'Ke+':run('Ke',0,1,6),'Ke-':run('Ke',-1,-1,6),'K2+':run('K2',0,1,9),'K4-':run('K4',-1,-1,9),
  'Kd+':run('Kd',0,1,9),'Kh-':run('Kh',-1,-1,6),'Ki+':run('Ki',0,1,6),'Kg+':run('Kg',0,1,9),
  'Kb+':run('Kb',0,1,9),'Kb-':run('Kb',-1,-1,9)
}
