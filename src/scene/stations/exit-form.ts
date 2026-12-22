import * as T from 'three'
import {canvasMap} from '../materials.ts'
import type {Batch} from '../geometry.ts'
import form from '../../seoul/exit-form.json' with {type:'json'}

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
type Exit={node:string,station:string,exit:string,en:string,width:number,length:number,apron:number[]}
const sets={teal:new Set(form.teal),black:new Set(form.black),slope:new Set(form.slope),stone:new Set(form.stone),iron:new Set(form.iron)}
export type ExitForm=Readonly<{pole?:'teal'|'black',slope:boolean,stone:boolean,iron:boolean}>
export function exitForm(e:{station:string,exit:string}):ExitForm{
  const id=e.station+'/'+e.exit
  return {pole:sets.teal.has(id)?'teal':sets.black.has(id)?'black':undefined,slope:sets.slope.has(id),stone:sets.stone.has(id),iron:sets.iron.has(id)}
}
type Point=(u:number,h:number,v:number)=>T.Vector3
type Box=(mat:string,u:number,h:number,v:number,a:number,bh:number,d:number,color:number)=>void
export type Site={point:Point,box:Box,ground:(u:number,v:number)=>number,frame:number,tint:number}

/** Canopy that follows the stairs down from the mouth. */
export function slopedRoof(b:Batch,e:Exit,s:Site){
  const {point,box}=s,w=e.width,l=e.length,edge=w/2-.13,front=-l/2,n=5
  const h=(t:number)=>2.9-1.42*Math.max(0,(t-.12)/.88)**1.35
  const at=(u:number,i:number,k=0)=>point(u,h(i/n)+k,front+l*i/n)
  for(let i=0;i<n;i++){
    b.quad('glass',at(-w/2,i,.05),at(-w/2,i+1,.05),at(w/2,i+1,.05),at(w/2,i,.05),s.tint)
    for(const side of [-1,1]){
      const u=side*edge
      b.rod('steel',at(u,i),at(u,i+1),.075,s.tint,.16)
      b.quad('glass',point(u,1.07,front+l*i/n),point(u,1.07,front+l*(i+1)/n),at(u,i+1),at(u,i),0x87bfc7)
    }
  }
  for(let i=0;i<=n;i++){
    const v=Math.min(l/2-.07,Math.max(front+.07,front+l*i/n)),top=h(i/n)
    for(const side of [-1,1])box('steel',side*edge,(1.03+top)/2,v,.11,top-1.03,.11,s.tint)
    box('steel',0,top-.02,v,w,.1,.1,s.tint)
  }
}

/** Engraved granite posts on both sides of an uncovered stair. */
export function stonePosts(b:Batch,e:Exit,s:Site){
  const key='Seoul exit stone'
  if(!b.kit.has(key)){
    const map=b.kit.keep(canvasMap(64,192,(c,w,h)=>{
      c.fillStyle='#b3b0a9';c.fillRect(0,0,w,h)
      c.fillStyle='#34332f';c.textAlign='center';c.textBaseline='middle';c.font='700 27px Seoul,"Malgun Gothic",sans-serif'
      Array.from('지하철입구').forEach((t,i)=>c.fillText(t,w/2,34+i*31,w))
    }))
    b.kit.set(key,new T.MeshStandardMaterial({map,roughness:.9}))
  }
  for(const side of [-1,1]){
    const u=side*(e.width/2-.17),v=-e.length/2+.2
    s.box('base',u,.72,v,.4,1.44,.46,0xb3b0a9)
    s.box('base',u,1.47,v,.31,.07,.36,0xa9a69f)
    s.box(key,u,.83,v-.235,.33,1.0,.012,0xffffff)
  }
}

