import type {Platform} from '../../course.ts'
import {PI,random,type Batch} from '../geometry.ts'

const panel=0xe6e7e4,stripe=0xa49d90,pane=0x2b4a52,dark=0x23343d,line=0xc3c6c4

// OSM building outline, 84 by 35 m, beside the Bokjeong-bound platform.
// t runs towards Sanseong and q away from the centre of the tracks.
// Elevations are estimated from the visits of December 2021 and January
// 2022: a leaning panelled block at the Sanseong end and a concave glass
// front towards Bokjeong, both carried on round columns.
const back=12.5,near=-49,far=31,lean=4.4,split=-1,under=2.35
const front=(t:number)=>33+13*((t+7)/42)**2
const roof=(t:number)=>13.7+(t-near)*.0225

export function namwiryeHall(b:Batch,st:Platform,center:number,name?:string){
  const dir=b.course.dir,at=(t:number)=>st.d+t*dir,x=(q:number)=>center+dir*q
  const p=(t:number,q:number,y:number)=>b.coord(at(t),x(q),y)
  const top=(q:number,t:number)=>p(t,q,roof(t))
  const n=20,seg=(i:number)=>near+(far-near)*i/n
  /** A band on the curved front, kept a little proud of the wall. */
  const band=(key:string,from:number,to:number,low:number,high:number,color:number,proud=0)=>{
    const parts=Math.max(1,Math.ceil((to-from)/4))
    for(let i=0;i<parts;i++){
      const u=from+(to-from)*i/parts,v=from+(to-from)*(i+1)/parts
      const lift=(t:number,y:number)=>Math.min(y,roof(t))
      b.quad(key,p(u,front(u)+proud,low),p(v,front(v)+proud,low),p(v,front(v)+proud,lift(v,high)),p(u,front(u)+proud,lift(u,high)),color)
    }
  }

  for(let i=0;i<n;i++){
    const u=seg(i),v=seg(i+1)
    b.quad('base',top(back,u),top(back,v),top(front(v),v),top(front(u),u),0xb9bcba)
    b.quad('base',p(u,back,under),p(v,back,under),p(v,front(v),under),p(u,front(u),under),0x5c6163)
    // The platform hall opens through the lower back wall.
    const low=u<13&&v>-13?7.6:under
    b.quad('base',p(u,back,low),p(v,back,low),top(back,v),top(back,u),panel)
  }
  // Curtain wall between the white sill and the parapet.
  band('base',near,far,under,4.55,panel)
  band('paint',near,split,4.55,11.3,pane)
  band('base',near,split,11.3,20,panel)
  band('base',split,far,4.55,20,panel)
  for(let t=near;t<split;t+=2.35)b.rod('base',p(t,front(t)+.05,4.5),p(t,front(t)+.05,11.35),.05,0x7f9aa5,.09)
  for(const y of [6.8,9.05])for(let t=near;t<split-.1;t+=4){
    const v=Math.min(split,t+4)
    b.rod('base',p(t,front(t)+.05,y),p(v,front(v)+.05,y),.045,0x7f9aa5,.08)
  }

  // Large-format joints and the scattered buff panels.
  for(let y=5.9;y<14.6;y+=1.35)for(let t=split;t<far;t+=4){
    const v=Math.min(far,t+4)
    if(y>roof(t)-.2)continue
    b.rod('base',p(t,front(t)+.015,y),p(v,front(v)+.015,y),.012,line,.03)
  }
  const rng=random(821)
  for(let i=0;i<24;i++){
    const row=i%8,y=2.95+row*1.35,t=split+2+rng()*25,l=2.6+rng()*5.2
    if(row===6&&t<21)continue
    band('base',t,Math.min(far-.3,t+l),y,y+.52,stripe,.03)
  }
  for(let i=0;i<5;i++)band('base',near+3+i*9.3,near+6+i*9.3+rng()*2,12.3,12.7,stripe,.03)
  // Shaded balcony below the name on the road side.
  band('paint',5,19,10.55,12.6,dark,.04)
  for(let t=5;t<=19;t+=3.5)b.rod('base',p(t,front(t)+.1,10.5),p(t,front(t)+.1,12.65),.28,panel,.32)

  end(b,p)
  // Rear corner towards Bokjeong and the lift head above the roof.
  b.quad('base',p(near,back,under),p(near,front(near),under),p(near,front(near),roof(near)),p(near,back,roof(near)),panel)
  b.quad('paint',p(near-.03,front(near)-13,4.55),p(near-.03,front(near)-.4,4.55),p(near-.03,front(near)-.4,11.3),p(near-.03,front(near)-13,11.3),pane)
  b.box('base',at(1),x(front(1)-6),roof(1)+1.6,5.4,3.2,4.6,panel)
  for(let i=0;i<n;i++){
    const u=seg(i),v=seg(i+1)
    for(const h of [.55,1.05])b.rod('steel',p(u,front(u)-.3,roof(u)+h),p(v,front(v)-.3,roof(v)+h),.02,0xb5babb)
    b.rod('steel',p(u,front(u)-.3,roof(u)),p(u,front(u)-.3,roof(u)+1.05),.02,0xb5babb)
  }

  // Set-back ground floor, columns and the covered stair to exit 3.
  for(let i=0;i<n;i++){
    const u=seg(i),v=seg(i+1),glazed=v<=split
    b.quad(glazed?'paint':'base',p(u,front(u)-7,-3.4),p(v,front(v)-7,-3.4),p(v,front(v)-7,under),p(u,front(u)-7,under),glazed?0x35555f:0xc6c7c3)
  }
  for(let t=near+2;t<far;t+=8.3){
    const q=front(t)-1.35
    b.pole('base',at(t),x(q),(under-3.4)/2,.47,under+3.4,0xdadbd8)
  }
  // The end over the car park shelters a panelled wall with service doors.
  const inner=far-3.2,reach=front(far)-7,ground=(q0:number,q1:number,y0:number,y1:number,color:number,key='base',out=0)=>
    b.quad(key,p(inner+out,q0,y0),p(inner+out,q1,y0),p(inner+out,q1,y1),p(inner+out,q0,y1),color)
  ground(back,reach,-3.4,under,0xd9dad6)
  for(const y of [-2,-.6,.8])b.rod('base',p(inner+.012,back,y),p(inner+.012,reach,y),.012,line,.03)
  ground(back+4.2,back+5.3,-3.4,-1.1,0x8f979a,'paint',.03)
  ground(back+7.2,back+9.6,-3.4,-.6,0x9aa1a3,'paint',.03)
  for(const q of [back+1.6,back+10.4,back+18.6])b.pole('base',at(far-1.1),x(q),(under-3.4)/2,.47,under+3.4,0xdadbd8)
  if(name)b.face(name,at(far+lean*.95+.12),x(back+5.6),14.2,8.4,1.68,dir>0?PI:0)
  stair(b,p,(t,low,high,y)=>b.box('cement',at(t),x((low+high)/2),y,high-low,.15,.66,0xb4b5b1))
}

