import type {Course,Platform} from '../../course.ts'
import type {Apron} from '../openStation.ts'
import {PI,type Batch,type ProfilePoint} from '../geometry.ts'
import {platformEnd} from '../turnout.ts'
import {stationHall} from '../concourse.ts'
import {underpassDrop,underpassSteps} from '../platform-access.ts'

// Sangbong, platforms 4 and 5 of the Gyeongchun Line: one wide island between
// the two tracks. Stairs and escalators lead down to the concourse
// (docs/seoul-station-survey.md). Lengths and places along the platform are
// estimates.
export const sangbong=(line:string,code:string)=>line.startsWith('Kf')&&code==='K120'

// Platforms 1 and 2 of the Gyeongui–Jungang Line. Platform 2 is an island with
// the refuge track (No. 3) at its back, 12.2 m from the main line. Platform 1
// is a side platform. Widths are estimates from the mapped track centres.
export const sangbongJungang=(line:string,code:string)=>line==='Kc'&&code==='K120'
export function sangbongAprons(c:Course,st:Platform,gap:number):Apron[]{
  const e=st.edge,island=12.2-e,single=e+5.8
  return c.dir>0?
    [{left:-island,right:-e,fence:0},{left:gap+e,right:gap+single,fence:1}]:
    [{left:-single,right:-e,fence:-1},{left:gap+e,right:gap+island,fence:0}]
}
/** Upright bars with a ribbed metal sheet leaning over the platform. */
export function sangbongFence(b:Batch,a:number,z:number,x:number,s:number,f:number){
  b.sweep('cement',a,z,[[x,-1.3,.5],[x,f+.12],[x-s*.16,f+.12],[x-s*.16,f]],0x9b9c98,2)
  const low=f+1.3,high=f+2.2,lean=.5
  for(const h of [f+.2,low])b.sweep('steel',a,z,[[x,h],[x,h+.05],[x-s*.05,h+.05]],0x9aa0a3)
  const sheet:ProfilePoint[]=[[x,low+.05],[x-s*lean,high]]
  b.sweep('paint',a,z,sheet,0xc3c8c8,2);b.sweep('paint',a,z,[sheet[1],sheet[0]],0xe6e9e8,2)
  b.sweep('steel',a,z,[[x-s*lean,high-.05],[x-s*lean,high+.03],[x-s*(lean-.05),high+.03]],0xb9bdbd)
  for(let d=a;d<z;d+=2.4)b.box('steel',d,x,f+.68,.08,1.3,.07,0x8f9699)
  for(let d=a+.16;d<z;d+=.16)
    b.quad('steel',b.coord(d-.014,x,f+.22),b.coord(d+.014,x,f+.22),b.coord(d+.014,x,low),b.coord(d-.014,x,low),0xb4b9bb)
  for(let d=a+.3;d<z;d+=.3){
    const p=(o:number,t:number)=>b.coord(d+o,x-s*(lean*t+.012),low+.05+(high-low-.05)*t)
    b.quad('steel',p(-.018,0),p(.018,0),p(.018,1),p(-.018,1),0xb7bdbd)
  }
}

export type Well={d:number,half:number,dir:number,moving:boolean}
/** Openings in the platform. `dir` points down the flight. */
export function sangbongWells(c:Course,st:Platform):Well[]{
  const east=c.dir
  return [
    {d:st.d-27*east,half:1.75,dir:east,moving:false},
    {d:st.d+27*east,half:2.3,dir:-east,moving:true}
  ]
}

