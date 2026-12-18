// Batch의 모든 메서드를 곡선 구간에서 부른다. Rust 쪽은 scene/geometry.rs의 시험이다.
import * as T from 'three'
import {Batch,random,tint} from '../../../../src/scene/geometry.ts'
import {trip,surfaces} from '../../fixture.mjs'
const run=(route,from,dir,at)=>async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces()
  const b=new Batch(course,kit,'시험'),r=random(91),o=new T.OctahedronGeometry(.4)
  for(let i=0;i<60;i++){
    const d=at+i*1.7,x=(r()-.5)*12,y=r()*5
    b.box('steel',d,x,y,.2+r(),.3,1.1,0x8899aa,r(),r()*.3,-r()*.2)
    b.pole('paint',d,x,y,.05+r()*.3,2.2,'#c84');b.face('light',d,x,y,1,2,.7,undefined,.2)
    b.block('column',i,y,-i,.1+r(),3,.2,tint(0xffffff,r()),r())
    b.rod('chrome',b.coord(d,x,y),b.coord(d+2,-x,y+1),.04,0x112233);b.rod('base',b.coord(d,x,0),b.coord(d,x,3),.05,0xffffff,.3)
    b.pipe('rubber',d,d+3,x,y,.02);b.place(o,'granite',d,x,y,1,2,3,new T.Color(.1,.2,.3))
    b.quad('tile',b.coord(d,0,0),b.coord(d+1,0,0),b.coord(d+1,0,1),b.coord(d,0,1),0xddeeff,1.27)
  }
  const profile=[[-2,0],[-1,.4,.6],[1,.4,.8],[2,0,1.1]]
  b.sweep('cement',at,at+97,profile);b.sweep('cement',at+97,at+97.00001,profile)
  b.sweep('rail-web',at,at+60,profile,0x8a7766,2.6,1.5,d=>Math.sin(d*.02),(d,x,y)=>1-.01*Math.abs(x)-.02*y,true,d=>1+.001*d,at,(d,x,y)=>y+.1*Math.cos(x+d))
  return {input:{...input,at},output:b.finish().group}
}
export default {straight:run('K3',0,1,900),curve:run('K2',0,1,3100),reverse:run('K1',-1,-1,5200),tram:run('Kj',0,1,2000)}
