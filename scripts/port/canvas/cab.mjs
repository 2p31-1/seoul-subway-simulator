// 운전실 화면. 계통마다 운행·제동·문 상태를 섞어 고른다.
import {transfers,trip,courseInput} from '../fixture.mjs'
import {getTrainSpec} from '../../../src/train/fleet.ts'
import {airportDisplay} from '../../../src/train/airport-display.ts'
import {RouteMonitor} from '../../../src/train/metro-desk.ts'
import {annunciator,arcSpeed,brakeMatrix,cabIndicators,changeoverAlert,changeoverStrip,digitalRepeater,metroSpeed,metroTgis,
  pressureGauge} from '../../../src/train/metro-display.ts'
import {BrakeBlend} from '../../../src/seoul/brake-blend.ts'
import {ChangeoverState} from '../../../src/seoul/changeover.ts'
import {random} from '../../../src/scene/geometry.ts'

export default async({draw,give})=>{
  const net=await transfers(),rng=random(20261219),pick=n=>Math.floor(rng()*n),one=list=>list[pick(list.length)]
  const notches=[-9,-8,-3,-1,0,0,1,5],doors=[0,0,.004,.35,1]
  const speed=()=>rng()<.2?0:pick(1100)/10,limit=()=>one([0,25,45,60,80,110])
  function brakes(){
    if(rng()<.3)return null
    return {cutOut:rng()<.2,steps:Array.from({length:1+pick(12)},()=>
      [rng()*4,rng()<.3?0:rng(),rng()*90,rng()<.15,rng()<.8])}
  }
  function blend(f,v){
    if(!v)return
    const b=new BrakeBlend(f);b.cutOut=v.cutOut
    for(const s of v.steps)b.update(...s)
    return b
  }
  // 열차위치정보는 시각표의 역 순서를 쓴다. 운행 자료를 흉내 낸 임의 값이다.
  function display(code){
    const stations=net[code].stops.map(s=>s.name)
    if(code==='K2')stations.pop()
    const n=stations.length,dir=rng()<.5?1:-1,now=14400+pick(80000),route=dir>0?[...stations]:[...stations].reverse()
    const from=pick(Math.max(1,n-3)),itinerary=route.slice(from,from+2+pick(n)),booked=rng()<.65
    const at=()=>code==='K2'?rng()*n:rng()*(n-1)
    const calls=booked?itinerary.map((name,i)=>({name,arrival:i?now-900+i*120:0,departure:i===itinerary.length-1?0:now-870+i*120})):[]
    return {stations,position:rng()<.4?pick(n):at(),dir,number:booked?String(2000+pick(999)):'2017',now,ato:rng()<.3,calls,itinerary,
      others:Array.from({length:pick(14)},()=>({number:String(2000+pick(999)),position:rng()<.3?pick(n):at(),dir:rng()<.5?1:-1,stopped:rng()<.4})),
      callIndex:rng()<.75?pick(itinerary.length):undefined,markerDir:rng()<.85?dir:-dir,stopped:rng()<.4,
      delaySeconds:rng()<.4?pick(400):undefined}
  }
  const metro=['K2','K2S','K2D','K3','K4','K5','K6','K7','K8']
  for(const code of metro){
    const f=getTrainSpec(code)
    for(let n=0;n<24;n++){
      const d=rng()<.85?display(code):null,next=d?one(d.itinerary):'',v={code,display:d,next,speed:speed(),limit:limit(),notch:one(notches),
        arc:code==='K6',open:rng()<.3,stopped:rng()<.4,left:one(doors),right:one(doors),number:'2017',brakes:brakes()}
      draw(`speed.${code}.${n}`,512,340,p=>v.arc?arcSpeed(p,v.speed,v.limit,v.notch,d??undefined):
        metroSpeed(p,v.speed,v.limit,v.notch,v.open,d??undefined),v)
      draw(`tgis.${code}.${n}`,512,340,p=>metroTgis(p,f,next,v.number,v.speed,v.notch,v.left,v.right,v.stopped,d??undefined,blend(f,v.brakes)),v)
      if(!d||code!==code.slice(0,2)||!/^K[2-8]$/.test(code))continue
      draw(`route.${code}.${n}`,1200,594,p=>{
        const monitor=Object.create(RouteMonitor.prototype)
        Object.assign(monitor,{canvas:{getContext:()=>p},map:{},key:''})
        monitor.update(code,d,next)
      },{code,display:d,next})
    }
  }
  for(const [code,vehicle] of [['K1','312025'],['K1','5111'],['Kc'],['K4'],['Ko']])for(let n=0;n<8;n++){
    const f=getTrainSpec(code,vehicle),v={code,vehicle,brakes:{...brakes(),cutOut:rng()<.3,steps:brakes()?.steps??[[1,.5,70,false,true]]},
      notch:one(notches),doors:one(['닫힘','왼쪽 열림'])}
    draw(`matrix.${f.number}.${n}`,512,340,p=>brakeMatrix(p,blend(f,v.brakes),false,v.notch,v.doors),v)
  }
  for(const code of ['K2','K4','K5','K6','Kp'])for(let n=0;n<9;n++){
    const v={code,index:n%3,brakes:brakes()}
    draw(`gauge.${code}.${n}`,118,118,p=>pressureGauge(p,v.index,blend(getTrainSpec(code),v.brakes)),v)
  }
  for(let i=0;i<6;i++)for(const on of [false,true])draw(`lamp.${i}.${on}`,21,22,p=>annunciator(p,i,on),{i,on})
  for(const v of [0,7.4,68,99.5,123])draw('digits.'+v,128,60,p=>digitalRepeater(p,v),{speed:v})
  for(let n=0;n<40;n++){
    const f=getTrainSpec('Ke'),v={code:'Ke',speed:speed(),limit:limit(),notch:one(notches),left:one(doors),right:one(doors),
      next:rng()<.9?one(net.Ke.stops).name:'',stopped:rng()<.5,brakes:brakes()}
    draw('airport.'+n,1024,340,c=>airportDisplay(c,f,v.speed,v.limit,v.notch,v.left,v.right,v.next,v.stopped,blend(f,v.brakes)),v)
  }
  // 교직·신호 절환. 실제 구간을 앞뒤로 지나간다.
  const trips=await Promise.all([['K1',0,1],['K1',-1,-1],['K4',0,1],['K4',-1,-1]].map(a=>trip(...a)))
  give('trips',trips.map(t=>courseInput(t.course)))
  draw('strip.none',512,340,p=>changeoverStrip(p,undefined),null)
  for(const [t,{course}] of trips.entries()){
    const last=course.stations.at(-1).d
    const probe=new ChangeoverState(course,0,last,false)
    for(const [k,section] of probe.sections.entries())for(const automatic of [false,true])for(const [n,offset] of [-400,-349,-120,-3,0,20,70].entries()){
      const v={trip:t,from:section.start-600,final:last,automatic,positions:[section.start+offset],metro:course.line.code==='K4'}
      const s=new ChangeoverState(course,v.from,last,false)
      for(const at of v.positions)s.update(at,automatic)
      draw(`strip.${t}.${k}.${automatic}.${n}`,512,340,p=>changeoverStrip(p,s),v)
      draw(`alert.${t}.${k}.${automatic}.${n}`,512,340,p=>changeoverAlert(p,s,v.metro),v)
    }
  }
  give('indicators',Array.from({length:60},()=>{
    const v=[speed(),limit(),one(notches),rng()<.5,rng()<.5]
    return [...v,cabIndicators(...v)]
  }))
}