export function sangbongIsland(b:Batch,st:Platform,x:number,f:number,roof:number,exit:string){
  const c=b.course,side=c.layoutSign(st.d)*c.dir
  for(const {d,half,dir,moving} of sangbongWells(c,st)){
    // The fixed flight is on the platform 4 side of the two escalators.
    const flight=moving?1:half,at=moving?x+side*(half-flight):x
    underpassSteps(b,d,at,f,dir,flight)
    if(moving){
      const mid=x-side*flight,wide=half-flight
      b.box('rubber',d,mid,f-6.17,2*wide,.039,14.02,0x202423)
      b.box('cement',d,x-side*half,f-3,.052,6,14,0xa9adab)
      b.box('steel',d-dir*6.62,mid,f-.05,2*wide-.06,.1,.88,0x8d9294)
      for(const k of [-.5,.5]){
        const q=mid+k*wide
        const n=30
        for(let i=0;i<n;i++){
          const t=(i+.5)/n
          b.box('steel',d+dir*(-6.2+12.4*t),q,f-.12-underpassDrop*t,.62,.24,.415,0x474b4e)
        }
        for(const o of [-1,1]){
          const u=q+o*.42,p=(t:number,h:number)=>b.coord(d+dir*(-6.2+12.4*t),u,f+h-underpassDrop*t)
          const pane=(t:number,v:number,h:number,k:number,material:string,color:number)=>{
            for(const [m,n] of [[t,v],[v,t]])b.quad(material,p(m,h),p(n,h),p(n,k),p(m,k),color)
          }
          pane(0,1,-.12,.3,'steel',0xbfc3c4)
          pane(0,1,.3,.88,'glass',0xb9c8c9)
          b.rod('rubber',p(0,.92),p(1,.92),.045,0x1b1d1f)
          // Level head of the balustrade over the comb plate.
          const head=d-dir*6.7
          b.box('steel',head,u,f+.15,.05,.3,1,0xbfc3c4)
          b.box('glass',head,u,f+.59,.03,.58,1,0xb9c8c9)
          b.box('rubber',head,u,f+.92,.07,.07,1.06,0x1b1d1f)
          b.box('rubber',d-dir*7.22,u,f+.52,.07,.74,.07,0x1b1d1f)
        }
      }
    }
    landing(b,d+dir*7,dir,x,half,f,!moving&&!!stationHall(st)?.doors)
    // White frames on a black stone curb: a mint panel below, clear glass above.
    for(const s of [-1,1]){
      const q=x+s*(half+.12)
      b.box('granite',d,q,f+.15,.24,.3,14.5,0x2a2b2d)
      b.sweep('dangsan-skylight',d-7.1,d+7.1,[[q,f+.36],[q,f+1.12]],0xa9d8d3)
      b.sweep('glass',d-7.1,d+7.1,[[q,f+1.2],[q,f+2.24]],0xcfdadb)
      for(const h of [.33,1.16,2.28])b.sweep('paint',d-7.1,d+7.1,[[q-.03,f+h-.03],[q-.03,f+h+.03],[q+.03,f+h+.03],[q+.03,f+h-.03]],0xe4e5e2)
      for(let i=0;i<=10;i++)b.box('paint',d-7.1+1.42*i,q,f+1.29,.07,1.98,.07,0xe4e5e2)
      for(const h of [.72,.98])b.rod('steel',b.coord(d-dir*6.9,q-s*.2,f+h),b.coord(d+dir*6.6,q-s*.2,f+h-underpassDrop*.98),.026,0xd3d6d6)
      // Hazard stripes on the posts at the mouth.
      for(let i=0;i<8;i++)b.box('paint',d-dir*7.1,q,f+.36+.15*i,.085,.075,.085,i%2?0x26272a:0xe7b52d)
    }
    const foot=d+dir*7.2
    b.box('granite',foot,x,f+.15,2*half+.48,.3,.24,0x2a2b2d)
    b.box('dangsan-skylight',foot,x,f+.74,2*half+.24,.76,.03,0xa9d8d3)
    b.box('glass',foot,x,f+1.72,2*half+.24,1.04,.03,0xcfdadb)
    for(const h of [1.16,2.28])b.box('paint',foot,x,f+h,2*half+.24,.06,.06,0xe4e5e2)
    b.box('bumps',d-dir*7.45,x,f+.013,2*half,.025,.4)
    const mouth=d-dir*7.3
    b.box('rubber',mouth,x,f+2.62,3.1,.52,.17,0x1d4f9f)
    for(const o of [-1,1])b.face(exit,mouth+o*.09,x,f+2.62,2.28,.5,o>0?PI:0)
    for(const o of [-1,1])b.box('steel',mouth,x+o*1.2,(roof+f+2.88)/2,.05,roof-f-2.88,.05,0x777f89)
  }
  shop(b,st.d+9*c.dir,x,f,side)
  screen(b,platformEnd(c,st,-1),platformEnd(c,st,1),c.dir>0?-1:1,2*x)
  kiosk(b,st.d-7*c.dir,x,f)
}

// Floor at the foot of a flight: up to the doors of the hall, or a short tiled
// passage without one.
function landing(b:Batch,at:number,dir:number,x:number,half:number,f:number,hall:boolean){
  const y=f-underpassDrop,head=y+2.5,run=hall?.24:2.6,mid=at+dir*run/2,w=2*half
  b.box('granite',mid,x,y-.066,w,.132,run,0xb7b7b2)
  b.box('cement',at+dir*.05,x,(f-.15+head)/2,w,f-.15-head,.1,0xa9adab)
  if(hall)return
  b.box('base',mid,x,head+.06,w,.12,run,0xd8d8d2)
  b.box('lamp',mid,x,head-.02,.16,.04,1.8,0xf6f3e8)
  b.box('base',at+dir*run,x,(y+head)/2,w,head-y,.1,0xd5d3ca)
  for(const s of [-1,1])b.box('base',mid,x+s*half,(y+head)/2,.06,head-y,run,0xd5d3ca)
}

