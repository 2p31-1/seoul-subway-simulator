import {LatheGeometry,Vector2,type Vector3} from 'three'
import {Batch,HALF,PI} from '../geometry.ts'
import {gateBoard,pave,pylon} from './forecourt.ts'
import type {signs} from '../signs.ts'

// Street halls of Icheon, Bubal, Sejongdaewangneung and Yeoju. Outlines of the
// plots come from the map. Arrangement and colours follow the photographs
// listed in docs/seoul-gyeonggang-platforms.md, sizes are estimated from doors.
type Labels=ReturnType<typeof signs>
/** Middle of the hall along the track, street face, outward side and level. */
export type Plot={d:number,front:number,s:number,ground:number,length:number}
/** Draws the solid part under the deck. */
export type Body=(key:string,d:number,x:number,y:number,w:number,h:number,l:number,color:number)=>void
type Site=ReturnType<typeof site>

const mullion=0xc9d0d3,dark=0x232c31,blue=0x2f5f86

/** u runs to the right of someone facing the hall, v out towards the street. */
function site(b:Batch,plot:Plot){
  const {s,ground}=plot,d=(u:number)=>plot.d+s*u,x=(v:number)=>plot.front+s*v
  const p=(u:number,v:number,h:number)=>b.coord(d(u),x(v),ground+h)
  /** Box between two corners. */
  const block=(key:string,u:number,w:number,v:number,o:number,low:number,high:number,color:number)=>
    b.box(key,d((u+w)/2),x((v+o)/2),ground+(low+high)/2,Math.abs(o-v),high-low,Math.abs(w-u),color)
  const rod=(key:string,a:[number,number,number],z:[number,number,number],r:number,color:number)=>b.rod(key,p(...a),p(...z),r,color)
  /** Glazing on a front face with its frame. */
  const glazing=(u:number,w:number,v:number,low:number,high:number,pitch:number,rise:number,color=blue)=>{
    block('steel',u,w,v-.1,v+.02,low,high,color)
    const n=Math.max(1,Math.round((w-u)/pitch)),m=Math.max(1,Math.round((high-low)/rise))
    for(let i=0;i<=n;i++)b.box('paint',d(u+(w-u)*i/n),x(v+.05),ground+(low+high)/2,.12,high-low,.07,mullion)
    for(let i=0;i<=m;i++)b.box('paint',d((u+w)/2),x(v+.05),ground+low+(high-low)*i/m,.12,.07,w-u,mullion)
  }
  /** Joints of cladding panels on a front face. */
  const joints=(u:number,w:number,v:number,low:number,high:number,pitch:number,rise:number,color:number)=>{
    for(let q=u+pitch;q<w-.1;q+=pitch)b.box('base',d(q),x(v+.006),ground+(low+high)/2,.012,high-low,.03,color)
    for(let h=low+rise;h<high-.1;h+=rise)b.box('base',d((u+w)/2),x(v+.006),ground+h,.012,.03,w-u,color)
  }
  return {b,plot,s,ground,d,x,p,block,rod,glazing,joints}
}

/** Letters on a white louvred frame above the roof. It faces the street, or
 * along the building when end is 1 (right) or -1 (left). */
function roofSign({b,s,d,x,rod,ground}:Site,key:string|undefined,u:number,v:number,h:number,w:number,end=0){
  const tall=w*.36,white=0xdfe2e1,half=w/2
  const at=(q:number,out:number,y:number):[number,number,number]=>end?[u+end*out,v-end*q,h+y]:[u+q,v+out,h+y]
  for(let i=0;i<8;i++)rod('paint',at(-half,0,.7+tall*i/7),at(half,0,.7+tall*i/7),.05,white)
  for(const q of [-half,0,half]){
    rod('paint',at(q,-.06,0),at(q,-.06,.7+tall),.06,white)
    rod('paint',at(q,-1.9,0),at(q,-.06,.5+tall*.8),.045,white)
  }
  if(!key)return
  const face=at(0,.12,.7+tall/2)
  b.face(key,d(face[0]),x(face[1]),ground+face[2],w,w*.2,end?(s*end>0?PI:0):s*HALF)
}

