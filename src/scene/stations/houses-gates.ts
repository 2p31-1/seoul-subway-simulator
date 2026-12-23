import {glazed,joints,type Labels,type Site} from './house-parts.ts'

// Street stairs in front of the halls of Deokso and Gangmae, from the
// photographs in docs/seoul-station-survey.md. The halls behind them come from
// over-halls.ts. Sizes are read off steps and doors, and the side of the
// tracks is an estimate.
const blue=0x2f68b4,silver=0xc9cccc

/** Steps and a pair of escalators climbing away from the street. */
function flight(s:Site,u:number,front:number,back:number,top:number,along:number,lifts:number[]){
  const n=16,run=(front-back)/n
  for(let i=0;i<n;i++)s.box('base',u,front-run*(i+.5),top*(i+1)/n/2-.3,along,run,top*(i+1)/n+.6,i%2?0x9c9b97:0xa9a8a3)
  for(const x of lifts){
    s.quad(0x4b5052,[x-.5,front+.6,.1],[x+.5,front+.6,.1],[x+.5,back,top+.1],[x-.5,back,top+.1])
    for(const o of [-.62,.62]){
      s.quad(0x33383a,[x+o,front+1,0],[x+o,front+1,1],[x+o,back,top+1],[x+o,back,top])
      s.rod([x+o,front+1,1],[x+o,back,top+1],.06,0x1f2223)
    }
  }
}

/** Deokso: two silver roofs and a dark green louvre over the stair, beside a
 *  round tower of green glass (19112, 31433). */
export function deokso(s:Site,labels:Labels){
  const front=6,glass=0x2c6a66,rail=0x57918b,cu=16,r=11.5
  // Tower: seven facets towards the street, closed at the back.
  const n=14,p=(k:number,q=r):[number,number]=>[cu-q*Math.cos(Math.PI*k/n),-4+q*Math.sin(Math.PI*k/n)]
  for(let k=0;k<n;k++){
    const [a,b]=p(k),[c,d]=p(k+1)
    s.quad(k%2?glass:0x33736e,[a,b,-.6],[c,d,-.6],[c,d,12.6],[a,b,12.6])
    s.quad(0xaeb3b2,[a,b,12.6],[c,d,12.6],[cu,-4,12.9],[cu,-4,12.9])
    s.rod([a,b,-.6],[a,b,12.6],.06,rail)
    for(let y=1.6;y<13;y+=1.83)s.rod([...p(k,r+.03),y],[...p(k+1,r+.03),y],.05,rail)
    s.rod([a,b,12.7],[c,d,12.7],.22,silver)
  }
  // Stair house between grey piers.
  flight(s,.7,front-1,-7,5,4.6,[-3.6,-2.1])
  s.quad(0x787b7a,[-5,-7,0],[4,-7,0],[4,-7,8.4],[-5,-7,8.4])
  for(const u of [-5,4])s.box('base',u,-1,2.4,.5,13,5.8,0xa7a8a4)
  for(const [y,v,w] of [[4.9,front+1.2,11.4],[8.7,front+.2,10.6]] as const){
    s.box('base',-.5,(v-7)/2,y,w,v+7,.5,silver)
    for(const o of [-.12,.12])s.box('steel',-.5,v+.03,y+o,w,.06,.05,0x8e9292)
    s.box('base',-.5,(v-7)/2,y-.28,w-.5,v+6.6,.08,0x7c807f)
  }
  s.box('base',-1.5,-1.5,9.2,7,9,.4,0xb7bab9)
  for(let y=5.5;y<8.3;y+=.23)s.box('steel',-.5,front-1.2,y,8.4,.1,.16,y%.46<.23?0x2f6d70:0x377a7c)
  for(const u of [-5,4])s.box('base',u,front-1.2,6.8,.45,.45,3.4,silver)
  for(const u of [-5,4.2])s.rod([u,front-1,8.4],[u+.5,front+1,5.2],.1,0xdfe2e2)
  s.box('paint',-.5,front+1.3,3.95,8.8,.16,.85,blue)
  for(const u of [-4,-.5,3])s.rod([u,front+1.2,4.3],[u,front+1.2,4.75],.05,0xdfe2e2)
  if(labels.exterior)s.sign(labels.exterior,-1.4,front+1.4,3.95,3.7,.74)
}

