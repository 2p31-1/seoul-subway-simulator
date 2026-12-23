import {gapAt} from '../way.ts'
import {crossBeam} from './cross-beam.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import {underpassDrop,underpassSteps} from '../platform-access.ts'
import {railFoot,railPierSite} from '../rail-ground.ts'
import {platformEnd} from '../turnout.ts'
import {Batch,HALF,PI,tint,type ProfilePoint} from '../geometry.ts'
import type {Shade} from '../geometry.ts'
import {access as exitway,accesses,endStairs,footbridge,footbridges,namePylon,plazaSteps} from './everline-access.ts'
import {pave,street,type pavements} from './forecourt.ts'
import {everlineHues} from '../koreanSigns.ts'
import type {signs} from '../signs.ts'
import type {Course,Platform} from '../../course.ts'

// Yongin EverLine. One hall covers both tracks at every stop. Sources are linked station by station
// in docs/seoul-everline.md. Heights and bays are estimated from the people,
// doors and vehicle in the photographs, in metres.
type Signs=ReturnType<typeof signs>
type Apron={left:number,right:number,fence:number}
type Stairs=(b:Batch,st:Platform,x:number,f:number,labels:Signs,hub:boolean,roof:number,d:number)=>void

const shed=new Set(['Y112','Y113','Y114','Y115','Y116','Y121','Y122'])
const vault=new Set(['Y117','Y118','Y119','Y120','Y123'])
const under=new Set(['Y111','Y124'])
/** Platforms above the ticket hall. The stairs lead down. */
export const everlineUpper=(st:Platform)=>shed.has(st.stop.code)||vault.has(st.stop.code)||st.stop.code==='Y110'
export const everline=(c:Course,st:Platform)=>c.line.code==='Kk'&&(everlineUpper(st)||under.has(st.stop.code))

// An escalator goes down beside the stairs, as in Commons photographs of
// 2013 of every stop between Jiseok and Jeondae·Everland. It is on the
// window side, except at Samga. Offsets run from the middle of the platform
// towards the windows. City Hall, Myongji Univ., Jungang Market and Dunjeon
// show the stairwell alone.
type Well={stairs:number,moving:number}
const beside:Well={stairs:0,moving:1.72}
const wells:Record<string,Well>={Y112:beside,Y113:beside,Y114:beside,Y115:beside,Y119:beside,Y121:beside,Y122:beside,Y116:{stairs:.9,moving:-.82}}
const flight=1.08,belt=.6
/** Edges of the floor opening from the middle of the platform, for windows on side `s`. */
export function everlineWell(c:Course,st:Platform,s:number):[number,number]|undefined{
  const w=c.line.code==='Kk'?wells[st.stop.code]:undefined
  if(!w)return
  const l=Math.min(w.stairs-flight,w.moving-belt),r=Math.max(w.stairs+flight,w.moving+belt)
  return s>0?[l,r]:[-r,-l]
}

const everlineHue=(st:Platform)=>everlineHues[(Number(st.stop.code.slice(1))-110)%5]

const pale=0xc9c6bd,clad=0xa79d8f,joint=0x857d72,rail=0xb9bcba,pane=0x9fc4c0

export function everlineStation(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,gap:number,stairs:Stairs){
  if(st.stop.code==='Y110')return terminus(b,st,labels,f,gap)
  const a=platformEnd(b.course,st,-1),z=platformEnd(b.course,st,1)
  const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
  b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x8d8b85,2.2)
  if(under.has(st.stop.code))lowerHall(b,st,aprons,labels,f,a,z,lo,hi,stairs)
  else trainHall(b,st,aprons,labels,f,gap/2,a,z,lo,hi)
}

const paint=(b:Batch,st:Platform)=>({...stationSurvey(b.course.line.code,st.stop.code),...platformDetails(b.course.line.code,st.stop.code,0)})