/** Closed shell through rings of the same number of points. */
function shell(b:Batch,rings:Vector3[][],shade:(ring:number,i:number)=>number,key='paint'){
  for(let j=1;j<rings.length;j++)for(let i=0;i<rings[j].length;i++){
    const k=(i+1)%rings[j].length
    b.quad(key,rings[j-1][i],rings[j-1][k],rings[j][k],rings[j][i],shade(j-1,i),1.6)
  }
}

/** Bus shelter or covered walk: a flat roof on two rows of posts. */
function shelter({d,x,ground,b,block}:Site,u:number,w:number,v:number,o:number,h:number,post:number,roof:number,key='paint'){
  block(key,u-.5,w+.5,v-.4,o+.4,h,h+.14,roof)
  for(const e of [v,o])block('paint',u-.5,w+.5,e-.06,e+.06,h-.16,h,post)
  const n=Math.max(1,Math.round((w-u)/5))
  for(let i=0;i<=n;i++)for(const e of [v,o])b.pole('paint',d(u+(w-u)*i/n),x(e),ground+h/2,.11,h,post)
}

/** Icheon: a gilded hall with rounded shoulders, a low glazed link and a pale
 * shell shaped like a jar with slanted slits (18851, 19314, 19784 and 27287). */
export const jar=new LatheGeometry([[9.7,0],[11.4,4.5],[11.5,5],[11.1,7.3],[9.9,10.3],[7.8,12.9],[5,14.6],[2.2,15.3],[0,15.4]]
  .map(([x,y])=>new Vector2(x,y)),36)
function icheon(e:Site,labels:Labels){
  const {b,d,x,p,block,glazing,rod,ground}=e,gold=0xb5a274,seam=0x8d7f5a
  // Rounded in plan as well as at the eaves.
  const [u0,u1,v0,v1]=[-45.5,-17,-16.5,1.5],ring=(h:number,inset:number)=>{
    const r=6.5,pts:Vector3[]=[]
    for(const [cu,cv,a] of [[u1-r,v1-r,0],[u0+r,v1-r,1],[u0+r,v0+r,2],[u1-r,v0+r,3]] as const)for(let i=0;i<=5;i++){
      const t=(a+i/5)*HALF,q=Math.max(.3,r-inset*.35)
      const su=a===0||a===3?1:-1,sv=a<2?1:-1
      pts.push(p(cu+Math.cos(t)*q-su*inset*.65,cv+Math.sin(t)*q-sv*inset*.65,h))
    }
    return pts
  }
  const tones=[0xae9b6d,0xb5a274,0xbaa87c]
  const rings=[ring(0,0),ring(4,0),ring(5.4,.2),ring(6.5,.8),ring(7.3,1.9),ring(7.9,3.6),ring(8.2,6)]
  shell(b,rings,(j,i)=>tones[(i*2+j)%3])
  b.quad('paint',p(u0+4,v1-4,8.2),p(u1-4,v1-4,8.2),p(u1-4,v0+4,8.2),p(u0+4,v0+4,8.2),gold)
  for(let u=u0+7;u<u1-6.4;u+=1.6)block('base',u-.02,u+.02,v1,v1+.02,0,4,seam)
  block('base',u0+6.5,u1-6.5,v1,v1+.03,3.96,4.04,seam)
  for(const u of [-37,-29])block('steel',u-.9,u+.9,v1,v1+.05,2,2.9,0x4b5a60)
  roofSign(e,labels.exterior,-28,-4,7.8,10.5)
  roofSign(e,labels.exterior,-41,-8,7.6,10.5,-1)
  // Link with a strip of windows over a brick sill.
  block('base',-19,9,-15,-1.6,0,4.5,0x8c8478)
  glazing(-17,6,-1.58,1.1,3.5,1.7,1.2,0x4b7470)
  block('paint',-19,9,-15.4,-.9,3.75,4.5,0xb98a4d)
  // Splayed golden cheeks beside the doors.
  block('base',5.2,14,-4,.2,0,4.4,dark)
  glazing(6.4,12.6,.24,0,3.5,1.55,2.6,0x55847a)
  for(const [u,o] of [[5.2,-1.1],[13.6,1.1]] as const){
    b.quad('paint',p(u,-.1,0),p(u+o,1.7,0),p(u+o*.5,1.7,4.7),p(u,-.1,4.7),0xd2a336)
    b.quad('paint',p(u+o,1.7,0),p(u+o*1.9,-.1,0),p(u+o*1.6,-.1,4.7),p(u+o*.5,1.7,4.7),0xd9ab3e)
  }
  block('paint',4.6,14.4,-.4,1.7,4.4,5,0xd2a336)
  gateBoard(b,labels.entrance,d(9.5),x(.5),ground+3.85,6.4,e.s)
  shelter(e,5.5,13.5,2,8.5,3.9,0x59606a,0x3d434b)
  shelter(e,-26,3,12.5,15.5,3.5,0x4a4f55,0x3f454c)
  // Jar, then the plain blue-grey service wing beyond it.
  b.place(jar,'base',d(21.5),x(-5.5),ground,1,1,1,0xd3cba4)
  const profile=(h:number)=>h<4.5?9.7+1.7*h/4.5:h<7.3?11.4-(h-5)*.13:h<10.3?11.1-(h-7.3)*.4:9.9-(h-10.3)*.81
  for(const [turn,h] of [[-1.15,7.6],[-.85,9.7],[-.62,7],[-.36,9.4],[-.2,9.6],[.05,6.9],[.3,9.8],[.55,7.4],[.8,9.5],[1.1,7.2],[1.35,9.2],[-1.45,9]] as const){
    const at=(y:number,q:number):[number,number,number]=>[21.5+Math.sin(turn+q)*(profile(y)+.03),-5.5+Math.cos(turn+q)*(profile(y)+.03),y]
    rod('base',at(h-1.4,-.03),at(h+1.4,.03),.17,0x37444a)
  }
  // Tall panes round the foot, leaning with the wall.
  const foot=(t:number,h:number)=>p(21.5+Math.sin(t)*(profile(h)+.08),-5.5+Math.cos(t)*(profile(h)+.08),h)
  for(let i=-3;i<=3;i++)b.quad('steel',foot(i*.21-.075,.2),foot(i*.21+.075,.2),foot(i*.21+.075,3.5),foot(i*.21-.075,3.5),0x4f7f79)
  block('base',30,45.5,-17,-2.5,0,5.4,0x66748a)
  e.joints(33,45.5,-2.5,0,5.4,2.4,1.35,0x4e5b70)
}