// Same plan with left and right exchanged.
const mirrored=(s:Site):Site=>({
  at:(u,v,y)=>s.at(-u,v,y),
  box:(key,u,...rest)=>s.box(key,-u,...rest),
  quad:(color,...points)=>s.quad(color,...points.map(([u,v,y]):[number,number,number]=>[-u,v,y]) as typeof points),
  rod:([u,v,y],[w,x,z],r,color)=>s.rod([-u,v,y],[-w,x,z],r,color),
  sign:(key,u,...rest)=>s.sign(key,-u,...rest)
})

/** Gangmae: a folded white canopy on slanting posts over a broad stair, with
 *  the gabled white hall next to it (19027). */
export function gangmae(site:Site,labels:Labels){
  const s=mirrored(site)
  const front=5,white=0xdfe1e0,glass=0x7fa79c
  flight(s,0,front-1.4,-8,5.2,4.8,[-3.4,3.4])
  s.quad(0x84898a,[-5.4,-8,0],[5.4,-8,0],[5.4,-8,8],[-5.4,-8,8])
  // Canopy: high at the street end, and higher over the right-hand corner.
  const lo:[number,number,number][]=[[-7,front+3.4,5],[7,front+3.4,6.7],[6.6,-8,7.4],[-6.2,-8,6.2]]
  const hi:[number,number,number][]=[[-7.3,front+3.8,6],[7.4,front+3.8,8.2],[6.8,-8,8.6],[-6.4,-8,7]]
  s.quad(0xb9bcbc,...lo as [number,number,number][])
  s.quad(0xeceeed,...hi as [number,number,number][])
  for(let i=0;i<4;i++){const j=(i+1)%4;s.quad(i===0?white:0xcfd2d2,lo[i],lo[j],hi[j],hi[i])}
  for(const o of [-1,1]){
    s.box('base',o*5.7,-1.4,.6,.6,11.6,2.4,white)
    s.quad(glass,[o*5.7,front-.8,1.8],[o*5.7,-7.4,1.8],[o*5.7,-7.4,6.6],[o*5.7,front-.8,o<0?5.3:6.9])
    for(let i=0;i<5;i++)s.rod([o*5.76,front-1-2.9*i,1.8],[o*5.76,front-1-2.9*i,o<0?5.6:7],.06,0xd3d8d6)
    for(const v of [front-.6,front-4.4])s.rod([o*5.7,v,1.8],[o*(5.7+.7),v+1.1,o<0?5.4:7],.17,0xeceeed)
  }
  s.box('paint',0,front-3.2,5.1,8.6,.2,.75,blue)
  // Gabled wing with a glazed slope along the inner stair.
  const v=front-2
  s.box('base',14.5,-3,2.7,16,2*v,6.6,white)
  joints(s,14.5,v-2.98,16,.3,5.8,1.2)
  s.quad(white,[6.5,v-3,6],[22.5,v-3,6],[22.5,v-3,7],[10.5,v-3,10])
  s.quad(glass,[8.3,v-2.95,6.2],[14,v-2.95,3.2],[14,v-2.95,8.6],[10.5,v-2.95,9.4])
  for(let i=1;i<5;i++)s.rod([8.3+1.14*i,v-2.9,6.2-.6*i],[8.3+1.14*i,v-2.9,8.9-.05*i],.05,0xd3d8d6)
  s.quad(0xc9cccb,[10.5,v-3,10],[22.5,v-3,7],[22.5,-9,7],[10.5,-9,10])
  s.quad(0xbfc3c2,[6.5,v-3,6],[10.5,v-3,10],[10.5,-9,10],[6.5,-9,6])
  glazed(s,18,v-2.94,5,.2,2.8,1.2,0x46565b)
  if(labels.exterior)s.sign(labels.exterior,-.6,front-3.06,5.1,3.3,.66)
}