// Acoustic screen behind the platform 5 track, green over blue.
function screen(b:Batch,a:number,z:number,s:number,gap:number){
  const x=s<0?-3.16:gap+3.16
  b.sweep('cement',a,z,[[x-.16,-1.36],[x-.16,.3],[x+.16,.3],[x+.16,-1.36]],0xa9a59b,2)
  for(const [u,v,color] of [[.3,1.9,0x5fa9cf],[1.9,3.25,0x7dbb55]] as const){
    const n=Math.round((v-u)/.45),line:ProfilePoint[]=[]
    for(let i=0;i<n;i++)line.push([x-s*.03,u+(v-u)*i/n,.5],[x-s*.06,u+(v-u)*i/n+.03,1],[x-s*.06,u+(v-u)*(i+1)/n,.86])
    b.sweep('paint',a,z,s<0?line:line.reverse(),color,2)
    b.sweep('paint',a,z,[[x+s*.04,u],[x+s*.04,v]],color,2)
  }
  b.sweep('paint',a,z,[[x-.08,3.2],[x-.08,3.32],[x+.08,3.32],[x+.08,3.2]],0x4f8f5c,2)
  const n=Math.round((z-a)/2.5)
  for(let i=0;i<=n;i++)b.box('steel',a+(z-a)*i/n,x,1.8,.14,3,.12,0x74867a)
}

// Convenience store: glazed on both sides under an orange fascia, no brand.
function shop(b:Batch,d:number,x:number,f:number,side:number){
  const w=2.7,l=8.4
  b.box('base',d,x,f+2.62,w+.12,.58,l+.12,0xdb5b27)
  b.box('base',d,x,f+2.95,w,.08,l,0x565a5c)
  b.box('base',d+l/2,x,f+1.17,w,2.34,.1,0x36393c)
  b.box('base',d-l/2,x,f+1.17,w,2.34,.1,0x36393c)
  for(const s of [-1,1]){
    const q=x+s*w/2
    b.box('glass',d,q,f+1.3,.03,2.08,l-.1,0x93a4a8)
    b.box('base',d,q,f+.13,.08,.26,l,0x4a4e50)
    b.box('paint',d,q+s*.02,f+1.02,.03,.2,l-.1,0xe0662c)
    for(let i=0;i<=6;i++)b.box('steel',d+(i/6-.5)*l,q,f+1.17,.07,2.34,.07,0xa9adae)
  }
  // Shelves behind the panes.
  for(let i=0;i<5;i++)for(const h of [.5,.95,1.4,1.8])
    b.box('base',d-3.2+1.6*i,x,f+h,1.5,.22,1.25,[0x9c4a3f,0x4a7f9c,0xb98f3e,0x6d8f55,0xc3bdb0][(i+Math.round(h*3))%5])
  b.box('lamp',d,x,f+2.3,.3,.03,l-1,0xf1f2ea)
  b.box('light',d+l/2+.06,x-side*.5,f+1.4,1,.9,.03,0xdfe6e4)
}

// Drink machines in a red cabinet with a rounded top.
/** Red Gyeongchun Line stand with drink machines on both faces. */
/** Machines under one red hood, or in the charcoal frame with amber ends. */
export function kiosk(b:Batch,d:number,x:number,f:number,amber=false){
  const w=1.7,l=4.6
  b.sweep('paint',d-l/2,d+l/2,[[x-w/2,f],[x-w/2,f+1.95],[x-w/2+.2,f+2.2],[x+w/2-.2,f+2.2],[x+w/2,f+1.95],[x+w/2,f]],amber?0x4b4d50:0xb3262a)
  for(const s of [-1,1]){
    b.box('paint',d+s*l/2,x,f+1.02,w-.02,2.04,.04,amber?0x4b4d50:0xa92327)
    if(amber)b.box('paint',d+s*(l/2+.022),x,f+1.02,.62,2.02,.02,0xe39a2b)
    for(let i=0;i<3;i++){
      const q=x+s*(w/2+.02),u=d-1.4+1.4*i
      b.box('base',u,q,f+1.02,.04,1.72,1.16,[0xd9d8d2,0x2c3034,0xd9d5bf][i])
      b.box('light',u-.1,q+s*.02,f+1.32,.02,.86,.8,0xdfe6e4)
      for(let j=0;j<3;j++)b.box('base',u-.1,q+s*.034,f+1.06+.26*j,.012,.13,.7,[0x9c4a3f,0x4a7f9c,0xb98f3e][j])
      b.box('rubber',u-.1,q+s*.025,f+.46,.02,.2,.7,0x22262a)
    }
  }
}