/** Bubal: blue glazing below a long orange eave, a panelled block with the name
 * on the right and orange frames before a terrace on the left (19315, 19789,
 * 23693, 23696 and 27266). */
function bubal(e:Site,labels:Labels){
  const {b,d,x,block,glazing,joints,ground}=e,orange=0xdb6a2a,stone=0xcbbb9f,line=0xa5967d
  block('base',14,46,-17,0,0,10.4,stone)
  joints(14,46,0,0,10.4,2.6,1.3,line)
  block('base',30,45,-.02,.03,0,2.9,dark)
  for(let u=30;u<=45;u+=3.75)block('base',u-.35,u+.35,0,.4,0,2.9,stone)
  if(labels.exterior)b.face(labels.exterior,d(29),x(.1),ground+7.9,15.5,3.1,e.s*HALF)
  block('base',-16,14,-17,-.15,0,8.3,0x2b3f4e)
  glazing(-16,14,0,.3,8.3,2,1.35)
  block('base',-34,-16,-17,-5,0,8.3,stone)
  joints(-34,-16,-5,0,8.3,2.6,1.3,line)
  for(const h of [3.4,6.2]){
    block('base',-33,-16,-5,-3.4,h,h+.25,0xd8d3c8)
    for(let u=-32.4;u<-16;u+=1.1)block('base',u-.16,u+.16,-3.7,-3.45,h+.25,h+1.3,0xe2ded4)
  }
  block('paint',-38,15,-17,2.4,8.3,9.7,orange)
  joints(-38,15,2.4,8.3,9.7,3,2,0xb55420)
  for(const u of [-37,-27])block('paint',u-1,u+1,-4.5,2.2,0,8.3,orange)
  block('base',-46,-38,-17,-1,0,4.9,0x7d7f7e)
  block('paint',-46.3,-38,-17,-.5,4.9,5.7,orange)
  // Porch over the doors.
  block('base',-2.4,8.4,-.1,.1,0,3.7,dark)
  glazing(-2.4,8.4,.12,0,3.6,1.55,2.6,0x496b70)
  block('paint',-4,10,-.1,4.6,3.7,4.8,orange)
  for(const u of [-2.6,8.6])b.pole('base',d(u),x(3.6),ground+1.85,.42,3.7,0xdfe1df)
  gateBoard(b,labels.entrance,d(3),x(4.7),ground+4.25,7.4,e.s)
  shelter(e,-10,2,6.5,12,4.2,0xb9b6ab,0xaaa89f)
  shelter(e,-40,-14,12.5,15.5,3.4,0x4a4f55,0x54585c)
  // Steel cube standing on a corner on a white mound.
  b.pole('base',d(19),x(11),ground+.35,3.2,.5,0xd8d8d3);b.pole('base',d(19),x(11),ground+.75,2,.5,0xe2e2dd)
  b.box('steel',d(19),x(11),ground+3.2,2.6,2.6,2.6,0xb6babc,.4,.62,.7)
}

