import {doors} from './houses-plaza.ts'
import {glazed,joints,white,type Labels,type Site} from './house-parts.ts'

// Susaek on the Gyeongui Line, and the three stations beyond Munsan. Fronts
// follow the photographs in docs/seoul-station-survey.md. Heights are counted
// in storeys and read off doors, so they are estimates, as are the depths.

const blue=0x2357a5
type Point=[number,number,number]
const both=(s:Site,color:number,color2:number,lo:Point[],hi:Point[])=>{
  for(let i=1;i<lo.length;i++)s.quad(i%2?color:color2,lo[i-1],lo[i],hi[i],hi[i-1])
}

/** Susaek: a long panelled hall with a raised glass storey, cut open at the
 *  Munsan end by slanting glass over a wing-shaped porch (19028, 27024). */
export function susaek(s:Site,labels:Labels){
  const front=7,panel=0xd6cfc6,glass=0x5c9486,end=-58
  s.box('base',7,-.5,3.7,102,13,8.6,panel)
  joints(s,7,front-.98,102,.4,7.8,1.15)
  for(let u=-42;u<58;u+=2.4)s.box('base',u,front-.98,3.9,.035,.03,7.8,0xb2aba3)
  s.box('base',7,-.5,8.1,102.6,13.6,.28,0xe3ddd4)
  // Small square windows in white surrounds.
  for(let u=-34;u<56;u+=4.8)for(const y of [1.6,5.6]){
    if(y<2&&u<-22)continue
    s.box('base',u,front-.94,y,1.5,.12,1.5,0xe9ebea)
    s.box('paint',u,front-.88,y,1.05,.1,1.05,0x47585c)
  }
  // Dark passage under the first floor, and the open stair beside it.
  s.box('paint',-33,front-.92,1.5,7,.12,3.2,0x5d5a56)
  s.quad(0xa98f6d,[-36.4,front-.84,3],[-30.4,front-.84,3],[-30.4,front-.84,1.5],[-36.4,front-.84,-.1])
  // Glass storey set back under louvres.
  glazed(s,-3,front-3,66,8.2,11.2,2.2,glass)
  s.box('base',-3,-1,9.6,66,9.8,2.8,0xb9c2bf)
  for(let i=0;i<4;i++)s.box('base',-3,front-2.7,11.4+.22*i,66.4,.5,.12,0xc4c2bd)
  s.box('base',-3,-1,12.3,68,12.4,.24,0xaaa9a5)
  for(const u of [-26,-6]){
    s.rod([u,0,12.3],[u,0,17.2],.1,0xe4e6e5)
    for(const w of [-5,5])for(const v of [-4,4])s.rod([u,0,17.1],[u+w,v,12.4],.03,0xdadddc)
  }
  // Panelled nose with the slanting window, over the glass porch.
  const nose=(v:number)=>{
    s.quad(panel,[-44,v,4],[-52.5,v,4],[-46.5,v,8.6],[-44,v,8.6])
    s.quad(glass,[-52.5,v+.02,4],[end,v+.02,4],[end-2,v+.02,8.6],[-46.5,v+.02,8.6])
    for(let i=1;i<6;i++)s.rod([-52.5+(end+52.5)*i/6,v+.06,4],[-46.5+(end+44.5)*i/6,v+.06,8.6],.05,0xdfe8e5)
    for(const t of [.33,.67])s.rod([-52.5+6*t,v+.06,4+4.6*t],[end-2*t,v+.06,4+4.6*t],.05,0xdfe8e5)
  }
  nose(front-1);nose(-7)
  s.quad(glass,[end,-7,4],[end,front-1,4],[end-2,front-1,8.6],[end-2,-7,8.6])
  s.quad(0xd9d3ca,[-44,-7.4,8.7],[-44,front-.6,8.7],[end-2.6,front-.6,8.9],[end-2.6,-7.4,8.9])
  s.box('base',-51,-.5,3.85,15,13.4,.5,panel)
  glazed(s,-49,front-.9,10,.2,3.6,1.6,0x3f6f63)
  s.box('paint',end+4.1,-.5,1.8,.12,12,3.4,0x3f6f63)
  const fin=(v:number)=>s.quad(0xd9d3ca,[end+4,v,3.6],[end+4,v,4.1],[end-13,v,5.6],[end-13,v,5.3])
  fin(front+1.4);fin(-6)
  for(const [y,z,c] of [[4.1,5.6,0xe0dad1],[3.6,5.3,0xb7b0a8]] as const)
    s.quad(c,[end+4,-6,y],[end+4,front+1.4,y],[end-13,front+1.4,z],[end-13,-6,z])
  s.quad(0xd9d3ca,[end-13,-6,5.3],[end-13,front+1.4,5.3],[end-13,front+1.4,5.6],[end-13,-6,5.6])
  for(const v of [front-.6,-4])s.rod([end+3,v,-.4],[end-8,v,4.8],.17,0xd9dcda)
  doors(s,-49,front-.72,5,2.6,4)
  // Blue board on a grey stand at the corner of the roof.
  s.box('base',-42.4,front-1.5,10.6,10.6,.6,4.6,0x9ba19f)
  if(labels.exterior)s.sign(labels.exterior,-42.8,front-1.14,10.7,18,3.6)
}