/** Black cast railing over the low side walls and across the far end. */
export function ironRail(b:Batch,e:Exit,s:Site){
  const {point}=s,edge=e.width/2-.13,z=e.length/2-.11,a=-e.length/2+.42,black=0x25282a
  const run=(p:(t:number)=>[number,number],length:number)=>{
    const at=(t:number,h:number)=>{const [u,v]=p(t);return point(u,h,v)},n=Math.max(2,Math.round(length/.62))
    for(const [h,r] of [[1.12,.05],[1.53,.075]])b.rod('steel',at(0,h),at(1,h),r/2,black,r)
    for(let i=0;i<n;i++)for(const [p0,p1] of [[1.13,1.51],[1.51,1.13]])b.rod('steel',at(i/n,p0),at((i+1)/n,p1),.013,black,.026)
    for(let i=0;i<=n;i+=2)b.rod('steel',at(i/n,1.0),at(i/n,1.53),.022,black,.044)
  }
  for(const side of [-1,1])run(t=>[side*edge,a+(z-a)*t],z-a)
  run(t=>[-edge+2*edge*t,z],2*edge)
}

// Body and head of each pillar. The dark kits of Line 9 and of Incheon stand
// on the ground like the black one, Korail's hangs on a pole like the teal one.
const kits={teal:['#1f5a60','#f0b51e',0x1c3c40],black:['#25242b','#f0b51e',0x25242b],blue:['#2456a8','#f0b51e',0x1d3f78],
  grey:['#45484c','#f0b51e',0x45484c],amber:['#6b6259','#ee8a2a',0x6b6259]} as const
/** Free-standing exit pillar with a yellow head beside the mouth. */
export function exitPole(b:Batch,e:Exit,s:Site,colour:keyof typeof kits,key:string){
  const [left,right,ahead]=e.apron,front=-e.length/2
  let u=0,v=front+.45
  if(right>=.95)u=e.width/2+.55
  else if(left>=.95)u=-e.width/2-.55
  else if(ahead>=1.6){u=e.width/2-.24;v=front-Math.min(ahead-.4,2.8)}
  else return false
  const black=colour!=='teal'&&colour!=='blue',[paint,cap,solid]=kits[colour]
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(128,black?1024:640,(c,w,h)=>{
    const text=(t:string,y:number,size:number,color:string,width=w-16)=>{
      c.fillStyle=color;c.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif';c.fillText(t,w/2,y,width)
    }
    c.fillStyle=paint;c.fillRect(0,0,w,h)
    c.textAlign='center';c.textBaseline='middle'
    const head=black?128:190
    c.fillStyle=cap;c.fillRect(0,0,w,head)
    // A plain front view of a train.
    c.fillStyle='#26272a';c.fillRect(36,24,56,60);c.fillRect(30,94,68,7)
    c.fillStyle=cap;c.fillRect(44,36,40,20);c.fillRect(44,67,9,8);c.fillRect(75,67,9,8)
    if(black){text(e.exit,188,84,'#f0b51e');text('EXIT',252,25,'#f0eee8')}
    else text(e.exit,146,72,'#26272a')
    const name=Array.from(e.station),top=black?320:222,room=(black?330:300),pitch=Math.min(74,room/name.length)
    name.forEach((t,i)=>text(t,top+pitch*(i+.5),Math.min(64,pitch*.92),'#f5f4ee'))
    text(e.en,top+pitch*name.length+30,20,'#f5f4ee')
  }))
  b.ownSign(key)
  const y=s.ground(u,v)
  if(black){
    s.box('rubber',u,y+1.86,v,.44,3.72,.44,solid)
    s.box(key,u,y+1.9,v,.455,3.6,.455,0xffffff)
    s.box('rubber',u,y+3.73,v,.47,.06,.47,solid)
  }else{
    b.rod('steel',s.point(u,y-.1,v),s.point(u,y+2,v),.075,0x8f9794)
    s.box(key,u,y+2.98,v,.42,2.1,.42,0xffffff)
    s.box('steel',u,y+4.045,v,.44,.03,.44,0xc9a02c)
    s.box('rubber',u,y+1.92,v,.44,.03,.44,solid)
  }
  return true
}
