import type {Course,Platform} from '../../course.ts'
import {HALF,PI,type Batch,type ProfilePoint,tint} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import {board,climb} from './incheon1.ts'
import {seat} from './incheon2.ts'
import {daegokBoard,neunggokBoard} from './seohae-guide.ts'

type Labels=ReturnType<typeof signs>

// Seohae Line islands on the surface. Photographs are linked from
// docs/seoul-elevated-platforms.md. All sizes are estimates.
//   vault  Daegok: thick cream columns in pairs under an arched middle bay
//   wings  Neunggok: one row of grey columns, roof rising to either edge
type Kind='vault'|'wings'
const kinds:Record<string,Kind>={S11:'vault',S12:'wings'}
export const seohae=(c:Course,st:Platform):Kind|undefined=>c.line.code==='Ki'&&st.outside?kinds[st.stop.code]:undefined

// The islands at Neunggok have screen doors only along the outer roads.
// The other edge keeps short hoops of steel railing with gaps between them
// (photographed in 2023 and 2025).
export const barEdge=(c:Course,st:Platform)=>seohae(c,st)==='wings'&&st.siding==='outer'
export function barFence(b:Batch,a:number,z:number,edge:number,out:number,f:number){
  const x=edge-out*.36,steel=0xb4b6b3,n=Math.round((z-a)/4.9),pitch=(z-a)/n
  for(let i=0;i<n;i++){
    const m=a+(i+.5)*pitch,l=3.1,p=(d:number,h:number)=>b.coord(d,x,f+h)
    for(const k of [-1,1]){
      b.pole('steel',m+k*l/2,x,f+.5,.027,1,steel)
      b.box('steel',m+k*l/2,x,f+.01,.13,.02,.13,0x8b8d8b)
      b.rod('steel',p(m+k*l/2,1),p(m+k*(l/2-.13),1.12),.027,steel)
    }
    b.rod('steel',p(m-l/2+.13,1.12),p(m+l/2-.13,1.12),.027,steel)
    for(const h of [.16,.96])b.box('steel',m,x,f+h,.032,.032,l,steel)
    for(let j=1;j<16;j++)b.box('steel',m-l/2+j*l/16,x,f+.56,.018,.8,.018,steel)
  }
}

