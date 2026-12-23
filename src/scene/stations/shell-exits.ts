import type {Platform} from '../../course.ts'
import {HALF,PI,type Batch} from '../geometry.ts'
import {railStreet} from '../rail-ground.ts'
import {gapAt} from '../way.ts'
import {exitBoards,forecourt} from './grand-park.ts'
import {stone} from './incheon2.ts'

// Covered stairs outside Geomdan Oryu and Wanggil: Commons Q20823454 and
// Q20823455, exits 1 and 2 and the side views of both stations, with Naver
// blog qkrtmdwns0x. Two roofed flights face away from one another along one
// flank of the building and meet at a landing in front of the ticket hall,
// where a glazed lift stands. One holds the steps, the other two escalators.
// The places are scaled from the side views; the mapped nodes of exit 1 lie
// several metres off. All sizes are estimates.
type Wing={centre:number,ko:string,en:string,exits:readonly {no:string,way:1|-1,moving:boolean}[]}
export const wings:Record<string,Wing>={
  I201:{centre:12.7,ko:'검단오류',en:'Geomdan Oryu',exits:[{no:'1',way:-1,moving:false},{no:'2',way:1,moving:true}]},
  I202:{centre:-12.7,ko:'왕길',en:'Wanggil',exits:[{no:'1',way:-1,moving:true},{no:'2',way:1,moving:false}]}
}
export const wingReach={landing:2.6,foot:13.4,mouth:21.4,axis:13.3,half:1.65} as const
const pale=0xc2c4c3,roofing=0xdcdedd,soffit=0xb4b6b4,glass=0x8fa9ab,frame=0x8d9294,dark=0x55524f

