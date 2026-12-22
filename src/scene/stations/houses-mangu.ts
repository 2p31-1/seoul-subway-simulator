import {doors} from './houses-plaza.ts'
import {glazed,joints,type Labels,type Site} from './house-parts.ts'

/** Mangu: a long white panelled block with a glass stair tower at its right.
 * Length and depth follow OSM; storeys and openings are read off photographs
 * in docs/seoul-station-survey.md. */
export function mangu(s:Site,labels:Labels){
  const front=11.4,wall=0xe2e5e4,glass=0x5a7f86,louvre=0xb4babc,blue=0x2357a5
  // The block, its left corner rounded off in five flat strips.
  s.box('base',-7,0,6.1,82,2*front,13.4,wall)
  const r=6,n=5
  for(let i=0;i<n;i++){
    const at=(k:number):[number,number]=>[-48-r*Math.sin(k*Math.PI/2/n),front-r+r*Math.cos(k*Math.PI/2/n)]
    const [a,b]=at(i+1),[c,d]=at(i)
    s.quad(i%2?0xd9dddc:wall,[a,b,-.8],[c,d,-.8],[c,d,12.8],[a,b,12.8])
  }
  s.box('base',-51,-r/2,6.1,6,2*front-r,13.4,wall)
  joints(s,-7,front+.02,82,4.8,12.6,.95)
  for(let u=-46;u<34;u+=4)s.box('paint',u,front+.02,8.7,.04,.04,8,0xb9bfbf)
  s.box('base',-10,0,12.95,89,2*front+.5,.35,0xc3c8c8)
  // Ribbon windows of the offices on the left half, one above the other.
  for(const y of [6.6,10.2]){
    glazed(s,-29,front+.05,26,y-.75,y+.75,2.2,glass)
    s.box('base',-29,front+.35,y-.95,26.8,.7,.16,0xcfd4d3)
  }
  // Louvred bays and small square windows towards the tower.
  for(const [u,w,y,h] of [[6,8,8.6,5],[21,8,9.8,2.4],[21,8,6.4,2.4]] as const){
    s.box('base',u,front+.04,y,w,.1,h,louvre)
    for(let k=y-h/2+.2;k<y+h/2;k+=.4)s.box('steel',u,front+.12,k,w,.08,.07,0x8d9598)
  }
  for(let i=0;i<4;i++)s.box('paint',-10+i*2.6,front+.05,10.3,1.1,.1,1.1,glass)
  // Shops under a thin canopy along the whole front.
  s.box('rubber',-7,front+.04,1.6,80,.1,3.6,0x3a4648)
  for(let i=0;i<=16;i++)s.box('base',-47+5*i,front+.1,1.6,.7,.24,3.6,0xc9cdcc)
  s.box('base',-7,front+1.7,3.9,83,3.5,.34,0x6d8490)
  s.box('paint',-7,front+3.47,3.9,83,.06,.42,0x3c6272)
  // Glass tower under a flat lid that oversails it.
  s.box('base',42.5,-1,7.6,16.4,2*front,16.4,wall)
  glazed(s,42.5,front+.05,14.6,4.6,14.6,1.8,0x4f8791)
  s.box('base',42.5,.8,16.1,19,2*front+3.4,.55,0xcdd2d2)
  for(const u of [35,50])s.box('base',u,front+1,8,.5,.5,16,0xd4d8d8)
  doors(s,42.5,front+.1,8,3,4)
  s.box('base',42.5,front+2.6,4.1,17.4,5.2,.8,0x31586b)
  s.box('paint',42.5,front+5.24,4.1,17.4,.1,.9,blue)
  if(labels.exit)s.sign(labels.exit,42.5,front+5.31,4.1,3.6,.84)
  // Blue name board on the roof, over the middle.
  for(const u of [-7,3])s.box('steel',u,front-2.2,13.6,.2,.2,1.4,0x7f878a)
  s.box('paint',-2,front-2,15.2,11,.7,2.7,0x2f6cb8)
  if(labels.exterior)s.sign(labels.exterior,-2,front-1.62,15.2,10.4,2.08)
}
