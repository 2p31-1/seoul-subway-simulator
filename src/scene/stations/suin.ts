import {MeshBasicMaterial} from 'three'
import {crossBeam} from './cross-beam.ts'
import {daylight} from '../airport-stations.ts'
import {stationSurvey} from '../station-survey.ts'
import {platformAccess} from '../turnout.ts'
import {railFoot} from '../rail-ground.ts'
import {coveredWalk,gateBoard,letters,pave,pylon,street} from './forecourt.ts'
import {funnel,hallPiers,nonhyeonFront,soraeFront,wolgotFront} from './suin-front.ts'
import {Batch,PI,tint} from '../geometry.ts'
import {stationHall} from '../concourse.ts'
import type {ProfilePoint} from '../geometry.ts'
import type {signs} from '../signs.ts'
import type {Course,Platform} from '../../course.ts'

// Suin section between Wolgot and Woninjae, and Eocheon. One roof covers both
// platforms at these stops, with a long central skylight except at Eocheon.
// Stations with separate canopies are in suin-canopy.ts. Sources are in docs/seoul-suin-platforms.md. Heights,
// bays and panel sizes are estimated from people, doors and signs, in metres.
type Signs=ReturnType<typeof signs>
type Apron={left:number,right:number,fence:number}
type Kind='truss'|'gable'|'shell'|'tent'|'wing'|'vault'|'hall'
type Plan={kind:Kind,eave:number,crown:number,slit:number,power:number,pitch:number,over:number}

const plans:Record<string,Plan>={
  // Jukjeon. One pale steel roof over two islands and four roads. Its edges
  // curve down to the windows, with roof lights along the slopes.
  K233:{kind:'hall',eave:5.3,crown:9.6,slit:1.5,power:2.5,pitch:7.6,over:.5},
  // Eocheon. Green curved girders over tall arched windows between white piers.
  K248:{kind:'vault',eave:5.6,crown:9.1,slit:0,power:2,pitch:6.5,over:.9},
  // Wolgot. White fabric over curved white ribs, pointed at the outer edge.
  K260:{kind:'tent',eave:5.7,crown:9.6,slit:2.1,power:2,pitch:8.2,over:.5},
  // Soraepogu. Curved girders with openings in the web and brown decking.
  K261:{kind:'truss',eave:5.9,crown:9.7,slit:1.7,power:2.1,pitch:7.2,over:.7},
  // Incheon Nonhyeon. Two straight slopes rise to the light over the tracks.
  K262:{kind:'wing',eave:6.7,crown:9.3,slit:2.3,power:1,pitch:7.3,over:.3},
  // Hogupo. Low gable on tapered portal frames.
  K263:{kind:'gable',eave:7.1,crown:9.2,slit:1.15,power:1,pitch:6.5,over:.35},
  // Woninjae. Shallow shell with round openings in the ribs.
  K265:{kind:'shell',eave:5.9,crown:8.9,slit:1.9,power:2.2,pitch:7.2,over:.6}
}

export type SuinRoof={plan:Plan,mid:number,half:number,at:(x:number)=>number}
export function suinRoof(c:Course,st:Platform,lo:number,hi:number):SuinRoof|undefined{
  const plan=c.line.code==='Kd'?plans[st.stop.code]:undefined
  if(!plan)return
  const mid=(lo+hi)/2,half=(hi-lo)/2+plan.over
  const at=(x:number)=>plan.crown-(plan.crown-plan.eave)*Math.min(1,Math.abs(x-mid)/half)**plan.power
  return {plan,mid,half,at}
}

