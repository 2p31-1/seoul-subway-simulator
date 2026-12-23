import type {Platform} from '../../course.ts'
import {HALF,type Batch} from '../geometry.ts'
import {vendors} from './canopies.ts'

// Rooms on the outer side of the two Gyeongui–Jungang platforms at Oksu,
// photographs 39939, 640, 47537, 47555 and 26566. The order is from the
// photographs, the distances from the middle of the station are estimates.
const room=46,drinks=51.2,shop=-43

/** True where a bench or board of the regular bays has to give way. */
export const oksuTaken=(o:number)=>o>room-4.4&&o<drinks+3.2||Math.abs(o-shop)<8.4

/** s points from the track to the outer wall. */
export function oksuRooms(b:Batch,st:Platform,wall:number,s:number,f:number){
  const dir=b.course.dir
  glassRoom(b,st.d+dir*room,wall-s*1.75,f)
  vendors(b,st.d+dir*drinks,wall-s*.72,f,-s,2,[0x5d646d,0xe2dcb4])
  // Orange stripes frame the end of the grey machine.
  b.box('paint',st.d+dir*drinks-1.2,wall-s*.72,f+.93,.36,1.8,.02,0xe58a25)
  store(b,st.d+dir*shop,wall-s*1.32,s,f)
}

// Clear panes on a kerb rail under a deep band of grey slats.
function glassRoom(b:Batch,d:number,x:number,f:number){
  const w=2.7,l=5.6,h=2.36
  for(const k of [-1,1]){
    b.box('glass',d,x+k*w/2,f+h/2,.03,h,l,0xb4c6cb)
    b.box('glass',d+k*l/2,x-w/4,f+h/2,w/2,h,.03,0xb4c6cb)
    for(let i=0;i<=5;i++)b.box('steel',d+(i/5-.5)*l,x+k*w/2,f+h/2,.05,h,.05,0xb7bcbd)
    for(let i=0;i<=2;i++)b.box('steel',d+k*l/2,x+(i/2-.5)*w,f+h/2,.05,h,.05,0xb7bcbd)
    b.pipe('steel',d-l/2-.12,d+l/2+.12,x+k*(w/2+.12),f+.17,.035,0xc3c7c7)
  }
  b.box('base',d,x,f+h+.31,w+.1,.62,l+.1,0x6d7274)
  for(let j=0;j<5;j++)b.box('steel',d,x,f+h+.06+j*.13,w+.22,.07,l+.22,0xa3a8aa)
  b.box('lamp',d,x,f+h-.03,.2,.03,l-1,0xdce8f9)
  for(const k of [-1,1])b.box('paint',d+k*1.1,x+.75,f+.44,.42,.07,1.7,0xa8703f)
  b.face('shadow',d,x,f+.03,3.4,6.6,0,0xffffff,-HALF)
}

// The shop front faces the train across the whole length.
function store(b:Batch,d:number,x:number,s:number,f:number){
  const w=2.3,l=12.6,h=2.5,front=x-s*w/2
  b.box('base',d,x+s*.04,f+(h+.62)/2,w-.1,h+.62,l-.06,0xd8d7d2)
  b.box('light',d,front-s*.01,f+1.62,.02,1.56,l-3.3,0xb9a98f)
  const bays=8,step=(l-2.4)/bays
  for(let i=0;i<=bays;i++)b.box('paint',d-l/2+2.3+i*step,front-s*.05,f+h/2,.12,h,.1,0xe07a28)
  for(const y of [.06,.84,h-.05])b.box('paint',d+1.15,front-s*.045,f+y,.1,.1,l-2.4,0xe07a28)
  for(let i=0;i<bays;i++){
    const u=d-l/2+2.3+(i+.5)*step
    b.box('glass',u,front-s*.03,f+1.67,.02,1.56,step-.1,0xa9bcb9)
    // Plain colour panels stand in for the food pictures under the glass.
    b.box('paint',u,front-s*.03,f+.45,.02,.68,step-.12,[0xb5502c,0xd48a3c,0x8f3a28,0xcf6a30][i%4])
    for(let j=0;j<3;j++)b.box('base',u,front-s*.018,f+1.12+.34*j,.012,.17,step-.34,[0x8c4a35,0x56774b,0xb39a4a][(i+j)%3])
  }
  b.box('paint',d-l/2+1.12,front-s*.04,f+h/2,.08,h,2.1,0xe4732a)
  b.box('paint',d-l/2+1.12,front-s*.085,f+.45,.012,.8,1.95,0x8dae52)
  b.box('paint',d-l/4,front-s*.09,f+h+.31,.2,.6,l/2,0xc63427)
  b.box('light',d+l/4,front-s*.09,f+h+.31,.2,.6,l/2,0xc4c6cf)
  b.box('paint',d-l/4,front-s*.2,f+h+.2,.02,.07,l/2,0xf0d9a4)
  b.face('shadow',d,x,f+.03,3,13.6,0,0xffffff,-HALF)
}