const pair=1.85
export function seohaeStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number,a:number,z:number){
  const kind=seohae(b.course,st)!,survey=stationSurvey('Ki',st.stop.code)
  const lo=aprons[0].left,hi=aprons.at(-1)!.right
  b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x767771,2.2)
  for(const {left,right} of aprons){
    const c=(left+right)/2,half=(right-left)/2,near=left<=st.edge+.05&&right>=-st.edge-.05
    const side=c>0?1:-1
    const detail=platformDetails('Ki',st.stop.code,near?b.course.dir:-b.course.dir)
    const beam=detail.beam??survey.beam??0x938777,ceiling=detail.ceiling??survey.ceiling??0x736961
    const y=kind==='vault'?
      (u:number)=>Math.abs(u)<pair?4.72+.86*(1-(u/pair)**2):4.72+.62*((Math.abs(u)-pair)/(half+.35-pair))**.7:
      (u:number)=>4.62+.98*(Math.abs(u)/(half+.35))**.8
    const edge=half+.35
    const line=(us:number[],lift=0,shade?:number)=>us.map(u=>[c+u,y(u)+lift,shade] as ProfilePoint)
    const us=kind==='vault'?[-edge,-(edge+pair)/2,-pair,-1.25,-.6,0,.6,1.25,pair,(edge+pair)/2,edge]:
      [-edge,-edge*.62,-edge*.3,-.12,.12,edge*.3,edge*.62,edge]
    const bays=Math.round((z-a)/(kind==='vault'?8.6:7.2)),pitch=(z-a)/bays
    if(kind==='vault'){
      b.sweep('base',a,z,line(us,.2),0x8f8d88,1,5)
      b.sweep('base',a,z,line(us,0,1.25),tint(ceiling,3.4),1,5)
    }else for(let i=0;i<bays;i++){
      // Yellowed translucent sheets in the middle of each bay.
      const d=a+i*pitch,m=d+pitch/2
      for(const [u,v] of [[d,m-1.15],[m+1.15,d+pitch]]){
        b.sweep('base',u,v,line(us,.12),0x9aa1a3,1,5)
        b.sweep('base',u,v,line(us,0,1.25),tint(ceiling,3.4),1,5)
      }
      for(const s of [-1,1]){
        b.sweep('glass',m-1.15,m+1.15,line([s*edge*.3,s*edge*.62,s*edge*.93],.06),0xe9e2b4,1,5)
        b.sweep('base',m-1.15,m+1.15,line([s*edge*.93,s*edge],.1),0x9aa1a3,1,5)
      }
      b.sweep('base',m-1.15,m+1.15,line([-edge*.3,-.12,.12,edge*.3],.1),0x9aa1a3,1,5)
    }
    for(const s of [-1,1])b.sweep('paint',a,z,[[c+s*edge,y(edge)-.12],[c+s*edge,y(edge)+.24],[c+s*(edge-.08),y(edge)+.24]],kind==='vault'?beam:0xc3c8c9,1,6)
    const ribs=kind==='vault'?[-3.9,-2.9,-1.15,-.4,.4,1.15,2.9,3.9]:[-4,-3,-2,-1,1,2,3,4]
    for(const u of ribs)if(Math.abs(u)<half)b.sweep('paint',a,z,[[c+u-.04,y(u)-.01],[c+u-.04,y(u)-.13],[c+u+.04,y(u)-.13]],beam,1,7)
    // Twin lines of tubes above the platform edges.
    for(const s of [-1,1]){
      const x=c+s*(half-1.15),h=y(half-1.15)-.34
      b.sweep('paint',a+.6,z-.6,[[x-.1,h],[x-.07,h+.09],[x+.07,h+.09],[x+.1,h]],0xd9d9d4,1,6)
      b.sweep('lamp',a+.6,z-.6,[[x-.055,h-.035],[x+.055,h-.035]],0xf4f8ff,1,6)
    }
    const stair=(d:number)=>Math.abs(d-st.d)<10.2
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*pitch
      for(const s of [-1,1])for(const [u,v] of kind==='vault'?[[0,.65],[.65,1.3],[1.3,pair],[pair,3.2],[3.2,half+.2]]:[[0,1.2],[1.2,2.6],[2.6,half+.2]])
        b.rod('paint',b.coord(d,c+s*u,y(u)-.22),b.coord(d,c+s*v,y(v)-.22),.15,beam,.17)
      // The arms leave the column in a curve below the girder.
      const rows=kind==='vault'||stair(d)?[-pair,pair]:[0]
      for(const q of rows){
        const x=c+q,top=y(q)-.2
        if(kind==='vault'){
          b.pole('base',d,x,f+1.42,.36,2.84,survey.postColor??0xded6c9)
          b.pole('base',d,x,f+.1,.375,.2,survey.base??0x716a62)
          b.pole('rubber',d,x,f+1.46,.363,.016,0x8d857a)
          b.box('paint',d,x,(f+2.84+top)/2,.3,top-f-2.84,.3,beam)
        }else{
          b.pole('base',d,x,(f+top)/2,.27,top-f,survey.postColor??0x9da8b0)
          b.pole('base',d,x,f+.12,.29,.24,0x7f878b)
        }
        const reach=kind==='vault'?.72:1.25,down=kind==='vault'?.62:.8
        for(const k of [-1,1]){
          let from=b.coord(d,x+k*.13,top-down)
          for(const [u,h] of [[.32,.42],[.66,.16],[1,.02]]){
            const to=b.coord(d,x+k*reach*u,y(q+k*reach*u)-.24-h*down)
            b.rod('paint',from,to,.12,beam,.14);from=to
          }
        }
        b.face('shadow',d,x,f+.036,2.1,2.4,0,0xffffff,-HALF)
      }
      if(stair(d)||i===bays-1||stair(d+pitch))continue
      const m=d+pitch/2
      if(i%2===0)seat(b,m,c,f)
      else for(const j of [-1,1]){
        // Suspended name board, read from both edges of the island.
        const h=f+2.72,q=c+j*.075
        if(j<0){
          b.box('steel',m,c,h,.13,.76,3.46,0x2d4c78)
          for(const k of [-1.2,1.2])b.box('steel',m+k,c,(h+y(0))/2,.05,y(0)-h,.05,0x5a6064)
        }
        b.face(labels.nameFor(j===st.side),m,q,h,3.36,.7,j*HALF)
      }
      if(kind==='vault'&&i%4===2){
        // One board spans the island. Both of its edges have trains, and the
        // Seohae Line keeps to the same one on either island.
        const q=d+1.1,h=f+2.98,edges=Math.sign(st.edge-c)*(near?1:-1)
        b.box('steel',q,c,h,4.1,.7,.2,0x232b63)
        for(const k of [-1.7,1.7])b.box('steel',q,c+k,(h+.35+y(k))/2,.07,y(k)-h-.35,.07,beam)
        for(const v of [-1,1])b.face(daegokBoard(b,st,near,v*edges*b.course.layoutSign(q)<0),q+v*.105,c,h,4.02,.6,v>0?PI:0)
      }else if(i%2===0)board(b,i%4===0?labels.led:labels.platform,d+1.1,c-side*(half-2.05),f+2.62,i%4===0?2.1:2.5,i%4===0?.6:.484,y(half-2.05)-.2)
    }
    if(kind==='wings')for(const v of [-1,1])for(const q of [-1,1]){
      // Read on the way to the stairs, one board on each side of the columns.
      const d=st.d+v*13.4,x=c+q*2.05,h=f+2.72
      b.box('steel',d,x,h,2.72,.56,.12,0x3c464c)
      for(const k of [-1,1])b.box('steel',d,x+k,(h+.28+y(q*2.05+k))/2,.035,y(q*2.05+k)-h-.28,.035,0x5a6064)
      b.face(neunggokBoard(b,v*q*b.course.layoutSign(d)<0),d+v*.065,x,h,2.66,.52,v>0?PI:0)
    }
    climb(b,st.d-7.2,c,f,1)
    b.box('rubber',st.d-7.9,c,f+2.55,2.3,.58,.16,0x24262a)
    b.face(labels.exit,st.d-8,c,f+2.55,2.2,.5,0)
    b.face(labels.exit,st.d-7.8,c,f+2.55,2.2,.5,PI)
    for(const k of [-.8,.8])b.box('rubber',st.d-7.9,c+k,(f+2.8+y(k))/2,.045,y(k)-f-2.8,.045,0x24262a)
    glassCase(b,st,c,f,kind)
    for(const end of [a,z]){
      b.box('cement',end,c,(f-.51)/2,2*half,f+.51,.16,0x777875)
      for(const h of [.42,.78,1.14])b.box('steel',end,c,f+h,2*half,.045,.045,0xb6babb)
      const n=Math.ceil(2*half/1.1)
      for(let j=0;j<=n;j++)b.box('steel',end,left+.05+j*(2*half-.1)/n,f+.58,.05,1.16,.05,0xb0b5b7)
    }
  }
  bridge(b,st,lo,hi,kind)
}