export function suinStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,a:number,z:number,lo:number,hi:number,f:number,roof:SuinRoof){
  const {plan,mid,half,at}=roof,{kind,slit}=plan
  const tone=stationSurvey(b.course.line.code,st.stop.code)
  const white=kind==='tent',solid=kind==='vault'
  const beam=white?0xe9e9e4:solid?0x2c8a73:tone.beam??0x8b8986,ceiling=white?0xf3f1ea:tint(solid?0x5f7f76:tone.ceiling??0x6b6966,1.8)
  const post=tone.postColor??0xa5a29d,skin=white?0xf0eee8:solid?0xd9dbd8:0x8f9294
  const n=Math.round((z-a)/plan.pitch),pitch=(z-a)/n
  const parts=plan.power===1?3:6
  const cuts=Array.from({length:parts+1},(_,i)=>half-(half-slit)*i/parts)
  for(const s of [-1,1]){
    const row=cuts.map(q=>mid+s*q)
    const over:ProfilePoint[]=row.map(x=>[x,at(x)+.3]),under:ProfilePoint[]=row.map(x=>[x,at(x)])
    b.sweep('base',a-.8,z+.8,over,skin,1.6)
    // Daylight comes through the fabric at Wolgot and lights it from behind.
    if(white&&!b.kit.has(daylight))b.kit.set(daylight,new MeshBasicMaterial({color:0xc5e7ff}))
    b.sweep(white?daylight:'base',a-.8,z+.8,under,white?0xf4cfb8:ceiling,1.6)
    b.sweep('paint',a-.8,z+.8,[[mid+s*half,plan.eave-.12],[mid+s*(half+.1),plan.eave-.12],[mid+s*(half+.1),plan.eave+.36],[mid+s*half,plan.eave+.36]],solid?0xe2e3de:beam)
    if(!solid)b.sweep('paint',a-.8,z+.8,[[mid+s*slit,at(mid+slit)-.1],[mid+s*slit,at(mid+slit)+.5],[mid+s*(slit+.13),at(mid+slit)+.5]],beam)
    // Purlins run between the main frames.
    if(!white)for(let q=slit+1.2;q<half-.3;q+=kind==='truss'?1.55:1.9){
      const x=mid+s*q,y=at(x)
      b.sweep('paint',a,z,[[x-.05,y],[x-.05,y-.15],[x+.05,y-.15],[x+.05,y]],beam)
    }
  }
  if(kind==='hall')for(let i=0;i<n;i++)for(const s of [-1,1])for(const q of [.42,.68]){
    // Flat roof lights between the purlins, read from below as bright panels.
    const x=mid+s*half*q,u=x-.62,v=x+.62,d=a+(i+.5)*pitch
    b.sweep('lamp',d-1.5,d+1.5,[[u,at(u)-.012],[v,at(v)-.012]],0xe2ebee)
  }
  const lid=at(mid+slit)+.42
  if(!solid)b.sweep('glass',a-.8,z+.8,[[mid-slit,lid],[mid,lid+(kind==='truss'?.35:.12)],[mid+slit,lid]],0xe6eff0)
  for(let i=0;i<=n;i++){
    const d=i===0?a+.2:i===n?z-.2:a+i*pitch
    frame(b,d,roof,cuts,beam)
    if(i<n&&!solid)for(let k=1;k<3;k++)b.box('paint',d+pitch*k/3,mid,lid-.05,2*slit,.08,.07,beam)
    for(const s of [-1,1]){
      const wall=s<0?lo:hi,y=plan.eave-.2
      if(kind==='truss'){
        // Painted columns stand clear of the window line.
        b.box('paint',d,wall-s*.24,(y+f)/2,.36,y-f,.36,0xa98a78)
      }else if(kind==='gable'){
        b.box('paint',d,wall-s*.2,(y+f)/2,.34,y-f,.26,beam)
        crossBeam(b,'paint',d,wall-s*.3,f+3.1,wall-s*1.15,at(wall-s*1.15)-.36,.2,.24,beam)
      }else if(kind==='shell')b.box('paint',d,wall-s*.12,(y+f)/2,.3,y-f,.62,post)
      else if(solid){
        // Deep plastered piers stand on both sides of the wall.
        b.box('base',d,wall-s*.2,(y+f)/2,.78,y-f,.72,0xdcdcd6)
        b.box('base',d,wall+s*.24,1.25,.36,8.7,.62,0xd3d0c7)
        b.rod('paint',b.coord(d,wall+s*.3,y-.9),b.coord(d,mid+s*(half-.1),y+.02),.06,0xd9dad6)
      }
      else if(kind==='wing'){
        b.box('paint',d,wall,(y-1)/2+.5,.24,y+1,.24,beam)
      }else funnel(b,Math.max(a+pitch*.2,Math.min(z-pitch*.2,d)),wall,s,plan.over,plan.eave,pitch,f+1.25)
    }
  }
  for(const s of [-1,1]){
    if(solid)arches(b,a,z,s<0?lo:hi,s,n,f+1.3,f+3,f+3.55,plan.eave,-3.1)
    else wallLine(b,a,z,s<0?lo:hi,s,f,plan,st.d)
  }
  // Songdo has doors towards the running lines only. The faces of the loops
  // have a steel railing behind the yellow line.
  if(st.stop.code==='K267')for(const p of aprons){
    const outer=p.left+p.right<lo+hi?p.left:p.right,s=outer===p.left?1:-1,x=outer+s*.42
    b.sweep('ribs',a,z,[[x+s*.3,f+.012],[x+s*.6,f+.012]],0xfbd484,.29)
    for(const h of [.34,.72,1.12])b.sweep('steel',a+.4,z-.4,[[x,f+h-.022],[x-s*.03,f+h],[x,f+h+.022],[x+s*.03,f+h],[x,f+h-.022]],0xa9aeb0)
    const n=Math.round((z-a-.8)/2)
    for(let i=0;i<=n;i++)b.pole('steel',a+.4+(z-a-.8)*i/n,x,f+.57,.026,1.14,0xa9aeb0)
  }
  if(!solid)columns(b,st,aprons,f,a,z,roof,post,tone.round,tone.base)
  building(b,st,a,z,lo,hi,kind,labels)
}