/** Imjingang: a low glazed wing under a rounded eave, with a flared roof
 *  over the middle (20284, 25466, 46837; tracks 19092). */
export function imjingang(s:Site,labels:Labels){
  const half=26,front=6,silver=0xb9bdbf
  s.box('base',0,0,1.6,2*half,2*front-.4,4.6,0xc6c9c9)
  s.box('base',0,0,4,2*half+1.4,2*front+1.2,.3,0x9da2a4)
  for(const v of [front+.7,-front-.7])s.rod([-half-.7,v,4.05],[half+.7,v,4.05],.3,silver)
  for(const o of [-1,1]){
    glazed(s,o*14.6,front-.16,20,.4,3.4,1.5,o<0?0x46565b:0x8f9c9f)
    s.rod([o*(half+.7),front+.7,4.05],[o*(half+.7),-front-.7,4.05],.3,silver)
  }
  // White gate with the blue strip.
  s.box('base',0,front+.3,1.7,8.6,1.4,4.6,0xdfe1e0)
  doors(s,0,front+1.02,6.6,3,6)
  s.box('paint',0,front+1.06,3.55,8.4,.12,.72,blue)
  // Track side: panels, a barred window and the way out under a yellow strip.
  joints(s,0,-front+.18,2*half,.2,3.6,1.1)
  s.box('paint',7,-front+.16,1.45,8,.1,2.9,0x35444a)
  for(let i=0;i<=5;i++)s.box('steel',3+1.6*i,-front+.1,1.45,.09,.1,2.9,0xc7cbcb)
  s.box('paint',7,-front+.1,3.2,8,.12,.5,0xe0b321)
  s.box('paint',-2.4,-front+.16,1.8,4.6,.1,1.7,0x566469)
  for(let i=0;i<=12;i++)s.box('steel',-4.6+.37*i,-front+.08,1.8,.04,.06,1.8,0xe3e6e6)
  // Glazed lantern under a roof that widens upwards on every side.
  s.box('base',0,-.4,5.3,15,8.4,2.4,0x8e999d)
  for(const v of [3.86,-4.66])glazed(s,0,v,15,4.3,6.5,1.7,0x37606f)
  const inner:Point[]=[[-7.8,4,6.3],[7.8,4,6.3],[7.8,-4.8,6.3],[-7.8,-4.8,6.3],[-7.8,4,6.3]]
  const eave:Point[]=[[-12,9.4,9.2],[12,9.4,9.2],[11,-8.2,8.2],[-11,-8.2,8.2],[-12,9.4,9.2]]
  const lift=(p:Point,h:number):Point=>[p[0],p[1],p[2]+h]
  both(s,0x8d8983,0x837f7a,inner,eave)
  both(s,0xc3c6c6,0xb3b7b8,eave,eave.map(p=>lift(p,1)))
  s.quad(0xa4a9ab,...eave.slice(0,4).map(p=>lift(p,1)) as [Point,Point,Point,Point])
  for(let i=1;i<eave.length;i++)s.rod(lift(eave[i-1],1),lift(eave[i],1),.2,silver)
  if(labels.exterior){
    s.box('base',0,front-1.2,6.1,5.6,.3,2.5,0xb4babd)
    s.sign(labels.exterior,0,front-1,6.3,9.4,1.88)
    s.box('base',0,-front-.2,11,7,.3,2.9,0xb4babd)
    for(const u of [-2.6,2.6])s.rod([u,-front-.1,8.8],[u,-front-.1,10],.12,0x9da2a4)
    s.sign(labels.exterior,0,-front-.4,11.2,12,2.4,true)
  }
}

