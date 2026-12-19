// 모듈별 대조가 잘 다루지 않는 경계 입력. 자료가 없는 지면, 칸·시간대 경계, 음수 시각, 양방향 노선을 넣는다.
import fs from 'node:fs'
import zlib from 'node:zlib'
import {fileURLToPath} from 'node:url'
import * as T from 'three'
import {trip} from '../../fixture.mjs'
import {random} from '../../../../src/scene/geometry.ts'
import {Flight} from '../../../../src/scene/flight.ts'
import {ResolutionPolicy} from '../../../../src/scene/adaptive.ts'
import * as river from '../../../../src/scene/riverside.ts'
import {riverSailings} from '../../../../src/scene/riverbus-route.ts'
import {getBusRoute,nearbyBusStops} from '../../../../src/scene/bus-routes.ts'
import {surveyRoads} from '../../../../src/scene/road-survey.ts'
import {markingRange} from '../../../../src/scene/road-junction.ts'
import {decodeCover} from '../../../../src/seoul/cover.ts'
import {environmentalStart,kstMinutes,validTime} from '../../../../src/seoul/environment.ts'
import {lightingMode} from '../../../../src/scene/materials.ts'
import * as fleet from '../../../../src/train/fleet.ts'
const file=name=>{const b=zlib.gunzipSync(fs.readFileSync(fileURLToPath(new URL('../../../../public/data/'+name,import.meta.url))));return b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength)}
const f64=list=>Float64Array.from(list)
export const hash=bytes=>{let a=0x811c9dc5;for(const b of bytes)a=Math.imul(a^b,0x01000193)>>>0;return a}