function trainHall(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,mid:number,a:number,z:number,lo:number,hi:number){
  const dir=b.course.dir,tone=paint(b,st),arched=vault.has(st.stop.code)
  const beam=tone.beam??0xa39d91,ceiling=tint(tone.ceiling??0x766f67,1.9),post=tone.postColor??0xbeb8b0
  const over=arched?.95:1.25,l=lo-over,r=hi+over,half=(r-l)/2,slit=2.05
  // The plain roofs rise towards Everland, steeply at first and then
  // almost level. The vaults keep one section along the whole platform.
  const crown=(d:number)=>arched?f+6.5:f+6.6-2.85*((1-Math.max(-1,Math.min(1,(d-st.d)*dir/(z-st.d))))/2)**2.1
  // City Hall·Yongin Univ. curls down on the Everland-bound side only. The
  // other side is a thin eave that reaches past the wall on slanted struts.
  const flat=st.stop.code==='Y117'?dir:0,reach=(s:number)=>half+(s===flat?1.5:0)
  const span=(t:number)=>mid+t*reach(Math.sign(t))
  const drop=(x:number)=>!arched?0:Math.sign(x-mid)===flat?-1.75*Math.abs((x-mid)/(half+1.5))**2.1:-3.25*Math.abs((x-mid)/half)**2.5
  const top=(d:number,x:number)=>crown(d)+drop(x)
  const follow=(d:number,x:number,h:number)=>top(d,x)+h
  const strip=(key:string,points:ProfilePoint[],color:Shade,from=a-1.1,to=z+1.1)=>
    b.sweep(key,from,to,points,color,1.4,arched?20:3.4,undefined,undefined,false,undefined,0,follow)
  for(const s of [-1,1]){
    const half=reach(s),cuts=arched?[half,half*.86,half*.7,half*.52,half*.34,slit]:[half,slit]
    const row=cuts.map(q=>mid+s*q)
    strip('base',row.map(x=>[x,.31]),0xa9a79f)
    strip('base',row.map(x=>[x,0]),ceiling)
    // Folded steel decking and its purlins.
    for(let q=slit+.42;q<half-.2;q+=.62)strip('base',[[mid+s*q,-.004],[mid+s*(q+.08),-.05],[mid+s*(q+.16),-.004]],ceiling)
    for(const q of [slit,half*.45,half*.66,half*.85]){
      const x=mid+s*q
      strip('paint',[[x-.055,0],[x-.055,-.17],[x+.055,-.17],[x+.055,0]],beam)
    }
    const e=mid+s*half
    strip('paint',[[e-s*.12,-.1],[e,-.1],[e,.38],[e-s*.12,.38]],pale)
    strip('paint',[[mid+s*slit,.28],[mid+s*slit,.47],[mid+s*(slit+.12),.47],[mid+s*(slit+.12),.3]],pale)
  }
  strip('glass',[[mid-slit,.4],[mid,.4],[mid+slit,.4]],0xe4eff0)
  strip('paint',[[mid-.05,.41],[mid-.05,.28],[mid+.05,.28],[mid+.05,.41]],beam)
  const segments=arched?[-1,-.86,-.7,-.52,-.34,-.15,.15,.34,.52,.7,.86,1]:[-1,1]
  for(const d of [a-1.1,z+1.1])for(let i=1;i<segments.length;i++){
    const u=span(segments[i-1]),v=span(segments[i])
    crossBeam(b,'paint',d,u,top(d,u)+.13,v,top(d,v)+.13,.18,.56,pale)
  }
  const bays=Math.round((z-a)/5),pitch=(z-a)/bays
  for(let i=0;i<=bays;i++){
    const d=i===0?a+.2:i===bays?z-.2:a+i*pitch
    for(let j=1;j<segments.length;j++){
      const u=span(segments[j-1]),v=span(segments[j])
      crossBeam(b,'paint',d,u,top(d,u)-.24,v,top(d,v)-.24,.2,.4,beam)
    }
    for(const s of [-1,1]){
      const wall=s<0?lo:hi,x=wall-s*.42,y=top(d,x)-.35
      if(arched){
        b.box('paint',d,x,(f+y)/2,.34,y-f,.24,post)
        // The posts bend into the arch above head height (Dunjeon platform).
        const p=x-s*.34,q=x-s*1.05
        crossBeam(b,'paint',d,x-s*.02,y-1.5,p,y-.55,.2,.34,post)
        crossBeam(b,'paint',d,p,y-.55,q,top(d,q)-.42,.2,.34,post)
      }
      else{
        b.pole('paint',d,x,(f+y)/2,.19,y-f,post)
        b.box('cement',d,x,f+.2,.62,.4,.62,0xa9a498)
      }
      // Floodlight on a short bracket and the hanging lamp over the aisle.
      b.box('steel',d,x-s*.42,f+2.96,.5,.045,.05,0x8f908d)
      b.box('paint',d,x-s*.72,f+3.02,.34,.09,.3,0xa9aaa5)
      if(i===bays)continue
      const e=d+pitch/2,q=mid+s*(slit+1.7),h=top(e,q)
      b.pole('steel',e,q,h-.31,.016,.5,0x8d8e8b)
      b.pole('steel',e,q,h-.58,.17,.1,0xa9aaa7)
      b.pole('lamp',e,q,h-.64,.13,.03,0xfff3df)
      for(let k=1;k<4;k++){
        const g=d+pitch*k/4
        if(s<0)b.box('paint',g,mid,top(g,mid)+.37,2*slit,.07,.06,beam)
      }
    }
  }
  // Flat bracing below the glass at either end of the hall.
  for(const [u,v] of [[a+.2,a+pitch],[z-pitch,z-.2]])for(const s of [-1,1])
    b.rod('paint',b.coord(u,mid-s*slit,top(u,mid)-.12),b.coord(v,mid+s*slit,top(v,mid)-.12),.045,beam)
  for(const s of [-1,1]){
    const wall=s<0?lo:hi
    glazing(b,a,z,wall,s,f,d=>top(d,wall)-(arched?.12:.06),arched)
    if(arched&&s===flat)eaveSide(b,a,z,wall,s,f,mid+s*reach(s),x=>top(st.d,x),dir)
    else if(arched)ribs(b,a,z,wall,s,f,top(st.d,wall+s*over))
    endScreens(b,a,z,wall,s,f,(d,x)=>top(d,x),(s<0?aprons[0].right:aprons[aprons.length-1].left)+s*.55)
  }
  for(const p of aprons){
    const s=p.fence||(p.left<mid?-1:1),wall=s<0?p.left:p.right
    // The panes of the roof light lie as pale patches on the polished stone.
    const glint=(s<0?p.right:p.left)+s*1.75,panes=bays*4
    for(let i=0;i<panes;i++){
      const d=a+(i+.5)*(z-a)/panes
      b.face('reflection',d,glint,f+.021,1.9,(z-a)/panes-.2,0,0xf4f7fa,-HALF)
    }
    const well=wells[st.stop.code],axis=(p.left+p.right)/2
    opening(b,st,axis+s*(well?.stairs??0),f,labels,d=>top(d,axis),well&&s*(well.moving-well.stairs))
    lift(b,(dir*s<0?z-2.6:a+2.6),(p.left+p.right)/2,f)
    furniture(b,st,labels,wall,s,f,d=>top(d,wall),a,z,mid,!!well)
  }
  body(b,st,a,z,lo,hi,mid,labels)
}

