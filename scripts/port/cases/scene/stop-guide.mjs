// 정차 안내의 상태, 위치, 부착물. Rust 쪽은 scene/stop_guide.rs의 시험이다.
import {Batch} from '../../../../src/scene/geometry.ts'
import {stopGuideState,indicatorDistance,stopGuidePosition,fitStopGuide,stopDisplay,stopPlate} from '../../../../src/scene/stop-guide.ts'
import {trip,surfaces} from '../../fixture.mjs'
const errors=[-25,-20.001,-20,-19.9995,-3.2,-3.0015,-3.0005,-3,-2.9,-.4005,-.4,-.0004,0,.0005,.4,.4005,.9995,1,1.0005,1.25,1.2501,NaN]
const states=()=>{
  const input=[]
  for(const error of errors)for(const open of [0,.0001,.5])for(const elapsed of [3.2,3.5,8.75])for(const flash of [false,true])
    for(const entrance of [20,30])input.push([error,open,elapsed,flash?1:0,entrance])
  return {input,output:input.map(([e,o,t,f,n])=>stopGuideState(e,o,t,!!f,n)??null)}
}
// 표시기와 정지 위치 표지의 그림. Rust는 그리기 명령을 비교한다.
const drawings=()=>{
  const input=[],sheet=(w,h,v,draw)=>{const c=document.createElement('canvas');c.width=w;c.height=h;draw(c.getContext('2d'));input.push({w,h,...v,ops:JSON.stringify(c.recorder.log)})}
  for(const bar of [false,true]){
    sheet(256,128,{display:true,bar},p=>stopDisplay(p,256,128,undefined,bar))
    for(const error of errors)for(const [open,elapsed,flash] of [[0,3.2,false],[.5,8.75,true]]){
      const state=stopGuideState(error,open,elapsed,flash,30)
      sheet(256,128,{display:true,bar,state:state??null},p=>stopDisplay(p,256,128,state,bar))
    }
  }
  for(const [disc,rail] of [[true,false],[true,true],[false,true],[false,false]])for(const count of [1,2,4,6,10])for(const station of ['옥수','동대문역사문화공원','Seoul','총신대입구(이수)'])
    sheet(256,384,{station,count,disc,rail},p=>stopPlate(p,256,384,station,count,disc,rail))
  return {input,output:input.length}
}
const along=(route,from,dir)=>async()=>{
  const {course,input}=await trip(route,from,dir),kit=await surfaces()
  const b=new Batch(course,kit)
  for(const st of course.stations)fitStopGuide(b,st,'paint',st.index%3?'light':undefined)
  return {input,output:{at:course.stations.map(st=>({indicator:indicatorDistance(course,st),...stopGuidePosition(course,st)})),model:b.finish().group}}
}
export default {states,drawings,line2:along('K2',0,1),line5:along('K5',0,1),line9:along('K9',0,-1),arex:along('Ke',0,1),shuttle:along('K1G',0,1),
  back:along('K1G',-1,-1),sillim:along('Kn',0,1),ever:along('Kj',0,1),kimpo:along('Kk',0,1),line4:along('K4',-1,-1)}
