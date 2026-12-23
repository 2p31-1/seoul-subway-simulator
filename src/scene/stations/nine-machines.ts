import {HALF,tint,type Batch,type Shade} from '../geometry.ts'
import {purifier} from './goldline.ts'

// Machines against the platform walls of Line 9. No maker's mark is copied.
// The order comes from the photograph; the place along the platform is
// estimated. s points from the wall to the walking area.
type Kind='snack'|'drinks'|'coffee'|'water'|'air'|'bin'
export const nineMachines:Readonly<Record<string,Kind[]>>={
  '909':['bin','snack','drinks','water'], // 39314
  '911':['water','snack','bin'],          // 39300
  '914':['drinks','snack'],               // 39281
  '916':['drinks','water','bin'],         // 38524
  '917':['bin','snack','coffee','water'], // 39272
  '918':['snack','water','air'],          // 39262
  '919':['bin','drinks','water'],         // 39254
  '920':['drinks','air']                  // 26547 and the hall
}
const wide:Record<Kind,number>={snack:1.16,drinks:1.1,coffee:.72,water:.78,air:.66,bin:.52}
const bottles=[0x5fae9c,0xd98a3c,0xe9e2cf,0x6f9fc4,0xb8453c,0x8fb75a]

export function machines(b:Batch,code:string,d:number,wall:number,s:number,f:number,dir=1){
  const row=nineMachines[code]
  if(!row)return
  let u=-row.reduce((t,k)=>t+wide[k]+.06,0)/2
  row.forEach((kind,n)=>{
    const w=wide[kind],q=d+dir*(u+w/2),deep=.78,x=wall+s*(deep/2+.04),front=wall+s*(deep+.04)
    u+=w+.06
    /** Panel on the front, l across and h high. */
    const on=(key:string,o:number,y:number,l:number,h:number,color:number,out=.006)=>b.box(key,q+o,front+s*out,f+y,.012,h,l,color)
    if(kind==='air')return purifier(b,q,wall+s*.02,s,f)
    if(kind==='bin'){
      const c=wall+s*.3
      b.box('glass',q,c,f+.4,.42,.66,.44,0xb9c4c8)
      for(const y of [.05,.76])b.box('steel',q,c,f+y,.46,.05,.48,0x8f9497)
      for(const i of [-1,1])for(const j of [-1,1])b.box('steel',q+i*.22,c+j*.21,f+.4,.025,.76,.025,0x8f9497)
      return
    }
    if(kind==='water'){
      b.box('paint',q,x-s*.06,f+.88,deep-.12,1.76,w,0xa3a7a9)
      on('light',0,1.42,w-.1,.52,0x2f7fbd,-.114)
      on('light',0,1.36,w-.1,.14,0x8fc3e4,-.11)
      on('light',0,.62,.26,.74,0x9fd0ea,-.114);on('light',0,1.03,.12,.12,0x3f8fc8,-.114)
      return
    }
    const dark=kind!=='drinks'
    b.box('paint',q,x,f+.95,deep,1.86,w,dark?0x26282b:0xb4b7b9)
    b.box('rubber',q,x,f+.03,deep-.06,.06,w-.06,0x17181a)
    if(kind==='coffee'){
      on('light',0,1.5,w-.12,.6,0x5b5148);on('light',.0,1.1,w-.16,.1,0xe6e4dd);on('rubber',0,.8,w-.2,.3,0x101113)
      return
    }
    // A lit window with four or five shelves of bottles, and the keypad beside it.
    const glass=dark?w-.3:w-.12,o=dark?-.09*dir:0,low=dark?.42:1.02,high=1.76,shelves=dark?5:3,step=(high-low)/shelves
    on('strip',o,(low+high)/2,glass,high-low,0xdde7e4)
    for(let i=0;i<shelves;i++){
      const y=low+step*i
      on('steel',o,y+.02,glass,.025,0x9aa0a2,.012)
      for(let k=0,m=Math.floor(glass/.13);k<m;k++)on('light',o+(k-(m-1)/2)*.13,y+.04+step*.33,.07,step*.62,bottles[(i*2+(k>>1)+n)%6],.012)
    }
    if(dark){on('rubber',(w/2-.09)*dir,1.2,.13,.9,0x111214);on('light',(w/2-.09)*dir,1.32,.08,.12,0x7fb4d8,.012);on('rubber',o,.24,glass,.16,0x111214)}
    else{b.box('paint',q,front+s*.004,f+1.84,.02,.09,w,0xb73a34);on('light',-.2*dir,.78,.4,.26,0x2b6ea8);on('rubber',.24*dir,.8,.26,.16,0x1b1d1f);on('rubber',0,.34,.7,.18,0x1b1d1f)}
  })
}