// Giheung. A broad island lies between the two tracks. Trains also face a
// narrow railed platform on the outside. The roof is a shallow arch on
// lattice girders, closed at the buffers and above the line towards Everland.
function terminus(b:Batch,st:Platform,labels:Signs,f:number,gap:number){
  const c=b.course,dir=c.dir,a=platformEnd(c,st,-1),z=platformEnd(c,st,1),mid=gap/2,e=st.edge
  const lo=-e-3.2,hi=gap+e+3.2,half=(hi-lo)/2+.7,slit=1.9
  const tone=paint(b,st),beam=0xb7b3aa,ceiling=tint(tone.ceiling??0x8d8880,1.7)
  const top=(x:number)=>f+7.1-2.2*((x-mid)/half)**2
  b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x8d8b85,2.2)
  for(const s of [-1,1]){
    const cuts=[half,half*.82,half*.62,half*.42,slit].map(q=>mid+s*q)
    b.sweep('base',a-.6,z+.6,cuts.map(x=>[x,top(x)]),ceiling,1.4)
    for(let q=slit+.5;q<half-.2;q+=.8)b.sweep('base',a,z,[[mid+s*q,top(mid+s*q)-.004],[mid+s*(q+.1),top(mid+s*q)-.06],[mid+s*(q+.2),top(mid+s*(q+.2))-.004]],ceiling,1.4)
  }
  // Outside, the roof is flat with round shoulders (cab frames 8727 and 8728).
  const crown=f+7.44,bend=2.7,skin=(x:number)=>{
    const t=Math.max(0,(Math.abs(x-mid)-half+bend)/bend)
    return crown-.02-2.9*(1-Math.sqrt(Math.max(0,1-t*t)))
  }
  const rim=[slit,half-bend,...[.35,.6,.8,.93,1].map(t=>half-bend+t*bend)]
  for(const s of [-1,1])b.sweep('base',a-.6,z+.6,(s>0?rim:[...rim].reverse()).map(q=>[mid+s*q,skin(mid+s*q)]),0xb9b7af,1.6)
  b.sweep('glass',a-.6,z+.6,[[mid-slit,crown],[mid,crown+.1],[mid+slit,crown]],0xe4eff0)
  const bays=8,pitch=(z-a)/bays,parts=16
  for(let i=0;i<=bays;i++){
    const d=i===0?a+.25:i===bays?z-.25:a+i*pitch
    for(let j=0;j<parts;j++){
      const u=mid+half*(2*j/parts-1),v=mid+half*(2*(j+1)/parts-1),y=top(u)-.14,h=top(v)-.14
      b.rod('paint',b.coord(d,u,y),b.coord(d,v,h),.055,beam)
      b.rod('paint',b.coord(d,u,y-.62),b.coord(d,v,h-.62),.055,beam)
      b.rod('paint',b.coord(d,u,y-(j%2?.62:0)),b.coord(d,v,h-(j%2?0:.62)),.032,beam)
    }
    for(const s of [-1,1]){
      const x=(s<0?lo:hi)-s*.3
      b.pole('paint',d,x,(f+top(x))/2,.15,top(x)-f,0xc9c6be)
    }
  }
  for(const s of [-1,1]){
    const wall=s<0?lo:hi,edge=s<0?-e:gap+e,l=Math.min(wall,edge),r=Math.max(wall,edge)
    b.sweep('granite',a,z,[[l,f-.16],[l,f],[r,f],[r,f-.16]],tone.floor??0xf3efe8,2.12)
    b.sweep('cement',a,z,[[edge,-.5],[edge,f-.16]],0xa4a39d,2)
    glazing(b,a,z,wall,s,f,()=>top(wall)-.1,false)
    // Continuous green glass railing beside the track.
    const q=edge+s*.42
    b.sweep('glass',a,z,[[q,f+.12],[q,f+1.02]],0x5fa79b)
    b.pipe('steel',a,z,q,f+1.12,.032,rail)
    for(let d=a+.6;d<z;d+=1.7)b.box('steel',d,q,f+.56,.05,1.1,.05,rail)
  }
  // The end wall behind the buffers and the pierced wall towards Everland.
  const closed=dir>0?a-.5:z+.5,open=dir>0?z+.5:a-.5
  const end=[...rim.slice(1).map(q=>mid-q).reverse(),...rim.slice(1).map(q=>mid+q)]
  // Tan panels below the shoulders, pale ribbed metal above them.
  const wall=(d:number,l:number,r:number,low:number,color:number)=>{
    const band=f+4.5,cut=[l,...end.filter(x=>x>l+.05&&x<r-.05),r]
    const sheet=(u:number,v:number,g:number,h:number,j:number,tone:number)=>{
      for(const o of [-1,1]){
        const q=d+o*.07,[m,n]=o>0?[v,u]:[u,v],[p,t]=o>0?[j,h]:[h,j]
        b.quad('base',b.coord(q,m,g),b.coord(q,n,g),b.coord(q,n,t),b.coord(q,m,p),tone,1.6)
      }
    }
    if(low<band)sheet(l,r,low,band,band,color)
    for(let i=1;i<cut.length;i++)sheet(cut[i-1],cut[i],Math.max(low,band),skin(cut[i-1]),skin(cut[i]),0xb9b7af)
    for(const o of [-1,1]){
      for(let h=low+1.6;h<crown-1;h+=1.55)if(h>low+.3&&(h<band+.2||r-l<9))b.box('base',d+o*.075,(l+r)/2,Math.min(h,band),r-l,.025,.012,0x77715f)
      b.box('steel',d+o*.08,(l+r)/2,Math.max(band,low+.05),r-l,.05,.02,0x8f8c83)
    }
    for(const x of [l,r])if(Math.abs(x-mid)<half-.2)b.box('base',d,x,(low+skin(x))/2,.02,skin(x)-low,.14,color)
  }
  wall(closed,mid-half,mid+half,-1.3,0xa6a29d)
  b.box('rubber',closed+dir*.09,mid,f+4.9,3,.8,.03,0x55585a)
  for(let i=0;i<5;i++)b.box('steel',closed+dir*.12,mid,f+4.6+i*.15,3,.04,.05,0x8e9090)
  for(const [l,r] of [[mid-half,-2.05],[2.05,gap-2.05],[gap+2.05,mid+half]])wall(open,l,r,-1.3,0x938a74)
  for(const x of [0,gap])wall(open,x-2.05,x+2.05,6.3,0x938a74)
  opening(b,st,mid,f,labels,()=>top(mid))
  lift(b,st.d-dir*13.2,mid,f)
  // Black posts with two curved arms carry the lamps along the island.
  for(const off of [-10.4,10.4,15.6]){
    const d=st.d+dir*off
    b.pole('paint',d,mid,f+1.75,.07,3.5,0x292b2c)
    b.pole('paint',d,mid,f+.13,.17,.26,0x292b2c)
    for(const s of [-1,1]){
      b.rod('paint',b.coord(d,mid,f+3.1),b.coord(d,mid+s*.95,f+3.62),.035,0x292b2c)
      b.pole('steel',d,mid+s*.95,f+3.56,.2,.09,0xa9aaa7)
      b.pole('lamp',d,mid+s*.95,f+3.5,.16,.03,0xfff3df)
    }
  }
  for(const s of [-1,1]){
    const d=st.d+dir*12.6,x=mid+s*2.1
    b.box('rubber',d,x,f+2.62,2.5,.42,.2,0x262b2f)
    for(const k of [-1,1]){
      b.face(x>gapAt(b.course,st.d)/2?labels.farLed??labels.led:labels.led,d+k*.105,x,f+2.62,1.42,.36,k>0?PI:0)
      b.pole('steel',d,x+k*.6,(top(x)+f+2.8)/2,.018,top(x)-f-2.8,0x8b8d8b)
    }
    // Name boards stand on the outer platforms and face the island.
    const q=(s<0?lo:hi)-s*1.05
    for(const off of [-9,8]){
      const at=st.d+dir*off
      b.box('rubber',at,q,f+2.36,.09,.58,2.9,0x30333f)
      b.face(labels.nameFor(-s===st.side),at,q-s*.05,f+2.36,2.84,.54,-s*HALF)
      for(const k of [-1,1])b.pole('steel',at+k*.95,q,(f+2.1+f)/2,.03,2.1,0x4c4f52)
    }
  }
  const seat=st.d+dir*17.6
  for(const k of [-1,1])b.box('cement',seat+k*.75,mid,f+.2,.5,.4,.24,0xaaa69d)
  b.box('paint',seat,mid,f+.44,1.1,.09,2.1,0x55504b)
  body(b,st,a,z,lo,hi,mid,labels)
  shell(b,closed,-dir,lo-.75,hi+.75,a,z,top,f)
}

// The cladding of Giheung wraps over the roof, bulges round the end behind
// the buffers and returns below the hall. Dark blades cross the green glass.
function shell(b:Batch,end:number,out:number,l:number,r:number,a:number,z:number,top:(x:number)=>number,f:number){
  const low=-6.5,high=top(l)+.4,cy=(low+high)/2,ry=(high-low)/2,bulge=5.6,parts=14
  const at=(t:number,x:number,k=1):[number,number]=>{
    // The upper half meets the arched roof, the lower half stays level.
    const q=PI*(t-.5),lift=t>.5?(top(x)+.36-high)*Math.sin(q):0
    return [end+out*bulge*Math.cos(q)*k,cy+ry*Math.sin(q)*k+lift]
  }
  const cuts=[0,.12,.26,.42,.58,.74,.88,1].map(t=>l+(r-l)*t)
  const p=(t:number,x:number,k=1)=>{const [d,y]=at(t,x,k);return b.coord(d,x,y)}
  for(let i=0;i<parts;i++){
    const t=i/parts,u=(i+1)/parts
    // A window band runs across the middle of the bulge.
    const window=i===8||i===9
    for(let j=1;j<cuts.length;j++){
      const [x,y]=[cuts[j-1],cuts[j]],glazed=window&&j>1&&j<cuts.length-1
      b.quad(glazed?'steel':'base',p(t,x),p(t,y),p(u,y),p(u,x),glazed?0x4a5254:i%2?0xa8a096:0xa49c92,1.6)
    }
    // Solid rim on both sides, with the glass set inside it.
    for(const x of [l,r]){
      b.quad('base',p(t,x),p(u,x),p(u,x,.62),p(t,x,.62),0xaca59a,1.6)
      const c=b.coord(end,x-Math.sign(x-(l+r)/2)*.12,cy),g=(v:number)=>{const [d,y]=at(v,x,.64);return b.coord(d,x-Math.sign(x-(l+r)/2)*.12,y)}
      b.quad('glass',g(t),g(u),c,c,0x5fa39c)
    }
  }
  for(const s of [-1,1]){
    const x=s<0?l:r
    for(const [y,h] of [[low+.45,.95],[high-.5,1]])b.sweep('base',a-.5,z+.5,[[x,y-h/2],[x,y+h/2],[x-s*.8,y+h/2]],0xaca59a,1.6,20)
    b.sweep('base',a-.5,z+.5,[[x,low],[(l+r)/2,low]],0x8f8a82,1.6,20)
    for(let y=low+1.3;y<high-1.2;y+=.74)if(Math.abs(y-f)>.3)
      b.sweep('paint',a-.5,z+.5,[[x-s*.32,y],[x-s*.05,y+.05]],0x59605f,1,20)
  }
}