// Plastered wall with one flat-arched window in every bay.
function arches(b:Batch,a:number,z:number,x:number,s:number,n:number,sill:number,spring:number,head:number,top:number,foot:number,glass=0x7fa3a6){
  const w=(z-a)/n,r=w/2-.42,wall=0xd6d2c9
  b.sweep('base',a,z,[[x+s*.07,foot],[x+s*.07,sill],[x-s*.09,sill],[x-s*.09,foot]],wall,1.6)
  b.sweep('glass',a,z,[[x,sill],[x,head]],glass)
  b.sweep('base',a,z,[[x+s*.07,head],[x+s*.07,top]],wall,1.6)
  b.sweep('base',a,z,[[x-s*.09,top],[x-s*.09,head]],0xe0e0da,1.6)
  for(const y of [sill+.03,sill+.55])b.sweep('paint',a,z,[[x-s*.05,y],[x-s*.05,y+.06],[x+s*.05,y+.06]],0x5d686b)
  const arc=(u:number)=>spring+(head-spring)*(1-(u/r)**2)
  for(let i=0;i<n;i++){
    const d=a+(i+.5)*w
    for(const k of [-1,-.5,0,.5,1])b.box('paint',d+k*r*.98,x,(sill+arc(k*r*.98))/2,.1,arc(k*r*.98)-sill,.06,0x5d686b)
    for(const o of [-1,1])b.box('base',d+o*(w/2-.21),x,(sill+head)/2,.15,head-sill,.42,wall)
    // Infill between the arch and the wall above it.
    for(let j=0;j<6;j++){
      const u=-r+2*r*j/6,v=-r+2*r*(j+1)/6
      for(const q of [x-s*.085,x+s*.065]){
        const p=[b.coord(d+u,q,arc(u)),b.coord(d+v,q,arc(v)),b.coord(d+v,q,head),b.coord(d+u,q,head)]
        b.quad('base',p[0],p[1],p[2],p[3],wall)
        b.quad('base',p[3],p[2],p[1],p[0],wall)
      }
    }
  }
}

// Main frame. The pierced girders have two chords with short webs.
function frame(b:Batch,d:number,{plan,mid,at}:SuinRoof,cuts:number[],color:number){
  const xs=[...cuts.map(q=>mid-q),...cuts.slice().reverse().map(q=>mid+q)]
  const pierced=plan.kind==='truss'||plan.kind==='shell'
  for(let i=1;i<xs.length;i++){
    const u=xs[i-1],v=xs[i],y=at(u),h=at(v)
    if(pierced){
      crossBeam(b,'paint',d,u,y-.2,v,h-.2,.15,.13,color)
      crossBeam(b,'paint',d,u,y-.58,v,h-.58,.15,.13,color)
      const web=Math.max(1,Math.round(Math.abs(v-u)/.95))
      for(let k=0;k<web;k++){
        const t=k/web
        b.box('paint',d,u+(v-u)*t,y+(h-y)*t-.39,.34,.34,.05,color)
      }
    }else crossBeam(b,'paint',d,u,y-.3,v,h-.3,.2,plan.kind==='tent'?.26:.5,color)
  }
}

