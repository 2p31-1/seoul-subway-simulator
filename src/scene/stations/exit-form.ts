import * as T from 'three'
import {canvasMap} from '../materials.ts'
import {escalatorWell,wellTint} from '../stairwell.ts'
import type {Batch} from '../geometry.ts'
import form from '../../../native/metal/src/port/data/exit-form.json' with {type:'json'}
import shapes from '../../../native/metal/src/port/data/exit-shape.json' with {type:'json'}

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
type Exit={node:string,station:string,exit:string,wall:string,en:string,width:number,length:number,apron:number[]}
const sets={teal:new Set(form.teal),black:new Set(form.black),blue:new Set(form.blue),slope:new Set(form.slope),stone:new Set(form.stone),iron:new Set(form.iron),round:new Set(form.round),visor:new Set(form.visor),cap:new Set(form.cap),pier:new Set(form.pier),truss:new Set(form.truss),gable:new Set(form.gable),city:new Set(form.city),fan:new Set(form.fan),bow:new Set(form.bow),barrel:new Set(form.barrel),flare:new Set(form.flare),shell:new Set(form.shell)}
const steps=new Map(Object.entries(form.steps))
const poleSides=new Map<string,string>(Object.entries(form.poleSide))
const beaks=new Map<string,string>(Object.entries(form.beak))
const mouths=new Map<string,string>(Object.entries(form.mouth))
const glaze=new Map(Object.entries(form.glaze as Record<string,string[]>).map(([id,c])=>[id,c.map(t=>parseInt(t.slice(1),16))]))
type Head='board'|'frame'|'lip'
const heads=new Map(Object.entries(form.head) as [string,Head][])
export type ExitForm=Readonly<{/** Risers between the pavement and the landing. */steps:number,pole?:'teal'|'black'|'blue',slope:boolean,stone:boolean,iron:boolean,round:boolean,visor:boolean,cap:boolean,pier:boolean,/** Solid roof on lattice beams. */truss:boolean,/** Standard canopy of the city's operator. */city:boolean,/** Side where its roof juts out. The local +u is on the left as one walks in. */beak?:1|-1,/** The lattice beams carry a low gable. */gable:boolean,/** Struts fan out below the rim of a bowed roof. */fan:boolean,/** The sloping roof bends down to the kerb at the far end. */bow:boolean,/** Half barrel behind a straight lintel. */barrel:boolean,/** Thin roof that rises and widens towards the street. */flare:boolean,/** Glass on a net of tubes, see shell-roof.ts. */shell:boolean,/** Lanes from left to right as seen from the street: s for stairs, e for an escalator. */mouth?:string,/** Coloured panes over the roof, then along the sides. */glaze?:readonly number[],/** What stands over the mouth of a sloping roof. */head?:Head}>
export function exitForm(e:{station:string,exit:string}):ExitForm{
  const id=e.station+'/'+e.exit
  return {steps:steps.get(id)??0,pole:sets.teal.has(id)?'teal':sets.black.has(id)?'black':sets.blue.has(id)?'blue':undefined,slope:sets.slope.has(id),stone:sets.stone.has(id),iron:sets.iron.has(id),round:sets.round.has(id),visor:sets.visor.has(id),cap:sets.cap.has(id),pier:sets.pier.has(id),truss:sets.truss.has(id),gable:sets.gable.has(id),city:sets.city.has(id),beak:beaks.get(id)==='left'?1:beaks.has(id)?-1:undefined,fan:sets.fan.has(id),bow:sets.bow.has(id),barrel:sets.barrel.has(id),flare:sets.flare.has(id),shell:sets.shell.has(id),mouth:mouths.get(id),glaze:glaze.get(id),head:heads.get(id)}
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

type Lane=Readonly<{kind:string,u:number,width:number}>
/** Lanes between the side walls. Escalators keep their size, stairs share the
 * rest. Someone who walks in has the local +u on the left. */
export function lanes(width:number,mouth='s'):Lane[]{
  const kinds=Array.from(mouth),room=width-(mouth==='s'?.49:.62),count=kinds.filter(k=>k==='e').length,stairs=kinds.length-count
  const lift=Math.min(stairs?1.6:9,room/kinds.length),step=stairs?(room-count*lift)/stairs:0
  let u=room/2
  return kinds.map(kind=>{const width=kind==='e'?lift:step;u-=width;return {kind,u:u+width/2,width}})
}
/** Heads of the escalators in the mouth, from the plates in the floor to the
 * handrails that go down out of sight, and rails between flights of stairs.
 * The slope is that of any escalator, the other sizes are estimates. */
export function escalatorHeads(b:Batch,e:Exit,s:Site,list:readonly Lane[]){
  const {point,box}=s,front=-e.length/2,nose=front+.95,brink=front+2.15,foot=brink+1.6,black=0x17181a
  for(const {u,width} of list.filter(l=>l.kind==='e')){
    box('steel',u,.024,(front+.62+brink)/2,width-.06,.03,brink-front-.62,0x8d908f)
    const back=e.length/2-.2
    box(escalatorWell,u,.036,(brink+back)/2,width-.06,.016,back-brink,wellTint(e.station,e.wall))
    for(const side of [-1,1]){
      const x=u+side*(width/2-.16),at=(h:number,v:number)=>point(x,h,v)
      box('steel',x,.15,(nose+brink)/2+.05,.25,.26,brink-nose+.3,0x9da09f)
      b.quad('glass',at(.27,nose+.05),at(.27,brink),at(.9,brink),at(.9,nose+.05),0x9fb4b6)
      b.quad('glass',at(.04,brink),at(.04,foot-.1),at(.9,brink+.02),at(.9,brink),0x9fb4b6)
      const rail:readonly (readonly [number,number])[]=[[.3,nose+.06],[.42,nose-.12],[.7,nose-.13],[.88,nose],[.93,nose+.2],[.93,brink],[.03,foot]]
      for(let i=1;i<rail.length;i++)b.rod('rubber',at(...rail[i-1]),at(...rail[i]),.036,black,.075)
      // Post with the sensor that starts the steps.
      box('steel',u+side*(width/2-.09),.49,front+.62,.13,.98,.13,0xb4b6b4)
      box('rubber',u+side*(width/2-.09),.62,front+.552,.085,.62,.008,0x26282a)
    }
  }
  for(const [i,l] of list.entries())if(i&&l.kind==='s'&&list[i-1].kind==='s'){
    const x=l.u+l.width/2,rail=(h:number,v:number)=>point(x,h,v)
    for(const h of [.5,.9])b.rod('steel',rail(h,front+.75),rail(h,front+1.15),.025,s.frame)
    b.rod('steel',rail(.9,front+1.15),rail(.05,front+2.75),.025,s.frame)
    for(const v of [front+.75,front+1.15])b.rod('steel',rail(0,v),rail(.9,v),.025,s.frame)
  }
}

/** Canopy that follows the stairs down from the mouth. The city's own type has
 * a dark rim and silver ribs. Its roof juts out over one side of the steps,
 * held by a bent post, while a straight dark post carries the other corner. */
export function slopedRoof(b:Batch,e:Exit,s:Site,f:ExitForm){
  const {bow,fan}=f,{point,box}=s,w=e.width,l=e.length,edge=w/2-.13,front=-l/2,n=bow?8:5,[roof,pane]=s.glaze??[]
  const rib=f.city?0x9c9b95:s.tint,rim=f.city?0x454348:s.tint
  const h=(t:number)=>bow?.55+2.4*Math.sqrt(1-Math.max(0,(t-.05)/.97)**2.2):2.9-1.42*Math.max(0,(t-.12)/.88)**1.35
  const at=(u:number,i:number,k=0)=>point(u,h(i/n)+k,front+l*i/n)
  for(let i=0;i<n;i++){
    b.quad(roof===undefined?'glass':tinted,at(-w/2,i,.05),at(-w/2,i+1,.05),at(w/2,i+1,.05),at(w/2,i,.05),roof??(f.city?0xc4ccce:s.tint))
    for(const side of [-1,1]){
      const u=side*edge
      b.rod('steel',at(u,i),at(u,i+1),.075,rim,.16)
      b.quad(pane===undefined?'glass':tinted,point(u,1.07,front+l*i/n),point(u,1.07,front+l*(i+1)/n),at(u,i+1),at(u,i),pane??0x87bfc7)
    }
  }
  for(let i=0;i<=n;i++){
    const v=Math.min(l/2-.07,Math.max(front+.07,front+l*i/n)),top=h(i/n)
    for(const side of [-1,1])box('steel',side*edge,(1.03+top)/2,v,.11,top-1.03,.11,i||side===f.beak?rib:rim)
    box('steel',0,top-.02,v,w,.1,.1,i?rib:rim)
  }
  if(f.city)for(let i=0;i<n;i++)b.rod('steel',at(0,i),at(0,i+1),.03,rib)
  if(f.beak){
    const o=f.beak,out=Math.min(1,e.apron[2]-.2),tip=(k=0)=>point(o*(w/2+.02),2.9+k,front-out),near=(k=0)=>point(-o*(w/2+.02),2.9+k,front),far=(k=0)=>point(o*(w/2+.02),2.9+k,front)
    // Both sides of the glass, as one looks up at it from the steps.
    b.quad('glass',near(.05),far(.05),tip(.05),near(.05),0xc4ccce);b.quad('glass',near(.05),tip(.05),far(.05),near(.05),0xc4ccce)
    b.rod('steel',near(),tip(),.09,rim,.2);b.rod('steel',tip(),far(),.08,rim,.18)
    b.rod('steel',point(0,2.88,front-out*.48),point(0,2.88,front),.03,rib)
    box('steel',-o*edge,1.44,front+.06,.2,2.9,.2,rim)
    const bend=(t:number)=>point(o*edge,1.03+1.8*Math.sin(t*Math.PI/2),front+.1-(out*.86+.1)*(1-Math.cos(t*Math.PI/2))**1.25)
    for(let k=0;k<6;k++)b.rod('steel',bend(k/6),bend((k+1)/6),.06,rib,.17)
  }
  // Struts spread from one foot on each kerb to the rim of the roof.
  if(fan)for(const side of [-1,1])for(const t of [.3,.46,.62]){
    const u=side*(edge+.09)
    b.rod('steel',point(u,.98,front+l*.74),point(u,h(t)-.03,front+l*t),.07,0xa9afb0,.16)
  }
  if(!bow)return
  // A flat lip shelters the steps.
  const out=Math.min(.7,e.apron[2]-.2)
  box('steel',0,2.98,front-out/2,w+.16,.1,out,0xb3b7b5)
}

/** Front of a sloping roof. Hyehwa carries a pale board between leaning blue
 * pipes, Dongguk University a broad bright frame, Seonbawi a level glass lip. */
export function roofHead(b:Batch,e:Exit,s:Site,kind:Head){
  const {point,box}=s,w=e.width,front=-e.length/2,edge=w/2-.13,room=e.apron[2]-.2
  if(kind==='board'){
    const out=Math.min(.75,room),blue=0x7fbfe0
    // The pipes lean back towards the roof and draw together as they rise.
    const at=(side:number,t:number)=>point(side*(edge-.16*t),.1+3.75*t,front-out*(1-t))
    for(const side of [-1,1]){
      b.rod('paint',at(side,0),at(side,1),.075,blue)
      b.rod('paint',at(side,.72),point(side*edge,2.86,front+.1),.05,blue)
    }
    for(const t of [.7,.97])b.rod('paint',at(-1,t),at(1,t),.06,blue)
    b.quad('base',at(-1,.71),at(1,.71),at(1,.96),at(-1,.96),0xe4e6dc)
    const inner=(side:number,t:number)=>at(side,t).add(point(0,0,.02)).sub(point(0,0,0))
    b.quad('base',inner(1,.71),inner(-1,.71),inner(-1,.96),inner(1,.96),0xc9ccc4)
    // Dark light box along the top edge.
    box('steel',0,4.02,front,w-.3,.3,.3,0x55585b)
    box('rubber',0,4.02,front-.16,w-.42,.2,.02,0x2c2f33)
  }else if(kind==='frame'){
    const out=Math.min(.35,room),pale=0xc9ccc9
    box('steel',0,2.98,front-out/2+.1,w+.3,.26,out+.2,pale)
    box('base',0,2.84,front-out/2+.1,w+.1,.02,out,0xaeb1ae)
    for(const side of [-1,1]){
      const top=point(side*(w/2+.04),2.98,front),mid=point(side*(w/2+.04),2.6,front+e.length*.5),low=point(side*(w/2+.04),1.56,e.length/2)
      b.rod('steel',top,mid,.09,pale,.2);b.rod('steel',mid,low,.09,pale,.2)
    }
  }else{
    const out=Math.min(1.1,room),back=front+1.5,h=3.24,pale=0xdfe2df,x=w/2+Math.min(.3,e.apron[0]+.1,e.apron[1]+.1)
    const pane=(u0:number,u1:number)=>b.quad(tinted,point(u0,h+.04,front-out),point(u0,h+.04,back),point(u1,h+.04,back),point(u1,h+.04,front-out),s.glaze?.[0]??s.tint)
    for(let i=0;i<3;i++)pane(-x+2*x*i/3,-x+2*x*(i+1)/3)
    for(let i=0;i<=3;i++)b.rod('paint',point(-x+2*x*i/3,h,front-out),point(-x+2*x*i/3,h,back),.05,pale,.12)
    for(const v of [front-out,front,back])b.rod('paint',point(-x,h,v),point(x,h,v),.05,pale,.14)
    for(const side of [-1,1])for(const v of [front+.07,back])b.rod('paint',point(side*edge,1.03,v),point(side*edge,h,v),.05,pale)
  }
}

/** Thin solid roof on lattice beams, higher at the street. The posts lean out. */
export function trussRoof(b:Batch,e:Exit,s:Site,gable=false){
  const {point}=s,w=e.width,front=-e.length/2,back=e.length/2,edge=w/2-.13,n=5,green=0x9dac9c,pale=0xc9ccc6
  const right=w/2+Math.min(.62,e.apron[1]+.1),left=w/2+Math.min(.62,e.apron[0]+.1),tip=front-Math.min(.8,e.apron[2]-.2)
  const ridge=gable?.62:0,low=gable?2.86:3.18
  const h=(v:number)=>low-.5*(v-tip)/(back-tip),at=(u:number,v:number,k=0)=>point(u,h(v)+k+ridge*(1-Math.abs(u)/(u<0?left:right)),v)
  for(const [u,q] of gable?[[-left,0],[0,right]]:[[-left,right]]){
    b.quad('steel',at(u,tip,.1),at(u,back,.1),at(q,back,.1),at(q,tip,.1),0xb7bab6)
    b.quad('base',at(q,tip),at(q,back),at(u,back),at(u,tip),pale)
    b.quad('steel',at(q,tip),at(u,tip),at(u,tip,.1),at(q,tip,.1),pale)
    b.quad('steel',at(u,back),at(q,back),at(q,back,.1),at(u,back,.1),pale)
  }
  b.quad('steel',at(-left,tip),at(-left,back),at(-left,back,.1),at(-left,tip,.1),pale)
  b.quad('steel',at(right,back),at(right,tip),at(right,tip,.1),at(right,back,.1),pale)
  // The heads of the posts reach the rim of the roof.
  const rim=(o:number)=>o<0?.18-left:right-.18
  const bays=2*Math.max(2,Math.round(w/1.9)),tie=(u:number,v:number)=>point(u,h(v)-.4,v)
  for(let i=0;i<=n;i++){
    const v=front+.08+(e.length-.16)*i/n
    for(const o of [-1,1])b.rod('steel',point(o*edge,1.03,v),at(rim(o),v),.05,green)
    // One lattice beam over each pair of posts, level along its foot.
    b.rod('steel',tie(rim(-1),v),tie(rim(1),v),.032,green)
    for(let j=0;j<bays;j++){
      const wide=(rim(1)-rim(-1))/bays,u=rim(-1)+wide*j,q=u+wide,m=(u+q)/2
      b.rod('steel',at(u,v,-.03),tie(m,v),.022,green);b.rod('steel',tie(m,v),at(q,v,-.03),.022,green)
    }
    if(i===n)continue
    const next=front+.08+(e.length-.16)*(i+1)/n
    for(const o of [-1,1])b.quad(s.glaze?.[1]===undefined?'glass':tinted,point(o*edge,1.07,v),point(o*edge,1.07,next),at(rim(o),next,-.04),at(rim(o),v,-.04),s.glaze?.[1]??0x87bfc7)
  }
}

/** Half barrel of coloured glass behind a straight lintel at the street. */
export function barrelRoof(b:Batch,e:Exit,s:Site,list:readonly Lane[]){
  const {point,box}=s,w=e.width,front=-e.length/2,back=e.length/2,r=w/2-.16,foot=1.05,rise=2.5,n=10
  const color=s.glaze?.[0]??s.tint,rib=0x6d8c74,lime=0xc3c8a0
  const at=(i:number,v:number)=>point(-r*Math.cos(Math.PI*i/n),foot+rise*Math.sin(Math.PI*i/n),v)
  for(let i=0;i<n;i++){
    b.quad(tinted,at(i,front),at(i,back),at(i+1,back),at(i+1,front),color)
    // The far end is a fan of glass.
    b.quad(tinted,point(0,foot,back-.05),at(i,back-.05),at(i+1,back-.05),point(0,foot,back-.05),color)
    for(let k=0;k<=5;k++){const v=front+.05+(e.length-.1)*k/5;b.rod('steel',at(i,v),at(i+1,v),.04,rib)}
    if(i%2)b.rod('steel',point(0,foot,back-.07),at(i,back-.07),.03,rib)
  }
  const right=Math.min(.25,e.apron[1]),left=Math.min(.25,e.apron[0])
  box('base',(right-left)/2,2.74,front-.12,w+left+right,.4,.5,lime)
  const split=list.length>1?[list[0].u-Math.sign(list[0].u||1)*list[0].width/2]:[]
  for(const u of [-w/2+.12,w/2-.12,...split])box('steel',u,1.27,front-.05,.16,2.54,.2,0x9a9d92)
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

/** Engraved granite posts on both sides of a stair. */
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

/** Yangjae and Namtaeryeong: split granite outside the parapet. */
const splitStone=new Set(['양재','남태령'])
/** Thick metal roof with round corners on round posts. The sides stay open.
 * Returns the face of the front fascia. */
export function capRoof(b:Batch,e:Exit,s:Site){
  const {point,box}=s,[left,right,ahead,rear]=e.apron,edge=e.width/2-.13,r=.42,low=2.62
  const x0=-e.width/2-Math.min(.3,left+.1),x1=e.width/2+Math.min(.3,right+.1)
  const v0=-e.length/2-Math.min(.75,ahead+.2),v1=e.length/2+Math.min(.3,rear+.05)
  // Half of the plan from the front to the back, [distance from the side, v].
  const turn=[0,1,2,3].map(i=>{const t=i*Math.PI/6;return [r-r*Math.sin(t),r-r*Math.cos(t)]})
  const half=[...turn.map(([q,v])=>[q,v0+v]),...turn.map(([q,v])=>[q,v1-v]).reverse()]
  const bands:[number,number,number][]=[[0,.11,0xbfc1be],[.11,.14,0x53585a],[.14,.25,0xb7bab7],[.25,.28,0x53585a],[.28,.4,0xc4c6c3]]
  for(let i=1;i<half.length;i++){
    const [a,va]=half[i-1],[c,vc]=half[i]
    b.quad('base',point(x0+a,low,va),point(x1-a,low,va),point(x1-c,low,vc),point(x0+c,low,vc),0xb5a999)
    b.quad('steel',point(x0+c,low+.4,vc),point(x1-c,low+.4,vc),point(x1-a,low+.4,va),point(x0+a,low+.4,va),0xa9acaa)
    for(const [h0,h1,color] of bands){
      b.quad('steel',point(x0+a,low+h0,va),point(x0+c,low+h0,vc),point(x0+c,low+h1,vc),point(x0+a,low+h1,va),color)
      b.quad('steel',point(x1-c,low+h0,vc),point(x1-a,low+h0,va),point(x1-a,low+h1,va),point(x1-c,low+h1,vc),color)
    }
  }
  for(const [h0,h1,color] of bands){
    b.quad('steel',point(x1-r,low+h0,v0),point(x0+r,low+h0,v0),point(x0+r,low+h1,v0),point(x1-r,low+h1,v0),color)
    b.quad('steel',point(x0+r,low+h0,v1),point(x1-r,low+h0,v1),point(x1-r,low+h1,v1),point(x0+r,low+h1,v1),color)
  }
  for(const side of [-1,1]){
    for(const v of [-e.length/2+.42,.3,e.length/2-.3])b.rod('steel',point(side*edge,1.0,v),point(side*edge,low+.02,v),.13,0xb4b2aa)
    box('base',side*edge,.56,-e.length/2+.24,.34,1.12,.46,0xb3b0a9)
  }
  if(splitStone.has(e.station)){
    // Rough upright slabs face the parapet, none quite as thick as the next.
    const n=Math.round((e.length-.9)/.36),w=(e.length-.9)/n
    for(const side of [-1,1])for(let i=0;i<n;i++){
      const k=(i*7+(side>0?3:0))%5
      box('base',side*(edge+.105),.6,-e.length/2+.6+(i+.5)*w,.05+.012*k,.74,w-.025,[0xb9b2a6,0xada69b,0xc1bab0,0xb3aca2,0xa8a297][k])
    }
  }
  return {u:(x0+x1)/2,h:low+.2,v:v0,width:x1-x0-2*r}
}

/** Two broad stone piers that carry a thin roof tilted up to the street, in
 * front of a glass box over the stairs. */
export function pierRoof(b:Batch,e:Exit,s:Site){
  const {point,box}=s,w=e.width,l=e.length,front=-l/2,tip=front-Math.min(.95,e.apron[2]+.2),end=front+1.75
  const h=(v:number)=>2.74+.24*(end-v)/(end-front+.95),a=w/2+.05,dark=0x4d5153
  b.quad('steel',point(-a,h(tip),tip),point(a,h(tip),tip),point(a,h(end),end),point(-a,h(end),end),0xb2b5b3)
  b.quad('steel',point(-a,h(end)+.17,end),point(a,h(end)+.17,end),point(a,h(tip)+.12,tip),point(-a,h(tip)+.12,tip),dark)
  b.quad('steel',point(a,h(tip),tip),point(-a,h(tip),tip),point(-a,h(tip)+.12,tip),point(a,h(tip)+.12,tip),dark)
  b.quad('steel',point(-a,h(end),end),point(a,h(end),end),point(a,h(end)+.17,end),point(-a,h(end)+.17,end),dark)
  b.quad('steel',point(-a,h(tip),tip),point(-a,h(end),end),point(-a,h(end)+.17,end),point(-a,h(tip)+.12,tip),dark)
  b.quad('steel',point(a,h(end),end),point(a,h(tip),tip),point(a,h(tip)+.12,tip),point(a,h(end)+.17,end),dark)
  const mid=(end+l/2)/2-.1
  box('base',0,2.79,mid,w,.12,l/2-end+.2,0xa5a8a6)
  for(const side of [-1,1]){
    const u=side*(w/2-.19)
    box('base',u,.25,front+.3,.52,.5,.72,0xa3a4a0)
    box('base',u,1.65,front+.3,.46,2.3,.64,0xbab9b4)
    box('rubber',u,1.38,front-.022,.47,.012,.01,0x6e706d)
    box('glass',side*(w/2-.13),1.9,.35,.029,1.69,l-1,0x87bfc7)
  }
}

/** Thin solid roof that rises and widens towards the street, on two round
 * posts near the mouth and dark square ones behind. */
export function flareRoof(b:Batch,e:Exit,s:Site){
  const {point,box}=s,[left,right,ahead]=e.apron,w=e.width,l=e.length,tip=-l/2-Math.min(.8,ahead-.2),end=l/2+.1
  const h=(v:number)=>2.55+.65*(end-v)/(end-tip),reach=(room:number,v:number)=>w/2+.08+Math.min(.5,room-.1)*(end-v)/(end-tip)
  const at=(side:number,v:number,up=0)=>point(side*reach(side<0?left:right,v),h(v)+up,v)
  const rim=0x8a837c
  b.quad('paint',at(-1,tip),at(1,tip),at(1,end),at(-1,end),0xd2cec6)
  b.quad('steel',at(-1,end,.14),at(1,end,.14),at(1,tip,.14),at(-1,tip,.14),0x8c8a87)
  b.quad('steel',at(1,tip),at(-1,tip),at(-1,tip,.14),at(1,tip,.14),rim)
  b.quad('steel',at(-1,end),at(1,end),at(1,end,.14),at(-1,end,.14),rim)
  b.quad('steel',at(-1,tip),at(-1,end),at(-1,end,.14),at(-1,tip,.14),rim)
  b.quad('steel',at(1,end),at(1,tip),at(1,tip,.14),at(1,end,.14),rim)
  // Pale slats close the ceiling over the lower half of the stairs.
  for(let i=0;i<7;i++){
    const a=.35+i*.45,z=a+.27
    b.quad('paint',point(-w/2+.35,h(a)-.03,a),point(w/2-.35,h(a)-.03,a),point(w/2-.35,h(z)-.03,z),point(-w/2+.35,h(z)-.03,z),0xdedcd2)
  }
  for(const side of [-1,1]){
    const u=side*(w/2-.13),front=-l/2+1.5
    b.rod('steel',point(u,1.03,front),point(u,h(front),front),.17,0x8b9298)
    for(const v of [.9,l/2-.35])box('steel',u,(1.03+h(v))/2,v,.17,h(v)-1.03,.24,0x35302f)
  }
}

/** Number panel under the pier roof and upright name plates on both piers. */
export function pierSigns(b:Batch,e:Exit,s:Site){
  const front=-e.length/2,ink='#303338',name='Seoul exit '+e.node,number='Seoul exit pier '+e.node
  const write=(key:string,w:number,h:number,draw:(c:CanvasRenderingContext2D)=>void)=>{
    if(!b.kit.has(key))b.kit.sign(key,canvasMap(w,h,c=>{
      c.fillStyle=ink;c.fillRect(0,0,w,h);c.textAlign='center';c.textBaseline='middle';draw(c)
    }))
    b.ownSign(key)
  }
  write(number,80,64,c=>{c.fillStyle='#f0b51e';c.font='700 50px Seoul,"Malgun Gothic",sans-serif';c.fillText(e.exit,40,34,70)})
  write(name,64,256,c=>{
    const chars=Array.from(e.station),pitch=Math.min(42,196/chars.length)
    c.fillStyle='#f5f4ee';c.font='700 '+Math.round(pitch*.86)+'px Seoul,"Malgun Gothic",sans-serif'
    chars.forEach((t,i)=>c.fillText(t,32,18+pitch*(i+.5),56))
    c.font='700 13px Seoul,"Malgun Gothic",sans-serif';c.fillText(e.en,32,238,58)
  })
  s.box('rubber',0,2.42,front+.25,.6,.5,.12,0x26292c)
  s.box(number,0,2.42,front+.185,.56,.45,.006,0xffffff)
  for(const side of [-1,1])s.box(name,side*(e.width/2-.19),1.98,front-.027,.28,1.12,.012,0xffffff)
}

// Body and head of each pillar. The dark kits of Line 9 and of Incheon stand
// on the ground like the black one, Korail's hangs on a pole like the teal one.
const kits={teal:['#1f5a60','#f0b51e',0x1c3c40],black:['#25242b','#f0b51e',0x25242b],blue:['#2456a8','#f0b51e',0x1d3f78],
  grey:['#45484c','#f0b51e',0x45484c],amber:['#575049','#ee8a2a',0xb3b0a9],
  // Incheon Line 1: pale head over sky blue (23512, 18536), its successor with
  // a yellow number (1150, 23991), and the lantern pillars of Songdo (19016, 24858).
  sky:['#5f8fcb','#dedccb',0x5f8fcb],aqua:['#2f9fd0','#f2c62a',0x2f9fd0],plum:['#41343b','#e79a35',0x41343b],
  // Slate all the way up, only the number is yellow (18601, 19015).
  slate:['#46494e','#46494e',0x46494e]} as const
/** Bodies of the four pillars of Incheon Line 1, 128 by 1024. */
function incheonPillar(c:CanvasRenderingContext2D,e:Exit,colour:'sky'|'aqua'|'plum'|'slate'){
  const [paint,cap]=kits[colour],w=128,h=1024
  const text=(t:string,y:number,size:number,color:string,width=w-16)=>{
    c.fillStyle=color;c.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif';c.fillText(t,w/2,y,width)
  }
  const down=(t:string,from:number,to:number,size:number,color:string)=>{
    const chars=Array.from(t),pitch=Math.min(size*1.12,(to-from)/chars.length)
    chars.forEach((k,i)=>text(k,from+pitch*(i+.5),Math.min(size,pitch*.92),color))
    return from+pitch*chars.length
  }
  c.textAlign='center';c.textBaseline='middle'
  c.fillStyle=paint;c.fillRect(0,0,w,h)
  if(colour==='sky'){
    c.fillStyle=cap;c.fillRect(0,0,w,344)
    c.strokeStyle='#2c2e30';c.lineWidth=7;c.beginPath();c.arc(w/2,64,27,.5,Math.PI*2);c.stroke()
    c.beginPath();c.moveTo(w/2-4,64);c.lineTo(w/2+36,64);c.stroke()
    down('지하철',116,330,58,'#2c2e30')
    c.fillStyle='#f4f4ef';c.beginPath();c.arc(w/2,440,40,0,Math.PI*2);c.fill()
    text(e.exit,442,56,paint,60)
    text(e.en,down(e.station,502,900,72,'#f4f4ef')+26,20,'#f4f4ef')
  }else if(colour==='aqua'){
    c.fillStyle=cap;c.fillRect(0,0,w,140);text(e.exit,72,104,'#26282a')
    c.fillStyle='#eef0ee';c.fillRect(0,140,w,330)
    down(e.station,160,460,62,'#26282a')
    c.fillStyle='#eef0ee';c.beginPath();c.arc(w/2,556,38,0,Math.PI*2);c.fill()
    text(e.en,650,20,'#eef0ee')
  }else if(colour==='slate'){
    c.fillStyle='#8f95b8';c.fillRect(42,30,44,46);c.fillRect(36,84,56,6)
    c.fillStyle=paint;c.fillRect(48,40,32,15)
    c.fillStyle='#c9ccce';c.fillRect(18,112,w-36,2)
    text(e.exit,162,84,'#f0b51e')
    text(e.en,down(e.station,214,470,62,'#f0eee8')+28,18,'#d5d8da')
    c.fillStyle='#e9ebea';c.fillRect(26,560,76,34)
    c.fillStyle='#8f9fd4';c.fillRect(20,664,w-40,26)
    c.fillStyle='#3a3d41';for(let y=706;y<h;y+=14)c.fillRect(0,y,w,4)
  }else{
    c.fillStyle=cap;c.fillRect(0,0,w,120)
    c.fillStyle='#2b2426';c.fillRect(38,28,52,46);c.fillRect(32,84,64,7)
    c.fillStyle=cap;c.fillRect(45,38,38,16)
    // The lantern: lit panes between thin frames.
    c.fillStyle='#d9cfae';c.fillRect(0,132,w,168)
    c.fillStyle='#8d7a62';for(const y of [120,176,232,288])c.fillRect(0,y,w,10)
    c.strokeStyle='#f0eee8';c.lineWidth=5;c.beginPath();c.arc(w/2,372,32,0,Math.PI*2);c.stroke()
    text(e.exit,374,44,'#f0eee8',48)
    text(e.en,down(e.station,424,900,64,'#f0eee8')+24,20,'#f0eee8')
  }
}
const arms=new Set(shapes.arm.flatMap(row=>{const [station,...exits]=row.split(' ');return exits.map(n=>station+'/'+n)}))
/** Blue name sign that reaches over open steps from one dark post, as at
 * Siheung City Hall (photographs 27267, 19328). Sizes are estimates. */
function armSign(b:Batch,e:Exit,s:Site,side:number,key:string){
  const front=-e.length/2,u=-side*(e.width/2+.12),dark=0x4a4d50,y=Math.min(0,s.ground(u,front+.3)),long=2.5
  s.box('paint',u,(y+2.95)/2,front+.3,.2,2.95-y,.24,dark)
  s.box('paint',u+side*long/2,2.93,front+.3,long,.07,.2,dark)
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(640,112,(c,w,h)=>{
    c.fillStyle='#2456a8';c.fillRect(0,0,w,h);c.textAlign='center';c.textBaseline='middle'
    c.fillStyle='#8fc31f';c.beginPath();c.arc(62,h/2,32,0,Math.PI*2);c.fill()
    const text=(t:string,x:number,y:number,size:number,width:number,weight=700)=>{
      c.fillStyle='#f5f7fa';c.font=weight+' '+size+'px Seoul,"Malgun Gothic",sans-serif';c.fillText(t,x,y,width)
    }
    text('서해선',62,h/2+1,17,56);text(e.station,232,h/2+2,56,230);text(e.en,432,h/2+2,20,150,500)
    text('출입구',538,h/2+2,18,50,500);text(e.exit,600,h/2+3,64,50)
  }))
  b.ownSign(key)
  s.box(key,u+side*long/2,2.65,front+.3,long-.1,.44,.1,0xffffff)
}
/** Free-standing exit pillar with a yellow head beside the mouth. Korail
 * stations of the Ilsan, Gwacheon and Ansan lines have the blue one. */
export function exitPole(b:Batch,e:Exit,s:Site,colour:keyof typeof kits,key:string){
  const [left,right,ahead]=e.apron,front=-e.length/2
  let u=0,v=front+.45
  // Someone who walks in has the local +u on the left.
  if(right>=.95&&!(left>=.95&&poleSides.get(e.station+'/'+e.exit)==='right'))u=e.width/2+.55
  else if(left>=.95)u=-e.width/2-.55
  else if(ahead>=1.6){u=e.width/2-.24;v=front-Math.min(ahead-.4,2.8)}
  else return false
  // The pillar of the glass dome stands outside, by its front steps.
  if(shapes.dome.includes(e.station+' '+e.exit)){u=-4.5;v=front-3.2}
  const black=colour!=='teal'&&colour!=='blue',[paint,cap,solid]=kits[colour]
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(128,colour==='amber'?704:black?1024:640,(c,w,h)=>{
    const text=(t:string,y:number,size:number,color:string,width=w-16)=>{
      c.fillStyle=color;c.font='700 '+size+'px Seoul,"Malgun Gothic",sans-serif';c.fillText(t,w/2,y,width)
    }
    if(colour==='sky'||colour==='aqua'||colour==='plum'||colour==='slate')return incheonPillar(c,e,colour)
    c.fillStyle=paint;c.fillRect(0,0,w,h)
    c.textAlign='center';c.textBaseline='middle'
    const head=black?128:190
    c.fillStyle=cap;c.fillRect(0,0,w,head)
    // A plain front view of a train.
    c.fillStyle='#26272a';c.fillRect(36,24,56,60);c.fillRect(30,94,68,7)
    c.fillStyle=cap;c.fillRect(44,36,40,20);c.fillRect(44,67,9,8);c.fillRect(75,67,9,8)
    if(colour==='amber')text(e.exit,196,84,'#f3efe6')
    else if(black){text(e.exit,188,84,'#f0b51e');text('EXIT',252,25,'#f0eee8')}
    else text(e.exit,146,72,'#26272a')
    const name=Array.from(e.station),top=colour==='amber'?282:black?320:222,room=black?330:300,pitch=Math.min(74,room/name.length)
    name.forEach((t,i)=>text(t,top+pitch*(i+.5),Math.min(64,pitch*.92),'#f5f4ee'))
    text(e.en,top+pitch*name.length+30,20,'#f5f4ee')
  }))
  b.ownSign(key)
  if(arms.has(e.station+'/'+e.exit))armSign(b,e,s,Math.sign(u)||1,key+' arm')
  const y=s.ground(u,v)
  if(colour==='amber'){
    // Pale stone up to the printed half, taller than the roofs (19302, 27257).
    s.box('base',u,y+1.12,v,.44,2.24,.44,solid)
    s.box(key,u,y+3.4,v,.455,2.4,.455,0xffffff)
    s.box('rubber',u,y+4.62,v,.47,.05,.47,0x4b4640)
  }else if(black){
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