// Transoms at 1 m, 1.45 m and 2.7 m. The lowest row holds the small vents.
function glazing(b:Batch,a:number,z:number,x:number,s:number,f:number,top:(d:number)=>number,arched:boolean){
  const frame=0xa9a69c,sill=arched?f+1.02:f+.12
  b.sweep('base',a,z,[[x,f-.5],[x,sill],[x-s*.12,sill],[x-s*.12,f]],arched?0xb7b2a9:0xb0aca2,1.2)
  b.sweep('glass',a,z,[[x,0],[x,1]],pane,1,3.4,undefined,undefined,false,undefined,0,(d,_x,h)=>h?top(d):sill)
  for(const h of arched?[1.02,1.5,2.45]:[.12,1,1.42,2.72])
    b.sweep('paint',a,z,[[x-s*.07,f+h],[x-s*.07,f+h+.075],[x+s*.05,f+h+.075]],frame,1,4)
  if(!arched)b.sweep('paint',a,z,[[x-s*.07,-.4],[x-s*.07,-.31],[x+s*.05,-.31]],frame,1,3.4,undefined,undefined,false,undefined,0,(d,_x,h)=>top(d)+h)
  const n=Math.round((z-a)/1.66)
  for(let i=0;i<=n;i++){
    const d=a+(z-a)*i/n,h=top(d)
    b.box('paint',d,x,(h+sill)/2,.13,h-sill,.075,frame)
  }
}

// Curved outer ribs with horizontal sun louvres, bulging from the roof edge
// and returning to the wall below the platform windows. They run a little
// past both ends of the hall, as at Gimnyangjang and Yongin Jungang Market.
function ribs(b:Batch,a:number,z:number,wall:number,s:number,f:number,eave:number){
  const at=(t:number):[number,number]=>{
    const q=t<.36?(.36-t)/.62:(t-.36)/.64
    return [wall+s*(.1+1.32*Math.sqrt(Math.max(0,1-q*q))),eave-(eave-f+1.05)*t]
  }
  const n=Math.round((z-a+2.4)/2.35)
  for(let i=0;i<=n;i++){
    const d=a-1.2+(z-a+2.4)*i/n
    for(let j=0;j<8;j++){
      const [x,y]=at(j/8),[u,v]=at((j+1)/8)
      crossBeam(b,'paint',d,x,y,u,v,.11,.2,pale)
    }
  }
  for(let j=1;j<15;j++){
    const [x,y]=at(j/15.5)
    b.sweep('paint',a-1.2,z+1.2,[[x-s*.1,y-.045],[x+s*.08,y+.045]],pale,1,20)
  }
}

// V-shaped struts from the foot of the glass to the eave, and the ribbed
// sheet that rolls down over the last bay towards Everland.
function eaveSide(b:Batch,a:number,z:number,wall:number,s:number,f:number,eave:number,top:(x:number)=>number,dir:number){
  const long=8.6,end=dir>0?z+1.1:a-1.1,start=end-dir*long
  const u=Math.min(dir>0?a:start,dir>0?start:z),v=Math.max(dir>0?a:start,dir>0?start:z)
  const n=Math.round((v-u)/4.6),pitch=(v-u)/n,x=eave-s*.45
  for(let i=0;i<n;i++)for(const k of [0,1])
    b.rod('paint',b.coord(u+(i+.5)*pitch,wall+s*.16,f+.35),b.coord(u+(i+k)*pitch,x,top(x)-.12),.07,pale)
  const high=top(eave)+.3,low=f-1.35,mid=(high+low)/2,r=(high-low)/2,parts=12
  const arc=Array.from({length:parts+1},(_,i):ProfilePoint=>{
    const q=PI*(i/parts-.5)
    return [eave+s*1.05*Math.cos(q)-s*(1-i/parts)*Math.abs(eave-wall-s*.1),mid+r*Math.sin(q),.72+.28*i/parts]
  })
  const m=Math.min(start,end),w=Math.max(start,end)
  b.sweep('base',m,w,arc,0xb1aea6,1.2,20)
  for(let d=m+.3;d<w;d+=.42)for(let i=2;i<parts;i+=1){
    const [p,q]=arc[i],[g,h]=arc[i+1]
    crossBeam(b,'base',d,p+s*.02,q,g+s*.02,h,.05,.05,0x8f8c85)
  }
  // Closed cheek and a solid rim at both ends of the roll.
  for(const d of [m,w])for(let i=0;i<parts;i++){
    const [p,q]=arc[i],[g,h]=arc[i+1]
    crossBeam(b,'paint',d,p,q,g,h,.16,.42,pale)
  }
}

function endScreens(b:Batch,a:number,z:number,wall:number,s:number,f:number,top:(d:number,x:number)=>number,edge:number){
  const w=Math.abs(edge-wall),frame=0xa9a69c
  for(const d of [a+.06,z-.06]){
    const n=4
    for(let i=0;i<n;i++){
      const u=wall+(edge-wall)*i/n,v=wall+(edge-wall)*(i+1)/n
      b.quad('glass',b.coord(d,u,f+.1),b.coord(d,v,f+.1),b.coord(d,v,top(d,v)-.4),b.coord(d,u,top(d,u)-.4),pane)
      b.box('paint',d,v,(f+top(d,v)-.4)/2,i===n-1?.16:.07,top(d,v)-.4-f,.1,frame)
    }
    for(const h of [.1,1.02,2.7,3.75])if(f+h<top(d,wall)-.4)b.box('paint',d,(wall+edge)/2,f+h,w,.075,.09,frame)
    // Stainless cabinet where the platform barrier meets the end ladder.
    const q=edge-s*.1,out=d<(a+z)/2?1:-1
    b.box('steel',d+out*.42,q,f+.62,.42,1.24,.5,0x9c9f9e)
    b.box('paint',d+out*.42,q-s*.216,f+.92,.012,.3,.36,0xe6c62e)
    for(const k of [-1,1])b.box('steel',d-out*.16,edge-s*.02+k*.2,f+2.1,.035,4.2,.035,frame)
    for(let j=0;j<13;j++)b.box('steel',d-out*.16,edge-s*.02,f+.2+j*.31,.4,.025,.025,frame)
  }
}