/** Dorasan: glass under one long arched roof that sweeps down to a low tail,
 *  with the name on louvres at the tall corner (23519, 25740, 26021). */
export function dorasan(s:Site,labels:Labels){
  const front=12,back=-14,n=20,low=-32,high=42,glass=0x6d9c9d,metal=0xa89f95
  const top=(u:number)=>7.4+7.6*Math.sin((u-low)/(high-low)*Math.PI*.56)
  const at=(i:number)=>low+(high-low)*i/n
  const over=front+6.5
  for(let i=0;i<n;i++){
    const u=at(i),w=at(i+1),y=top(u),z=top(w)
    s.quad(i%2?metal:0xa1988e,[u,over,y],[w,over,z],[w,back-3,z-1.6],[u,back-3,y-1.6])
    s.quad(0x5c605f,[u,over,y-1.5],[w,over,z-1.5],[w,back-3,z-2.6],[u,back-3,y-2.6])
    s.quad(i%2?0x94877b:0x8c8075,[u,over+.7,y-.1],[w,over+.7,z-.1],[w,over,z-1.6],[u,over,y-1.6])
    s.quad(0x8f8a84,[u,back-3,y-2.6],[w,back-3,z-2.6],[w,back-3,z-1.6],[u,back-3,y-1.6])
    s.rod([u,over+.7,y],[w,over+.7,z],.22,0xc0bcb6)
    for(const v of [front,back])s.quad(i%3?glass:0x5f8d90,[u,v,-.6],[w,v,-.6],[w,v,z-(v>0?1.8:2.5)],[u,v,y-(v>0?1.8:2.5)])
    for(const v of [front+.05,back-.05])s.rod([u,v,-.6],[u,v,y-(v>0?1.8:2.5)],.06,0xc9cfcd)
  }
  for(let y=2;y<11;y+=1.9){
    const from=y>5.4?low+(high-low)*Math.asin((y-5.6+.01)/7.6>1?1:Math.max(0,(y-5.6)/7.6))/(Math.PI*.56):low
    for(const v of [front+.06,back-.06])s.box('steel',(from+high)/2,v,y,high-from,.08,.07,0xc9cfcd)
  }
  // Tall gable, with the roof edge carried round it.
  s.quad(glass,[high,back,-.6],[high,front,-.6],[high,front,top(high)-1.8],[high,back,top(high)-2.5])
  s.quad(0x94877b,[high+.1,over+.7,top(high)-1.6],[high+.1,back-3,top(high)-2.7],[high+.1,back-3,top(high)-1.5],[high+.1,over+.7,top(high)])
  for(let v=back;v<=front;v+=3.2)s.rod([high+.06,v,-.6],[high+.06,v,top(high)-2.2],.06,0xc9cfcd)
  // Low tail with an upturned edge.
  const tail:[number,number][]=[[-32,6.6],[-38,5.5],[-44,5.2],[-49,5.7],[-52,6.6]]
  for(let i=1;i<tail.length;i++){
    const [u,y]=tail[i-1],[w,z]=tail[i]
    s.quad(metal,[u,over-1,y],[w,over-1,z],[w,back,z],[u,back,y])
    s.quad(0x5c605f,[u,over-1,y-.6],[w,over-1,z-.6],[w,back,z-.6],[u,back,y-.6])
    for(const v of [over-1,back])s.quad(0x94877b,[u,v,y],[w,v,z],[w,v,z-.6],[u,v,y-.6])
  }
  s.box('paint',-39,-1.5,2.2,14,23,5.6,0x6d9c9d)
  for(let u=-46;u<=-32;u+=2.8)for(const v of [front-1.94,back+.94])s.box('steel',u,v,2.2,.1,.1,5.6,0xc9cfcd)
  // Slanting props from the wall to the eave.
  for(let u=-22;u<high;u+=11.5)for(const k of [-1,1])
    s.rod([u,front+.2,Math.min(6,top(u)-3)],[u+4.4*k,over-.6,top(Math.min(high,Math.max(low,u+4.4*k)))-1.6],.17,0xd3d5d2)
  // Louvred corner that carries the name.
  s.box('paint',29,front+1.2,3.9,25,2.2,9,0x33474b)
  s.box('paint',high-.2,front-5,3.9,2.4,14,9,0x33474b)
  for(let y=.1;y<8.4;y+=.46){
    s.box('steel',29.2,front+2.6,y,26.6,.16,.2,0xb3aeaa)
    s.box('steel',high+1.3,front-4.6,y,.16,14.6,.2,0xb3aeaa)
  }
  for(const u of [16,22.4,28.8,35.2,42.4])s.box('steel',u,front+2.45,3.9,.2,.2,9,0x9d9996)
  if(labels.exterior)s.sign(labels.exterior,28,front+2.76,6.4,15,3)
  // Porch on pairs of slanting posts.
  const roof=(i:number)=>4.6+.9*Math.sin(Math.PI*i/8)
  for(let i=0;i<8;i++){
    const u=-30+5*i,w=u+5,y=roof(i),z=roof(i+1)
    s.quad(0xb4aca3,[u,front,y+.2],[w,front,z+.2],[w,front+10,z],[u,front+10,y])
    s.quad(0xd6d3cc,[u,front,y-.3],[w,front,z-.3],[w,front+10,z-.5],[u,front+10,y-.5])
    s.quad(0x94877b,[u,front+10,y],[w,front+10,z],[w,front+10,z-.6],[u,front+10,y-.6])
  }
  for(const u of [-24,-14,-4,6])for(const k of [-1,1])s.rod([u,front+7,-.4],[u+2.7*k,front+8.4,4.4],.16,0xe1e3e0)
  doors(s,-10,front+.12,22,3,12)
  // Row of lamp pillars with red and blue rings along the kerb.
  for(let u=-44;u<=28;u+=9){
    s.rod([u,front+19,-.6],[u,front+19,3.5],.38,0xa9a9a5)
    s.rod([u,front+19,2.6],[u,front+19,2.78],.4,0xb23a3a)
    s.rod([u,front+19,2.82],[u,front+19,3],.4,0x33539b)
    s.box('base',u,front+19,3.75,1.3,1.3,.14,0xd8cfc0)
  }
  // Stone block of the platform side.
  s.box('base',2,back-2.4,1.7,58,4.6,4.6,0xd8d4ca)
  joints(s,2,back-4.72,58,.2,3.8,.9)
  s.box('base',2,back-4.8,4.3,58.4,.3,1.3,0xb9c1c6)
  for(const u of [-20,-6,10,24])doors(s,u,back-4.8,4.4,2.6,2)
  s.box('paint',-6,back-5,3.1,5,.12,.5,0xe0b321)
}

