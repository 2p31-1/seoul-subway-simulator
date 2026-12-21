import type {Course,Platform} from '../course.ts'
import {Euler,Vector3} from 'three'
import {crewWindow,koreanEye} from '../train/crew-window.ts'
import type {Batch} from './geometry.ts'
import {isKorail,stationFont} from './koreanSigns.ts'
import {spareCars} from './spare-cars.ts'

// KRRI 2016-161, pp. 13–14, table 1-1-4. This is a visual indication.
// The game still handles stop acceptance and re-spotting in Simulation.
// https://www.codil.or.kr/filebank/original/RK/OTKCRK180694/OTKCRK180694.pdf#page=32
export function stopGuideState(error:number,open:number,elapsed:number,flashError:boolean,entrance=20){
  // The numeric row comes on at 20 m. Keep the overrun indication up
  // to the simulator's 1.25 m arrival window.
  if(!Number.isFinite(error)||error< -entrance||error>1.25)return
  if(error< -20)return {word:'진입',distance:'',red:false,dim:false}
  const mm=Math.round(error*1000)
  const word=mm< -3000?'진입':mm< -400?'미달':mm>400?'초과':'양호'
  const errorLamp=word==='미달'||word==='초과'
  const unlocked=word==='양호'&&open>.0001
  const dim=(unlocked||errorLamp&&flashError)&&elapsed%1>=.5
  const distance=Math.abs(mm)<=1000?String(mm):(mm/1000).toFixed(1)+'m'
  return {word,distance:mm>0?'+'+distance:distance,red:errorLamp||unlocked,dim}
}

// Dimensions of the wall plate and the free-standing EMU disc come from
// SR, 토목 일반, table 8-14 (한국철도공사). Applied as a shared approximation
// where a station-specific plate could not be verified.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=260
export function stopPlate(p:CanvasRenderingContext2D,w:number,h:number,station:string,count:number,disc:boolean,rail:boolean){
  p.textBaseline='middle';p.textAlign='center'
  if(disc){
    p.clearRect(0,0,w,h)
    for(const [r,color] of [[.5,'#fafafa'],[.48,'#d91222'],[.295,'#fafafa']] as const){
      p.fillStyle=color;p.beginPath();p.arc(w/2,h/2,w*r,0,Math.PI*2);p.fill()
    }
    p.fillStyle='#141719';p.font='700 '+w*.4+'px Arial, sans-serif'
    p.fillText(String(count),w/2,h*.53,w*.45)
  }else if(rail){
    p.fillStyle='#008ecc';p.fillRect(0,0,w,h)
    p.fillStyle='#fff';p.font='700 '+h*.16+'px '+stationFont(rail,station)
    p.fillText(station,w/2,h*.21,w*.82)
    p.font='700 '+h*.56+'px Arial, sans-serif'
    p.fillText(String(count),w/2,h*.64,w*.69)
  }else{
    // Seoul council transportation committee, 2022-11-08, L944–946:
    // black ~300×500 mm board on lines 1–4. Shared urban-rail style here.
    // https://ms.smc.seoul.kr/record/recordView.do?key=66febf907df27571305e43ca9f65583f4c9854197dbfb4f82565f23569a0e030e375c1c595b1238b
    p.fillStyle='#131618';p.fillRect(0,0,w,h)
    p.fillStyle='#fafaf5';p.font='700 '+h*.61+'px Arial, sans-serif'
    p.fillText(String(count),w/2,h*.527,w*.89)
    for(const top of [0,h*.81]){
      p.fillRect(w*.474,top,w*.052,h*.19)
      p.fillRect(w*.39,top===0?h*.158:h*.81,w*.22,h*.032)
    }
  }
}

export function stopDisplay(p:CanvasRenderingContext2D,w:number,h:number,state?:ReturnType<typeof stopGuideState>,bar=false){
  p.fillStyle='#090e0e';p.fillRect(0,0,w,h)
  if(!state)return
  p.textAlign='center';p.textBaseline='middle'
  p.fillStyle=state.red?(state.dim?'#6b1814':'#ff3520'):'#41f760'
  // The northbound Yongsan view shows a full-width green field above
  // signed millimetres. youtube.com/watch?v=vVKWyFbRGKY&t=4040s
  if(bar&&state.word==='양호')p.fillRect(w*.04,h*.055,w*.92,h*.53)
  else{
    p.font='800 '+h*.5+'px '+stationFont(true,state.word)
    p.fillText(state.word,w/2,h*.315,w*.92)
  }
  p.font='700 '+h*.355+'px monospace'
  p.fillText(state.distance,w/2,h*.816,w*.89)
  p.fillStyle='rgba(0,0,0,.28)'
  for(let x=0;x<w;x+=5)p.fillRect(x,0,1,h)
  for(let y=0;y<h;y+=5)p.fillRect(0,y,w,1)
}