function wallLine(b:Batch,a:number,z:number,x:number,s:number,f:number,plan:Plan,centre:number){
  const {kind,eave}=plan
  const panel={hall:0xcdc8ba,truss:0xe3e0d8,gable:0xa7a49b,shell:0xc6bcae,tent:0xd9d8d2,wing:0xdcdbd7,vault:0xd6d2c9}[kind]
  const pane=kind==='truss'?0xb6d6d6:0x9fcfc6,metal=kind==='gable'?0x7b7d7e:0xd2d4d2
  const sill=f+(kind==='shell'||kind==='hall'?1.15:kind==='gable'?.95:kind==='truss'?.5:1.25)
  const head=kind==='tent'?f+3.1:kind==='wing'?f+3.2:kind==='gable'?f+2.35:eave
  // The panels lie outside the edge of the deck and its parapet.
  b.sweep('base',a,z,[[x+s*.05,-3.1],[x+s*.05,sill],[x-s*.15,sill],[x-s*.15,f-.1]],panel,1.6)
  b.sweep('glass',a,z,[[x,sill],[x,head]],pane)
  if(kind==='gable'){
    b.sweep('base',a,z,[[x,head],[x,eave],[x-s*.12,eave],[x-s*.12,head]],panel,1.6)
    for(let y=head+.5;y<eave;y+=.5)b.sweep('base',a,z,[[x+s*.012,y],[x+s*.012,y+.03]],0x7d7a74)
    for(let y=-2.7;y<sill-.1;y+=.5)b.sweep('base',a,z,[[x+s*.056,y],[x+s*.056,y+.03]],0x7d7a74)
  }
  const rows=kind==='shell'||kind==='hall'?[sill,f+1.95,f+3.5,head-.06]:kind==='truss'?[sill,f+1.35,f+2.6,f+3.9,head-.06]:[sill,(sill+head)/2,head-.06]
  for(const y of rows)b.sweep('paint',a,z,[[x-s*.06,y],[x-s*.06,y+.07],[x+s*.05,y+.07]],metal)
  const n=Math.round((z-a)/1.8)
  for(let i=0;i<=n;i++)b.box('paint',a+(z-a)*i/n,x,(sill+head)/2,.12,head-sill,.07,metal)
  if(kind==='gable'){
    // Leaning strips of glass cut through the closed upper wall.
    for(let d=a+3;d<z-3;d+=9.4)for(const t of [0,1.5]){
      const u=b.coord(d+t,x-s*.14,head),v=b.coord(d+t+.34,x-s*.14,head)
      const w=b.coord(d+t+1.5,x-s*.14,eave-.3),q=b.coord(d+t+1.16,x-s*.14,eave-.3)
      b.quad('glass',u,v,w,q,0xa9d6c8)
      const o=(p:number,y:number)=>b.coord(p,x+s*.03,y)
      b.quad('glass',o(d+t,head),o(d+t+.34,head),o(d+t+1.5,eave-.3),o(d+t+1.16,eave-.3),0x86b7ab)
      // Outside, the strip goes on down to the soffit of the hall (25055, 38984).
      const g=(y:number)=>d+t+1.16*(y-head)/(eave-.3-head),e=(p:number,y:number)=>b.coord(p,x+s*.07,y)
      b.quad('steel',e(g(-3.1),-3.1),e(g(-3.1)+.34,-3.1),e(g(sill)+.34,sill),e(g(sill),sill),0x4f8a82)
    }
  }
  if(kind==='wing'){
    // Row of half-round frames above the windows.
    const m=Math.round((z-a)/5.4),w=(z-a)/m,r=w/2-.25
    for(let i=0;i<m;i++){
      const d=a+(i+.5)*w
      if(Math.abs(d-centre)<w)continue
      for(let j=0;j<8;j++){
        const u=PI*j/8,v=PI*(j+1)/8
        b.rod('paint',b.coord(d+r*Math.cos(u),x,head+.72*r*Math.sin(u)),b.coord(d+r*Math.cos(v),x,head+.72*r*Math.sin(v)),.075,0x9a9c9b,.2)
      }
    }
  }
}