/** Sangcheon: cream panels beside green glass, under a porch of glazed
 *  squares (31513, 37231). Only the entrance is pictured. */
export function sangcheon(s:Site,labels:Labels){
  const front=7.4,cream=0xdcd7c6,mint=0x8fbcb1
  s.box('base',0,0,3.4,34,2*front,8,cream)
  joints(s,0,front+.02,34,.4,7.2,1)
  s.box('base',0,0,7.5,34.6,2*front+.6,.3,0xb9bab2)
  glazed(s,-8.6,front+.06,8,.2,6.6,1.6,mint)
  glazed(s,10.4,front+.06,9,3.8,6.6,1.6,mint)
  doors(s,.6,front+.1,6.8,2.9,4)
  s.box('paint',.6,front+.34,3.5,7.6,.3,.8,blue)
  for(let i=0;i<=5;i++)s.rod([-7.4+3.2*i,front,5.3],[-7.4+3.2*i,front+6.4,5.9],.13,0xcfdcd3)
  for(let j=0;j<=4;j++)s.rod([-7.4,front+1.6*j,5.3+.15*j],[8.6,front+1.6*j,5.3+.15*j],.13,0xcfdcd3)
  s.quad(0xa9cdc6,[-7.4,front,5.46],[8.6,front,5.46],[8.6,front+6.4,6.06],[-7.4,front+6.4,6.06])
  for(const u of [-6.6,7.8])s.rod([u,front+5.6,-.4],[u,front+5.6,5.8],.2,white)
  if(labels.exterior)s.sign(labels.exterior,-1,front+.3,8.4,6.4,1.28)
}

