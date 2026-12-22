// 동부 역의 건물과 배선. Rust 쪽은 scene/oksu_station.rs의 시험이다.
import {MeshBasicMaterial} from 'three'
import {Batch} from '../../../../src/scene/geometry.ts'
import {vergeLand} from '../../../../src/scene/verge.ts'
import {gapAt} from '../../../../src/scene/way.ts'
import {oksuStation} from '../../../../src/scene/oksu-station.ts'
import {jayangStation} from '../../../../src/scene/jayang.ts'
import {hanyangPlatform} from '../../../../src/scene/hanyang-platform.ts'
import {hanyangSeoul} from '../../../../src/scene/hanyang-seoul.ts'
import {hanyangSide,hanyangOverlay} from '../../../../src/scene/hanyang-yard.ts'
import {konkukHall} from '../../../../src/scene/konkuk.ts'
import {jangamStation} from '../../../../src/scene/dobong.ts'
import {dobongsanStation} from '../../../../src/scene/stations/dobongsan.ts'
import {junctionTracks} from '../../../../src/scene/seongsu.ts'
import {seongsuCell,yardCell} from '../../../../src/seoul/seongsu.ts'
import {trip,surfaces,courseInput} from '../../fixture.mjs'
import {ground} from './roads.mjs'

/** 안내 표지는 이름만 같은 재질로 대신한다. Signs::stand_in과 이름이 같다. */
const names=['name','opposite','exterior','liftName','warning','store','mall','towerAd','gangnamGuide','pole','farPole','platform','farPlatform',
  'exit','farExit','waiting','daiso','office','yongsanTransfer','map','led','stop','indicator','car','operator','header','farHeader']
function signs(kit){
  const labels={ads:[0,1,2,3].map(i=>'sign-ad'+i),korail:false}
  for(const n of names)labels[n]='sign-'+n
  for(const key of [...labels.ads,...names.map(n=>labels[n])])kit.set(key,new MeshBasicMaterial())
  labels.nameFor=other=>other?labels.opposite:labels.name
  return labels
}
const sites={
  jayang:['K7','728',(b,st,o)=>jayangStation(b,st,o.labels,o.f,o.gap)],
  oksu:['K3','335',(b,st,o)=>oksuStation(b,st,o.aprons,o.labels,o.f,o.gap,o.bench)],
  'oksu Gyeongui':['Kc','K114',(b,st,o)=>oksuStation(b,st,o.aprons,o.labels,o.f,o.gap,o.bench)],
  'hanyang Seoul':['K2','209',(b,st,o)=>hanyangSeoul(b,st,o.lo,o.hi,o.f)],
  'hanyang Ansan':['K4','449',(b,st,o)=>hanyangPlatform(b,st,o.a,o.z,o.lo,o.hi,o.aprons)],
  'hanyang Suin':['Kd','K251',(b,st,o)=>hanyangPlatform(b,st,o.a,o.z,o.lo,o.hi,o.aprons)],
  konkuk:['K2','212',(b,st,o)=>konkukHall(b,st,o.lo,o.hi,o.f)],
  dobongsan:['K7','710',(b,st,o)=>dobongsanStation(b,st,o.aprons,o.labels,o.f,x=>b.box('base',st.d,x,4,1,2,3,0x123456))],
  jangam:['K7','709',(b,st,o)=>jangamStation(b,st,o.aprons[0],o.labels,o.f)]
}
const cases={}
for(const [name,[route,code,draw]] of Object.entries(sites))for(const dir of [1,-1])for(const land of [true,false]){
  cases[name+(dir>0?' out':' back')+(land?' on land':'')]=async()=>{
    const {course:c,input}=await trip(route,dir>0?0:-1,dir),kit=await surfaces()
    const st=c.stations.find(s=>s.stop.code===code)
    if(!st)throw Error('역 없음 '+route+' '+code+': '+c.stations.map(s=>s.stop.code+s.stop.name).join(' '))
    if(land)vergeLand.set(c,{ground,plantingClear:()=>true})
    const gap=gapAt(c,st.d),e=st.edge,b=new Batch(c,kit)
    const aprons=[{left:gap+e,right:gap+e+7.3,fence:1},{left:-e-7.3,right:-e,fence:-1}]
    const o={f:1.13,gap,aprons,lo:-e-9.1,hi:gap+e+9.1,a:st.d-st.half-3,z:st.d+st.half+3}
    draw(b,st,{...o,labels:signs(kit),bench:(d,x,s)=>b.box('base',d,x,s,1,2,3,0x123456)})
    return {input:{...input,index:c.stations.indexOf(st),land,f:o.f,gap,lo:o.lo,hi:o.hi,a:o.a,z:o.z,aprons:Float64Array.from(aprons.flatMap(p=>[p.left,p.right,p.fence]))},
      output:b.finish().group}
  }
}
for(const [name,route,from,dir] of [['loop out','K2','시청',1],['loop back','K2','시청',-1],['branch out','K2S','성수',1],['branch back','K2S','신설동',-1]]){
  cases['junction '+name]=async()=>{
    const {course:c,input}=await trip(route,from,dir),kit=await surfaces(),roads=[],out=[]
    for(const key of ['K2','K2S'])for(const d of [1,-1])roads.push(courseInput((await trip(key,0,d)).course))
    vergeLand.set(c,{ground,plantingClear:()=>true})
    for(let a=-480;a<c.length+400;a+=60){
      const b=new Batch(c,kit),cells=[seongsuCell(c,a,a+60),yardCell(c,a,a+60)].filter(Boolean)
      for(const j of cells)junctionTracks(b,j,a,a+60)
      if(cells.length)out.push([a,b.finish().group])
    }
    return {input:{...input,roads},output:out}
  }
}
// 한대앞 배선: 지상 철도 자료를 바꾸는 표와 유치선 폭.
for(const [route,code] of [['K4','449'],['Kd','K251']])for(const dir of [1,-1])cases['overlay '+route+(dir>0?' out':' back')]=async()=>{
  const {course:c,input}=await trip(route,dir>0?0:-1,dir),st=c.stations.find(s=>s.stop.code===code)
  const rows=[]
  for(let t=-1000;t<420;t+=13)for(let q=-30;q<=30;q+=4.1){
    const x=-10996.5-.61171*t+.79108*q,z=28445.2-.79108*t-.61171*q
    rows.push(x,z,x-.61171*13,z-.79108*13)
  }
  const out=[],side=[]
  for(let i=0;i<rows.length;i+=4)out.push(hanyangOverlay(c,rows.slice(i,i+4),ground))
  for(let t=-300;t<450;t+=3.7)for(const s of [-1,1])side.push(hanyangSide(c,st.d+t*c.dir,s))
  return {input:{...input,rows:Float64Array.from(rows),index:c.stations.indexOf(st)},
    output:{side:Float64Array.from(side),rows:out.map(v=>v===undefined?'mapped':v===null?null:[...v.row,v.y,v.h])}}
}
export default cases