function opening(b:Batch,st:Platform,x:number,f:number,labels:Signs,top:(d:number)=>number,moving=0){
  const d=st.d
  underpassSteps(b,d,x,f)
  if(moving)descending(b,d-7,x+moving,f,Math.sign(moving))
  b.box('bumps',d-7.32,x,f+.013,2.18,.025,.4)
  // Green glass balustrade with a steel top rail around the stairwell.
  for(const s of [-1,1]){
    // The guard rail runs round the outside of the escalator.
    const q=x+s*1.13+(s===Math.sign(moving)?s*(Math.abs(moving)-.48):0)
    b.box('granite',d,q,f+.05,.13,.1,14,0xb6b7b6)
    b.box('glass',d,q,f+.6,.02,.86,13.9,0x5fa79b)
    b.pipe('steel',d-7,d+7,q,f+1.12,.03,rail)
    for(let i=0;i<=8;i++)b.box('steel',d-7+i*1.75,q,f+.58,.05,1.08,.05,rail)
  }
  const more=moving?Math.abs(moving)-.48:0,back=x+Math.sign(moving)*more/2
  b.box('glass',d+7,back,f+.6,2.2+more,.86,.02,0x5fa79b)
  b.box('steel',d+7,back,f+1.12,2.26+more,.06,.06,rail)
  const h=f+2.95,at=d-7.5,roof=top(at)
  b.box('rubber',at,x,h,2.35,.5,.14,0x222b30)
  b.face(labels.exit,at-.075,x,h,2.28,.46,0)
  b.face(labels.exit,at+.075,x,h,2.28,.46,PI)
  for(const s of [-1,1])b.pole('steel',at,x+s*.8,(roof+h)/2,.022,roof-h,0x8b8d8b)
}

function lift(b:Batch,d:number,x:number,f:number){
  const h=2.85
  for(const s of [-1,1]){
    b.box('glass',d,x+s*1.02,f+h/2,.03,h,2.1,pane)
    for(const k of [-1,1])b.box('paint',d+k*1.05,x+s*1.02,f+h/2,.15,h,.15,0xa5a59f)
    b.box('glass',d+s*1.05,x,f+h/2,1.9,h,.03,pane)
    b.box('steel',d+s*1.07,x,f+1.08,1.02,2.16,.05,0x8b9190)
    b.box('rubber',d+s*1.1,x,f+1.08,.02,2.1,.03,0x33383a)
  }
  b.box('base',d,x,f+h+.12,2.3,.26,2.3,0x9e9d97)
}

function furniture(b:Batch,st:Platform,labels:Signs,wall:number,s:number,f:number,top:(d:number)=>number,a:number,z:number,mid:number,moving=false){
  const x=wall-s*.62,dir=b.course.dir
  // Timber seats on concrete feet below the windows.
  for(const off of [-12.5,12.5]){
    const d=st.d+off*dir
    for(const k of [-1,1])b.box('cement',d+k*.92,x,f+.2,.42,.4,.26,0xaaa69d)
    b.box('paint',d,x,f+.44,.48,.09,2.5,0xb98a56)
  }
  for(const off of moving?[-12.5,12.5]:[-12.5,-2.5,12.5]){
    const d=st.d+off*dir
    if(d<a+1.6||d>z-1.6)continue
    const q=wall-s*.86,y=f+2.36,h=top(d)-.35
    b.box('rubber',d,q,y,.09,.58,2.9,0x30333f)
    // The far face of the board is behind the glass.
    b.face(labels.nameFor(-s===st.side),d,q-s*.05,y,2.84,.54,-s*HALF)
    for(const k of [-1,1])b.pole('steel',d+k*.95,q,(h+y)/2,.018,h-y,0x8b8d8b)
  }
  // Fire cabinet with the station plan, extinguisher and drinks machine.
  const c=st.d-(moving?9.9:7.5)*dir
  b.box('steel',c,x,f+.98,.36,1.96,1.05,0xa8abaa)
  b.box('rubber',c-.26,x-s*.186,f+1.45,.014,.5,.4,0x25282b)
  b.box('paint',c-.26,x-s*.197,f+1.36,.01,.2,.2,0xc42c31)
  b.box('paint',c+.3,x-s*.19,f+1.1,.03,.13,.13,0xb42a29)
  b.box('paint',c+.78,x,f+.27,.16,.5,.16,0xb42a29)
  const v=st.d+(moving?9.9:7.5)*dir
  b.box('paint',v,x,f+.93,.72,1.84,1.02,0x2a7f4a)
  b.box('lamp',v,x-s*.366,f+1.32,.012,.86,.82,0x6f8693)
  b.box('rubber',v,x-s*.37,f+.45,.014,.2,.7,0x1b2422)
  // Double sided indicator above the edge of the platform.
  const near=mid+s*(mid+st.edge+1.15),d=st.d-9.2*dir,h=f+3.12,roof=top(d)
  b.box('rubber',d,near,h,1.5,.42,.2,0x262b2f)
  for(const k of [-1,1]){
    b.face(wall>gapAt(b.course,st.d)/2?labels.farLed??labels.led:labels.led,d+k*.105,near,h,1.42,.36,k>0?PI:0)
    b.pole('steel',d,near+k*.5,(roof+h)/2+.6,.018,Math.max(.1,roof-h+1.2),0x8b8d8b)
  }
}

// Panelled ticket hall below the tracks. It meets the plaza at Dongbaek and
// Chodang and stands on the viaduct columns above a road or stream elsewhere.
// Outer walls. Shapes follow one 2013 photograph per station, so the far side
// is assumed to match. Positions run from -.5 at Giheung to .5 at Everland.
type Facade={
  clad:number,name:number,louvre?:boolean
  /** Centre, length, middle height, height and rows of panes, in metres. */
  glass?:[number,number,number,number,number]
  vents:[number,number][]
}
const slots:[number,number][]=[[.2,-2.9],[.18,-2.9],[.16,-2.9],[.08,-3],[-.02,-3.1],[-.06,-3.1]]
const row:[number,number][]=[[.12,-2],[.06,-2.1],[.02,-2.1],[-.04,-1.9],[-.06,-1.9],[-.14,-1.8]]
const facades:Record<string,Facade>={
  Y110:{clad:0xa39d94,name:-.3,glass:[0,99,-2.9,5.4,4],vents:[]},
  Y112:{clad:0x9b938a,name:.3,glass:[.06,8,-3.5,3.3,3],vents:[]},
  Y113:{clad:0xa3978a,name:.27,vents:slots},
  Y114:{clad:0xa3917a,name:.32,vents:slots},
  Y115:{clad:0xa5957e,name:.28,vents:slots.slice(0,4)},
  Y116:{clad:0x9c958c,name:.3,glass:[.04,14.4,-3.3,4.6,8],vents:[[-.14,-1.6],[-.17,-1.6],[-.28,-3.2]]},
  Y117:{clad:0xb1ada5,name:.3,glass:[-.16,22,-4,1.9,2],vents:[]},
  Y118:{clad:0xaaa49a,name:.34,louvre:true,glass:[-.24,20,-3.1,2.1,2],vents:[]},
  Y119:{clad:0xb0aba2,name:.36,louvre:true,glass:[.36,8,-3.3,2,2],vents:row},
  Y120:{clad:0xaca69d,name:.28,louvre:true,glass:[-.24,20,-3,2,2],vents:[[.22,-1.9],[.14,-1.8],[.4,-2.9]]},
  Y121:{clad:0xc2baad,name:-.36,glass:[0,99,-3.6,1.7,2],vents:[]},
  Y122:{clad:0xa89e92,name:-.32,glass:[-.36,8,-3.5,1.9,2],vents:[[.02,-2.7],[.06,-2.7],[.2,-2.7]]},
  Y123:{clad:0xa3957f,name:.34,louvre:true,vents:[[.4,-3.3],[.1,-2.2],[.06,-2.2],[-.1,-2.1],[-.24,-2]]}
}