/** Sejongdaewangneung: a dark roof tilted over brown cladding, carried by V
 * posts on the left, a red portal, and a lower striped wing (19316, 19317,
 * 19793, 19794 and 34520). */
function sejong(e:Site,labels:Labels){
  const {b,d,x,p,block,glazing,joints,rod,ground}=e,clay=0xa8522f,line=0x7d3a20,red=0xb93a25,roof=0x494e56
  block('base',-22,8,-16,0,0,6,clay)
  joints(-22,-8.4,0,0,6,2.4,.75,line)
  block('base',-20,7.6,-15,-1.4,6,7.4,0x6b3b2a)
  // Glazed tiles with relief letters: only their colours are repeated.
  const tile=[0xc97a2f,0xa9472a,0xd9953c,0xb8562f]
  for(let i=0;i<11;i++)for(let j=0;j<5;j++){
    const u=-8.4+i*.74,h=2.6+j*.68
    b.quad('base',p(u,.03,h),p(u+.71,.03,h),p(u+.71,.03,h+.65),p(u,.03,h+.65),tile[(i*7+j*5+i*j)%4])
  }
  glazing(-8.4,-.3,.03,0,2.55,1.6,2.55,0x39536b)
  glazing(-.2,8,.03,0,7.2,1.64,1.4)
  const top=(u:number)=>7.35+(9-u)*.032,L=-37,R=9.6,F=5.4,B=-17
  for(const [o,c] of [[0,0x857f78],[.62,roof]] as const)b.quad('base',p(L,B,top(L)+o),p(R,B,top(R)+o),p(R,F,top(R)+o),p(L,F,top(L)+o),c,1.6)
  for(const [u,v,w,q] of [[L,F,R,F],[R,F,R,B],[R,B,L,B],[L,B,L,F]] as const)
    b.quad('paint',p(u,v,top(u)),p(w,q,top(w)),p(w,q,top(w)+.62),p(u,v,top(u)+.62),roof)
  for(const v of [2.6,-8])for(const o of [-1,1])rod('paint',[-33,v,0],[-33+o*1.9,v+o*.5,top(-33)],.24,0xd9dbd9)
  for(const u of [-22.5,-12])rod('paint',[u,2.8,0],[u,2.8,top(u)],.2,0xd9dbd9)
  roofSign(e,labels.exterior,-9,-2,8,10.5)
  roofSign(e,labels.exterior,-16,-8,8.2,10.5,-1)
  // Portal.
  block('paint',2.2,11.4,-1,1.3,0,4.3,red)
  block('base',3.3,10.3,1.2,1.33,0,3,dark)
  glazing(3.3,10.3,1.35,0,3,1.4,2.4,0x4a6670)
  gateBoard(b,labels.entrance,d(6.8),x(1.4),ground+3.65,7,e.s)
  block('base',11.4,29,-16,0,0,5.5,clay)
  joints(11.4,18.5,0,0,5.5,2.4,.75,line)
  for(let i=0;i<5;i++){
    const u=18.6+i*2.05
    block('steel',u,u+1,-.05,.04,.5,5,blue)
    block('paint',u+1,u+2.05,-.05,.05,.1,5.4,i%2?red:0x8a3221)
  }
  block('base',11.2,29.2,-16.2,.2,5.5,5.8,roof)
  shelter(e,3.5,10.5,2.6,15,4.5,0xe4e6e4,0x9fc0c0,'glass')
  shelter(e,14,34,13,15.6,3.3,0x4a4f55,0x54585c)
}

