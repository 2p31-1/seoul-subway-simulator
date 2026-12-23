import type {Platform} from '../course.ts'
import {tint,Batch,HALF,PI} from './geometry.ts'
import {canvasMap} from './materials.ts'
import {stationDoors} from './openStation.ts'
import {finishPitch} from './platform-finish.ts'
import {platformDetails} from './platform-details.ts'
import {stationSurvey} from './station-survey.ts'
import {doorStuds} from './stations/arex-parts.ts'
import type {signs} from './signs.ts'

// Seoul Metro 9, Gimpo Airport plans A-102/A-103 and section A-111.
// https://www.g2b.go.kr/pn/pnp/pnpe/UntyAtchFile/downloadFile.do?bidPbancNo=20240909684&bidPbancOrd=000&fileSeq=15&fileType=&prcmBsneSeCd=07#page=6
// https://www.airportrailroad.com/train/normal/info/050
// B3/B4 wayfinding and column finishes: https://www.youtube.com/watch?v=3AtYkI4Ha9A&t=25s
// Transverse coordinates from the Line 9 centre towards AREX, in metres.
// The doors face the same island in both basements. The unused platform
// and siding north of Line 9 exist only on B3. Lift and escalator centres
// are read off the column grid (X11 is the station centre, 7.5 m a bay).
// The remaining fixtures are schematic.
const span=21.25,spare=-11.35
const gold=0xb89d64,blue=0x008ac1,ivory=0xe9e6db,grey=0x91979a
type Labels=ReturnType<typeof signs>
export function gimpoLayout(st:Platform,dir:number){
  const nine=st.stop.code==='902'
  const upper=nine?dir>0:dir<0
  const x=(u:number)=>st.side*(nine?u:span-u)
  return {upper,nine,x,nineTrack:x(0),airportTrack:x(span),siding:upper?x(spare):undefined}
}

function directionSign(b:Batch,upper:boolean,nine:boolean){
  const key='gimpo-'+(upper?'B3':'B4')+(nine?'-9':'-AREX')
  if(!b.kit.has(key)){
    const to=upper?'중앙보훈병원':'개화',en=upper?'VHS Medical Center':'Gaehwa'
    b.kit.sign(key,canvasMap(960,160,(ctx,w,h)=>{
      if(!nine){
        // Sky blue over the doors, in two lines: photos 4923, 5475 and 18824.
        ctx.fillStyle='#1497e2';ctx.fillRect(0,0,w,h)
        ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillStyle='#fff'
        ctx.font='bold 74px sans-serif';ctx.fillText((upper?'서울역':'인천국제공항')+' 방면',480,60,880)
        ctx.font='38px sans-serif';ctx.fillText(upper?'To Seoul Station':"To Incheon Int'l Airport",480,126,880)
        return
      }
      ctx.fillStyle='#574b35';ctx.fillRect(0,0,w,h)
      ctx.fillStyle='#be9e58';ctx.fillRect(0,0,154,h)
      ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillStyle='#fff'
      ctx.font='bold 82px sans-serif';ctx.fillText(upper?'B3':'B4',77,83)
      ctx.font='bold 58px sans-serif';ctx.fillText('9호선  '+to+' 방면',555,56,775)
      ctx.font='36px sans-serif';ctx.fillText('Line 9   '+en,555,122,774)
    }),1.04)
  }
  b.ownSign(key)
  return key
}

/** Slate plate on the columns of the airport side. Seen from the doors the
 * trains leave to the right on B3 and to the left on B4: photos 2089, 41321,
 * 2281 and 24343. */