// Glazed cheeks along the rising stair; at Neunggok the panes at the head
// are teal.
function glassCase(b:Batch,st:Platform,c:number,f:number,kind:Kind){
  const base=st.d-7.2,tint=kind==='wings'?0x35b6a0:0x9fc8c6,frame=kind==='wings'?0xc3c8c9:0xb9b3a7
  for(const s of [-1,1]){
    const x=c+s*1.24
    for(let i=0;i<8;i++){
      const d=base+1.8*i,h=(t:number)=>f+1.05+(t-base)/14.4*(7.62-f),top=6.3
      const u=Math.min(top,h(d)),v=Math.min(top,h(d+1.8))
      b.box('paint',d,x,(f+top)/2,.07,top-f,.09,frame)
      if(u<top-.05)b.quad('glass',b.coord(d,x,u),b.coord(d+1.8,x,v),b.coord(d+1.8,x,top),b.coord(d,x,top),i>4?tint:0xb9d2d4)
    }
  }
}

function bridge(b:Batch,st:Platform,lo:number,hi:number,kind:Kind){
  const from=st.d+3.4,to=st.d+13.4,m=(from+to)/2,l=to-from,c=(lo+hi)/2,span=hi-lo+2.4,floor=7.55
  b.box('cement',m,c,floor-.42,span,.7,l,0x9b9a94)
  const skin=kind==='wings'?0xd4d7d5:0xb8b5ad,pane=kind==='wings'?0x57a998:0x7f9ea6
  for(const d of [from,to]){
    b.box('base',d,c,floor+.45,span,1.05,.16,skin)
    b.box('glass',d,c,floor+1.85,span,1.75,.06,pane)
    b.box('base',d,c,floor+2.9,span,.36,.18,skin)
    const n=Math.round(span/2.1)
    for(let j=0;j<=n;j++)b.box('paint',d,c-span/2+j*span/n,floor+1.85,.08,1.75,.13,0xe2e4e2)
    b.box('paint',d,c,floor+1.4,span,.05,.13,0xe2e4e2)
  }
  for(const s of [-1,1])b.box('base',m,c+s*span/2,floor+1.5,.18,3.1,l,skin)
  // Neunggok has a roof that dips and rises again across the tracks.
  const n=20,h=(t:number)=>floor+3.25+(kind==='wings'?.75*Math.sin(2*PI*t)*Math.sign(b.course.dir)+.55:0)
  for(let j=0;j<n;j++){
    const p=(t:number,d:number,lift=0)=>b.coord(d,c-span/2-.5+t*(span+1),h(t)+lift)
    b.quad('base',p(j/n,from-.7),p((j+1)/n,from-.7),p((j+1)/n,to+.7),p(j/n,to+.7),0xaeb3b3)
    for(const d of [from-.7,to+.7])b.quad('base',p(j/n,d),p((j+1)/n,d),p((j+1)/n,d,-.22),p(j/n,d,-.22),0xdcdedc)
    if(kind==='wings')for(const d of [from,to]){
      const q=(t:number,y:number)=>b.coord(d,c-span/2+t*span,y)
      b.quad('glass',q(j/n,floor+3.05),q((j+1)/n,floor+3.05),q((j+1)/n,h((j+1)/n)-.02),q(j/n,h(j/n)-.02),0x6ab7a7)
    }
  }
}