function columns(b:Batch,st:Platform,aprons:Apron[],f:number,a:number,z:number,{plan,at}:SuinRoof,post:number,round:boolean|undefined,base:number|undefined){
  const access=platformAccess(b.course,st),n=Math.ceil((z-a)/plan.pitch),pitch=(z-a)/n
  const island=st.layout==='island'||st.siding==='inner'
  for(const p of aprons){
    const s=p.left>0?1:-1,w=p.right-p.left
    const x=(p.left+p.right)/2+(island?0:s*(w/2-2.15))
    for(let i=0;i<n;i++){
      const d=a+(i+.5)*pitch
      if(Math.abs(d-access)<8.6)continue
      if(plan.kind==='truss'||plan.kind==='gable'){
        // Four tubes above a stainless casing carry signs, not the roof.
        if(i%2)continue
        b.box('steel',d,x,f+.46,.4,.92,.4,0xa3a19d)
        for(const u of [-1,1])for(const v of [-1,1])b.pole('paint',d+u*.13,x+v*.13,f+2.3,.045,2.76,0xb9b8b4)
        b.box('steel',d,x,f+3.7,.36,.07,.36,0xa3a19d)
        continue
      }
      if(plan.kind==='hall'){
        // White columns stand on a waist-high olive base.
        const h=at(x)-.3,low=base??0xaba58f
        b.pole('paint',d,x,(h+f)/2,.36,h-f,post)
        b.pole('base',d,x,f+.7,.375,1.4,low)
        b.pole('steel',d,x,f+.06,.4,.12,0x4a4642)
        continue
      }
      const h=at(x)-.3,r=plan.kind==='wing'?.33:.24
      if(plan.kind==='shell'&&i%2)continue
      if(round===false)b.box('paint',d,x,(h+f)/2,r*1.7,h-f,r*1.7,post)
      else b.pole('paint',d,x,(h+f)/2,r,h-f,post)
      if(round===false)b.box('steel',d,x,f+.08,r*1.7+.05,.16,r*1.7+.05,base??0x55524f)
      else b.pole('steel',d,x,f+.08,r+.025,.16,base??0x3b3836)
      if(plan.kind==='wing'){
        // Thin terracotta joints between the curved panels (photographs 3576, 6024 and 33751).
        for(const y of [1.2,2.5,3.8])if(f+y<h)b.pole('paint',d,x,f+y,r+.004,.016,0xb07a62)
        for(let k=0;k<4;k++){
          const t=(k+.5)*PI/2
          b.box('paint',d+Math.cos(t)*r,x+Math.sin(t)*r,(h+f+.16)/2,.016,h-f-.16,.016,0xb07a62)
        }
      }
      if(plan.kind==='wing')for(const k of [-1,1])
        b.rod('paint',b.coord(d,x,h-1.5),b.coord(d,x+k*2.1,at(x+k*2.1)-.34),.07,0xb9bab6,.14)
    }
  }
}