function arexPlate(ctx:CanvasRenderingContext2D,w:number,h:number,upper:boolean){
  ctx.fillStyle='#3d454b';ctx.fillRect(0,0,w,h)
  ctx.fillStyle='#1d9be4';ctx.beginPath();ctx.arc(192,106,66,0,Math.PI*2);ctx.fill()
  // A train head on rails.
  ctx.fillStyle='#fff';ctx.beginPath();ctx.roundRect(160,62,64,70,18);ctx.fill()
  ctx.fillStyle='#1d9be4';ctx.fillRect(169,78,46,24)
  for(const x of [174,210]){ctx.beginPath();ctx.arc(x,117,5,0,Math.PI*2);ctx.fill()}
  ctx.strokeStyle='#fff';ctx.lineWidth=6;ctx.beginPath()
  for(const o of [-1,1]){ctx.moveTo(192+o*18,134);ctx.lineTo(192+o*32,158)}
  ctx.moveTo(168,148);ctx.lineTo(216,148);ctx.stroke()
  ctx.fillStyle='#fff';ctx.textAlign='center';ctx.textBaseline='middle'
  ctx.font='bold 58px sans-serif';ctx.fillText('김포공항',192,224,300)
  ctx.font='30px sans-serif';ctx.fillText("Gimpo Int'l Airport",192,274,300)
  ctx.font='22px sans-serif';ctx.fillText('金浦空港 · 金浦机场',192,308,300)
  ctx.fillRect(28,344,328,4)
  const s=upper?1:-1,left=upper?34:128
  const stops=upper?[['마곡나루','Magongnaru'],['서울역','Seoul Station']]:[['계양','Gyeyang'],['인천국제공항',"Incheon Int'l Airport"]]
  ctx.textAlign='left'
  for(const [i,[ko,en]] of stops.entries()){
    ctx.font='bold 32px sans-serif';ctx.fillText(ko,left,392+i*76,222)
    ctx.font='20px sans-serif';ctx.fillText(en,left,422+i*76,222)
  }
  ctx.lineWidth=11;ctx.beginPath()
  const x=192+s*122
  ctx.moveTo(x-s*36,440);ctx.lineTo(x+s*32,440);ctx.moveTo(x+s*4,410);ctx.lineTo(x+s*34,440);ctx.lineTo(x+s*4,470);ctx.stroke()
}

function levelSign(b:Batch,upper:boolean,nine:boolean){
  const key='gimpo-pillar-'+(upper?'B3':'B4')+(nine?'-9':'-AREX')
  if(!b.kit.has(key)){
    if(!nine)b.kit.sign(key,canvasMap(384,528,(ctx,w,h)=>arexPlate(ctx,w,h,upper)))
    else b.kit.sign(key,canvasMap(384,480,(ctx,w,h)=>{
      ctx.fillStyle='#14171c';ctx.fillRect(0,0,w,h)
      ctx.fillStyle='#827559';ctx.fillRect(0,295,w,185)
      ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillStyle='#ffffff'
      ctx.font='bold 76px sans-serif';ctx.fillText(upper?'지하3층':'지하4층',192,85)
      ctx.font='bold 100px sans-serif';ctx.fillText(upper?'B3':'B4',192,210)
      ctx.font='bold 52px sans-serif'
      ctx.fillText(upper?'중앙보훈병원':'개화 방면',192,357,355)
      ctx.font='36px sans-serif';ctx.fillText('9호선  Line 9',192,426,350)
    }))
  }
  b.ownSign(key)
  return key
}

