import * as T from 'three'
import {canvasMap} from '../materials.ts'
import type {Batch} from '../geometry.ts'
import form from '../../seoul/exit-form.json' with {type:'json'}

// Street furniture read from photographs of each exit. Exits that are not
// listed keep the plain shape. Sources in docs/seoul-exit-form.md.
type Exit={node:string,station:string,exit:string,en:string,width:number,length:number,apron:number[]}
const sets={teal:new Set(form.teal),black:new Set(form.black),blue:new Set(form.blue),slope:new Set(form.slope),stone:new Set(form.stone),iron:new Set(form.iron),cap:new Set(form.cap),pier:new Set(form.pier)}
export type ExitForm=Readonly<{pole?:'teal'|'black'|'blue',slope:boolean,stone:boolean,iron:boolean,cap:boolean,pier:boolean}>
export function exitForm(e:{station:string,exit:string}):ExitForm{
  const id=e.station+'/'+e.exit
  return {pole:sets.teal.has(id)?'teal':sets.black.has(id)?'black':sets.blue.has(id)?'blue':undefined,slope:sets.slope.has(id),stone:sets.stone.has(id),iron:sets.iron.has(id),cap:sets.cap.has(id),pier:sets.pier.has(id)}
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
    s.box('granite',u,.72,v,.4,1.44,.46,0xb3b0a9)
    s.box('granite',u,1.47,v,.31,.07,.36,0xa9a69f)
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