/** Yeoju: a tapering drum banded in glass and white metal, with a brown wing
 * on each side and a pale upper storey on the right (18850, 19797, 19800,
 * 19802 and 20550). */
function yeoju(e:Site,labels:Labels){
  const {b,d,x,p,block,glazing,joints,ground}=e,brown=0x6e473c,line=0x4f3129,pale=0xc3c8cb,grey=0x6f747a,red=0xa6342c
  const wing=(u:number,w:number,h:number)=>{
    block('base',u,w,-17,0,0,h,brown)
    joints(u,w,0,0,h,2.6,.65,line)
    block('base',u-.1,w+.1,-17.1,.1,h,h+.22,0x5a3a31)
  }
  wing(-9,44,4.8);wing(-44,-27,5.2)
  for(let u=1;u<43;u+=6.2)glazing(u,u+1.6,.03,1.7,3.2,.8,1.5,0x40525c)
  for(const u of [-41,-37.5])glazing(u,u+1.5,.03,1.7,3.1,.75,1.4,0x40525c)
  // Upper storeys are set back behind a railing.
  block('base',-14,43,-17,-4.2,4.8,8.5,pale)
  joints(-14,43,-4.2,4.8,8.5,2.8,1.25,0x9fa6aa)
  block('base',-14.2,43.2,-17.2,-3.9,8.5,9.4,grey)
  for(let u=-10;u<42;u+=5.2)glazing(u,u+1.3,-4.17,6,7.4,.65,1.4,0x40525c)
  block('paint',-9,44,-.4,-.34,5.95,6.01,0xb9bdbf)
  for(let u=-9;u<=44;u+=2.65)block('paint',u-.03,u+.03,-.4,-.34,5,6,0xb9bdbf)
  block('base',-40,-27,-15,-1.6,5.2,7.8,0x9b9a99)
  joints(-40,-27,-1.6,5.2,7.8,1.9,1.3,0x7e7d7c)
  block('base',-34,-30,-1.6,-1.55,5.8,7.4,dark)
  // Drum.
  const cu=-19,cv=-3.6,n=28
  const bands:[number,number][]=[[0,0xb9c2c8],[.7,0x2f6276],[2.6,0xc5ccd0],[5,0x2f6276],[7.3,0xc5ccd0],[9.4,0x23485a],[10.5,0x8b9297],[11,0x8b9297]]
  const radius=(h:number)=>9.6-h*.19
  const rings=bands.map(([h])=>Array.from({length:n},(_,i)=>p(cu+Math.sin(i/n*2*PI)*radius(h),cv+Math.cos(i/n*2*PI)*radius(h),h)))
  shell(b,rings,j=>bands[j][1],'steel')
  for(let i=0;i<n;i++){
    b.quad('base',rings[7][i],rings[7][(i+1)%n],p(cu,cv,11.1),p(cu,cv,11.1),0x8d9396)
    b.rod('paint',rings[0][i],rings[7][i],.05,mullion)
  }
  // Red porch between the drum and the right wing, and the way in on the left.
  block('base',-10.5,-3.4,-.1,.2,0,3.2,dark)
  glazing(-10.5,-3.4,.22,0,3.2,1.4,2.4,0x4a6670)
  block('paint',-11,-2.6,-.1,3.6,3.3,3.9,red)
  gateBoard(b,labels.entrance,d(-6.8),x(3.7),ground+3.6,6.4,e.s)
  block('base',-34.6,-29,-.1,.1,0,3,dark)
  glazing(-34.6,-29,.12,0,3,1.4,2.4,0x4a6670)
  gateBoard(b,labels.entrance,d(-31.8),x(.2),ground+3.6,6,e.s)
  block('paint',-28.6,-28,.1,.7,0,5.2,red)
  roofSign(e,labels.exterior,35,-6,9.2,9.5)
  roofSign(e,labels.exterior,42,-11,9.2,9.5,1)
  shelter(e,-10,8,9,13,3.8,0xc4c8c9,0x8d9396)
  shelter(e,-34,-12,13,15.6,3.3,0x4a4f55,0x54585c)
}

/** Samdong below its vault: name on a white band, ochre panels with stray
 * orange ones, a green lift tower and square piers (19307, 19308, 19762 and
 * 25456). The tower follows map outline 627904279. */