// 자료가 빠진 줄(NaN)과 지붕이 섞인 지면.
const ground=(x,z)=>(Math.floor(x/97)+Math.floor(z/83))%7===0?NaN:40*Math.sin(x*.01)+30*Math.cos(z*.013)
const roof=(x,z)=>Math.floor(x/60)%3===0?62+9*Math.sin(z*.05):Math.floor(x/60)%3===1?NaN:-Infinity
const keys=['forward','back','left','right','up','down','fast']
const fly=(route,from,dir,at,modes)=>async()=>{
  const {course,input}=await trip(route,from,dir),r=random(at),f=new Flight(course,ground,roof),camera=new T.PerspectiveCamera()
  const steps=[],out=[]
  let d=at
  for(const [k,mode] of modes.entries()){
    const follow=k>0&&k%2===1
    f.reset(mode,d,follow?camera:undefined)
    for(let i=0;i<90;i++){
      const held=keys.map(()=>r()<.4),dt=[1/60,.031,.19,.4,0][i%5],look=[(r()-.5)*90,(r()-.5)*60],zoom=i%9===0?(r()-.5)*900:0
      d+=(r()-.3)*8
      steps.push([dt,d,look[0],look[1],zoom,...held.map(Number)])
      f.look(mode,look[0],look[1]);if(zoom)f.zoom(zoom)
      f.move(mode,dt,key=>held[keys.indexOf(key)]);f.update(mode,d);f.place(camera,mode)
      const q=camera.quaternion
      out.push(f.position.x,f.position.y,f.position.z,f.distance,+f.sky,f.glide.speed,f.glide.height,f.glide.boost,+f.glide.boosting,q.x,q.y,q.z,q.w)
    }
  }
  return {input:{...input,at,modes,steps:steps.map(f64)},output:f64(out)}
}
const water=(route,dir)=>async()=>{
  const {course,input}=await trip(route,0,dir),points=[],out=[]
  const bytes=file('seoul-han-water.bin');river.setHanWater(bytes)
  const grid=(x0,x1,z0,z1,step)=>{for(let x=x0;x<=x1;x+=step)for(let z=z0;z<=z1;z+=step)points.push(x,z)}
  grid(6976,8480,3584,4384,32);grid(-12000,10000,-1200,6400,416);grid(5760,6944,-16512,-11648,96);grid(-35776,-33376,1280,3168,32)
  for(const x of [-35700,-35700.01,-33450,-33449.99,-33000,7000,8450,5800,6900])for(const z of [1340,1339.99,3100,3100.01,3620,4340,-11700,-16450,4123.456])points.push(x,z)
  for(let i=0;i<points.length;i+=2){
    const [x,z]=[points[i],points[i+1]]
    out.push(river.hanShore(x,z),+river.hanWater(x,z),river.tidalShore(x,z),river.riverSurface(x,z),river.riverBed(course,x,z,23.7),+river.tidalGrove(x,z,3))
  }
  return {input:{...input,points:f64(points)},output:f64(out)}
}
async function cover(){
  river.setHanWater(file('seoul-han-water.bin'))
  const {course}=await trip('K3',0,1),tiles=decodeCover(file('seoul-cover.bin')),out=river.riverCover(course,tiles),shore=river.shoreCover(out)
  const sum=t=>Object.fromEntries(Object.entries(t).map(([k,v])=>[k,hash(v)]))
  return {input:{},output:{out:sum(out),shore:sum(shore),source:sum(tiles)}}
}
const roads=()=>JSON.parse(new TextDecoder().decode(file('seoul-streets.bin')))[0]
const pick=r=>[0,1,2,3,4,6,7,10,11,16,17,18,21].map(i=>r[i]??0)
function survey(){
  const all=roads(),out={}
  for(const k in all){
    const fixed=surveyRoads(all[k])
    fixed.forEach((r,i)=>{if(r!==all[k][i])out[k+'/'+i]=f64(pick(r))})
  }
  return {input:{},output:out}
}
function junctions(){
  const all=roads(),out={}
  const dense=Object.keys(all).sort((a,b)=>all[b].length-all[a].length).slice(0,60)
  for(const k of [...dense,'-12,23','-13,23','25,8','26,9','-11,22'])if(all[k])out[k]=f64(all[k].flatMap(r=>{const q=markingRange(all,r);return [q.from,q.to]}))
  return {input:{},output:out}
}
function boats(){
  const clocks=[-105,-1,0,35999.99,36000,79200,79200.01,86400,86400*3+45000,-41000]
  const firsts=[682,780,742,660],minutes=[19,18,29,10,14,15,14]
  for(const m of firsts)for(const trip of [0,7])for(const e of [-105.01,-105,-.001,0,.001,2,3,60*minutes[0],60*minutes[0]+1,60*19+299,60*19+300,60*19+300.001])clocks.push((m+trip*60)*60+e)
  for(let t=36000;t<79500;t+=173.3)clocks.push(t)
  return {input:{clocks:f64(clocks)},output:clocks.map(c=>riverSailings(c).map(s=>[s.line,s.trip,s.section,s.x,s.z,s.heading,s.speed,s.boarding,s.at??-1]))}
}
function buses(){
  const points=[],out=[],r=random(77)
  for(let i=0;i<1500;i++)points.push((r()-.5)*36000,(r()-.45)*30000,Math.floor(r()*4294967296)-(i%3?0:4294967296))
  for(const s of nearbyBusStops(0,2000,900))points.push(s.x+240,s.z,5,s.x,s.z,0)
  for(let i=0;i<points.length;i+=3)for(const kind of ['blue','green'])out.push(getBusRoute(points[i],points[i+1],kind,points[i+2])??'')
  const near=[[0,0,240],[250,250,0],[-250,500,500],[100,100,-1],[0,0,2001],[NaN,0,5]].map(p=>nearbyBusStops(...p).map(s=>s.id))
  return {input:{points:f64(points)},output:{routes:out,near}}
}
function clocks(){
  const times=[],starts=[]
  for(let t=-2e12;t<3e12;t+=9.7e9+123456)times.push(Math.round(t))
  for(const m of [2,5,8,11])for(let h=0;h<24;h+=.05)times.push(Math.round(Date.UTC(2026,m,21)+h*3600000))
  for(const time of ['','00:00','23:59','24:00','9:30'])for(const light of ['real','day','dusk','night'])for(const now of [0,-1,1742439600000,1766100000123])for(const service of [undefined,0,86400.5])starts.push([time,light,now,service??null])
  return {input:{times:f64(times),starts},output:{light:times.map(t=>lightingMode('real',t)),clock:times.map(kstMinutes),
    start:starts.map(([time,light,now,service])=>environmentalStart({time,light},77.25,now,service??undefined)),valid:['00:00','29:00','20:60',' 1:00','12:30\n'].map(validTime)}}
}
function trains(){
  const codes=['K1','K1G','K2','K2S','K2D','K3','K4','K5','K6','K7','K8','K9','K9X','Ka','Kb','Kc','Kd','Ke','KeX','Kf','Kg','Kh','Ki','Kj','Kk','Kl','Km','Kn','Ko','Kp','G','M','Mb','H','T','C','Y','F','Z','N','A','I','S','E']
  const vehicles=[null,'311047','5111','312014','312025','5001','9999'],out={}
  for(const code of codes)for(const v of vehicles){
    const s=fleet.getTrainSpec(code,v??undefined)
    out[code+'/'+v]={...s,doors:f64(s.doors),rear:fleet.rearNumber(s),cars:Array.from({length:s.count},(_,i)=>fleet.metroCar(s,i)??null)}
  }
  const calls=[[],['201'],['201','202'],['202','201'],['201','243'],['243','201'],['211','211-1'],['211-4','211-3'],['234','234-1'],['234-4','234-3'],['x','y']]
  const reverse=[]
  for(const code of ['K2','K2S','K2D'])for(const c of calls)for(const to of ['성수','신도림','까치산'])reverse.push(fleet.lineTwoReverse(code,c.map(code=>({code})),to))
  return {input:{codes,vehicles,calls},output:{spec:out,reverse}}
}
function policy(){
  const p=new ResolutionPolicy(),r=random(3),times=[],out=[]
  let now=0
  for(let i=0;i<9000;i++){
    const phase=Math.floor(i/700)%4
    now+=i%811===0?400:i%997===0?0:phase===0?16+r()*4:phase===1?30+r()*12:phase===2?22+r()*8:12+r()*9
    times.push(now);out.push(+p.sample(now),p.scale)
    if(i===6000)p.reset()
  }
  return {input:{times:f64(times)},output:f64(out)}
}
const modes=['glide','free','drone','glide','free','glide']
export default {flyK3:fly('K3',0,1,9000,modes),flyK1back:fly('K1','용산',-1,4000,modes),flyK9end:fly('K9',0,1,20,['free','drone','glide']),
  waterKe:water('Ke',1),waterK7back:water('K7',-1),cover,survey,junctions,boats,buses,clocks,trains,policy}