// Along the line towards Everland, then outwards from the wall of the second track.
const plazas:Record<string,[from:number,to:number,near:number,far:number,kind:keyof typeof pavements]>={
  Y113:[-16,14,7,20,'block'],Y114:[-24,24,.2,18,'slab'],Y115:[-24,24,.2,24,'block']
}
const grounded=new Set(['Y114','Y115'])
// Stairs and lift outside the end towards Everland.
const towers=new Set(['Y112','Y119','Y121','Y122','Y123'])

function body(b:Batch,st:Platform,a:number,z:number,lo:number,hi:number,axis:number,labels:Signs){
  const c=b.course,l=lo-.16,r=hi+.16,mid=(l+r)/2,u=a-.4,v=z+.4,look=facades[st.stop.code],clad=look.clad
  const foot=Math.min(railFoot(c,a,mid,-30,r-l,1),railFoot(c,z,mid,-30,r-l,1),railFoot(c,st.d,mid,-30,r-l,1))
  // The walls of Dongbaek and Chodang reach the plaza. City Hall·Yongin
  // Univ. stands on piers above lower ground.
  const bottom=st.stop.code!=='Y117'&&(foot>-9.4||grounded.has(st.stop.code))?Math.min(-6.2,foot):-6.2
  for(const s of [-1,1]){
    const x=s<0?l:r
    b.sweep('base',u,v,[[x,bottom],[x,.5],[x-s*.3,.5]],clad,1.6,5)
    for(let y=-.55;y>-6;y-=1.12)b.sweep('base',u,v,[[x+s*.006,y],[x+s*.006,y+.024]],joint,1,5)
    const n=Math.round((v-u)/1.9)
    for(let i=1;i<n;i++)b.box('base',u+(v-u)*i/n,x+s*.004,(-6.2+.5)/2,.016,6.7,.024,joint)
    // Ticket hall window, vents and the louvred plant floor.
    // Sweeps keep the long bands on the wall where the platforms curve.
    const strip=(key:string,out:number,y:number,h:number,color:number,p=u,q=v)=>
      b.sweep(key,p,q,[[x+s*out,y-h/2],[x+s*out,y+h/2]],color,1,5)
    if(look.glass){
      const [at,long,y,h,rows]=look.glass,l=Math.min(long,v-u-1.2)
      const w=long>v-u?(u+v)/2:st.d+c.dir*(z-a)*at,p=w-l/2,q=w+l/2
      strip('glass',.03,y,h,st.stop.code==='Y110'?0x5fa39c:0x7d9da0,p,q)
      strip('rubber',.014,y,h,0x506166,p,q)
      const n=Math.round(l/1.6)
      for(let i=0;i<=n;i++)b.box('paint',p+l*i/n,x+s*.05,y,.07,h+.06,.08,pale)
      for(let i=0;i<=rows;i++)strip('paint',.09,y+h*(i/rows-.5),.07,pale,p,q)
    }
    for(const [at,y] of look.vents)b.box('rubber',st.d+c.dir*(z-a)*at,x+s*.02,y,.03,.34,.62,0x3a3f41)
    if(look.louvre){
      strip('base',.05,-5.5,1.18,0x918a80)
      for(let i=0;i<8;i++)strip('rubber',.065,-5.98+i*.14,.03,0x5b5853)
    }
    if(labels.exterior)b.face(labels.exterior,st.d+c.dir*(z-a)*look.name,x+s*.1,-1.35,6.4,1.28,s*HALF)
  }
  for(const d of [u,v]){
    b.box('base',d,mid,(bottom-1.3)/2,r-l,-1.3-bottom,.12,clad)
    for(const s of [-1,1]){
      const wall=s<0?l:r,edge=axis+s*(axis+st.edge+.17)
      b.box('base',d,(wall+edge)/2,-.4,Math.abs(wall-edge),1.8,.12,clad)
    }
  }
  const tone=everlineHue(st),deck=Math.max(bottom,-6.2)+.7
  for(const o of accesses[st.stop.code]??[])exitway(b,st.d,o.side*c.dir<0?l:r,deck,o,c.dir,labels.pylon,tone)
  const route=footbridges[st.stop.code]
  if(route)footbridge(b,st.d,axis,c.dir>0?r:l,deck,route,c.dir,labels.pylon,tone)
  // Paving seen in front of the halls. It follows the terrain and leaves roads free.
  const plaza=plazas[st.stop.code]
  if(plaza){
    const [from,to,near,far,kind]=plaza,m=(d:number)=>st.d+c.dir*d
    const wall=c.dir>0?r:l
    pave(b,Math.min(m(from),m(to)),Math.max(m(from),m(to)),wall+c.dir*near,wall+c.dir*far,kind)
  }
  if(st.stop.code==='Y115')plazaSteps(b,st.d+c.dir*4,c.dir>0?r:l,deck,c.dir)
  if(towers.has(st.stop.code)){
    const end=c.dir>0?v:u,f=c.line.train.floor-.026
    for(const s of [-1,1]){
      const wall=s<0?l:r,exit=st.stop.code==='Y121'&&s===-c.dir
      const ground=exit?street(b,end+c.dir*1.75,wall-s*1.4):undefined
      endStairs(b,end,wall,c.dir,-s,f,-5.9,f+4.4,ground)
      if(exit)namePylon(b,labels.pylon,end+c.dir*5.5,wall+s*1.2,tone)
    }
  }
  if(bottom<-6.2)return
  b.sweep('cement',u,v,[[l,bottom],[r,bottom]],0x9d9a92,2.4,5)
  // Three pairs of square piers carry the hall over the street or stream.
  for(const at of [-.34,0,.34])for(const s of [-1,1]){
    const site=railPierSite(c,(u+v)/2+(v-u)*at,()=>mid+s*(r-l)*.27)
    if(!site||site.d<u+1.4||site.d>v-1.4)continue
    const x=mid+s*(r-l)*.27+site.posts[0]
    if(x<l+1.1||x>r-1.1)continue
    const base=railFoot(c,site.d,x,-16,2,2.4)
    b.box('column',site.d,x,(base-6.2)/2,2,-6.2-base,2.4,0xa19a8d)
  }
}

// Parallel to stairs() in openStation: the same foot, run and rise.
function escalator(b:Batch,foot:number,x:number,f:number){
  const top=7.62,run=14.4,n=Math.ceil((top-f)/.2)
  for(let i=0;i<n;i++){
    const h=f+(top-f)*(i+1)/n
    b.box('rubber',foot+run*(i+.5)/n,x,h-.16,.84,.32,run/n+.006,0x3b3e40)
    b.box('paint',foot+run*(i+.04)/n,x,h+.003,.84,.012,.03,0xd9b23a)
  }
  for(const s of [-1,1]){
    const q=x+s*.52
    b.rod('steel',b.coord(foot-.3,q,f+.02),b.coord(foot+run,q,top+.02),.3,0xa9adae,.1)
    // Glass balustrade under the moving handrail, level at the newel.
    b.quad('glass',b.coord(foot,q,f+.2),b.coord(foot+run,q,top+.2),b.coord(foot+run,q,top+.92),b.coord(foot,q,f+.92),0x7fa9a4)
    b.rod('rubber',b.coord(foot-.1,q,f+.96),b.coord(foot+run,q,top+.96),.045,0x1c2023)
    b.pipe('rubber',foot-1.05,foot-.1,q,f+.96,.045,0x1c2023)
    b.box('steel',foot-.55,q,f+.47,.1,.92,1,0xa9adae)
  }
  b.box('steel',foot-.7,x,f+.012,.94,.024,1.3,0x8f9394)
}