export function samdongHall(b:Batch,st:{d:number},m:number,r:number,labels:Labels,body:Body){
  const dir=b.course.dir,silver=0xb9bec0,ochre=0xd2a65f,green=0x4d8279,pier=0xb4b7b5
  body('cement',st.d,m,-4.1,2*r,6.56,80,0xabaaa2)
  for(const s of [-1,1]){
    const e=site(b,{d:st.d,front:m+dir*s*r,s:s*dir,ground:-6.31,length:80}),{block,glazing,joints,rod,d,x}=e
    block('base',-40,40,0,.25,5.75,7.45,0xdfe1de)
    joints(-40,40,.25,5.75,7.45,3.2,.85,0xb0b4b3)
    block('base',-40,40,0,.2,2.95,5.75,ochre)
    joints(-40,40,.2,2.95,5.75,3.2,.47,0xb98d4a)
    for(let i=0;i<15;i++){
      const u=-37+(i*23%74),h=3.42+(i*3%5)*.47
      if(Math.abs(u+3*s)>4)block('base',u,u+1.55,.2,.215,h,h+.45,0xdf8238)
    }
    for(const h of [2.95,7.45,11.15])block('base',-40.2,40.2,0,.42,h-.08,h+.08,0xd5d8d5)
    for(let i=-10;i<10;i+=4)for(const k of [-1,1])rod('paint',[i*4+8,.3,7.6],[i*4+8+k*4,.3,11.1],.24,green)
    // Tower of green glass, standing clear of the wall.
    const t=-3*s
    block('steel',t-1.85,t+1.85,.1,2.25,0,11.9,0x3f8478)
    for(const k of [-1,1])block('paint',t+k*1.85-.07,t+k*1.85+.07,.1,2.3,0,12,0x2f6a60)
    for(let h=1.2;h<11.9;h+=1.2)block('paint',t-1.88,t+1.88,2.2,2.31,h,h+.07,0x2f6a60)
    b.face(labels.exterior,d(20),x(.32),.3,9.2,1.84,s*dir*HALF)
    // Doors between green panels, below a canopy of glass on white posts.
    block('base',-24,-8,-.1,.22,0,2.95,silver)
    glazing(-22,-10,.26,0,2.9,1.5,1.45,0x3f6f66)
    for(const u of [-22,-16,-10])block('base',u-.7,u+.7,.1,.4,0,2.95,0x5fa08b)
    gateBoard(b,labels.entrance,d(-16),x(.46),-6.31+2.55,6,s*dir)
    shelter(e,-21,-11,2.6,8.6,3.4,0xe6e8e6,0x9ac1b7,'glass')
    for(const [u,w] of [[-40,-24],[8,40]]){
      block('base',u,w,-.1,.05,0,2.95,0x454b4c)
      for(let q=u+1;q<w;q+=5)block('base',q-.5,q+.5,0,.5,0,2.95,pier)
    }
    if(s>0)pylon(b,labels.pylon,d(47),x(11))
    block('base',-8,8,-.1,.2,0,2.95,silver)
    joints(-8,8,.2,0,2.95,2,.74,0x959b9e)
  }
}

/** Gyeonggi Gwangju: a deep white eave on four thick columns that branch out,
 * over a stone wall with arched windows and an open gallery (19309, 19310,
 * 19694, 25277, 31525 and 37293). */