export function gimpoTransfer(b:Batch,st:Platform,labels:Labels,f:number,leaves:[Batch,Batch],steps:Batch){
  const c=b.course,t=c.line.train
  const {upper,nine,x,nineTrack,airportTrack,siding}=gimpoLayout(st,c.dir)
  const a=st.d-st.half,z=st.d+st.half,e=st.edge,mid=span/2
  const at=(east:number)=>st.d+east*(upper?1:-1)
  // B3 eastbound is shown in the 2024 Line 9 photo. The 2026 AREX
  // Incheon Airport sign identifies B4. Use the floor, not the player's
  // train, to choose the island's finish from docs/photo-audit/airport.md.
  const survey=upper?stationSurvey('K9','902'):stationSurvey('Ke','A05')
  // A05's blue Seoul Station header identifies the AREX side of B3.
  // Match the physical track even when looking across from Line 9.
  const arex=platformDetails('Ke','A05',upper?-1:1)
  const roof=5.82,ceiling=f+(upper?4.27:3.16)
  const left=upper?spare-2.51:-2.55,right=span+2.55
  const escalators=[-34,26,55.5].filter(t=>Math.abs(t)+8<=st.half)
  const strip=(material:string,u:number,v:number,y:number,color:Parameters<Batch['sweep']>[4],start=a,end=z)=>{
    b.sweep(material,start,end,[[x(u),y],[x(v),y]],color,1.67,1.8)
  }
  strip('bed',left,right,-.425,0x585450)
  strip('liner',left,right,roof,0x959596)
  // The player's rail and contact wire come from trackSection.
  for(const q of [nineTrack,airportTrack,siding]){
    if(q===undefined||q===0)continue
    b.sweep('cement',a,z,[[q-1.45,-.42],[q-1.26,-.23],[q+1.26,-.23],[q+1.45,-.42]],0x676561)
    for(const s of [-1,1]){
      const r=q+s*.751
      b.sweep('steel',a,z,[[r-.061,-.16],[r-.017,-.1],[r-.035,-.019],[r+.035,-.019],[r+.061,-.16]],0x7d6453)
      b.sweep('chrome',a,z,[[r-.034,-.018],[r-.032,0],[r+.032,0],[r+.034,-.018]],0xc5bfb7)
    }
    for(let d=a+.34;d<z;d+=.63)b.box('sleeper',d,q,-.21,2.39,.11,.21,0x959189)
    b.sweep('steel',a,z,[[q-.025,4.6],[q-.045,4.7],[q+.045,4.7],[q+.025,4.6]],0x99897a)
    for(let d=a+5;d<z;d+=9)b.box('steel',d,q,5.24,.09,1.14,.09,grey)
  }
  for(const [u,sign] of [[left,1],[right,-1]]){
    const tint=u===right?blue:gold,face=Math.sign(x(u+sign)-x(u))
    b.sweep('tile',a,z,[[x(u),-.42,.35],[x(u),1.36,.85],[x(u),3.2,1.14],[x(u),roof,.56]],ivory,1.27)
    for(const h of [1.32,3.48])b.sweep('paint',a,z,[[x(u)+face*.02,h],[x(u)+face*.02,h+.09]],tint)
    for(let i=-Math.floor((st.half-4)/7.5);i<=Math.floor((st.half-4)/7.5);i++){
      const d=at(i*7.5)
      if(i%2===0&&nine===(u===left)){
        const w=nine?2.18:3.85,h=nine?1.09:.82
        b.box('steel',d,x(u)+face*.055,2.47,.108,h+.076,w+.074,0x333839)
        b.face(labels.nameFor(false),d,x(u)+face*.114,2.47,w,h,face*HALF)
      }else if(i%2!==0&&labels.ads.length){
        b.face(labels.ads[Math.abs(i)%labels.ads.length],d,x(u)+face*.03,2.47,1.65,1.65,face*HALF)
      }
      b.box('steel',d+2.9,x(u)+face*.05,2.6,.12,6,.035,grey)
    }
  }
  const deck=(u:number,v:number,color:number)=>{
    b.sweep('cement',a,z,[[x(u),-.42],[x(u),f-.14],[x(v),f-.14],[x(v),-.42]],0x989896)
    b.sweep('paving',a,z,[[x(u),f-.15,.5],[x(u),f],[x((u+v)/2),f,1.15],[x(v),f],[x(v),f-.15,.5]],color,finishPitch.paving,1.3)
  }
  // Dark polished stone between the rows of columns (photos 227 and 4160).
  const floor=(u:number,v:number,start=a,end=z)=>b.sweep('paving',start,end,[[x(u),f],[x(v),f]],0x858a8d,finishPitch.paving,1.3)
  deck(e,mid-3.68,survey.floor??0xe2dfd4)
  deck(mid+3.68,span-e,arex.floor??survey.floor??0xe2dfd4)
  for(const s of [-1,1])floor(mid+s*2.15,mid+s*3.68)
  let start=a
  if(upper)for(const centre of escalators){
    floor(mid-2.15,mid+2.15,start,at(centre)-6.94)
    start=at(centre)+6.94
  }
  floor(mid-2.15,mid+2.15,start,z)
  strip('light',e,span-e,ceiling,tint(survey.ceiling??0xe0ded5,.62))
  if(upper){
    deck(spare+e,-e,0xb2b0ab)
    strip('light',spare+e,-e,ceiling,tint(0xc8c8c1,.5))
    for(const u of [spare+e+.16,-e-.16]){
      for(const h of [.17,.58,1.14])strip('steel',u-.045,u+.045,f+h,grey)
      for(let d=a+.4;d<z;d+=1.54){
        b.box('steel',d,x(u),f+.57,.09,1.14,.08,grey)
        b.box('glass',d+.76,x(u),f+.61,.033,.96,1.46,0x909c98)
      }
    }
    for(let d=a+3.75;d<z;d+=7.5){
      b.pole('cement',d,x(spare/2),(ceiling+f)/2,.55,ceiling-f,0xc7c4bc)
      b.box('strip',d,x(spare/2+1.38),ceiling-.07,.14,.084,3.65,0xe0e3db)
      if(nine){
        b.box('steel',d,x(-e-.23),f+1.56,.1,.93,1.87,0x262e36)
        b.face(labels.nameFor(false),d,x(-e-.16),f+1.56,1.76,.88,-Math.sign(x(-e))*HALF)
      }
    }
  }
  const positions:number[]=[]
  // AREX non-stop trains have fewer passenger doors. They pass a fixed
  // set of gates laid out for the four-door commuter stock.
  const through=t.code==='KeX'
  const doors=through?[-7.08,-2.36,2.36,7.08]:t.doors
  for(let i=0;i<t.count;i++){
    const centre=st.d+c.halfTrain-t.length*(i+.5)
    for(const dz of doors){
      const d=centre-dz
      positions.push(d)
      if(through)continue
      const sill=c.bodyEdge(centre,dz,st.side)
      if(e-sill>.112)steps.box('steel',d,st.side*(sill+.745),f-.014,t.doorWidth+.14,.035,.46,0xc6c9cb,st.side*HALF)
    }
  }
  positions.sort((p,q)=>p-q)
  const width=Math.max(1.96,t.doorWidth+.44)
  for(const local of [true,false]){
    const edge=x(local?e:span-e),s=local===nine?st.side:-st.side
    const key=directionSign(b,upper,local),line=local?gold:blue,pillar=levelSign(b,upper,local)
    const boards={...labels,korail:false,warning:undefined,farHeader:key,header:key,
      operator:local===nine?labels.operator:key}
    // Eight-car gate banks, but only the six occupied cars open.
    const reserve=st.half>=81&&t.count===6
    const split=reserve?60:st.half
    stationDoors(b,boards,positions,edge,s,f,width,line,st.d-split,st.d+split,!through&&local===nine?leaves:undefined)
    if(reserve)for(const o of [-1,1]){
      const unused=doors.map(dz=>st.d+o*70-dz).sort((p,q)=>p-q)
      stationDoors(b,boards,unused,edge,s,f,width,line,o<0?a:st.d+60,o<0?st.d-60:z)
    }
    const q=edge+s*.18
    b.sweep('base',a,z,[[q-s*.12,f+2.948],[q-s*.12,ceiling],[q+s*.12,ceiling],[q+s*.12,f+2.948]],0xb1b4b4)
    b.sweep('strip',a,z,[[q+s*.13,f+2.91],[q+s*.13,f+2.998]],0xfff9e8)
    for(let i=0;i<4;i++){
      const h=f+2.25+i*.024
      b.sweep('rubber',a,z,[[q+s*.127,h],[q+s*.127,h+.012]],0x282b30)
    }
    if(upper)b.sweep('light',a,z,[[q+s*.14,f+3],[q+s*.24,f+3.48],[q+s*.44,f+3.82],
      [q+s*.74,f+4.09],[q+s*1.14,ceiling]],tint(ivory,.62))
    b.sweep('ribs',a,z,[[edge+s*2.95,f+.01],[edge+s*3.23,f+.01]],0xedd188,.3)
    for(const d of positions){
      doorStuds(b,d,u=>edge+s*u,f,false,0xffd048)
      if(local&&upper)for(let i=0;i<4;i++)
        b.box('paint',d+i*.47-.7,edge+s*2.18,f+.019,2.11,.012,.055,i===3?0x279663:0xc24242)
    }
    const detail=local?undefined:arex
    const height=detail?.baseHeight,centre=height===undefined ? .09 : height/2
    for(let i=-Math.floor((st.half-4)/7.5);i<=Math.floor((st.half-4)/7.5);i++){
      const d=at(i*7.5),u=local?5.94:14.96
      // Broad columns in grey sheet metal.
      b.pole('paint',d,x(u),(ceiling+f)/2,.7,ceiling-f,tint(detail?.postColor??survey.postColor??0xbfc2c1,1.5))
      b.pole('rubber',d,x(u),f+centre,.72,height??.175,detail?.base??survey.base??0x33363a)
      const q=x(u)-s*.711
      const tall=local?.875:.9625
      b.box('base',d,q,f+1.81,.045,tall+.005,.71,0x282b2f)
      b.face(pillar,d,q-s*.025,f+1.81,.7,tall,-s*HALF)
      for(const offset of upper?[1.62,3.63,5.86]:[5.86]){
        b.box('light',d,edge+s*offset,ceiling-.061,.37,.115,4.92,grey)
        b.box('strip',d,edge+s*offset,ceiling-.131,.27,.035,4.75,0xfff8e8)
      }
      if(!upper){
        // Square panels and short cross lights take turns over the doors on
        // B4: photos 18824 and 41324. Their spacing is an estimate.
        const u=edge+s*2.45
        b.box('light',d-1.875,u,ceiling-.02,1.26,.04,1.26,0x9a9c9c)
        for(const o of [-.305,.305])b.box('strip',d-1.875,u+o,ceiling-.045,.58,.02,1.2,0xf6f8fb)
        b.box('light',d+1.875,u,ceiling-.035,1.34,.07,.24,grey)
        b.box('strip',d+1.875,u,ceiling-.078,1.27,.02,.17,0xfff8e8)
      }
      if(i%2===0){
        const y=f+2.56
        b.box('rubber',d,edge+s*2.86,y,2.86,.525,.167,0x252931)
        for(const o of [-1,1]){
          b.box('steel',d,edge+s*2.86+o*.96,(ceiling+y)/2,.035,ceiling-y,.04,grey)
          b.face(key,d+o*.089,edge+s*2.86,y,2.79,.46,o===1?PI:0)
        }
      }
    }
  }
  // Recessed cross lights above the centre aisle. Keep the light bank
  // and the individual granite stools outside the lift and stair openings.
  for(let i=-Math.floor((st.half-4)/7.5);i<=Math.floor((st.half-4)/7.5);i++){
    const east=i*7.5
    if(Math.abs(east+56.25)<4||escalators.some(c=>Math.abs(c-east)<8))continue
    for(const o of [-1,1]){
      const u=x(mid+o*2.14)
      b.box('light',at(east),u,ceiling-.033,3.54,.066,.358,grey)
      for(const k of [-1,1])b.box('strip',at(east+.071*k),u,ceiling-.073,3.42,.023,.092,0xfffef6)
    }
    if(!upper&&Math.abs(i)===2){
      for(const off of [-.53,.53])for(const q of [12.32,13.25]){
        b.box('granite',at(east+off),x(q),f+.213,.508,.426,.519,0xb3aba0)
        b.box('paint',at(east+off),x(q),f+.447,.53,.042,.542,0x85573e)
      }
      b.pole('red',at(east+.68),x(14.96),f+.294,.106,.524,0xc02120)
      b.box('rubber',at(east+.68),x(14.96),f+.579,.193,.052,.087,0x342f2b)
    }
  }
  // Paired escalators in the middle, between the two rows of columns.
  for(const centre of escalators){
    const d=at(centre)
    if(upper)b.box('rubber',d,x(mid),-.38,4.31,.023,13.9,0x25292d)
    // Pale casing under the two flights.
    else{
      const run=6.1,rise=ceiling-f,way=Math.sign(at(1)-at(0))
      b.box('paint',at(centre-6.6+run/2),x(mid),f+rise/2-.13,4.1,.08,Math.hypot(run,rise),0xc6c9ca,0,way*Math.atan(rise/run))
    }
    for(let i=0;i<42;i++){
      const y=f+(upper?-1:1)*i*.164
      if(y<-.29||y>ceiling)break
      for(const o of [-1,1])b.box('steel',at(centre-6.7+i*.323),x(mid+o),y+.043,1.84,.18,.327,0x61676a)
    }
    for(const u of [mid-2,mid,mid+2]){
      const d1=at(centre-6.93),d2=at(centre+(upper?6.93:-.5))
      const y0=f+.96,y1=upper?y0:ceiling
      if(!upper)b.rod('steel',b.coord(d1,x(u),y0-.45),b.coord(d2,x(u),y1-.45),.08,0x9eb7b9,.12)
      b.rod('rubber',b.coord(d1,x(u),y0),b.coord(d2,x(u),y1),.057,0x222426)
      if(upper)b.box('steel',d,x(u),f+.48,.125,.96,13.9,0xa8aaaa)
    }
  }
  const lift=at(-56.25)
  b.box('steel',lift,x(mid),.5*(f+ceiling),5.23,ceiling-f,4.97,grey)
  for(const o of [-1,1]){
    b.box('glass',lift,x(mid+o*2.63),f+1.2,.052,2.32,4.4,0x5d737e)
    for(const k of [-1,1])b.box('base',lift+k*.47,x(mid+o*2.67),f+1.11,.045,2.19,.92,0xbcbfbf)
  }
  // Portal walls close off the passenger spaces, leaving the two live
  // running roads unobstructed through both ends of the station.
  for(const d of [a,z]){
    b.box('cement',d,x(mid),roof/2,span-2*e,roof,.25,0xb1afab)
    for(const u of [left-.3,right+.3])b.box('cement',d,x(u),2.77,1.55,6.55,.25,0x8d8c89)
    if(upper)b.box('cement',d,x(spare/2),roof/2,-spare-2*e,roof,.25,0x797c7a)
    for(const u of upper?[0,span,spare]:[0,span]){
      b.box('cement',d,x(u),5.42,4.64,.8,.25,0x797b78)
      if(x(u)!==0)b.box('rubber',d,x(u),2.3,e*2,5.45,.18,0x0f1316)
    }
  }
}