export function shellExits(b:Batch,st:Platform,hall:number,wallAt:number){
  const wing=wings[st.stop.code];if(!wing)return
  const dir=b.course.dir,side=dir*b.course.layoutSign(st.d),{landing,foot,mouth,axis,half}=wingReach
  const at=(t:number)=>st.d+t*dir,x=(t:number,u:number)=>gapAt(b.course,at(t))/2-side*u
  const p=(t:number,u:number,h:number)=>b.coord(at(t),x(t,u),h)
  const box=(key:string,t:number,u:number,h:number,w:number,k:number,l:number,color:number|ReturnType<typeof stone>)=>b.box(key,at(t),x(t,u),h,w,k,l,color)
  const ground=(t:number,u:number)=>railStreet(b.course,at(t),x(t,u),-11.4)
  const mid=wing.centre

  for(const {no,way,moving} of wing.exits){
    const T=(v:number)=>mid+way*v,street=ground(T(mouth),axis)+.1,rise=hall-street
    const line=[[mouth,street],[foot,street],[landing,hall],[0,hall]] as const
    const across=(key:string,color:number|ReturnType<typeof stone>,i:number,up:number,w:number=half)=>{
      const [v0,h0]=line[i],[v1,h1]=line[i+1]
      b.quad(key,p(T(v0),axis-w,h0+up),p(T(v0),axis+w,h0+up),p(T(v1),axis+w,h1+up),p(T(v1),axis-w,h1+up),color)
    }
    for(let i=0;i<3;i++){
      across('base',roofing,i,3.1,half+.14);across('base',soffit,i,2.5)
      if(i)across('cement',0x9b9c98,i,-.38)
      const [v0,h0]=line[i],[v1,h1]=line[i+1]
      for(const s of [-1,1]){
        const u=axis+s*half
        const band=(key:string,color:number,from:number,to:number,o=0)=>b.quad(key,p(T(v0),u+s*o,h0+from),p(T(v1),u+s*o,h1+from),p(T(v1),u+s*o,h1+to),p(T(v0),u+s*o,h0+to),color)
        band('base',pale,i?-.38:-.5,.95);band('base',pale,2.42,3.1,.14)
        // The landing is open towards the building, where the link joins.
        if(i===2&&s<0)continue
        band('glass',glass,.95,2.42)
        const n=Math.round((v0-v1)/1.55)
        for(let j=0;j<=n;j++){
          const v=v0+(v1-v0)*j/n,h=h0+(h1-h0)*j/n
          if(v<mouth-1.4&&(j||!i))b.rod('paint',p(T(v),u,h+.95),p(T(v),u,h+2.42),.05,frame,.09)
        }
      }
    }
    // Portal: cladding legs lean out over a plain base.
    const g=street-.1
    for(const s of [-1,1]){
      const u0=axis+s*(half+.16),u1=axis+s*(half-.42)
      const profile=[[mouth-.95,mouth-1.95,g-.4],[mouth-.95,mouth-1.95,g+1],[mouth+.05,mouth-1.15,g+2.55]] as const
      for(let i=0;i<2;i++){
        const [a,z,h]=profile[i],[c,e,k]=profile[i+1],color=i?0xb3b5b3:0xd0d2d1
        for(const u of [u0,u1])b.quad('base',p(T(a),u,h),p(T(z),u,h),p(T(e),u,k),p(T(c),u,k),color)
        b.quad('base',p(T(a),u0,h),p(T(a),u1,h),p(T(c),u1,k),p(T(c),u0,k),color)
        b.quad('base',p(T(z),u0,h),p(T(z),u1,h),p(T(e),u1,k),p(T(e),u0,k),color)
      }
    }
    box('base',T(mouth+.02),axis,g+2.9,2*half+.62,.76,.18,pale)
    const [name,post]=exitBoards(b,wing.ko,wing.en,no),yaw=way*dir>0?PI:0
    box('rubber',T(mouth+.15),axis,g+2.86,3.5,.46,.1,dark)
    b.face(name,at(T(mouth+.21)),x(T(mouth),axis),g+2.86,3.4,.42,yaw)
    for(const v of [mouth-1.4,mouth-5])for(const o of [-.75,.75])box('lamp',T(v),axis+o,street+2.48,.12,.02,1.1,0xf4f6ef)
    // Floor of the porch, reached level from the pavement.
    b.quad('granite',p(T(mouth),axis-half,street+.02),p(T(mouth),axis+half,street+.02),p(T(foot),axis+half,street+.02),p(T(foot),axis-half,street+.02),stone(0xbcbab4,3.2))
    if(moving){
      for(const o of [-.72,.72])b.quad('rubber',p(T(foot),axis+o-.5,street+.08),p(T(foot),axis+o+.5,street+.08),p(T(landing),axis+o+.5,hall+.08),p(T(landing),axis+o-.5,hall+.08),0x2f3235)
      for(const o of [-1.33,-.1,.1,1.33]){
        b.quad('paint',p(T(foot+.8),axis+o,street),p(T(landing),axis+o,hall),p(T(landing),axis+o,hall+.92),p(T(foot+.8),axis+o,street+.92),0x1f6570)
        b.rod('rubber',p(T(foot+.8),axis+o,street+.96),p(T(landing),axis+o,hall+.96),.05,0x1b1e20,.08)
      }
      for(const o of [-1.33,0,1.33])box('paint',T(foot+2.3),axis+o,street+.5,.14,1,.14,0xecebe5)
    }else{
      const n=Math.round(rise/.168),run=(foot-landing)/n,tread=stone(0xc0bdb5,3.4),riser=stone(0x9d9a93,3.4)
      for(let i=0;i<n;i++){
        const t=T(foot-run*i),v=T(foot-run*(i+1)),y=street+rise*(i+1)/n,u0=axis-half+.12,u1=axis+half-.12
        b.quad('granite',p(t,u0,y),p(t,u1,y),p(v,u1,y),p(v,u0,y),tread)
        b.quad('granite',p(t,u0,y-rise/n),p(t,u1,y-rise/n),p(t,u1,y),p(t,u0,y),riser)
      }
      for(const o of [-half+.2,half-.2])b.rod('chrome',p(T(foot),axis+o,street+.9),p(T(landing),axis+o,hall+.9),.03,0xd3d6d5)
    }
    forecourt(b,p,ground,T(mouth),T(mouth+4.6),axis-2.9,axis+2.9)
    // The numbered pillar stands on the side of the building.
    const t=T(mouth+.4),u=axis-half-1.25,base=ground(t,u)
    box('steel',t,u,base+1.95,.42,3.9,.42,0x8b8e90)
    for(const k of [-1,1]){
      b.face(post,at(t+k*.215),x(t,u),base+1.95,.42,3.9,k*dir>0?PI:0)
      b.face(post,at(t),x(t,u+k*.215),base+1.95,.42,3.9,-k*side*HALF)
    }
  }

  // Landing, the link to the hall and the piers below them.
  const inner=axis-half,span=inner-wallAt,joint=(inner+wallAt)/2
  b.quad('granite',p(mid-landing,inner,hall+.02),p(mid-landing,axis+half,hall+.02),p(mid+landing,axis+half,hall+.02),p(mid+landing,inner,hall+.02),stone(0xbcbab4,3.2))
  box('cement',mid,joint,hall-.18,span,.4,3.6,0x9b9c98)
  box('base',mid,joint,hall+2.8,span,.6,3.8,pale)
  for(const k of [-1,1]){
    box('base',mid+k*1.8,joint,hall+.45,span,.95,.1,pale);box('glass',mid+k*1.8,joint,hall+1.7,span,1.5,.05,glass)
    const t=mid+k*1.9,g=ground(t,axis)-.8
    box('column',t,axis,(g+hall-.38)/2,.7,hall-.38-g,.7,0xaaa79e)
  }
  // Glazed lift in front of the landing.
  const u=axis+half+1.25,g=ground(mid,u)-.2,top=hall+3.6
  box('glass',mid,u,(g+top)/2,2.2,top-g,2.4,0x9fcac8)
  box('base',mid,u,top+.12,2.4,.3,2.6,pale);box('base',mid,u,g+.2,2.3,.6,2.5,pale)
  for(const k of [-1,1])for(const o of [-1,1])box('paint',mid+k*1.2,u+o*1.1,(g+top)/2,.12,top-g,.12,0xd7dbda)
  for(let y=g+2.1;y<top-1;y+=2.1)box('paint',mid,u,y,2.26,.09,2.46,0xd7dbda)
}