export function indicatorDistance(c:Course,st:Platform){
  // Use the fixed bay between the first two unused gates on a longer
  // platform. At Gimpo the first short bay is behind the AREX A-pillar.
  const reserve=(st.stop.code==='902'||st.stop.code==='A05')&&st.half>=81&&c.line.train.count===6||spareCars(c,st).some(d=>d>st.d)||
    c.line.code==='K1G'&&(st.stop.code==='140'||st.stop.code==='141'&&c.dir<0)
  return st.d+c.halfTrain+(reserve?5.72:3.46)
}

export function stopGuidePosition(c:Course,st:Platform){
  const t=c.line.train,tip=st.d+c.halfTrain,centre=tip-t.length/2,eye=koreanEye(t)
  const disc=st.stop.code==='P144-1',d=indicatorDistance(c,st)
  // Unattended stock has a passenger observation area. Leave the sliding
  // gate clear on Sillim, which has no side aperture in the front corner.
  if(t.code==='Kn')return {at:tip-.83,y:t.floor+1.31,d,disc}
  // On the EverLine keep the numeral clear of the priority-seat decal.
  const glass=t.code==='Kj'?{z:-t.length/2+.53+.547,y:t.floor+1.214}:
    t.code==='Kk'?{z:(-t.length/2+.53+t.doors[0]-t.doorWidth/2)/2-.36,y:t.floor+1.3}:crewWindow(t)
  const side=c.doorSide(st)
  // Project through the centre of the actual aperture. The coach follows
  // a chord between bogies, the screen doors follow the curved platform.
  const body=c.coach(centre),rotation=new Euler(body.pitch,body.yaw,body.roll,'YXZ')
  const point=new Vector3(side*(t.width/2-.0575),glass.y,glass.z)
  const ray=point.clone().sub(eye).applyEuler(rotation)
  point.applyEuler(rotation).add(new Vector3(body.x,body.y,body.z))
  let at=centre-glass.z,y=glass.y
  for(let i=0;i<3;i++){
    const p=c.place(at,side*(st.edge+(disc?.25:.035)))
    const k=((p.z-point.z)*p.dx-(p.x-point.x)*p.dz)/(ray.z*p.dx-ray.x*p.dz)
    at+=(point.x+ray.x*k-p.x)*p.dx+(point.z+ray.z*k-p.z)*p.dz
    y=point.y+ray.y*k-p.y
  }
  return {at,y,d,disc}
}

export function fitStopGuide(b:Batch,st:Platform,plate:string,display?:string){
  const c=b.course,s=st.side,e=st.edge,f=c.line.train.floor-.026
  const {at,y,d,disc}=stopGuidePosition(c,st)
  // The local edge is signed once here. Batch applies the track's layout
  // reversal, including routes that swap sides at a grade separation.
  const yaw=-s*Math.PI/2
  if(disc){
    b.pole('steel',at,s*(e+.28),(f+y)/2,.026,y-f,0x707574)
    b.face(plate,at,s*(e+.25),y,.36,.36,yaw)
    return
  }
  const w=isKorail(c.line,st.stop.code,st.outside)?.4:.3
  b.box('rubber',at,s*(e+.113),y,.043,.374,w-.057,0x333738)
  b.box('steel',at,s*(e+.069),y,.061,.503,w+.005,0x696c6d)
  b.face(plate,at,s*(e+.035),y,w,.5,yaw)
  if(!display)return
  // Cant the display towards the approaching cab. The outer edge sits in
  // the fixed pane, and the near corner stays outside the swept car body.
  const angle=-s*.71,x=s*(e+.222),h=f+1.822
  b.box('steel',d+.13,s*(e+.29),f+1.137,.075,2.274,.078,0x585d60)
  b.box('base',d+.07,s*(e+.25),h,.25,.22,.18,0x202428,angle)
  b.box('rubber',d,x,h,.582,.462,.102,0x171a1d,angle)
  b.face(display,d-.053*Math.cos(angle),x+.053*Math.sin(angle),h,.545,.421,angle)
}