// Down to the same landing as underpassSteps. The well has its own cheek
// away from the stairs, a dark floor and an end wall.
function descending(b:Batch,from:number,x:number,f:number,s:number){
  const low=f-underpassDrop,foot=from+1.05,run=underpassDrop/Math.tan(PI/6),n=Math.round(underpassDrop/.2),end=foot+run
  b.box('steel',from+.5,x,f+.012,.9,.024,1.06,0x8f9394)
  for(let i=0;i<n;i++){
    const h=f-underpassDrop*(i+1)/n
    b.box('rubber',foot+run*(i+.5)/n,x,h-.16,.84,.32,run/n+.006,0x3b3e40)
    b.box('paint',foot+run*(i+.96)/n,x,h+.003,.84,.012,.03,0xd9b23a)
  }
  b.box('rubber',(end+from+14)/2,x,low-.03,1.18,.06,from+14-end,0x313339)
  b.box('cement',from+7,x+s*.6,f-3,.052,6,14,0xa9adab)
  b.box('cement',from+13.97,x,f-3,1.2,6,.05,0xa9adab)
  for(const k of [-1,1]){
    const q=x+k*.5
    b.rod('steel',b.coord(foot-.3,q,f),b.coord(end,q,low),.3,0xa9adae,.1)
    b.quad('glass',b.coord(foot,q,f+.2),b.coord(end,q,low+.2),b.coord(end,q,low+.92),b.coord(foot,q,f+.92),0x7fa9a4)
    b.rod('rubber',b.coord(foot-.1,q,f+.96),b.coord(end,q,low+.96),.045,0x1c2023)
    b.pipe('rubber',from-.35,foot-.1,q,f+.96,.045,0x1c2023)
    b.box('steel',from+.3,q,f+.47,.1,.92,1.2,0xa9adae)
    // Post with an upright notice at the head of the belt.
    b.box('steel',from-.75,q,f+.55,.15,1.1,.1,0xb9bcba)
    b.box('paint',from-.803,q,f+.62,.11,.78,.012,0xeceeea)
  }
}

// Gangnam Univ. and Jeondae·Everland have the ticket hall over the tracks.
function lowerHall(b:Batch,st:Platform,aprons:Apron[],labels:Signs,f:number,a:number,z:number,lo:number,hi:number,stairs:Stairs){
  const tone=paint(b,st),mid=(lo+hi)/2,dir=b.course.dir,y=f+3.62
  const ceiling=tint(tone.ceiling??0xa38e76,1.9),access=st.d
  const panel=(u:number,v:number,l:number,r:number)=>{
    b.sweep('paint',u,v,[[l,y],[r,y]],ceiling,1.2,20)
  }
  // An escalator runs beside the stairs, on the window side, at both stations.
  const kangnam=st.stop.code==='Y111',side=(p:Apron)=>p.fence||(p.left<mid?-1:1)
  const wells=aprons.map(p=>{
    const x=(p.left+p.right)/2,s=side(p),far=2.42
    return s<0?[x-far,x+1.17]:[x-1.17,x+far]
  }).sort((p,q)=>p[0]-q[0])
  const over=(x:number)=>wells.some(([p,q])=>x>p-.03&&x<q+.03)
  panel(a,access-6,lo,hi);panel(access+6,z,lo,hi)
  let from=lo
  for(const [p,q] of wells){panel(access-6,access+6,from,p);from=q}
  panel(access-6,access+6,from,hi)
  const clear=(x:number,d:number)=>Math.abs(d-access)>6.1||!over(x)
  for(let x=lo+.6;x<hi;x+=1.2){
    if(!over(x))b.sweep('base',a,z,[[x-.012,y-.006],[x+.012,y-.006]],joint,1,20)
    else for(const [u,v] of [[a,access-6],[access+6,z]])b.sweep('base',u,v,[[x-.012,y-.006],[x+.012,y-.006]],joint,1,20)
  }
  for(let d=a+.6;d<z;d+=.6)if(Math.abs(d-access)>6)b.box('base',d,mid,y-.004,hi-lo,.006,.02,joint)
  const cx=(p:Apron)=>(p.left+p.right)/2
  for(const p of aprons){
    const s=side(p),wall=s<0?p.left:p.right,edge=s<0?p.right:p.left
    const row=edge+s*.95
    b.sweep('steel',a,z,[[row-.1,y-.01],[row-.1,y-.07],[row+.1,y-.07],[row+.1,y-.01]],0xd6d6d0,1,20)
    b.sweep('lamp',a,z,[[row-.062,y-.074],[row+.062,y-.074]],0xeef2f4,1,20)
    for(let d=a+2.4;d<z-1;d+=2.4)for(const q of [cx(p)-1.55,cx(p)+1.55])if(clear(q,d)){
      b.box('lamp',d,q,y-.01,.6,.02,1.18,0xcfd8dc)
      for(let j=-2;j<=2;j++)b.box('steel',d+j*.2,q,y-.026,.6,.02,.016,0xd7d9d7)
    }
    // White mosaic columns with a flared metal head.
    for(const off of [-15.6,10.2]){
      const d=st.d+off*dir,x=cx(p)
      b.pole('tile',d,x,(f+y-.72)/2,.52,y-.72-f,tone.postColor??0xdcdcd8)
      b.pole('steel',d,x,f+.07,.54,.14,0xb7b4ac)
      b.pole('steel',d,x,y-.76,.535,.09,0xb7b4ac)
      for(let j=0;j<4;j++)b.pole('paint',d,x,y-.64+j*.18,.58+j*.075,.18,0xa9a49a)
    }
    stairs(b,st,cx(p),f,labels,false,y,access)
    escalator(b,st.d-7.8,cx(p)+s*1.76,f)
    glazing(b,a,z,wall,s,f,()=>y,false)
    endScreens(b,a,z,wall,s,f,()=>y+.4,edge+s*.55)
    furniture(b,st,labels,wall,s,f,()=>y,a,z,mid,true)
    // The front of the terminus towards Giheung has no lift towers.
    for(const d of [a-1.3,z+1.3])if(kangnam||(d-st.d)*dir>0)tower(b,d,wall-s*1.55,f)
  }
  // Glazed upper storey and light spandrel over the tracks. The roof bows
  // along the line, highest past the middle, and turns down at its edges.
  const peak=f+9.5,u=a-.5,v=z+.5,l=lo-.3,r=hi+.3
  const bow=(d:number)=>{
    const t=(d-st.d)*dir/(z-st.d)-.25
    return -2.1*(t/(t<0?1.25:.75))**2*(t<0?1:.45)
  }
  const strip=(key:string,points:ProfilePoint[],color:Shade)=>
    b.sweep(key,u,v,points,color,1.6,2.6,undefined,undefined,false,undefined,0,(d,_x,h)=>h+bow(d))
  for(const s of [-1,1]){
    const x=s<0?l:r
    b.sweep('base',u,v,[[x,y-.1],[x,y+1.25]],clad,1.6,20)
    b.sweep('steel',u,v,[[x,0],[x,1]],0x587478,1,2.6,undefined,undefined,false,undefined,0,(d,_x,h)=>h?peak-.6+bow(d):y+1.25)
    strip('base',[[x,peak-.6],[x-s*.2,peak-.18],[x-s*.8,peak]],0xb4b2aa)
    for(const h of [2.3,3.35])b.sweep('paint',u,v,[[x+s*.05,y+h],[x+s*.05,y+h+.07]],pale,1,20)
    const n=Math.round((v-u)/1.6)
    // The street side of Kangnam Univ. is panelled towards Everland and
    // glazed towards Giheung. The far side has no photograph.
    const solid=kangnam&&s===dir
    if(solid){
      const [g,h]=dir>0?[st.d+1,v]:[u,st.d-1]
      b.sweep('base',g,h,[[x+s*.09,0],[x+s*.09,1]],0xb9ad9a,1.6,2.6,undefined,undefined,false,undefined,0,(d,_x,k)=>k?peak-.6+bow(d):y-.1)
      for(let k=1.3;k<5.2;k+=1.15)b.sweep('base',g,h,[[x+s*.095,y+k],[x+s*.095,y+k+.024]],joint,1,20)
      for(let d=g+1.9;d<h;d+=1.9)b.box('base',d,x+s*.094,(y+peak-.6+bow(d))/2,.012,peak-.6+bow(d)-y,.024,joint)
    }
    for(let i=0;i<=n;i++){
      const d=u+(v-u)*i/n,top=peak-.6+bow(d)
      if(solid&&(d-st.d)*dir>1)continue
      b.box('paint',d,x+s*.03,(y+1.25+top)/2,.09,top-y-1.25,.07,pale)
    }
    if(labels.exterior)b.face(labels.exterior,st.d+dir*(solid?14:4),x+s*(solid?.14:.1),peak-1.5,6.4,1.28,s*HALF)
  }
  for(const o of accesses[st.stop.code]??[])exitway(b,st.d,o.side*dir<0?l:r,y+.55,o,dir,labels.pylon,everlineHue(st))
  strip('base',[[l+.8,peak],[mid,peak+.12],[r-.8,peak]],0xa5a49e)
  if(!kangnam)hood(b,dir>0?u:v,-dir,-dir,l,r,y,peak+bow(dir>0?u:v))
  for(const d of kangnam?[u,v]:[dir>0?v:u]){
    const s=d===u?-1:1,top=peak+bow(d)
    b.box('base',d,mid,y+.6,r-l,1.4,.16,0xaeaaa2)
    b.box('steel',d,mid,(y+1.3+top-.4)/2,r-l,top-y-1.7,.1,0x587478)
    b.box('base',d,mid,top-.2,r-l-.7,.4,.3,0xb4b2aa)
    for(const h of [2.3,3.35])b.box('paint',d+s*.06,mid,y+h,r-l,.07,.06,pale)
    for(let i=0;i<=11;i++)b.box('paint',d+s*.06,l+(r-l)*i/11,(y+1.3+top-.4)/2,.07,top-y-1.7,.06,pale)
  }
}

