import type {Course} from '../../course.ts'
import type {Batch} from '../geometry.ts'
import {gapAt} from '../way.ts'
import {barriers} from '../verge.ts'

// 경강선 고가의 흰 난간과 초월~곤지암 사장교. 운전실 영상 y1SC3C0GhiI
// 840–861초와 1137–1204초, 수인선 고가의 회색 난간은 9Ea7jFvnkZQ 69–81초의 어림이며 도면 치수가 아니다.
const kerb=.3,rails=[.52,.77,1.02,1.32]

/** Low kerb with a white four-bar railing, instead of the tall city parapet. */
export function viaductRail(b:Batch,a:number,z:number,side:number,x0:(d:number)=>number){
  // Leave out the stretches where a noise wall or solid parapet stands.
  let from=a
  for(const run of barriers(b.course,a,z).filter(r=>!r.side||r.side===side).sort((p,q)=>p.a-q.a)){
    if(run.a-from>.05)railing(b,from,run.a,side,x0)
    from=Math.max(from,run.z)
  }
  if(z-from>.05)railing(b,from,z,side,x0)
}
function railing(b:Batch,a:number,z:number,side:number,x0:(d:number)=>number){
  const st=b.course.nearest((a+z)/2)
  const tone=b.course.line.code==='Kh'&&/^K41[2-5]$/.test(st.stop.code)?0xe6e9e8:0xb7bbba
  const q=side*2.48
  b.sweep('cement',a,z,[[q,-.4,.7],[q,kerb],[q+side*.3,kerb],[q+side*.3,-.4]],0xc9c5ba,2,2.5,x0)
  const x=q+side*.15
  for(const y of rails)b.sweep('paint',a,z,[[x-side*.03,y-.025],[x-side*.03,y+.025],[x+side*.03,y+.025]],tone,2,2.5,x0)
  for(let d=Math.ceil(a/2)*2;d<z;d+=2)b.box('paint',d,x0(d)+x+side*.05,(kerb+1.36)/2,.1,1.36-kerb,.09,tone)
}

// 초월역에서 곤지암 쪽으로 잰 두 탑의 자리. 영상 속 탑 간격과 화각으로 어림했다.
const towers=[1830,1915]
const crown=13.2,wall=2.2

export const towerSites=(c:Course)=>{
  if(c.line.code!=='Kh')return []
  const st=c.stations.find(s=>s.stop.code==='K414')
  return st?towers.map(t=>st.d+c.dir*t):[]
}

/** Two pairs of short towers that widen at the top, with fans of white stays
 * down to the solid parapets. */
export function stayTowers(b:Batch,a:number,z:number){
  const c=b.course
  for(const d of towerSites(c)){
    if(d<a||d>=z)continue
    for(const side of [-1,1]){
      const at=(s:number)=>(side<0?0:gapAt(c,s))+side*3.55
      const x=at(d),concrete=0xe0ddd3
      b.box('cement',d,x,(wall-1.6)/2,1.15,wall+1.6,3.2,concrete)
      b.box('cement',d,x,(wall+8.4)/2,.95,8.4-wall,2.1,concrete)
      b.box('cement',d,x,(8.4+crown)/2,1.35,crown-8.4,1.7,concrete)
      for(const way of [-1,1])for(let i=0;i<5;i++){
        const foot=d+way*(15+i*5.5)
        b.rod('paint',b.coord(d,x,8.7+i*.85),b.coord(foot,at(foot)-side*.12,wall-.1),.075,0xf0f1ee)
        b.box('cement',foot,at(foot)-side*.2,wall-.35,.5,.9,1.1,concrete)
      }
    }
  }
}