// The hall stands on the street below the platforms. Side skirts follow the
// whole deck, and the enclosed part is limited to the middle of the station.
function building(b:Batch,st:Platform,a:number,z:number,lo:number,hi:number,kind:Kind,labels:Signs){
  const l=lo-.12,r=hi+.12,mid=(l+r)/2,span=kind==='vault'?z-a:kind==='gable'?40:46
  // The hall for people on foot lies towards one end of the building. Incheon
  // Nonhyeon hangs above a street, so its building goes on to the end of it.
  const room=stationHall(st)?.under?stationHall(st):undefined,hung=room&&kind==='wing'
  const u=Math.max(a,st.d-span/2),v=Math.min(z,hung?room.z+1.9:st.d+span/2)
  const foot=Math.min(...[u,st.d,v].map(d=>railFoot(b.course,d,mid,-30,r-l,1)))
  if(foot>-4.6)return
  const wall={hall:0xcac5b7,truss:0xe2dfd7,gable:0xa7a49b,shell:0xcfc5b7,tent:0x9fb4bd,wing:0xe0dfdb,vault:0xd6d2c9}[kind]
  const trim={hall:0x6d7a78,truss:0x6ea3a4,gable:0x5f7f7c,shell:0x9b8f82,tent:0x7d9fa8,wing:0x5d7f72,vault:0x5a4338}[kind]
  // An end wall, left open where the hall passes through it.
  const end=(d:number,low:number)=>{
    const top=-1.36,p=l+.15,q=r-.15,part=(m:number,n:number,y:number,h:number)=>{
      if(n-m>.02&&h-y>.02)b.box('base',d,(m+n)/2,(y+h)/2,n-m,h-y,.12,wall)
    }
    if(!room||d<room.a-.3||d>room.z+2)return part(p,q,low,top)
    const m=room.left-.13,n=room.right+.13
    part(p,m,low,top);part(n,q,low,top);part(m,n,low,room.y-.36)
  }
  if(kind==='truss'||kind==='tent'||kind==='wing'){
    // The hall under Incheon Nonhyeon hangs above the street.
    const hall=hung?room.y-.36:kind==='wing'?Math.min(-3.6,Math.max(foot+4.2,-5)):foot
    for(const s of [-1,1]){
      const x=s<0?l:r
      if(kind==='tent')wolgotFront(b,st,labels,x,s,u,v,(v-u)/6,-3.1)
      else{
        b.sweep('base',u,v,[[x,hall],[x,-3.1]],wall,1.6)
        if(kind==='truss')soraeFront(b,st,labels,x,s,Math.min(30,st.d-a-2,z-st.d-2),5.7)
        else{
          nonhyeonFront(b,st,labels,x,s,hall)
          letters(b,labels.exterior,st.d,x+s*.4,3.1,1.05,s)
          pave(b,st.d-25,st.d+25,x+s*.1,x+s*14,'brick')
        }
      }
    }
    for(const d of [u,v])end(d,hall)
    if(kind==='wing')hallPiers(b,u,v,l,r,hall)
    return
  }
  for(const s of [-1,1]){
    const x=s<0?l:r
    if(kind==='vault'){
      // The arcade continues below the whole length of the platforms.
      const n=Math.round((v-u)/6.5)
      arches(b,u,v,x,s,n,foot+.5,foot+2.4,foot+3.3,-3.1,foot,0x3f7f80)
      for(let i=0;i<=n;i++)b.box('base',u+(v-u)*i/n,x+s*.14,(foot-3.1)/2,.36,-3.1-foot,.62,0xd3d0c7)
    }else b.sweep('base',u,v,[[x,foot],[x,-3.1]],wall,1.6)
    for(let y=foot+1.3;y<-3.2;y+=1.3)b.sweep('base',u,v,[[x+s*.006,y],[x+s*.006,y+.025]],0x9b9890)
    // Dark teal glazing on both sides of the doors at Hogupo.
    if(kind==='gable')for(const o of [-1,1]){
      const w=span/2-11,d=st.d+o*(11+w/2),n=Math.round(w/1.5)
      b.box('steel',d,x+s*.03,(foot-3.4)/2+.1,.05,-3.6-foot,w,0x2f5f5c)
      for(let i=0;i<=n;i++)b.box('paint',d-w/2+w*i/n,x+s*.07,(foot-3.4)/2+.1,.05,-3.6-foot,.07,0x8fa09d)
      for(let y=foot+1.5;y<-3.8;y+=1.5)b.box('paint',d,x+s*.07,y,.05,.07,w,0x8fa09d)
    }
    entrance(b,st,kind,labels,x,s,foot,trim)
  }
  for(const d of [u,v])end(d,foot)
}