/** Safety zone by the station office: a dark window in the wall, a red
 * emergency telephone sign and a post with a red lamp. Photos 36509 and 36497. */
export function safetyZone(b:Batch,d:number,wall:number,s:number,f:number,post:boolean){
  for(const o of post?[-.2]:[-1.6,1.3]){
    b.box('steel',d+o,wall+s*.02,f+1.62,.05,1.26,1.72,0x8d9294)
    b.box('glass',d+o,wall+s*.05,f+1.62,.012,1.18,1.64,0x39444a)
    b.box('light',d+o+.3,wall+s*.044,f+1.9,.008,.05,.8,tint(0xdfe9ec,1.2))
  }
  const q=d+(post?1.5:-.15)
  b.box('paint',q,wall+s*.03,f+1.22,.05,.3,.2,0x2c2f32)
  // Handset between its two cups, and three short strokes below it.
  for(const o of [-.07,.07])b.box('strip',q-.035*s,wall+s*.03,f+1.98+o*1.5,.03,.07,.09,0xe23b32)
  b.box('strip',q+.035*s,wall+s*.03,f+1.98,.03,.26,.05,0xe23b32)
  for(const o of [-.09,0,.09])b.box('strip',q+o,wall+s*.03,f+1.74,.03,.08,.06,0xe23b32)
  if(!post)return
  const x=wall+s*.62,p=d-1.55
  b.pole('base',p,x,f+.04,.15,.08,0x55585a)
  b.box('paint',p,x,f+.84,.15,1.6,.15,0x4a4d50);b.box('strip',p,x,f+1.79,.16,.3,.16,0xf05a3c)
}

/** Seokchon: a long core with rounded ends stands in the row of columns and
 * holds the lift. Photos 44580, 6736 and 6738. The length, the order of the
 * boards and which end of the platform it stands on are estimates. */
export function liftBlock(b:Batch,d:number,x:number,f:number,h:number,r:number,post:Shade,base:Shade,name:(right:boolean)=>string){
  const half=2.1,dark=0x3d4046
  b.box('paint',d,x,f+.006,2*r+.88,.012,2*half,0x5c5d5b)
  const layer=(key:string,y:number,tall:number,out:number,c:Shade)=>{
    b.box(key,d,x,f+y,2*(r+out),tall,2*half,c)
    for(const e of [-half,half])b.pole(key,d+e,x,f+y,r+out,tall,c)
  }
  for(const e of [-half,half])b.pole('paint',d+e,x,f+.006,r+.44,.012,0x5c5d5b)
  layer('paint',h/2,h,0,post)
  for(const y of [.14,.91,1.68,2.45,3.22])if(y<h-.05)layer('steel',y,.014,.005,0x757677)
  layer('base',.065,.13,.012,base)
  for(const k of [-1,1]){
    const side=(u:number,y:number,w:number,tall:number,c:Shade,key='paint',out=.012)=>b.box(key,d+u,x+k*(r+out/2),f+y,out,tall,w,c)
    // Dark bands of the transfer signs run from floor to ceiling.
    side(-1.75,h/2,.62,h,dark)
    // The door of the lift in its steel frame, with the call button.
    side(.95,1.12,1.36,2.24,0xb9bcbe,'steel',.02);side(.95,1.05,1.06,2.1,0x6f7478,'steel',.03)
    side(.95,1.05,.012,2.1,0x33363a,'steel',.034);side(1.78,1.1,.12,.3,0x2f3236,'paint',.024)
    side(-.55,1.5,1.24,.64,0x6e7174,'steel',.02)
    b.face(name(k>0),d-.55,x+k*(r+.026),f+1.5,1.2,.6,k*HALF)
    b.box('red',d+.02,x+k*(r+.02),f+2.3,.04,.26,.26,0xc4262b)
  }
}
