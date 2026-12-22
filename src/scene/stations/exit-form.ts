import * as T from 'three'
import {canvasMap} from '../materials.ts'
import type {Batch} from '../geometry.ts'
import form from '../../seoul/exit-form.json' with {type:'json'}

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
type Exit={node:string,station:string,exit:string,en:string,width:number,length:number,apron:number[]}
const sets={teal:new Set(form.teal),black:new Set(form.black),blue:new Set(form.blue),slope:new Set(form.slope),stone:new Set(form.stone),iron:new Set(form.iron),round:new Set(form.round),visor:new Set(form.visor),gate:new Set(form.gate)}
const steps=new Map(Object.entries(form.steps))
const glaze=new Map(Object.entries(form.glaze as Record<string,string[]>).map(([id,c])=>[id,c.map(t=>parseInt(t.slice(1),16))]))
export type ExitForm=Readonly<{/** Risers between the pavement and the landing. */steps:number,pole?:'teal'|'black'|'blue',slope:boolean,stone:boolean,iron:boolean,round:boolean,visor:boolean,gate:boolean,/** Coloured panes over the roof, then along the sides. */glaze?:readonly number[]}>
export function exitForm(e:{station:string,exit:string}):ExitForm{
  const id=e.station+'/'+e.exit
  return {steps:steps.get(id)??0,pole:sets.teal.has(id)?'teal':sets.black.has(id)?'black':sets.blue.has(id)?'blue':undefined,slope:sets.slope.has(id),stone:sets.stone.has(id),iron:sets.iron.has(id),round:sets.round.has(id),visor:sets.visor.has(id),gate:sets.gate.has(id),glaze:glaze.get(id)}
}
type Point=(u:number,h:number,v:number)=>T.Vector3
type Box=(mat:string,u:number,h:number,v:number,a:number,bh:number,d:number,color:number)=>void
export type Site={point:Point,box:Box,ground:(u:number,v:number)=>number,frame:number,tint:number,glaze?:readonly number[]}
/** Coloured panes let half of the light through, plain ones nearly all. */
export const tinted='dangsan-skylight'

export const riser=.155
/** Granite landing in front of the mouth and the steps up to it. The number of
 * risers is counted on photographs, their size and the landing are estimates. */
export function frontSteps(e:Exit,s:Site,steps:number,skirt:number){
  const front=-e.length/2,room=e.apron[2]-.15,side=Math.min(e.apron[0],e.apron[1],.45)
  const tread=Math.min(.32,Math.max(.12,(room-.35)/Math.max(1,steps-1)))
  const landing=Math.max(.35,Math.min(1.1,room-tread*(steps-1)))
  for(let i=0;i<steps;i++){
    // Each lower step reaches further out and a little to both sides.
    const reach=landing+tread*i,top=-riser*i,w=e.width+2*Math.min(.15*i,side)
    const end=front-reach+(i?tread:landing)/2,depth=i?tread:landing
    s.box('base',0,(top-skirt)/2,end,w,top+skirt,depth,i%2?0xb1aea7:0xb8b5ae)
    s.box('base',0,top-.012,front-reach+.012,w,.03,.03,0xd0cdc6)
  }
  s.box('paint',0,.012,front-landing*.45,e.width-.5,.024,.3,0xf1c046)
}

/** Canopy that follows the stairs down from the mouth. */
export function slopedRoof(b:Batch,e:Exit,s:Site){
  const {point,box}=s,w=e.width,l=e.length,edge=w/2-.13,front=-l/2,n=5,[roof,pane]=s.glaze??[]
  const h=(t:number)=>2.9-1.42*Math.max(0,(t-.12)/.88)**1.35
  const at=(u:number,i:number,k=0)=>point(u,h(i/n)+k,front+l*i/n)
  for(let i=0;i<n;i++){
    b.quad(roof===undefined?'glass':tinted,at(-w/2,i,.05),at(-w/2,i+1,.05),at(w/2,i+1,.05),at(w/2,i,.05),roof??s.tint)
    for(const side of [-1,1]){
      const u=side*edge
      b.rod('steel',at(u,i),at(u,i+1),.075,s.tint,.16)
      b.quad(pane===undefined?'glass':tinted,point(u,1.07,front+l*i/n),point(u,1.07,front+l*(i+1)/n),at(u,i+1),at(u,i),pane??0x87bfc7)
    }
  }
  for(let i=0;i<=n;i++){
    const v=Math.min(l/2-.07,Math.max(front+.07,front+l*i/n)),top=h(i/n)
    for(const side of [-1,1])box('steel',side*edge,(1.03+top)/2,v,.11,top-1.03,.11,s.tint)
    box('steel',0,top-.02,v,w,.1,.1,s.tint)
  }
}

/** Escalator hall with a raised glass box over the mouth and a glass canopy
 * that reaches out in front of it. */
