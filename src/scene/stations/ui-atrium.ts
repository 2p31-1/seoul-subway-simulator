import type {Course,Platform} from '../../course.ts'
import {type Batch,HALF,PI} from '../geometry.ts'
import type {Hall} from '../concourse.ts'
import {uiBench} from './ui.ts'

// Samyang to Jeongneung and Sinseol-dong on the Ui line. Two flights rise along the
// wall towards each other and meet on a landing. From there a short flight
// crosses the platform to the ticket hall over the tracks, and the ceiling is
// left out above all of it (photographs 7184, 7188, 7205, 7213, 21429 and
// 21430). Steps are counted on 21429 and 7213, other sizes are estimates.
// Jeongneung (20564, 35462) and Sinseol-dong (30509, 32787) are built alike.
const open=['S115','S116','S117','S118','S119','S122']
export const uiAtrium=(c:Course,st:Platform)=>c.line.code==='Kl'&&open.includes(st.stop.code)

const riser=.157,tread=.292,lower=17,cross=10,width=2,inner=width+.06,rest=2.1
/** From the wall to the edge of the hall, where the short flight ends. */
export const reach=inner+cross*tread
/** Foot of the first flight, middle of the landing and foot of the second. */
const plan=(st:Platform)=>{
  const foot=st.d-15.5,middle=foot-tread/2+lower*tread+rest/2
  return {foot,middle,far:2*middle-foot}
}
export function planAtrium(st:Platform,f:number,ceiling:number,left:number,right:number):Hall{
  const {foot,middle,far}=plan(st),end=far+1.2,mid=(left+right)/2,off=Math.min(4.1,(right-left)*.24)
  const gate=end+8.6
  return {y:f+(lower+cross)*riser,a:foot-6.2,gate,z:gate+17.5,left,right,
    flights:[left+.06+width/2,right-.06-width/2].map(x=>({d:foot,x,width,low:lower,count:lower+cross})),
    well:[foot-1.2,end],mouths:[mid-off,mid+off],open:{reach,middle,under:ceiling}}
}

const stone=0x9f9e9b,lip=0xb7b6b2,white=0xe4e5e1,mint=0xd9ebe4,edge=0x8fc4ae,steel=0xd3d6d7
type Spot=readonly [d:number,x:number,h:number]
/** Clear glass between posts under a round rail. */
function pane(b:Batch,p:Spot,q:Spot){
  const at=(t:number,h:number)=>b.coord(p[0]+(q[0]-p[0])*t,p[1]+(q[1]-p[1])*t,p[2]+(q[2]-p[2])*t+h)
  b.quad('glass',at(0,.06),at(0,.95),at(1,.95),at(1,.06),mint)
  b.rod('paint',at(0,.96),at(1,.96),.013,edge)
  b.rod('steel',at(0,1.05),at(1,1.05),.024,steel)
  const n=Math.max(1,Math.round(Math.hypot(q[0]-p[0],q[1]-p[1])/1.2))
  for(let i=0;i<=n;i++)b.rod('steel',at(i/n,-.04),at(i/n,1.04),.018,0xb9bebf)
}

