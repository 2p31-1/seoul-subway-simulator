// 지도에서 온 유치선의 높이와 받침. 실제 유치선 자료를 쓰고 지형과 이웃 선로는 식으로 대신한다.
import * as T from 'three'
import {unzip} from '../../../../src/city.ts'
import {Batch} from '../../../../src/scene/geometry.ts'
import {SidetrackLevels,drawSidetrackBed,onPlatform,sidetrackMastClear} from '../../../../src/scene/sidetrack-support.ts'
import {surfaces,trip} from '../../fixture.mjs'
const ground=(x,z)=>12+9*Math.sin(x*.013)*Math.cos(z*.017)+3*Math.sin(z*.19)
const adjacent=(x,z)=>({distance:Math.abs(x*.31+z*.17)%60,height:15+4*Math.sin(x*.01)})
let kit,all
const run=(route,dir,near)=>async()=>{
  kit??=await surfaces()
  all??=JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-yards.bin')))
  const {course:c,input}=await trip(route,dir>0?0:-1,dir),p=c.frame(c.stations.find(s=>s.stop.name===near).d)
  const i=Math.floor(p.x/250),j=Math.floor(p.z/250),yards={}
  for(let a=-4;a<=4;a++)for(let b=-4;b<=4;b++){const k=(i+a)+','+(j+b);if(all[k])yards[k]=all[k]}
  const levels=new SidetrackLevels(),heights=[],clear=[],b=new Batch(c,kit),paving=new T.BoxGeometry()
  for(const rows of Object.values(yards))for(const row of rows){
    const [y,h]=[0,2].map(k=>levels.at({ground},yards,{adjacent},c,row[k],row[k+1]))
    heights.push(y,h);drawSidetrackBed(b,paving,{ground},row,y,h)
    for(const d of [0,1.7,1.9,11])clear.push(sidetrackMastClear(yards,row[0]+d,row[1]-d))
  }
  // 승강장 바닥 위의 점은 전주 자리에서 빠진다. 끝과 옆 가장자리 양쪽을 묻는다.
  const points=[],floor=[]
  for(const s of c.stations)for(const t of [-s.half-3,-s.half-.2,-40,0,55,s.half+.2,s.half+3])for(let v=-22;v<=30;v+=2.6){
    const f=c.frame(s.d+t),q=[f.x-f.dz*v,f.z+f.dx*v];points.push(q);floor.push(onPlatform(c,...q))
  }
  return {input:{...input,yards,points},output:{heights,clear,floor,group:b.finish().group}}
}
export default {'용산 경의중앙선':run('Kc',1,'용산'),'용산 1호선':run('K1',-1,'용산'),'구로':run('K1',1,'구로'),'지축':run('K3',1,'지축')}