/** West front of Jeondae·Everland (Jt-wJk5vgaQ, 1645 to 1700 s): a blank grey
 * metal box over the tracks. Its far corner is rounded and leans inwards to a
 * recessed soffit, and a thin roof slab runs out on the near side.
 * out points along the track, right to the rounded side. */
function hood(b:Batch,end:number,out:number,right:number,l:number,r:number,y:number,top:number){
  const mid=(l+r)/2,half=(r-l)/2+.35,face=end+out*2.4,color=0x9aa1a4,seam=0x7d8487
  // Height above the soffit, then how far each side stands in.
  const rows:[number,number,number][]=[[-.1,1.55,.55],[1.1,1.05,.32],[2.6,.55,.12],[top-y-1.5,.2,0],[top-y-.75,.28,0],[top-y-.3,.62,0],[top-y+.02,1.15,0],[top-y+.12,1.9,0]]
  const at=(d:number,row:[number,number,number],s:number)=>b.coord(d,mid+s*right*(half-(s>0?row[1]:row[2])),y+row[0])
  for(let i=1;i<rows.length;i++){
    const p=rows[i-1],q=rows[i],tone=i===1?0x8b9194:color
    const [g,h,j,k]=[at(face,p,-1),at(face,p,1),at(face,q,1),at(face,q,-1)]
    if(right*out>0)b.quad('base',h,g,k,j,tone,1.6);else b.quad('base',g,h,j,k,tone,1.6)
    for(const s of [-1,1]){
      const [m,n,o,t]=[at(face,p,s),at(end,p,s),at(end,q,s),at(face,q,s)]
      if(s*right*out>0)b.quad('base',m,n,o,t,tone,1.6);else b.quad('base',n,m,t,o,tone,1.6)
    }
  }
  for(const h of [1.55,3.05,4.5])if(h<top-y-1.4){
    const x=(s:number)=>mid+s*right*(half-(s>0?.62:.2))
    b.rod('base',b.coord(face+out*.012,x(-1),y+h),b.coord(face+out*.012,x(1),y+h),.012,seam)
  }
  for(let x=mid-half+2.2;x<mid+half-1.6;x+=2.1)b.box('base',face+out*.008,x,y+(top-y)*.47,.022,(top-y)*.78,.012,seam)
  b.box('base',(end+face)/2,mid-right*.5,y-.06,2*half-2.1,.12,2.4,0xa3957e)
  // The slab runs out past the near wall on slanted brackets.
  const w=2*half+.1,x=mid-right*(half+1.85-w/2)
  b.box('base',(end+face)/2+out*.2,x,top+.1,w,.16,2.9,0x9ba0a2)
  for(const o of [-.7,.7])b.rod('paint',b.coord((end+face)/2+o,mid-right*(half-.05),top-1),b.coord((end+face)/2+o,mid-right*(half+1.4),top),.07,0x9ba0a2)
  // Sand-coloured round posts with flared heads stand outside both tracks.
  for(const s of [-1,1]){
    const q=mid+s*(mid+3.05),d=face-out*.75
    b.pole('cement',d,q,(y-1.6)/2,.42,y+.8,0xb9a88b)
    b.sweep('cement',d-.5,d+.5,[[q-1.15,y-.12],[q+1.15,y-.12],[q+.42,y-.95],[q-.42,y-.95],[q-1.15,y-.12]],0xb9a88b,1.6)
  }
}

// Open steel lift tower outside each corner of the over-track building.
function tower(b:Batch,d:number,x:number,f:number){
  const h=f+8.3,base=-1.2
  for(const s of [-1,1])for(const k of [-1,1])b.box('paint',d+k*.95,x+s*1.05,(h+base)/2,.2,h-base,.2,0xaaa9a3)
  for(const y of [f+.1,f+2.7,f+5.4,h]){
    for(const s of [-1,1]){
      b.box('paint',d,x+s*1.05,y,.18,.2,1.9,0xaaa9a3)
      b.box('paint',d+s*.95,x,y,2.1,.2,.18,0xaaa9a3)
    }
  }
  for(const s of [-1,1]){
    b.box('glass',d,x+s*1.02,(h+f)/2,.03,h-f,1.8,pane)
    b.box('glass',d+s*.92,x,(h+f)/2,2,h-f,.03,pane)
    for(const y of [f+.1,f+2.7])b.rod('paint',b.coord(d+s*.98,x-1,y),b.coord(d+s*.98,x+1,y+2.6),.05,0xaaa9a3)
  }
  b.box('base',d,x,h+.12,2.4,.16,2.2,0xa5a49e)
}