/** Uncheon: one storey of ochre brick with an open passage, and a glazed
 *  entrance under a deep folded eave (31405, 34831, 36947). */
export function uncheon(s:Site,labels:Labels){
  const front=4.5,half=18,brick=0xc79d63,course=0xb58a52,grey=0x8d8c92,post=0x5d6066
  const wall=(from:number,to:number)=>{
    const u=(from+to)/2,along=to-from
    s.box('base',u,0,1.7,along,2*front,4.6,brick)
    for(let y=.5;y<4;y+=.5)s.box('base',u,0,y,along+.03,2*front+.03,.05,course)
    s.box('base',u,0,4.08,along+.2,2*front+.2,.16,0xd8d3c8)
  }
  wall(-half,-13);wall(-10,-6);wall(6.5,half)
  // Passage to the lavatories, open from front to back.
  s.box('base',-11.5,0,3.55,3,2*front,.9,brick)
  s.box('base',-11.5,0,4.08,3,2*front+.2,.16,0xd8d3c8)
  s.box('paint',-11.5,front+.1,2.85,1.9,.1,.34,0xe3e6e6)
  // Hall in dark frames, the glass set just behind the brick. The gates open
  // on the platform behind it and are drawn with the platform.
  s.box('base',.25,1.3,1.7,12.5,2*front-4.4,4.6,0x7f8a8c)
  glazed(s,.25,front-.8,12.5,.1,2.7,2.5,0x5f7f7b)
  for(let i=0;i<=5;i++)s.box('steel',-6+2.5*i,front-.72,1.6,.16,.16,3.2,post)
  doors(s,.25,front-.66,4.8,2.5,2)
  s.box('paint',.25,front-.5,3.05,9.6,.24,.66,blue)
  // The eave: a slanting fascia over a soffit that rises outwards.
  const lip=front+2.4
  for(let i=0;i<10;i++){
    const u=-6.4+1.33*i,w=u+1.33
    s.quad(i%2?grey:0x86858b,[u,lip,3.7],[w,lip,3.7],[w,lip-.7,5.2],[u,lip-.7,5.2])
    s.quad(0x9b9aa0,[u,front-1,3.45],[w,front-1,3.45],[w,lip,3.7],[u,lip,3.7])
  }
  s.quad(0xa5a4a8,[-6.4,lip-.7,5.2],[6.9,lip-.7,5.2],[6.9,-front,4.6],[-6.4,-front,4.6])
  for(const u of [-6.4,6.9])s.quad(grey,[u,-front,3.45],[u,lip,3.7],[u,lip-.7,5.2],[u,-front,4.6])
  // Bent rails before the doors.
  for(const u of [-4.6,-2.9,3.4,5.1]){
    for(const o of [-.6,.6])s.rod([u+o,front+1.1,-.4],[u+o,front+1.1,.7],.05,0xc9cdce)
    s.rod([u-.6,front+1.1,.7],[u+.6,front+1.1,.7],.05,0xc9cdce)
  }
  s.box('paint',14.6,front+.03,3.1,1,.06,.4,0xcfd2d0)
  if(labels.exterior)s.sign(labels.exterior,-.6,front-.36,3.05,2.9,.58)
}