/** The end wall leans out over the car park, with one tall window. */
function end(b:Batch,p:(t:number,q:number,y:number)=>ReturnType<Batch['coord']>){
  const h=roof(far+lean),lead=(y:number)=>far+lean*(y-under)/(h-under)
  const f=front(far),fh=front(far+lean)-.6
  const edge=(y:number)=>f+(fh-f)*(y-under)/(h-under)
  b.quad('base',p(far,back,under),p(far,f,under),p(far+lean,fh,h),p(far+lean,back,h),panel)
  b.quad('base',p(far,f,under),p(far,f,under),p(far+lean,fh,h),p(far,f,roof(far)),panel)
  b.quad('base',p(far,back,under),p(far,back,under),p(far+lean,back,h),p(far,back,roof(far)),panel)
  b.quad('base',p(far,back,roof(far)),p(far+lean,back,h),p(far+lean,fh,h),p(far,f,roof(far)),0xb9bcba)
  const face=(q:number,y:number,out:number)=>p(lead(y)+out,q,y)
  const l=back+10.6,r=back+21.4
  b.quad('paint',face(l,5.1,.05),face(r,5.1,.05),face(r,12.7,.05),face(l,12.7,.05),0x25393f)
  for(let i=0;i<=5;i++){const q=l+(r-l)*i/5;b.rod('base',face(q,5.1,.08),face(q,12.7,.08),.03,0x73858b,.06)}
  for(const y of [5.1,7,8.9,10.8,12.7])b.rod('base',face(l,y,.08),face(r,y,.08),.03,0x73858b,.06)
  for(let y=3.5;y<h-.3;y+=1.35)for(const [u,v] of y>5&&y<12.7?[[back,l],[r,edge(y)]]:[[back,edge(y)]])
    b.rod('base',face(u,y,.012),face(v,y,.012),.012,line,.03)
  const rng=random(1218)
  for(let i=0;i<14;i++){
    const y=3.05+(i%8)*1.35,left=i%2===0,w=2+rng()*4.4
    if(y>h-1)continue
    const q=left?back+.8+rng()*(8.8-w):r+.9+rng()*Math.max(.2,edge(y)-r-w-1.8)
    b.quad('base',face(q,y,.03),face(q+w,y,.03),face(q+w,y+.46,.03),face(q,y+.46,.03),stripe)
  }
}