/** Stairs, landing and the edge of the hall. They stand at any distance. */
export function atriumStairs(b:Batch,st:Platform,hall:Hall,f:number,y:number){
  const {foot,middle,far}=plan(st),{y:floor,left,right,well:[w0,w1]}=hall,half=rest/2
  const rest0=f+lower*riser
  for(const [wall,s] of [[left,1],[right,-1]] as const){
    const x=wall+s*(.06+width/2),out=wall+s*inner,rim=wall+s*reach
    for(const [d,dir] of [[foot,1],[far,-1]] as const){
      const at=(j:number)=>d+dir*j*tread,top=at(lower-.5)
      for(let j=0;j<lower;j++){
        const h=(j+1)*riser,t=Math.min(h,.34)
        b.box('base',at(j),x,f+h-t/2,width,t,tread+.002,stone)
        b.box('base',at(j)-dir*.13,x,f+h-.012,width+.004,.03,.05,lip)
      }
      // Soffit and white stringer. The space below is open to the platform.
      const line=(d:number)=>f+Math.max(0,((d-at(-.5))*dir)/tread*riser),near=at(1.6)
      b.quad('base',b.coord(near,wall+s*.02,f),b.coord(near,out,f),b.coord(top,out,line(top)-.34),b.coord(top,wall+s*.02,line(top)-.34),0xc9cac8)
      b.quad('base',b.coord(at(-.5),out+s*.004,f),b.coord(near,out+s*.004,f),b.coord(top,out+s*.004,line(top)-.36),b.coord(top,out+s*.004,line(top)+.06),white)
      pane(b,[at(-.3),out,f+riser],[top,out,rest0])
      for(const q of [out-s*.1,wall+s*.1])b.rod('steel',b.coord(at(-.9),q,f+.86),b.coord(top,q,rest0+.86),.022,steel)
      b.sweep('bumps',Math.min(at(-3.2),at(-1.2)),Math.max(at(-3.2),at(-1.2)),[[x-width/2,f+.017],[x+width/2,f+.017]],0xf4e2b4,.3,2)
      const post=at(-1.5)
      b.box('base',post,out,f+.95,.17,1.9,.17,0x33363a)
      b.face('ui-exit',post-.088,out,f+1.3,.165,.8,0)
      b.face('ui-exit',post+.088,out,f+1.3,.165,.8,PI)
      b.face('ui-exit',post,out+s*.088,f+1.3,.165,.8,s*HALF)
      b.face('ui-way',at(-5),wall+s*.02,f+1.45,.82,2.5,s*HALF)
    }
    // Benches with steel arms under the landing (7205, 7209).
    for(const o of [-1,1])uiBench(b,middle+o*1.05,out-s*.45,f)
    b.box('base',middle,(wall+out)/2,rest0-.17,inner,.34,rest,stone)
    b.sweep('bumps',middle-half+.05,middle+half-.05,[[out-s*.45,rest0+.012],[out-s*.05,rest0+.012]],0xf4e2b4,.3,2)
    const up=(j:number)=>out+s*(j+.5)*tread
    for(let j=0;j<cross;j++){
      const top=rest0+(j+1)*riser
      b.box('base',middle,up(j),top-.17,tread+.002,.34,rest-.1,stone)
      b.box('base',middle,up(j)-s*.13,top-.012,.05,.03,rest-.09,lip)
    }
    for(const o of [-1,1]){
      const d=middle+o*(half-.04)
      b.quad('base',b.coord(d+o*.01,out,rest0+.04),b.coord(d+o*.01,rim,floor+.04),b.coord(d+o*.01,rim,floor-.36),b.coord(d+o*.01,out,rest0-.36),white)
      pane(b,[d,out,rest0+riser],[d,rim,floor])
      b.rod('steel',b.coord(d-o*.1,out,rest0+.86),b.coord(d-o*.1,rim,floor+.86),.022,steel)
    }
    b.quad('base',b.coord(middle-half,out,rest0-.34),b.coord(middle+half,out,rest0-.34),b.coord(middle+half,rim,floor-.34),b.coord(middle-half,rim,floor-.34),0xc9cac8)
    // White band round the opening between the ceiling below and the hall.
    const band=(floor+y)/2,tall=floor-y+.02
    for(const [u,v] of [[w0,middle-half],[middle+half,w1]])b.box('base',(u+v)/2,rim+s*.05,band,.1,tall,v-u,white)
    b.box('base',middle,rim+s*.05,(y+floor-.36)/2,.1,floor-.36-y,rest,white)
    // The row of tubes beside the doors goes on under the edge of the hall.
    b.sweep('steel',w0,w1,[[rim+s*.16,y-.02],[rim+s*.16,y-.12],[rim+s*.6,y-.12],[rim+s*.6,y-.02]],0x9a9fa1)
    b.sweep('lamp',w0,w1,[[rim+s*.24,y-.125],[rim+s*.52,y-.125]],0xe4eeff)
    for(const d of [w0,w1])b.box('base',d,(wall+rim)/2,band,reach,tall,.1,white)
    pane(b,[w0,rim,floor],[middle-half,rim,floor]);pane(b,[middle+half,rim,floor],[w1,rim,floor])
    for(const d of [w0,w1])pane(b,[d,wall+s*.05,floor],[d,rim,floor])
  }
}