// Width of the glazed entrance, letter height and the level of the letters.
// Read against doors 2.1 m high in the photographs of each station.
type Front={glass:number,canopy:number,letter:number,y:number,paving:'slab'|'sett'|'brick',depth:number}
const fronts:Record<Kind,Front>={
  hall:{glass:14.4,canopy:.5,letter:1,y:-1.75,paving:'slab',depth:0},
  vault:{glass:9.6,canopy:.34,letter:1.55,y:-.4,paving:'slab',depth:22},
  truss:{glass:34,canopy:1.05,letter:1.6,y:-1.62,paving:'sett',depth:15},
  tent:{glass:30,canopy:.9,letter:1.5,y:2.5,paving:'slab',depth:20},
  gable:{glass:20,canopy:.5,letter:1.1,y:-1.75,paving:'slab',depth:9},
  wing:{glass:14.4,canopy:.5,letter:1.05,y:-1.6,paving:'slab',depth:8},
  shell:{glass:14.4,canopy:.5,letter:.95,y:-1.75,paving:'slab',depth:9}
}
function entrance(b:Batch,st:Platform,kind:Kind,labels:Signs,x:number,s:number,foot:number,trim:number){
  const {glass,canopy,letter,y,paving,depth}=fronts[kind],d=st.d,brown=0x4f3a34
  b.box('glass',d,x+s*.03,foot+1.75,.05,3.3,glass,0x40605f)
  const n=Math.round(glass/1.8)
  for(let i=0;i<=n;i++)b.box('paint',d-glass/2+i*glass/n,x+s*.06,foot+1.75,.08,3.3,.09,0xcfd2d0)
  b.box('paint',d,x+s*.05,foot+2.45,.1,.08,glass,0xcfd2d0)
  const reach=kind==='vault'?2.6:kind==='truss'||kind==='tent'?1.7:1.1
  b.box('paint',d,x+s*reach/2,foot+3.4+canopy/2,reach,canopy,glass+4.6,kind==='vault'?brown:trim)
  if(kind==='vault')for(const k of [-1,1])b.box('paint',d+k*(glass/2+1.6),x+s*(reach-.25),foot+1.7,.22,3.4,.22,brown)
  else for(const k of kind==='truss'?[-1.5,-.5,.5,1.5]:[-1,1])
    b.pole('base',d+k*(kind==='truss'?9:kind==='tent'?11:7.9),x+s*(reach-.5),foot+1.7,kind==='truss'?.6:.42,3.4,trim)
  gateBoard(b,labels.entrance,d,x+s*(reach+.08),foot+3.4+canopy/2,canopy>.8?7.4:5.2,s)
  if(kind==='shell'){
    if(labels.exterior)b.face(labels.exterior,d,x+s*.05,y,8.2,1.64,s*PI/2)
  }else if(kind!=='gable')letters(b,labels.exterior,d,x+s*(kind==='vault'||kind==='tent'?.42:.06),y,letter,s)
  if(depth)pave(b,d-25,d+25,x+s*.1,x+s*depth,paving)
  if(kind==='vault'){
    pylon(b,labels.pylon,d+b.course.dir*s*7.5,x+s*9)
    coveredWalk(b,d-b.course.dir*s*3.6,x+s*3,x+s*22,brown)
  }
  // Hogupo. The lift tower rises well above the ridge beside the entrance.
  if(kind==='gable'&&s===b.course.dir)tower(b,d+b.course.dir*s*16,x+s*2.3,labels,s)
}

function tower(b:Batch,d:number,x:number,labels:Signs,s:number){
  const y=street(b,d,x),top=y+21,w=4.4,l=5.8,h=top-y
  b.box('base',d,x,(y+top)/2,w,h,l,0xdcdcd4)
  b.box('base',d,x,top+.1,w+.2,.2,l+.2,0xb6b8b4)
  for(const o of [-1,1]){
    b.box('glass',d+o*(l/2+.03),x-s*.5,(y+top)/2,2.5,h-1,.08,0x3e7f80)
    for(let q=y+1.5;q<top-.6;q+=1.5)b.box('steel',d+o*(l/2+.08),x-s*.5,q,2.5,.07,.06,0xb9c6c5)
  }
  for(let q=y+1.2;q<top;q+=1.2)b.box('steel',d,x+s*(w/2+.004),q,.01,.025,l,0xaaaaa3)
  for(const o of [-1,0,1])b.box('steel',d+o*l/4,x+s*(w/2+.004),(y+top)/2,.01,h,.025,0xaaaaa3)
  // Coloured panels are scattered on the grid of the cladding.
  for(const [o,i,n,c] of [[-1,1,4,0xd9b272],[1,2,2,0x86a34f],[-.33,5,3,0xaeb4ab],[.33,7,3,0xd9b272],[-1,8,3,0xd9b272],[1,9,2,0xaeb4ab],[-.33,11,2,0x86a34f],[.33,12,2,0x9aa89a]] as const)
    b.box('paint',d+o*l*.375,x+s*(w/2+.012),y+1.2*(i+n/2),.012,1.2*n-.04,l/4-.05,c)
  letters(b,labels.exterior,d,x+s*(w/2+.05),top-2.3,.95,s)
}