export function gwangjuHall(b:Batch,st:{d:number},mid:number,r:number,labels:Labels,body:Body){
  const s=b.course.dir,e=site(b,{d:st.d,front:mid+s*r,s,ground:-6.31,length:72}),{block,glazing,joints,rod,p,d,x,ground}=e
  const stone=0xcac6ba,white=0xe4e5e1,teal=0x3f7f7b
  body('cement',st.d,mid,-4.17,2*r,6.4,71.83,0xb8b2a1)
  block('base',-36,36,-.1,.2,0,6.3,stone)
  joints(-36,36,.2,0,6.3,2.4,.9,0xa9a598)
  // Louvres, then the glazed parapet of the gallery.
  for(let i=0;i<4;i++)block('paint',-36,36,.18,.34,6+i*.24,6.12+i*.24,0x9aa0a0)
  block('steel',-36,36,.1,.2,7,8.1,teal)
  for(let i=0;i<=24;i++)block('paint',-36+i*3-.04,-36+i*3+.04,.16,.28,7,8.2,0xb9c0bf)
  // Half-round windows.
  for(const u of [-31,9,27]){
    const n=8,R=u<0?3.6:5.2,at=(i:number,k=1):[number,number,number]=>[u-Math.cos(i/n*PI)*R*k,.24,Math.sin(i/n*PI)*R*.86*k]
    for(let i=0;i<n;i++){
      b.quad('steel',p(u,.24,0),p(...at(i)),p(...at(i+1)),p(u,.24,0),0x3d6664)
      rod('paint',at(i),at(i+1),.09,white)
    }
    for(let i=1;i<n;i+=1)rod('paint',[u-Math.cos(i/n*PI)*R,.27,0],at(i),.045,0xc9d0ce)
    for(const h of [1.4,2.8])rod('paint',[u-R*.93,.27,h],[u+R*.93,.27,h],.045,0xc9d0ce)
  }
  // Rounded porch with a leaning strip of glass above it.
  block('base',-24,-7,.1,.24,0,4.6,0x283234)
  glazing(-23,-8,.3,0,3.1,1.5,2.5,0x466b69)
  for(let i=0;i<10;i++){
    const u=-24+i*1.7,w=u+1.7,bow=(q:number)=>1+2.6*(1-((q+15.5)/8.5)**2)
    b.quad('base',p(u,0,3.2),p(w,0,3.2),p(w,bow(w),3.2),p(u,bow(u),3.2),0xcfd1cd)
    b.quad('base',p(u,bow(u),3.2),p(w,bow(w),3.2),p(w,bow(w),4),p(u,bow(u),4),white)
    b.quad('base',p(u,bow(u),4),p(w,bow(w),4),p(w,.2,4.1),p(u,.2,4.1),0xd5d7d3)
    b.quad('steel',p(u,.9,4.1),p(w,.9,4.1),p(w,.3,5.3),p(u,.3,5.3),0x7fa39e)
    rod('paint',[u,.95,4.1],[u,.35,5.3],.05,white)
  }
  gateBoard(b,labels.entrance,d(-15.5),x(.5),ground+2.75,6.4,s)
  for(const u of [-27,-9,9,27]){
    b.pole('base',d(u),x(4.4),ground+3.35,.74,6.7,white)
    for(const h of [1.4,2.8,4.2,5.6])b.pole('base',d(u),x(4.4),ground+h,.75,.04,0xb5b7b3)
    for(const k of [-1,1])for(const o of [7.4,3])rod('paint',[u+k*.3,4.4,6.6],[u+k*o,4.4+(o>5?-1.6:3.1),12],.17,white)
    for(const k of [-1,1])rod('paint',[u+k*.3,4.4,6.6],[u+k*4.6,1,11.9],.14,white)
  }
  block('base',-34.5,34.5,-.4,8.3,11.95,12.45,0xc3c7c6)
  block('base',-34.6,34.6,8.2,8.5,11.9,12.75,white)
  // White slats with blue letters hang from the eave on the right.
  for(let i=0;i<9;i++)block('paint',5,18,8.55,8.62,8.6+i*.36,8.78+i*.36,0xe8eae8)
  for(const u of [5,11.5,18])block('paint',u-.06,u+.06,8.45,8.56,8.5,12,0xc9cdcb)
  if(labels.exterior)b.face(labels.exterior,d(11.5),x(8.66),ground+10.1,12.6,2.52,s*HALF)
  shelter(e,-14,24,9.4,11.8,3.3,0xb9bec0,0xa9b0b0)
  pylon(b,labels.pylon,d(46),x(13))
}

const halls:Record<string,(e:Site,labels:Labels)=>void>={K417:icheon,K418:bubal,K419:sejong,K420:yeoju}
export const streetHalls=new Set(Object.keys(halls))
export function streetHall(b:Batch,code:string,plot:Plot,labels:Labels){
  const e=site(b,plot),half=plot.length/2
  halls[code](e,labels)
  pave(b,plot.d-half,plot.d+half,plot.front+plot.s*.3,plot.front+plot.s*16,code==='K419'?'slab':'brick')
  pylon(b,labels.pylon,e.d(code==='K418'?-44:44),e.x(20))
}