function stair(b:Batch,p:(t:number,q:number,y:number)=>ReturnType<Batch['coord']>,tread:(t:number,low:number,high:number,y:number)=>void){
  const low=20,high=5,rise=(t:number)=>-2.1+(low-t)*(4.55+2.1)/(low-high)
  const q0=front(12)+.5,q1=q0+3.5
  for(const q of [q0,q1]){
    b.quad('base',p(low,q,rise(low)-.5),p(high,q,rise(high)-.5),p(high,q,rise(high)+1),p(low,q,rise(low)+1),panel)
    b.quad('glass',p(low,q,rise(low)+1),p(high,q,rise(high)+1),p(high,q,rise(high)+1.7),p(low,q,rise(low)+1.7),0x9fc0c4)
    b.quad('base',p(low,q,rise(low)+3.1),p(high,q,rise(high)+3.1),p(high,q,rise(high)+3.9),p(low,q,rise(low)+3.9),panel)
    b.quad('base',p(high,q,rise(high)-.5),p(split-3,q,rise(high)-.5),p(split-3,q,rise(high)+1),p(high,q,rise(high)+1),panel)
    b.quad('base',p(high,q,rise(high)+3.1),p(split-3,q,rise(high)+3.1),p(split-3,q,rise(high)+3.9),p(high,q,rise(high)+3.9),panel)
    for(const t of [low-.3,high,split-3])b.rod('base',p(t,q,rise(Math.max(high,t))-.4),p(t,q,rise(Math.max(high,t))+3.4),.24,panel,.4)
  }
  for(const [y,color] of [[-.45,0x8b8e8d],[3.9,0xc9ccca],[3.12,0xd6d8d5]]){
    b.quad('base',p(low,q0,rise(low)+y),p(high,q0,rise(high)+y),p(high,q1,rise(high)+y),p(low,q1,rise(low)+y),color)
    b.quad('base',p(high,q0,rise(high)+y),p(split-3,q0,rise(high)+y),p(split-3,q1,rise(high)+y),p(high,q1,rise(high)+y),color)
  }
  for(let i=0;i<24;i++){
    const t=low-(i+.5)*(low-high)/24
    tread(t,q0+.1,q1-.1,rise(t))
  }
  for(const t of [high-.6,split-2.6])b.rod('base',p(t,q1-.5,-3),p(t,q1-.5,rise(high)-.4),.34,0xdadbd8,.68)
}
