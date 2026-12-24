import type {Platform} from '../../course.ts'
import {PI,type Batch} from '../geometry.ts'
import {stationHall} from '../concourse.ts'
import {stairwell,underpassDrop} from '../platform-access.ts'
import type {signs} from '../signs.ts'

const count=38,landing=18,wide=1.24
const green=0x2f7d66,rail=0xd3d6d5

// Commons Gyeyang platform view and Naver blog qkrtmdwns0x: green panels on
// the escalator and on the guard, two stainless rails above them. The
// dimensions, and which way the steps run, are estimates.
export function gyeyangAccess(b:Batch,st:Platform,labels:ReturnType<typeof signs>,x:number,s:number,f:number){
  const d=st.d,{inner,outer}=stairwell(b.course,st),low=f-underpassDrop
  const u=(q:number)=>x+s*q,middle=(outer-inner)/2,width=inner+outer
  // Stone flight on the track side with a landing half way down.
  const flight=u(-inner+.06+wide/2),riser=underpassDrop/count
  for(let i=0;i<count;i++){
    const flat=i===landing?1.14:0,at=d-7+(i+.5)*.32+(i>landing?1.14:0)+flat/2,top=f-(i+1)*riser
    b.box('granite',at,flight,top-.115,wide,.23,.322+flat,0xb7b7b2)
    b.box('steel',at-.137-flat/2,flight,top+.002,wide-.02,.008,.04,0xd6d4d0)
  }
  b.box('rubber',d,u(middle),low-.24,width,.039,14.02,0x202423)
  b.box('rubber',d+6.65,u(middle),low-.066,width,.132,.7,0x313339)
  for(const q of [-inner,outer])b.box('cement',d,u(q),f-3,.052,6,14,0xa9adab)
  // Both flights end at a door of the ticket hall.
  const door=stationHall(st)?.doors?2.4:-.3
  b.box('cement',d+7.02,u(middle),low+(door+5.7)/2,width,5.7-door,.05,0xa9adab)
  if(door>0)b.box('granite',d+7.08,u(middle),low-.066,width,.132,.24,0xb7b7b2)

  // Standing escalator on the wall side, level at the head and at the foot.
  const near=-inner+wide+.16,far=outer-.06,mid=u((near+far)/2),w=far-near
  const head=-5.9,foot=4.6,run=foot-head,len=Math.hypot(run,underpassDrop),lean=-Math.atan2(underpassDrop,run)
  const t=d+(head+foot)/2,h=f-underpassDrop/2
  b.box('rubber',t,mid,h-.05,w-.3,.1,len,0x2b2d30,0,lean)
  for(let i=0;i<26;i++){
    const k=(i+.5)/26
    b.box('steel',d+head+run*k,mid,f-underpassDrop*k+.02,w-.34,.012,.05,0x6c6f72)
  }
  b.box('steel',d-6.45,mid,f-.01,w,.024,1.1,0x9a9c9b)
  b.box('steel',d+5.8,mid,low+.01,w,.024,2.4,0x9a9c9b)
  for(const q of [near+.07,far-.07]){
    b.box('steel',t,u(q),h+.06,.14,.26,len,0xaeb0b0,0,lean)
    b.box('paint',t,u(q),h+.56,.03,.74,len,green,0,lean)
    b.box('rubber',t,u(q),h+.98,.08,.07,len,0x1d2022,0,lean)
    for(const [a,z,y] of [[-7.3,head,f],[foot,foot+1.3,low]]){
      b.box('paint',d+(a+z)/2,u(q),y+.5,.03,.96,z-a,green)
      b.box('rubber',d+(a+z)/2,u(q),y+1.01,.08,.07,z-a+.12,0x1d2022)
    }
  }
  // Panelling below the escalator closes the side seen from the stairs.
  const p=(v:number,y:number)=>b.coord(d+v,u(near-.02),y)
  b.quad('base',p(head,f-1.7),p(foot,low-.2),p(foot,low+.1),p(head,f+.04),0xc9cbc8)
  for(const q of [-inner+.1,near-.07])for(const y of [.62,.9])
    b.rod('chrome',b.coord(d-6.9,u(q),f+y),b.coord(d+6.4,u(q),low+y),.022,rail)

  // Guard round the opening: green panels on a kerb, open at the head.
  for(const q of [-inner-.05,outer+.05]){
    b.box('granite',d,u(q),f+.06,.16,.12,14.1,0xa9a9a5)
    b.box('paint',d,u(q),f+.5,.03,.66,14,green)
    for(const y of [.94,1.1])b.pipe('chrome',d-7,d+7,u(q),f+y,.03,rail)
    for(let i=0;i<=7;i++)b.box('steel',d-7+2*i,u(q),f+.58,.05,1.04,.05,0xb7babb)
  }
  b.box('paint',d+7,u(middle),f+.5,width+.1,.66,.03,green)
  for(const y of [.94,1.1])b.box('chrome',d+7,u(middle),f+y,width+.12,.05,.05,rail)
  b.box('bumps',d-7.62,u(middle),f+.013,width,.025,.4)

  const q=u(middle-.3)
  b.box('rubber',d-7.6,q,f+2.62,2.4,.52,.16,0x24262a)
  for(const k of [-1,1])b.face(labels.exit,d-7.6+k*.09,q,f+2.62,2.28,.48,k>0?PI:0)
  for(const j of [-.8,.8])b.box('rubber',d-7.6,q+j,f+3.5,.04,1.3,.04,0x24262a)
}