export function frontVisor(e:Exit,s:Site){
  const w=e.width,front=-e.length/2,out=Math.min(1.25,e.apron[2]-.3),glass=s.glaze?tinted:'glass',color=s.glaze?.[0]??0x87bfc7
  const box=s.box
  box(glass,0,2.97,front-out/2,w+.3,.05,out,color)
  for(const v of [front-out+.06,front-out*.5])box('steel',0,2.92,v,w+.3,.1,.1,s.tint)
  for(const u of [-w/2-.1,0,w/2+.1])box('steel',u,2.92,front-out/2,.1,.12,out,s.tint)
  // The box over the escalator heads stands half a metre above the roof.
  const deep=1.9,top=3.52
  box(glass,0,top,front+deep/2,w,.05,deep,color)
  for(const v of [front+.06,front+deep-.06]){
    box(glass,0,(2.95+top)/2,v,w-.1,top-2.95,.03,color)
    box('steel',0,top-.03,v,w,.09,.1,s.tint)
    for(const u of [-1,1])box('steel',u*(w/2-.06),(2.9+top)/2,v,.1,top-2.9,.1,s.tint)
  }
  for(const u of [-1,1])box('steel',u*(w/2-.06),top-.03,front+deep/2,.1,.09,deep,s.tint)
}

/** Stone piers that carry a deep solid roof ahead of the mouth. */
export function gateRoof(e:Exit,s:Site){
  const front=-e.length/2,out=Math.min(1.1,e.apron[2]-.5),side=Math.min(.3,e.apron[0],e.apron[1])
  s.box('base',0,2.92,front-out/2+.25,e.width+2*side,.36,out+.5,s.tint)
  for(const u of [-1,1]){
    const at=u*(e.width/2+side-.25)
    s.box('base',at,1.4,front-.2,.5,2.8,.62,0xb9b5b0)
    s.box('base',at,.35,front-.2,.54,.7,.66,0x77787a)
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

/** Granite walls without a railing. Their rounded tops climb towards the far
 * end, where a straight wall closes the well. */
export function roundWalls(b:Batch,e:Exit,s:Site){
  const {point,box}=s,edge=e.width/2-.19,front=-e.length/2+.3,back=e.length/2-.19,n=6,color=0xa8a49c
  const top=(i:number)=>{const t=i/n;return .92+.62*t*t*(3-2*t)}
  for(const side of [-1,1])for(let i=0;i<n;i++){
    const a=front+(back-front)*i/n,z=front+(back-front)*(i+1)/n,h=top(i),k=top(i+1),u=side*edge
    for(const o of [-.19,.19])b.quad('base',point(u+o,0,a),point(u+o,0,z),point(u+o,k,z),point(u+o,h,a),color)
    b.rod('base',point(u,h,a),point(u,k,z),.19,color)
    b.rod('steel',point(u-side*.3,h-.14,a),point(u-side*.3,k-.14,z),.025,s.frame)
  }
  box('base',0,.77,back,e.width,1.54,.38,color)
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

/** Free-standing exit pillar with a yellow head beside the mouth. Korail
 * stations of the Ilsan, Gwacheon and Ansan lines have the blue one. */
export function exitPole(b:Batch,e:Exit,s:Site,colour:'teal'|'black'|'blue',key:string){
  const [left,right,ahead]=e.apron,front=-e.length/2
  let u=0,v=front+.45
  if(right>=.95)u=e.width/2+.55
  else if(left>=.95)u=-e.width/2-.55
  else if(ahead>=1.6){u=e.width/2-.24;v=front-Math.min(ahead-.4,2.8)}
  else return false
  const black=colour==='black'
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(128,black?1024:640,(c,w,h)=>{
    const body=black?'#25242b':colour==='blue'?'#2456a8':'#1f5a60',text=(t:string,y:number,size:number,color:string,width=w-16)=>{
      c.fillStyle=color;c.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif';c.fillText(t,w/2,y,width)
    }
    c.fillStyle=body;c.fillRect(0,0,w,h)
    c.textAlign='center';c.textBaseline='middle'
    const head=black?128:190
    c.fillStyle='#f0b51e';c.fillRect(0,0,w,head)
    // A plain front view of a train.
    c.fillStyle='#26272a';c.fillRect(36,24,56,60);c.fillRect(30,94,68,7)
    c.fillStyle='#f0b51e';c.fillRect(44,36,40,20);c.fillRect(44,67,9,8);c.fillRect(75,67,9,8)
    if(black){text(e.exit,188,84,'#f0b51e');text('EXIT',252,25,'#f0eee8')}
    else text(e.exit,146,72,'#26272a')
    const name=Array.from(e.station),top=black?320:222,room=(black?330:300),pitch=Math.min(74,room/name.length)
    name.forEach((t,i)=>text(t,top+pitch*(i+.5),Math.min(64,pitch*.92),'#f5f4ee'))
    text(e.en,top+pitch*name.length+30,20,'#f5f4ee')
  }))
  b.ownSign(key)
  const y=s.ground(u,v)
  if(black){
    s.box('rubber',u,y+1.86,v,.44,3.72,.44,0x25242b)
    s.box(key,u,y+1.9,v,.455,3.6,.455,0xffffff)
    s.box('rubber',u,y+3.73,v,.47,.06,.47,0x25242b)
  }else{
    b.rod('steel',s.point(u,y-.1,v),s.point(u,y+2,v),.075,0x8f9794)
    s.box(key,u,y+2.98,v,.42,2.1,.42,0xffffff)
    s.box('steel',u,y+4.045,v,.44,.03,.44,0xc9a02c)
    s.box('rubber',u,y+1.92,v,.44,.03,.44,0x1c3c40)
  }
  return true
}
