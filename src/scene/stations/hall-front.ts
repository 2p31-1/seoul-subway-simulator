import {HALF,PI,random,type Batch} from '../geometry.ts'
import type {Hall} from './gyeongin-halls.ts'

/** Street front below a hall over the tracks: glazed bays between piers, and
 *  doors under a blue name band in the middle bays. Soyosan (#25122), Deokgye
 *  (#24936), Seokgye (#28298), Baegun (#25133) and Singil (#24478).
 *  `x` is the wall and s points to the street. */
export function hallFront(b:Batch,a:number,z:number,x:number,s:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,high=1.2,mid=(a+z)/2,n=Math.max(1,Math.floor((z-a-3)/4.6))
  b.sweep('cement',a+.6,z-.6,[[x+s*.06,low-.5],[x+s*.06,low+.02]],0x8f8c85,2.4,8,axis)
  for(let i=0;i<=n;i++){
    const d=mid+(i-n/2)*4.6
    b.box('front-panel',d,axis(d)+x+s*.06,(low+high)/2,.24,high-low,.62,hall.wall)
  }
  // A door bay lies on the centre line of the front.
  const centre=n%2?mid:mid+2.3
  for(let i=0;i<n;i++){
    const d=mid+(i-(n-1)/2)*4.6,q=axis(d)+x+s*.05,door=Math.abs(d-centre)<.1
    for(const y of [low+.05,high-.05,...door?[low+2.2]:[low+.75]])b.box('steel',d,q,y,.09,.08,3.98,0x9ba1a3)
    for(const o of door?[-1.96,-1.2,0,1.2,1.96]:[-1.96,-.66,.66,1.96])b.box('steel',d+o,q,(low+high)/2,.09,high-low,.07,0x9ba1a3)
    if(door)for(const o of [-.12,.12])b.box('steel',d+o,q+s*.08,low+1.05,.03,.5,.03,0xd7dbdc)
  }
  if(hall.portal&&hall.portal.crown!=='barrel'){portal(b,centre,axis(centre)+x,s,low,hall.portal,band);return}
  if(!band)return
  const q=axis(centre)+x+s*1.12
  b.box('paint',centre,q,2.36,.16,1.02,8.2,0xb9bebf)
  b.face(band,centre,q+s*.092,2.36,8.06,.94,s*HALF)
}

/** Porch in front of the doors: two piers, a lintel with the name band and a
 *  crown. Jungdong (#25332, #30891) has a mint arch, Onsu (#28296, #28299) a tiled
 *  gable. The depth and the width are estimates. */
function portal(b:Batch,d:number,x:number,s:number,low:number,{paint,crown,fill}:NonNullable<Hall['portal']>,band?:string){
  // Onsu spans three bays with pink piers at the ends.
  const onsu=crown==='gable',deep=3.4,half=onsu?6.5:4.75,under=1.55,top=2.75,q=x+s*deep
  const key=crown==='arch'?'base':'front-panel'
  for(const k of [-1,1]){
    b.box(key,d+k*half,q-s*.32,(low+under)/2,.62,under-low,.74,onsu?0xcfab9c:paint)
    b.box('base',d+k*half,q-s*.32,low+.12,.68,.24,.8,0x4a4643)
  }
  b.box(key,d,q-s*.3,(under+top)/2,.6,top-under,half*2+.74,paint)
  for(const k of [-1,1])b.box(key,d+k*(half+.07),x+s*(deep-.6)/2,(under+top)/2,deep-.6,top-under,.6,paint)
  b.box('base',d,x+s*deep/2,top+.07,deep+.16,.14,half*2+.9,0x9d9a93)
  b.box('base',d,x+s*deep/2,low-.02,deep+.3,.06,half*2+.9,0x9a958b)
  b.box('base',d,x+s*deep/2,under-.03,deep-.5,.06,half*2-.6,0xc9c5ba)
  for(const k of [-2.6,0,2.6])b.box('lamp',d+k,x+s*deep/2,under-.075,.9,.04,.3,0xfff4dd)
  // The way in is open: a dim recess with the first steps to the hall.
  const inner=x+s*.16
  b.box('base',d,inner,(low+under)/2,.1,under-low,half*2-.74,onsu?0xaea9a1:0x35312e)
  // A teal booth hides the stairs (#28296).
  if(onsu){
    b.box('base',d+1.3,x+s*1.1,(low+under)/2,1.9,under-low-.1,4.6,0x3aa7ad)
    b.box('steel',d+1.1,x+s*2.07,low+1.75,.05,.95,1.7,0x23507a)
    b.box('base',d-3.6,x+s*.24,(low+under)/2-.3,.08,under-low-.7,2.6,0x35312e)
  }else for(let i=0;i<9;i++){
    const rise=.17*(i+1)
    b.box('granite',d+(i-1.5)*.32,x+s*1.15,low+rise/2,1.7,rise,.34,0x9c9890)
  }
  if(!onsu)b.rod('steel',b.coord(d-.6,x+s*2.05,low+1),b.coord(d+2.1,x+s*2.05,low+2.4),.03,0xc7ccce)
  // The crown is an extruded outline standing on the lintel.
  const n=crown==='gable'?2:12,r=onsu?3.3:2.35,rise=onsu?2.9:2.35
  const at=(i:number,k:number)=>crown==='gable'?[d+(i-1)*r*k,top+.14+(i===1?rise*k:0)] as const
    :[d-r*k*Math.cos(Math.PI*i/n),top+.14+rise*k*Math.sin(Math.PI*i/n)] as const
  const back=q-s*.62
  for(const [face,k,colour,mat] of [[q,1,paint,key],[q+s*.02,.72,fill,'base']] as const)for(let i=0;i<n;i++){
    if(crown==='gable'&&k<1)continue
    const [u0,y0]=at(i,k),[u1,y1]=at(i+1,k),foot=top+.14
    const p=[b.coord(u0,face,foot),b.coord(u1,face,foot),b.coord(u1,face,y1),b.coord(u0,face,y0)] as const
    if(s>0)b.quad(mat,p[0],p[1],p[2],p[3],colour,2.4)
    else b.quad(mat,p[1],p[0],p[3],p[2],colour,2.4)
  }
  for(let i=0;i<n;i++){
    const [u0,y0]=at(i,1),[u1,y1]=at(i+1,1)
    b.quad('base',b.coord(u0,q,y0),b.coord(u1,q,y1),b.coord(u1,back,y1),b.coord(u0,back,y0),paint,2.4)
    b.quad('base',b.coord(u1,q,y1),b.coord(u0,q,y0),b.coord(u0,back,y0),b.coord(u1,back,y1),paint,2.4)
  }
  for(let i=0;i<n;i++){
    const [u0,y0]=at(i,1),[u1,y1]=at(i+1,1),foot=top+.14
    const p=[b.coord(u0,back,foot),b.coord(u1,back,foot),b.coord(u1,back,y1),b.coord(u0,back,y0)] as const
    if(s>0)b.quad(key,p[1],p[0],p[3],p[2],paint,2.4)
    else b.quad(key,p[0],p[1],p[2],p[3],paint,2.4)
  }
  if(band)b.face(band,d,q+s*.012,(under+top)/2,8.06,.94,s*HALF)
}

/** How far the street front of Juan stands out from its mapped outline, which
 *  is straight. The front in the photos (#19391, #25136) is bowed over its whole
 *  length; the depth is an estimate. `u` runs from -1 to 1 along the front. */
export const juanBulge=(u:number)=>.4+8.6*(1-u*u)
/** Bowed front of Juan: blank panels, a band of glass under wide eaves and a
 *  strip of windows with a brown frame towards one end `k`. */
export function juanFront(b:Batch,a:number,z:number,x:number,s:number,k:number,hall:Hall,axis:(d:number)=>number){
  const low=-1.7,top=hall.top,sill=top-3.7,head=top-.55,n=24,mid=(a+z)/2,half=(z-a)/2
  const at=(u:number,y:number,q=0)=>b.coord(mid+u*half,axis(mid+u*half)+x+s*(juanBulge(u)+q),y)
  const wall=(key:string,u:number,v:number,y0:number,y1:number,color:number,q=0,tile?:number)=>{
    if(s<0)[u,v]=[v,u]
    b.quad(key,at(u,y0,q),at(v,y0,q),at(v,y1,q),at(u,y1,q),color,tile)
  }
  const eave=(u:number)=>2.7-.5*Math.abs(u)
  for(let i=0;i<n;i++){
    const u=-1+2*i/n,v=u+2/n,m=(u+v)/2
    wall('front-panel',u,v,low,sill,hall.wall,0,2.4)
    wall('steel',u,v,sill,head,hall.glass)
    wall('front-panel',u,v,head,top,hall.wall,0,2.4)
    b.rod('steel',at(u,sill,.03),at(u,head,.03),.06,0xc6cbc7)
    b.rod('steel',at(u,sill+1.05,.03),at(v,sill+1.05,.03),.045,0xc6cbc7)
    b.rod('steel',at(m,sill,.03),at(m,head,.03),.04,0xc6cbc7)
    if(m*k>.5){
      wall('base',u,v,sill-3.5,sill-2.3,0x8d5a48,.03)
      wall('steel',u,v,sill-3.36,sill-2.44,hall.glass,.05)
      b.rod('steel',at(u,sill-3.4,.06),at(u,sill-2.4,.06),.05,0x8d5a48)
    }
    // Eaves: soffit, fluted edge and the sheet over them.
    const [p,q]=s>0?[u,v]:[v,u]
    b.quad('base',at(q,top-.08),at(p,top-.08),at(p,top+.02,eave(p)),at(q,top+.02,eave(q)),0xa8a59b)
    b.quad('base',at(p,top+.02,eave(p)),at(q,top+.02,eave(q)),at(q,top+.86,eave(q)),at(p,top+.86,eave(p)),0xc4bdb0)
    b.quad('base',at(p,top+.86,eave(p)),at(q,top+.86,eave(q)),b.coord(mid+q*half,axis(mid+q*half)+x-s*3,top+.62),b.coord(mid+p*half,axis(mid+p*half)+x-s*3,top+.62),hall.roof)
    for(const w of [u,m])b.rod('base',at(w,top+.02,eave(w)+.03),at(w,top+.86,eave(w)+.03),.07,0xa79d90)
  }
  for(const u of [-1,1]){
    const back=(y:number,q=0)=>b.coord(mid+u*half,axis(mid+u*half)+x-s*3+s*q,y),faces=u*s>0
    const end=(key:string,y0:number,y1:number,q:number,color:number)=>{
      const p=[at(u,y0,q),back(y0),back(y1),at(u,y1,q)] as const
      if(faces)b.quad(key,p[0],p[1],p[2],p[3],color,2.4)
      else b.quad(key,p[1],p[0],p[3],p[2],color,2.4)
    }
    end('front-panel',low,top,0,hall.wall)
    end('base',top+.02,top+.74,eave(u),0xc4bdb0)
  }
}

/** Corner porch of Bugae at the end of the hall towards Incheon (#18974,
 *  #28226, #25331): open to the street and along the tracks, with brown stone
 *  piers, a blue band round the slab and a glazed barrel over it. The covered
 *  stairs start behind it. Width, depth and height are estimates. `end` is the
 *  end wall, `way` the running sense away from it. */
export function bugaePorch(b:Batch,end:number,way:number,x:number,s:number,wide:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,under=2.35,top=3.55,deep=8.4,{paint,fill}=hall.portal!,blue=0x1f5fb4
  const D=(t:number)=>end+way*t,X=(t:number,u:number)=>axis(D(t))+x-s*u
  const m=wide/2
  b.box('base',D(deep/2),X(deep/2,m),low-.02,wide+.5,.06,deep+.4,0x9a958b)
  // Piers at the street corner, by the hall and at the end of the inner wall.
  for(const [t,u] of [[deep-.45,.45],[.5,.45],[deep-.45,wide-.45]] as const){
    b.box('front-panel',D(t),X(t,u),(low+under)/2,.9,under-low,.9,paint)
    b.box('base',D(t),X(t,u),low+.14,.98,.28,.98,0x4a4643)
  }
  b.box('front-panel',D(deep/2),X(deep/2,wide-.2),(low+under)/2,.3,under-low,deep-.9,paint)
  // Slab with the band on the two open sides.
  b.box('base',D(deep/2),X(deep/2,m),(under+top)/2,wide+.3,top-under,deep+.3,0xc3bdb2)
  b.box('paint',D(deep+.17),X(deep,m),(under+top)/2-.12,wide+.34,.72,.06,blue)
  b.box('paint',D(deep/2),X(deep/2,-.17),(under+top)/2-.12,.06,.72,deep+.34,blue)
  if(band)b.face(band,D(deep+.215),X(deep,m),(under+top)/2-.12,6.1,.71,way>0?PI:0)
  b.box('base',D(deep/2),X(deep/2,m),under-.03,wide-.8,.06,deep-.6,0x5d6468)
  for(let t=1.4;t<deep;t+=2.2)b.box('steel',D(t),X(t,m),under-.16,wide-.9,.2,.16,0x7b8184)
  for(const u of [m-1.8,m+1.8])b.box('lamp',D(deep/2),X(deep/2,u),under-.28,.16,.05,1.3,0xfff4dd)
  // Dim shaft with the first steps of the stairs and their middle rail.
  b.box('base',D(.06),X(0,m),(low+under)/2,wide-1.2,under-low,.08,0x2c2f31)
  for(let i=0;i<14;i++){
    const rise=.17*(i+1),t=4.7-i*.33
    b.box('granite',D(t),X(t,m-.5),low+rise/2,wide-3,rise,.34,0x9c9890)
  }
  for(const u of [1.1,m-.5,wide-2.1])b.rod('steel',b.coord(D(4.8),X(4.8,u),low+1),b.coord(D(.3),X(.3,u),low+3.3),.035,0xc7ccce)
  // Barrel over the slab, with a fan of glazing bars facing along the tracks.
  const r=2.7,n=12,sheet=(i:number,t:number)=>b.coord(D(t),X(t,m-r*Math.cos(PI*i/n)),top+r*Math.sin(PI*i/n))
  for(let i=0;i<n;i++){
    const p=[sheet(i,.1),sheet(i+1,.1),sheet(i+1,deep-.5),sheet(i,deep-.5)] as const
    b.quad('base',p[0],p[1],p[2],p[3],fill);b.quad('base',p[3],p[2],p[1],p[0],fill)
    const c=b.coord(D(deep-.55),X(deep-.55,m),top),u=sheet(i,deep-.55),v=sheet(i+1,deep-.55)
    b.quad('base',c,u,v,c,0xc9d2d4);b.quad('base',c,v,u,c,0xc9d2d4)
    b.rod('paint',sheet(i,deep-.48),sheet(i+1,deep-.48),.07,0xe6e8e6)
    const half=(j:number)=>b.coord(D(deep-.48),X(deep-.48,m-r*.5*Math.cos(PI*j/n)),top+r*.5*Math.sin(PI*j/n))
    b.rod('paint',half(i),half(i+1),.04,0xe6e8e6)
    if(i%2===0&&i)b.rod('paint',b.coord(D(deep-.48),X(deep-.48,m),top),sheet(i,deep-.48),.04,0xe6e8e6)
  }
}

/** Street stairs under a glazed barrel, running down beside the building:
 *  Sinimun (#18967), Hankuk Univ. of Foreign Studies (#18968), Wolgye
 *  (#20242), Baegun (#18975, #25335), Dohwa (#18943, #18945), Ganseok (#18554,
 *  #18942) and Juan (#19391, #25958). `top` is the
 *  upper end, `way` the running sense downhill. */
export function barrelStair(b:Batch,top:number,way:number,x:number,s:number,high:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const inner=.3,outer=3.9,low=-1.7,half=(outer-inner)/2,middle=(outer+inner)/2
  const flights=3,steps=Math.round((high-low)/flights/.168),rise=(high-low)/flights/steps,go=.3,rest=1.5
  const at=(t:number,u:number,y:number)=>b.coord(top+way*t,axis(top+way*t)+x+s*u,y)
  // Sheets and side walls are seen from the street and from the stairs.
  const both=(key:string,p:ReturnType<typeof at>[],color:number,tile?:number)=>{
    b.quad(key,p[0],p[1],p[2],p[3],color,tile);b.quad(key,p[3],p[2],p[1],p[0],color,tile)
  }
  // Nodes of the walking line, from the landing at the hall downwards.
  const nodes:[number,number][]=[[0,high],[1.6,high]]
  for(let k=0;k<flights;k++){
    const [t,y]=nodes[nodes.length-1]
    for(let i=0;i<steps;i++)b.box('granite',top+way*(t+(i+.5)*go),axis(top+way*(t+(i+.5)*go))+x+s*middle,y-(i+1)*rise-.02+rise/2,outer-inner-.3,rise,go+.02,0xb7b3aa)
    nodes.push([t+steps*go,y-steps*rise])
    if(k<flights-1)nodes.push([t+steps*go+rest,y-steps*rise])
  }
  const arch=Array.from({length:9},(_,i)=>{
    const a=Math.PI*i/8
    return [middle-half*Math.cos(a),2.2+1.15*Math.sin(a)] as const
  })
  const frame=0xdde1dd
  const rib=(t:number,y:number,r=.045)=>{
    for(let i=1;i<arch.length;i++)b.rod('paint',at(t,arch[i-1][0],y+arch[i-1][1]),at(t,arch[i][0],y+arch[i][1]),r,frame)
    for(const u of [inner,outer])b.rod('paint',at(t,u,y-.25),at(t,u,y+2.2),r,frame)
  }
  // Juan (#19391): every second sheet of the tube is nearly black.
  let sheet=0
  for(let k=1;k<nodes.length;k++){
    const [p,h]=nodes[k-1],[q,g]=nodes[k],n=Math.max(1,Math.round((q-p)/1.7))
    for(let j=0;j<n;j++){
      const roof=hall.oriel!==undefined&&sheet++%2?0x2b3937:hall.porch!
      const t0=p+(q-p)*j/n,t1=p+(q-p)*(j+1)/n,y0=h+(g-h)*j/n,y1=h+(g-h)*(j+1)/n
      for(let i=1;i<arch.length;i++)both('steel',[at(t0,arch[i-1][0],y0+arch[i-1][1]),at(t1,arch[i-1][0],y1+arch[i-1][1]),at(t1,arch[i][0],y1+arch[i][1]),at(t0,arch[i][0],y0+arch[i][1])],roof)
      for(const u of [inner,outer]){
        both('front-panel',[at(t0,u,y0-.42),at(t1,u,y1-.42),at(t1,u,y1+.95),at(t0,u,y0+.95)],hall.wall,2.4)
        both('steel',[at(t0,u,y0+.95),at(t1,u,y1+.95),at(t1,u,y1+2.2),at(t0,u,y0+2.2)],roof)
      }
      both('cement',[at(t0,inner,y0-.42),at(t1,inner,y1-.42),at(t1,outer,y1-.42),at(t0,outer,y0-.42)],0x8f8c86,2.4)
      rib(t0,y0)
    }
    if(q-p<2)b.box('granite',top+way*(p+q)/2,axis(top+way*(p+q)/2)+x+s*middle,h-.06,outer-inner-.1,.12,q-p+.06,0xb7b3aa)
    // Two posts carry each landing above the street.
    if(q-p<2&&h>1)for(const u of [inner+.3,outer-.3]){
      const d=top+way*(p+q)/2
      b.box('cement',d,axis(d)+x+s*u,(h-.4-3.4)/2,.42,h-.4+3.4,.42,0xb3b0a8)
    }
  }
  // The upper end is closed; the mouth carries a stouter hoop and the name.
  const [end,foot]=nodes[nodes.length-1]
  both('front-panel',[at(0,inner,high-.42),at(0,outer,high-.42),at(0,outer,high+2.2),at(0,inner,high+2.2)],hall.wall,2.4)
  for(let i=1;i<arch.length;i++)both('steel',[at(0,middle,high+2.2),at(0,middle,high+2.2),at(0,arch[i][0],high+arch[i][1]),at(0,arch[i-1][0],high+arch[i-1][1])],hall.porch!)
  rib(end,foot,.13)
  if(!band)return
  const d=top+way*(end+.02),q=axis(d)+x+s*middle
  b.box('paint',d,q,foot+2.42,3.46,.46,.1,0xb9bebf)
  b.face(band,d+way*.06,q,foot+2.42,3.36,.392,way>0?PI:0)
}

/** Middle of the Jemulpo front (#23351, #24556): a redder wall between two
 *  taller piers, small square windows, and doors under a strip of glass. */
export function frontBlock(b:Batch,d:number,x:number,s:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,half=15,pier=5.4,foot=2.2,q=axis(d)+x,paint=hall.block!
  const top=hall.top+1.1,high=hall.top+2.3,out=1.35
  b.box('front-panel',d,q+s*out/2,(foot+top)/2,out,top-foot,half*2-pier,0xe6ab9c)
  for(const k of [-1,1]){
    const u=d+k*half,face=q+s*(out+.55)
    b.box('front-panel',u,q+s*(out+.55)/2,(low+high)/2,out+.55,high-low,pier,paint)
    b.box('base',u,q+s*(out+.55)/2,high+.09,out+.75,.18,pier+.2,0xe0a595)
    // A plain ring is set in the panels near the top.
    for(let i=0;i<20;i++){
      const at=(j:number)=>b.coord(u+1.45*Math.cos(j*PI/10),face+s*.03,hall.top-1.5+1.45*Math.sin(j*PI/10))
      b.rod('paint',at(i),at(i+1),.035,0x9d5c52)
    }
  }
  const front=q+s*(out+.03)
  for(let i=0;i<4;i++){
    const u=d+(i-1.5)*4.9
    b.box('steel',u,front,hall.top-2.1,.07,1.7,1.9,hall.glass)
    for(const o of [-1,1])b.box('steel',u+o*.98,front+s*.03,hall.top-2.1,.06,1.8,.07,0x9ba1a3)
  }
  b.box('steel',d,front,4.15,.07,1.25,half*2-pier-1.4,hall.glass)
  for(let i=0;i<=9;i++)b.box('steel',d+(i/9-.5)*(half*2-pier-1.4),front+s*.03,4.15,.06,1.25,.07,0x9ba1a3)
  // Eave over the doors with the name.
  b.box('base',d,q+s*2.05,2.55,1.5,.9,half*2-pier-.2,paint)
  if(band)b.face(band,d,q+s*2.812,2.55,7.4,.86,s*HALF)
}

/** Lift shaft of glass between slender posts: Ganseok (#2532, #18554) with a
 *  stepped cap, Hankuk Univ. of Foreign Studies (#18968) with a green one,
 *  Baegun (#25335) level with the roof. Sizes are estimates. */
export function liftTower(b:Batch,d:number,x:number,s:number,hall:Hall,axis:(d:number)=>number){
  const {glass,crown,rise}=hall.lift!,low=-1.7,wide=2.7,high=hall.top+rise,q=axis(d)+x+s*(wide/2+.1)
  b.box('steel',d,q,(low+high)/2,wide-.16,high-low,wide-.16,glass)
  for(const u of [-1,1])for(const v of [-1,1])b.box('paint',d+u*(wide/2-.08),q+v*(wide/2-.08),(low+high)/2,.18,high-low,.18,0xc3c8c6)
  const n=Math.round((high-low)/1.75)
  for(let i=1;i<n;i++)b.box('paint',d,q,low+(high-low)*i/n,wide-.08,.09,wide-.08,0xc3c8c6)
  b.box('cement',d,q,low-.9,wide+.1,2.4,wide+.1,0x9b978f)
  for(let i=0;i<3;i++)b.box('paint',d,q,high+.16+i*.36,wide+.16+i*.18,.24,wide+.16+i*.18,crown)
}

/** Pale blue arches under the brick hall of Ganseok (#2532), on brick piers
 *  for the side that stands clear of the tracks. Bay and rise are estimates. */
export function arcade(b:Batch,a:number,z:number,x:number,s:number,top:number,hall:Hall,axis:(d:number)=>number){
  const n=Math.round((z-a)/7.3),bay=(z-a)/n,wide=.9,low=-1.7,half=bay/2-wide/2
  const under=(u:number)=>top-.35-1.75*(1-Math.sqrt(1-Math.min(1,Math.abs(u)/half)**2))
  for(let i=0;i<n;i++){
    const mid=a+(i+.5)*bay,m=10,at=(j:number,y:number,o=0)=>{const u=-half+2*half*j/m;return b.coord(mid+u,axis(mid+u)+x+s*(.06-o),y)}
    for(let j=0;j<m;j++){
      const p=under(-half+2*half*j/m),q=under(-half+2*half*(j+1)/m)
      b.quad('base',at(j,p),at(j+1,q),at(j+1,top+.1),at(j,top+.1),hall.stripe)
      b.quad('base',at(j,p),at(j+1,q),at(j+1,q,.35),at(j,p,.35),hall.stripe)
    }
  }
  for(let i=0;i<=n;i++){
    const d=Math.min(z-wide/2,Math.max(a+wide/2,a+i*bay)),q=axis(d)+x
    b.box('base',d,q-s*.12,top-1.02,.38,2.24,wide,hall.stripe)
    b.box('front-panel',d,q-s*.3,(low+top-2.1)/2,.75,top-2.1-low,wide,hall.wall)
  }
}

/** Half-round window in a coloured surround above the eaves, Ganseok (#2532);
 *  the top of the one towards exit 1 shows in #18554. */
export function brow(b:Batch,d:number,x:number,s:number,hall:Hall,axis:(d:number)=>number){
  const r=3.1,ring=.85,foot=hall.top-1.1,q=axis(d)+x+s*.32,n=14,paint=hall.brow!
  const at=(i:number,k:number,face=q)=>b.coord(d-k*Math.cos(PI*i/n),face,foot+k*Math.sin(PI*i/n))
  const both=(key:string,p:ReturnType<typeof at>[],color:number)=>{
    b.quad(key,p[0],p[1],p[2],p[3],color)
  }
  for(let i=0;i<n;i++){
    both('steel',[at(i,.02),at(i+1,.02),at(i+1,r),at(i,r)],hall.glass)
    both('paint',[at(i,r,q+s*.1),at(i+1,r,q+s*.1),at(i+1,r+ring,q+s*.1),at(i,r+ring,q+s*.1)],paint)
    both('paint',[at(i,r+ring,q+s*.1),at(i+1,r+ring,q+s*.1),at(i+1,r+ring,q-s*.75),at(i,r+ring,q-s*.75)],paint)
  }
  for(let i=1;i<7;i++)b.rod('paint',at(i*2,.7,q+s*.05),at(i*2,r,q+s*.05),.045,0xe6ded2)
  for(let i=0;i<n;i++)b.rod('paint',at(i,.7,q+s*.05),at(i+1,.7,q+s*.05),.045,0xe6ded2)
  for(const k of [-1,1])b.box('paint',d+k*(r+ring+.75),q+s*.06,foot+.28,.24,.56,2.1,paint)
  b.box('paint',d,q+s*.06,foot-.1,.24,.2,r*2+.4,paint)
}

/** Roofs which are not flat. Onsu (#26100, #28296) carries a red bow along
 *  each front with glazing under it; Sinimun (#18967) a ribbed green hip.
 *  The rises are estimates. */
export function hallRoof(b:Batch,a:number,z:number,l:number,r:number,hall:Hall,axis:(d:number)=>number){
  const foot=hall.top+.34
  if(hall.bow!==undefined){
    const rise=(d:number)=>4.2*Math.sin(PI*Math.max(0,Math.min(1,(d-a)/(z-a))))
    const lift=(d:number,_x:number,y:number)=>foot+(y>50?rise(d)+y-100:0)
    const across=(points:[number,number][],color:number,key='base')=>
      b.sweep(key,a,z,points,color,2.4,3.2,axis,undefined,false,undefined,0,lift)
    across([[l-.9,100],[r+.9,100]],hall.roof)
    for(const [x,s] of [[l,-1],[r,1]]){
      across([[x+s*.05,0],[x+s*.05,100]],hall.glass,'steel')
      across([[x+s*.9,100.1],[x+s*.9,99.05],[x+s*.02,99.05]],hall.bow)
    }
    for(let i=1,n=Math.floor((z-a)/3.4);i<n;i++){
      const d=a+(z-a)*i/n,h=rise(d)
      if(h>1.1)for(const [x,s] of [[l,-1],[r,1]])b.box('base',d,axis(d)+x+s*.09,foot+h/2,.09,h,.14,0xd9d7d1)
    }
  }
  if(hall.hip!==undefined){
    const mid=(a+z)/2,half=Math.min(16,(z-a)/2-1),ridge=foot+(half<16?1.9:2.8),inset=half/2,m=(l+r)/2,at=(u:number,x:number,y:number)=>b.coord(mid+u,axis(mid+u)+x,y)
    const [q0,q1,p0,p1]=[at(-half+inset,m,ridge),at(half-inset,m,ridge),at(-half,l+1,foot),at(half,l+1,foot)]
    const [s0,s1]=[at(-half,r-1,foot),at(half,r-1,foot)]
    for(const p of [[p0,p1,q1,q0],[s1,s0,q0,q1],[s0,p0,q0,q0],[p1,s1,q1,q1]] as const){
      b.quad('base',p[0],p[1],p[2],p[3],hall.hip);b.quad('base',p[3],p[2],p[1],p[0],hall.hip)
    }
    // Standing seams towards both streets.
    for(let i=1;i<20;i++){
      const u=-half+2*half*i/20,top=Math.max(-half+inset,Math.min(half-inset,u)),k=Math.min(1,(half-Math.abs(u))/inset)
      for(const x of [l+1,r-1])b.rod('paint',at(u,x,foot+.04),at(Math.abs(u)>half-inset?u:top,x+(m-x)*k,foot+(ridge-foot)*k+.04),.05,half<16?0x5aa1d8:0x78ab9b)
    }
  }
}

/** Baegun (#25335, #18975): broad steps from the street straight into the
 *  front under a green barrel, and the name on its first hoop. */
export function frontMouth(b:Batch,d:number,x:number,s:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,half=2.5,steps=15,go=.32,rise=.16,q=axis(d)+x,far=steps*go+.9,floor=low+steps*rise
  for(let i=0;i<steps;i++){
    const h=rise*(steps-i)
    b.box('granite',d,q+s*(.9+(i+.5)*go),low+h/2,go+.01,h,half*2-.3,0x9d988f)
  }
  b.box('granite',d,q+s*.45,(low+floor)/2,.9,floor-low,half*2-.3,0x9d988f)
  b.box('base',d,q+s*.04,floor+1.45,.1,2.9,half*2-.5,0x2f3231)
  const spring=floor+1.5,at=(i:number,u:number,k=1)=>b.coord(d-k*half*Math.cos(PI*i/12),q+s*u,spring+k*half*.96*Math.sin(PI*i/12))
  const both=(key:string,p:ReturnType<typeof at>[],color:number)=>{
    b.quad(key,p[0],p[1],p[2],p[3],color);b.quad(key,p[3],p[2],p[1],p[0],color)
  }
  const n=4
  for(let j=0;j<n;j++)for(let i=0;i<12;i++)
    both('steel',[at(i,far*j/n),at(i+1,far*j/n),at(i+1,far*(j+1)/n),at(i,far*(j+1)/n)],hall.mouth!)
  for(let j=0;j<=n;j++)for(let i=0;i<12;i++)b.rod('paint',at(i,far*j/n),at(i+1,far*j/n),j===n?.16:.06,j===n?0x9fb8b0:0xd5dcd8)
  for(const k of [-1,1]){
    b.box('cement',d+k*half,q+s*far/2,(low+floor+.75)/2,far,floor+.75-low,.3,0xaaa69d)
    for(let j=0;j<n;j++)both('steel',[
      b.coord(d+k*half,q+s*far*j/n,floor+.7),b.coord(d+k*half,q+s*far*(j+1)/n,floor+.7),
      b.coord(d+k*half,q+s*far*(j+1)/n,spring),b.coord(d+k*half,q+s*far*j/n,spring)],hall.mouth!)
  }
  if(!band)return
  b.box('paint',d,q+s*(far+.05),spring+.35,.12,.62,4.3,0xb9bebf)
  b.face(band,d,q+s*(far+.12),spring+.35,4.2,.49,s*HALF)
}

/** Arched centre of a street front: Dujeong (#18709) a broad pink segment,
 *  Seonghwan (#19098) a tall grey bay under a green barrel, Seojeongni
 *  (#26605) a cream tower. Wall, large glazed
 *  arch over the doors and the name between them. Sizes are estimates. */
export function archFront(b:Batch,d:number,x:number,s:number,row:NonNullable<Hall['arch']>,axis:(d:number)=>number,glass:number,band?:string,name?:string){
  const {half,spring,rise,paint,roof,deep}=row,low=-1.7,n=16,back=axis(d)+x-s*.4,face=axis(d)+x+s*deep
  const at=(i:number,q:number,k=1)=>[d-half*k*Math.cos(PI*i/n),q,spring+rise*k*Math.sin(PI*i/n)] as const
  const quad=(key:string,p:(readonly [number,number,number])[],color:number,tile?:number)=>{
    const g=p.map(([u,q,y])=>b.coord(u,q,y))
    b.quad(key,g[0],g[1],g[2],g[3],color,tile)
  }
  const sill=row.sill??3.7,head=row.door??sill-1.3,inner=.74
  for(let i=0;i<n;i++){
    const [p,q,u,v]=[at(i,face),at(i+1,face),at(i+1,face,inner),at(i,face,inner)]
    quad('front-panel',[p,q,u,v],paint,2.4)
    const [g,h]=[at(i,face-s*.25,inner),at(i+1,face-s*.25,inner)]
    quad('steel',[[g[0],g[1],sill],[h[0],h[1],sill],h,g],glass)
    quad('base',[at(i,back,1.02),at(i+1,back,1.02),at(i+1,face+s*.35,1.02),at(i,face+s*.35,1.02)],roof)
  }
  // Piers beside the opening, the lintel and the side walls.
  for(const k of [-1,1]){
    b.box('front-panel',d+k*half*(1+inner)/2,face-s*.2,(low+spring)/2,.4,spring-low,half*(1-inner),paint)
    b.box('front-panel',d+k*(half-.15),(back+face)/2,(low+spring)/2,Math.abs(face-back),spring-low,.3,paint)
  }
  const wide=half*2*inner
  b.box('front-panel',d,face-s*.2,(sill+head)/2,.4,sill-head,wide,paint)
  b.box('steel',d,face-s*1.1,(low+head)/2,.08,head-low,wide,0x2f3c40)
  for(let i=0;i<=8;i++){
    const u=d+(i/8-.5)*wide,y=spring+rise*inner*Math.sqrt(Math.max(0,1-(1-i/4)**2))
    b.box('steel',u,face-s*1.04,(low+head)/2,.07,head-low,.07,0x9ba1a3)
    if(i&&i<8)b.box('base',u,face-s*.2,(sill+y)/2,.09,y-sill,.1,0xdfe2de)
  }
  for(const y of [spring,spring+rise*inner*.5]){
    const w=y===spring?wide:wide*Math.sqrt(.75)
    b.box('base',d,face-s*.19,y,.08,.1,w,0xdfe2de)
  }
  // Seonghwan (#19098): beside the bay the wall comes down in steps, each under
  // a quarter round of green glass. Sizes are estimates.
  if(row.steps)for(let i=0;i<row.steps;i++){
    const r=2.5,k=s,u=d+k*(half+i*r),top=8.7-i*1.45,q0=back,q1=face-s*.7
    b.box('front-panel',u+k*r/2,(q0+q1)/2,(low+top)/2,Math.abs(q1-q0),top-low,r,paint)
    for(let j=0;j<6;j++){
      const [p,q]=[j,j+1].map(j=>[u+k*r*Math.sin(j/6*PI/2),top+r*Math.cos(j/6*PI/2)] as const)
      quad('steel',[[p[0],q0,p[1]],[q[0],q0,q[1]],[q[0],q1,q[1]],[p[0],q1,p[1]]],0x2f7a5c)
      quad('steel',[[q[0],q0,q[1]],[p[0],q0,p[1]],[p[0],q1,p[1]],[q[0],q1,q[1]]],0x2f7a5c)
      const fan:(readonly [number,number,number])[]=[[u,q1,top],[p[0],q1,p[1]],[q[0],q1,q[1]],[u,q1,top]]
      quad('steel',fan,glass);quad('steel',[...fan].reverse(),glass)
      if(j%2===0)b.rod('base',b.coord(u,q1+s*.04,top),b.coord(p[0],q1+s*.04,p[1]),.03,0xa9c4b4)
    }
  }
  // Seonghwan (#19098): the blue name board stands over the lintel.
  if(name&&sill-head>2){
    b.box('paint',d,face+s*.1,sill-.7,.2,2.4,6.3,0xc9cdcd)
    b.face(name,d,face+s*.21,sill-.7,6.1,2.2875,s*HALF)
  }
  // Dujeong (#18709, #24570): a flat slab on round posts before the doors, the
  // name board in the glass over it. The size is an estimate.
  if(row.porch){
    const o=face+s*2.1
    b.box('base',d,o,head+.45,4.4,.9,12.4,0xd6cfc8)
    for(const k of [-5.6,-2,2,5.6])b.pole('base',d+k,face+s*3.7,(low+head)/2,.34,head-low,0xb9b2aa)
    if(name){
      b.box('paint',d,face+s*.16,head+2.45,.24,2.4,6.3,0x3d4a63)
      b.face(name,d,face+s*.29,head+2.45,6.1,2.2875,s*HALF)
    }
    if(band)b.face(band,d,face+s*4.32,head+.45,7.06,.82,s*HALF)
    return
  }
  if(!band)return
  b.box('paint',d,face+s*.06,head+.68,.12,.9,7.2,0xb9bebf)
  b.face(band,d,face+s*.125,head+.68,7.06,.82,s*HALF)
}

/** Bowed front of pale panels with a raised middle, Jinwi (#24953, #19096):
 *  glazing in three rows and an open bay with a green glass shaft at the
 *  doors. The bow and the heights are estimates. */
export function bowedFront(b:Batch,d:number,x:number,s:number,half:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,n=16,bulge=2.7,top=hall.top,h=top-low
  const out=(u:number)=>s*(.25+bulge*(1-u*u))
  const at=(u:number,y:number,q=0)=>b.coord(d+u*half,axis(d+u*half)+x+out(u)+s*q,y)
  const quad=(key:string,u:number,v:number,y0:number,y1:number,color:number,q=0,tile?:number)=>{
    b.quad(key,at(u,y0,q),at(v,y0,q),at(v,y1,q),at(u,y1,q),color,tile)
  }
  // Rows of glass: lower and upper edge as shares of the height, reach.
  const rows=[[.05,.33,.62],[.37,.53,.94],[.57,.74,.5]] as const
  for(let i=0;i<n;i++){
    const u=-1+2*i/n,v=u+2/n,m=Math.abs((u+v)/2),crest=top+(m<.62?1.5:.35)
    const bay=m<.2
    let from=bay?low+h*.33:low
    if(bay)quad('base',u,v,low,from,0x8b8e90,-1.6)
    for(const [p,q,reach] of rows){
      // Doors and the recess take the middle of the lowest row.
      if(m>reach||p<.1&&bay)continue
      quad('front-panel',u,v,from,low+h*p,hall.wall,0,2.4)
      quad('steel',u,v,low+h*p,low+h*q,hall.glass,-.12)
      b.rod('steel',at(u,low+h*p),at(u,low+h*q),.05,0xd9dcdb)
      b.rod('steel',at(u,low+h*(p+q)/2),at(v,low+h*(p+q)/2),.045,0xd9dcdb)
      from=low+h*q
    }
    quad('front-panel',u,v,from,crest,hall.wall,0,2.4)
    b.quad('base',at(u,crest),at(v,crest),b.coord(d+v*half,axis(d+v*half)+x-s*.5,crest),b.coord(d+u*half,axis(d+u*half)+x-s*.5,crest),hall.roof)
  }
  for(const k of [-1,1]){
    // Ends of the raised part and of the whole front.
    for(const [u,y0,y1] of [[k*.625,top+.35,top+1.5],[k,low,top+.35]] as const){
      const back=(y:number)=>b.coord(d+u*half,axis(d+u*half)+x-s*.5,y)
      b.quad('front-panel',at(u,y0),back(y0),back(y1),at(u,y1),hall.wall,2.4)
    }
    b.box('front-panel',d+k*.2*half,axis(d)+x+out(.2)-s*.35,low+h*.165,.7,h*.33,.5,hall.wall)
  }
  const q=axis(d)+x+out(0)
  b.box('steel',d,q-s*1.1,low+h*.165,.9,h*.33,2.2,0x4b9a7c)
  for(const k of [-1,1])b.box('steel',d+k*1.12,q-s*.62,low+h*.165,.1,h*.33,.1,0xc9cdcd)
  if(!band)return
  b.box('paint',d,q+s*.1,low+h*.35,.16,1.02,8.2,0xb9bebf)
  b.face(band,d,q+s*.185,low+h*.35,8.06,.94,s*HALF)
}

/** Dark roof before Dongducheon (#18960): flat over the doors at one end, it
 *  climbs along the front to a peak above the eaves at the other. `k` points
 *  to the low end. The curve and its depth are estimates. */
export function sweptRoof(b:Batch,d:number,x:number,s:number,k:number,half:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,deep=4,thick=.62,dark=0x55585b
  const curve=[[-1,1.7],[-.42,1.7],[-.2,2.1],[.02,3.2],[.2,4.9],[.37,7.2],[.52,9.8],[.64,12.2],[.76,14.2],[.84,14.7],[1,13.6]] as const
  const lift=(hall.top+2.3-1.7)/13,high=(y:number)=>1.7+(y-1.7)*lift
  const at=(u:number,q:number,y:number)=>b.coord(d-k*u*half,axis(d-k*u*half)+x+s*q,y)
  const both=(key:string,p:ReturnType<typeof at>[],color:number)=>{
    b.quad(key,p[0],p[1],p[2],p[3],color);b.quad(key,p[3],p[2],p[1],p[0],color)
  }
  for(let i=1;i<curve.length;i++){
    const [u,p]=curve[i-1],[v,r]=curve[i],y=high(p),h=high(r)
    both('base',[at(u,0,y+thick),at(v,0,h+thick),at(v,deep,h+thick),at(u,deep,y+thick)],dark)
    both('base',[at(u,0,y),at(v,0,h),at(v,deep,h),at(u,deep,y)],0x8d8f8f)
    both('base',[at(u,deep,y),at(v,deep,h),at(v,deep,h+thick),at(u,deep,y+thick)],dark)
    // Glass below the curve up to the pale block at the high end.
    if(v<=.65){
      both('steel',[at(u,.9,low),at(v,.9,low),at(v,.9,h),at(u,.9,y)],hall.glass)
      b.rod('steel',at(v,.95,low),at(v,.95,h),.06,0xc6cbcb)
    }
  }
  for(let y=1.7;y<hall.top;y+=2.2){
    const i=curve.findIndex(([,q])=>high(q)>y),[u,p]=curve[Math.max(1,i)-1],[v,r]=curve[Math.max(1,i)]
    const from=u+(v-u)*Math.max(0,Math.min(1,(y-high(p))/Math.max(.01,high(r)-high(p))))
    if(from<.62)b.rod('steel',at(from,.95,y),at(.64,.95,y),.05,0xc6cbcb)
  }
  const wide=.34*half,m=d-k*.81*half
  b.box('front-panel',m,axis(m)+x+s*1.65,(low+hall.top-.2)/2,3.3,hall.top-.2-low,wide,hall.wall)
  b.box('steel',m+k*wide*.28,axis(m)+x+s*3.32,(low+hall.top)/2+.4,.08,hall.top-low-3,wide*.24,hall.glass)
  for(const u of [-.96,-.5])b.box('front-panel',d-k*u*half,axis(d)+x+s*(deep-.4),(low+1.7)/2,.5,1.7-low,.5,hall.wall)
  if(!band)return
  const e=d+k*.72*half
  b.box('paint',e,axis(e)+x+s*(deep+.09),1.7+thick/2,.14,.78,6.4,0xb9bebf)
  b.face(band,e,axis(e)+x+s*(deep+.165),1.7+thick/2,6.3,.735,s*HALF)
}

/** Glazed bay standing out from the hall over the square, Juan (#19391,
 *  #25136): rounded ends, a tiled skirt with a salmon edge, a dark slit in the
 *  middle and a flat roof beyond the glass. Sizes are estimates. */
export function oriel(b:Batch,d:number,x:number,s:number,low:number,hall:Hall,axis:(d:number)=>number,drop=.35){
  const half=8.6,deep=5,n=14,top=hall.top-drop,sill=low+2.3,out=1.9
  const at=(i:number,y:number,k=0)=>{
    const u=-1+2*i/n,o=deep*Math.pow(1-Math.abs(u)**4,.5)+k*(Math.abs(u)<1?1:0)
    return b.coord(d+u*(half+k),axis(d+u*half)+x+s*o,y)
  }
  for(let i=0;i<n;i++){
    const slit=i===n/2||i===n/2-1
    b.quad('front-panel',at(i,low),at(i+1,low),at(i+1,sill),at(i,sill),slit?hall.glass:hall.wall,2.4)
    b.quad('steel',at(i,sill),at(i+1,sill),at(i+1,top),at(i,top),slit?0x2f4a48:hall.glass)
    b.quad('base',at(i,sill-.3,.04),at(i+1,sill-.3,.04),at(i+1,sill,.04),at(i,sill,.04),0xc98f76)
    b.quad('base',at(i,low,.04),at(i+1,low,.04),at(i+1,low+.28,.04),at(i,low+.28,.04),0xc98f76)
    b.rod('steel',at(i,sill),at(i,top),.05,0xc6cbc7)
    b.rod('steel',at(i,(sill+top)/2),at(i+1,(sill+top)/2),.045,0xc6cbc7)
    const [p,q]=[at(i,low),at(i+1,low)],inner=(j:number,y:number)=>b.coord(d+(-1+2*j/n)*half,axis(d+(-1+2*j/n)*half)+x-s*.2,y)
    b.quad('base',p,q,inner(i+1,low),inner(i,low),0xa9a69c)
    for(const [y,k] of [[top,out],[top+.62,out]])b.quad('base',at(i,y,k),at(i+1,y,k),inner(i+1,y),inner(i,y),y>top?hall.roof:0xc4c0b4)
    b.quad('base',at(i,top,out),at(i+1,top,out),at(i+1,top+.62,out),at(i,top+.62,out),0xb8a99a)
  }
  // Tiled block under the room, set back from its rim.
  for(const k of [-1,1])b.box('front-panel',d+k*(half/2+.2),axis(d)+x+s*(deep/2-1.1),(low-1.7)/2,half-2.6,low+1.7,deep-.6,hall.wall)
  // The slit runs down to the street as a glazed lift shaft.
  b.box('steel',d,axis(d)+x+s*(deep-.75),(low-1.7)/2,1.4,low+1.7,2.4,hall.glass)
  for(const k of [-1,1])b.box('steel',d+k*1.2,axis(d)+x+s*(deep-.05),(low-1.7)/2,.1,low+1.7,.1,0xc6cbc7)
}

// South end of Uijeongbu station from its OSM footprint, west to east: metres
// from the stopping centre and to the right, for a train to Seoul.
const uijeongbuEnd=[[-95.5,51.2],[-93.5,50.8],[-84.8,46.3],[-77.2,39],[-74.2,34],[-72,28.4],[-69.5,22.3],[-68.1,16.7],[-67.2,8.9],
  [-67.4,.4],[-68.5,-4.6],[-71,-13.3],[-76.5,-22.7],[-83.5,-30.8],[-87,-34.4],[-95.5,-38.1]] as const
/** Curved south end of Uijeongbu, seen in the photo from the south-west
 *  (#18963): a band of glass between blank panels and louvred sheets, under a
 *  dark overhanging roof, with a visor near the middle. `centre` is the
 *  stopping centre and `open` the span of the doors to the platforms. Walls
 *  reach the street beyond `clear`. The heights are estimates. */
export function curvedEnd(b:Batch,centre:number,k:number,deck:number,hall:Hall,axis:(d:number)=>number,clear:(s:number)=>number,open?:readonly[number,number]){
  const top=hall.top,tall=top+1.7,sill=tall*.45-1.7,head=tall*.67-1.7,eave=tall*.87-1.7,n=uijeongbuEnd.length
  const at=(i:number,y:number,q=0)=>{
    const [u,v]=uijeongbuEnd[i],[e,f]=uijeongbuEnd[Math.max(0,i-1)],[g,h]=uijeongbuEnd[Math.min(n-1,i+1)]
    // Outward is to the south, square to the neighbours.
    const m=Math.hypot(g-e,h-f),d=centre+k*(u-(h-f)/m*q)
    return b.coord(d,axis(d)+k*(v+(g-e)/m*q),y)
  }
  const back=(i:number,y:number)=>{const d=centre+k*-95.6,v=uijeongbuEnd[i][1];return b.coord(d,axis(d)+k*v,y)}
  for(let i=0;i+1<n;i++){
    const j=i+1,p=uijeongbuEnd[i][1],q=uijeongbuEnd[j][1],m=(p+q)/2
    const quad=(key:string,lo:number,hi:number,o:number,color:number,tile?:number)=>b.quad(key,at(i,lo,o),at(j,lo,o),at(j,hi,o),at(i,hi,o),color,tile)
    const door=open&&Math.max(p*k,q*k)>open[0]&&Math.min(p*k,q*k)<open[1]
    const foot=Math.abs(m)>clear(Math.sign(m))+3?-1.7:door?deck+3.2:deck-1.16
    b.quad('cement',back(i,deck-1.16),back(j,deck-1.16),at(j,deck-1.16),at(i,deck-1.16),0x8b8984,2.4)
    // The doors take the lower part of the glass in the middle.
    const from=Math.max(sill,foot)
    if(foot<sill)quad('front-panel',foot,sill,0,hall.wall,2.4)
    quad('steel',from,head,-.1,hall.glass)
    quad('base',head,eave,0,0xa9aeae)
    for(let l=1;l<6;l++){const h=head+(eave-head)*l/6;quad('base',h-.09,h+.09,.05,0x7f8686)}
    for(let l=0;l<=3;l++){const h=from+(head-from)*l/3;b.rod('steel',at(i,h),at(j,h),.05,0xd3d8d7)}
    // Uprights about 1.7 m apart.
    const [e,f]=[at(i,from),at(j,from)],bays=Math.max(1,Math.round(Math.hypot(f.x-e.x,f.z-e.z)/1.7))
    for(let l=0;l<bays;l++){const g=e.clone().lerp(f,l/bays),h=g.clone();h.y+=head-from;b.rod('steel',g,h,.05,0xd3d8d7)}
    quad('base',eave,eave+.5,1.1,0x4d555b)
    b.quad('base',at(i,eave),at(j,eave),at(j,eave,1.1),at(i,eave,1.1),0x747b7e)
    b.quad('base',at(i,eave+.5,1.1),at(j,eave+.5,1.1),back(j,eave+.5),back(i,eave+.5),0x4d555b)
  }
  // Visor over the way in.
  const root=tall*.74-1.7
  for(let i=5;i<9;i++){
    const o=(l:number)=>l===5?.2:6.4,y=(l:number)=>root+(l===5?.2:.9)
    for(const [h,c] of [[0,0x747b7e],[.35,0x4d555b]] as const)b.quad('base',at(i,root+h),at(i+1,root+h),at(i+1,y(i+1)+h,o(i+1)),at(i,y(i)+h,o(i)),c)
    b.quad('base',at(i,y(i),o(i)),at(i+1,y(i+1),o(i+1)),at(i+1,y(i+1)+.35,o(i+1)),at(i,y(i)+.35,o(i)),0x4d555b)
  }
}

/** Long front of Jiksan (#19099, #31558): white tiles between red bands, a
 *  row of small windows on a pink strip, tall green panes about the middle and
 *  a green shaft under the sign. OSM gives one front of this length, left of a
 *  train for Sinchang. The openings are counted, their sizes estimated. */
export function jiksanFront(b:Batch,a:number,z:number,x:number,s:number,hall:Hall,axis:(d:number)=>number,band?:string){
  const low=-1.7,tall=hall.top-low,mid=(a+z)/2,y=(share:number)=>low+tall*share
  const pane=(key:string,o:number,w:number,p:number,q:number,color:number,out:number)=>{
    const u=mid+o-w/2,v=mid+o+w/2,at=(d:number,h:number)=>b.coord(d,axis(d)+x+s*out,y(h))
    b.quad(key,at(u,p),at(v,p),at(v,q),at(u,q),color,key==='front-panel'?1.6:undefined)
  }
  b.sweep('front-panel',a,z,[[x+s*.25,low],[x+s*.25,hall.top]],hall.wall,1.6,8,axis)
  for(const [p,q] of [[.005,.03],[.2,.215],[.62,.635],[.755,.77],[.935,.96]])b.sweep('base',a,z,[[x+s*.28,y(p)],[x+s*.28,y(q)]],0xb4625c,1,8,axis)
  // Sixteen windows, with wider gaps beside the shaft. Those next to it have
  // a tall green pane below, between pink tiles.
  for(const k of [-1,1]){
    pane('front-panel',k*17.4,17.6,.635,.755,0xd9a9a2,.27)
    pane('front-panel',k*8.8,9.4,.36,.62,0xd9a9a2,.27)
    for(const [i,o] of [5.7,8.8,12,14.6,17.4,20,22.7,25.4].entries()){
      pane('steel',k*o,1.35,.64,.75,0x47565c,.3)
      if(i<3){
        pane('steel',k*o,1.45,.36,.62,0x5b8f76,.3)
        for(const h of [.42,.49,.56])pane('base',k*o,1.45,h,h+.005,0xc9d2cc,.32)
      }
    }
    for(const o of [2,17.4,20.9])pane('steel',k*o,1.25,.38,.46,0x5b8f76,.3)
  }
  pane('front-panel',0,2.9,.215,.93,0xd9a9a2,.27)
  pane('steel',0,1.1,.2,.93,0x5b8f76,.31)
  // Ground floor: glazed doors on both sides of the shaft and wide windows.
  for(const [o,w,q] of [[-21,6.4,.14],[-8,3,.16],[5.4,4.6,.16],[13.4,6,.16],[21.4,2.2,.15]]){
    pane('steel',o,w,.004,q,0x3f5258,.3)
    for(let i=0;i<=Math.round(w/1.5);i++)pane('base',o-w/2+w*i/Math.round(w/1.5),.07,.004,q,0xc9cdcb,.33)
  }
  if(!band)return
  const d=mid+5.4,q=axis(d)+x+s*.42
  b.box('paint',d,q,y(.183),.14,.8,6.2,0xb9bebf)
  b.face(band,d,q+s*.08,y(.183),6.1,.712,s*HALF)
}

/** Half-round name sign on the roof: Juan (#25136), Dohwa (#18943), Gwanak
 *  (#28267), Sungkyunkwan Univ. (#25141, #26624) and Hwaseo (#24950). */
export function discSign(b:Batch,d:number,x:number,y:number,name:string,color:number,rim=0x3e7f93){
  const r=3.5,n=14
  const at=(i:number,o:number,k=1)=>b.coord(d-r*k*Math.cos(PI*i/n),x+o,y+r*k*Math.sin(PI*i/n))
  for(let i=0;i<n;i++){
    for(const s of [-1,1]){
      b.quad('paint',b.coord(d,x+s*.24,y),at(i,s*.24),at(i+1,s*.24),b.coord(d,x+s*.24,y),rim)
      b.quad('paint',b.coord(d,x+s*.26,y),at(i,s*.26,.9),at(i+1,s*.26,.9),b.coord(d,x+s*.26,y),color)
    }
    b.quad('paint',at(i,-.24),at(i+1,-.24),at(i+1,.24),at(i,.24),rim)
  }
  for(const s of [-1,1])b.face(name,d,x+s*.28,y+.98,4.9,1.8375,s*HALF)
  for(const k of [-2.4,2.4])b.box('steel',d+k,x,y-.5,.16,1,.16,0x7d8486)
}

/** End of the hall rising towards the square, with the roof climbing to it.
 *  Jeongok (#18959) folds the end into pale and dark facets around a slanted
 *  window; Yeoncheon (#18958) frames a deep glazed end and scatters light and
 *  dark sheets over its grey sides. The rise and the folds are estimates. */
export function risingEnd(b:Batch,a:number,z:number,l:number,r:number,s:number,slab:number,hall:Hall,axis:(d:number)=>number){
  const {rise,kind,panels}=hall.head!,top=hall.top+.34,end=(s<0?l:r)+s*.02,from=(l+r)/2-s*(r-l)*.12,face=end+s*.05
  const p=(d:number,x:number,y:number)=>b.coord(d,axis(d)+x,y)
  b.quad('base',p(a-.12,from,top),p(z+.12,from,top),p(z+.12,end,top+rise),p(a-.12,end,top+rise),hall.roof)
  for(const d of [a,z])b.quad('front-panel',p(d,from,top-.34),p(d,end,top-.34),p(d,end,top+rise),p(d,from,top),hall.wall,2.4)
  b.quad('front-panel',p(a,end,top-.34),p(z,end,top-.34),p(z,end,top+rise),p(a,end,top+rise),hall.wall,2.4)
  if(kind==='frame'){
    // Dark reveal with tall panes, the side walls carried past it.
    const low=slab+2.6,high=top+rise-.9
    b.box('base',(a+z)/2,axis((a+z)/2)+face,(low+high)/2,.12,high-low,z-a-3.2,0x33373a)
    b.box('steel',(a+z)/2,axis((a+z)/2)+face+s*.06,(low+high)/2-.3,.08,high-low-1.3,z-a-6,hall.glass)
    for(let i=0;i<=6;i++)b.box('steel',a+3+(z-a-6)*i/6,axis((a+z)/2)+face+s*.12,(low+high)/2-.3,.08,high-low-1.3,.09,0xc3c7c8)
    for(const d of [a+.8,z-.8])b.box('front-panel',d,axis(d)+face+s*.8,(low+high)/2,1.7,high-low+1.6,1.6,hall.wall)
    b.box('base',(a+z)/2,axis((a+z)/2)+face+s*.8,high+.45,1.7,.9,z-a,hall.roof)
    const rng=random(9011),floors=Math.max(1,Math.round((hall.top-slab-1.5)/4.1)),storey=(hall.top-slab-1.3)/floors
    for(const d of [a,z])for(let i=0;i<90;i++){
      const u=rng(),x=(s<0?r:l)+(end-(s<0?r:l))*u,crest=top-.6+Math.max(0,(x-from)*s)/Math.abs(end-from)*rise
      const wide=1.5+rng()*1.7,h=.5+rng()*.25,y=slab+1.5+rng()*(crest-slab-2.6),out=d===a?-.17:.17
      const tone=panels[Math.floor(rng()*panels.length)]
      // Leave the windows of each storey free.
      const part=((y-slab-1.3)/storey)%1,tall=(h+wide*.14)/storey
      if(y<hall.top-.3&&part+tall>.33&&part<.77)continue
      b.quad('base',p(d+out,x-wide/2,y),p(d+out,x+wide/2,y+wide*.14),p(d+out,x+wide/2+.45,y+h+wide*.14),p(d+out,x-wide/2+.45,y+h),tone)
    }
    return
  }
  // Rim of the end and two points pushed out of it. Everything between is flat.
  const w=z-a,at=(u:number,v:number,q:number)=>p(a+w*u,end+s*q,slab+(top+rise-slab)*v)
  const k=b.course.dir>0?1:0,m=(u:number)=>k?u:1-u
  const rim=[[0,.04],[.36,-.05],[.72,-.05],[1,.1],[1,.72],[.74,1],[.2,1],[0,.6]] as const,q=[.36,.55,3.1] as const,v=[.7,.38,3.4] as const
  const tri=(i:readonly number[],j:readonly number[],h:readonly number[],color:number,key='front-panel')=>{
    const [e,f,g]=[i,j,h].map(([u,y,o=0])=>at(m(u),y,o))
    b.quad(key,e,f,g,g,color,2.4)
  }
  const [pale,dark]=panels
  tri(rim[0],rim[1],q,pale);tri(rim[1],v,q,dark);tri(rim[1],rim[2],v,pale);tri(rim[2],rim[3],v,dark)
  tri(rim[4],v,rim[3],pale);tri(rim[4],rim[5],v,pale);tri(rim[5],q,v,hall.glass,'steel');tri(rim[5],rim[6],q,pale)
  tri(rim[6],rim[7],q,dark);tri(rim[0],q,rim[7],pale)
  for(let i=1;i<5;i++){
    const t=i/5,e=[rim[5][0]+(q[0]-rim[5][0])*t,rim[5][1]+(q[1]-rim[5][1])*t,q[2]*t],f=[v[0]+(q[0]-v[0])*t,v[1]+(q[1]-v[1])*t,v[2]+(q[2]-v[2])*t]
    b.rod('steel',at(m(e[0]),e[1],e[2]+.05),at(m(f[0]),f[1],f[2]+.05),.06,0xd5d8d8)
  }
  // White columns under the folds.
  for(const u of [.1,.36,.64,.9])b.pole('base',a+w*u,axis(a+w*u)+end+s*.7,(slab-1.7)/2+.2,.48,slab+2.1,0xe9eae7)
}

/** Roof held clear of the hall on dark posts, over a glazed storey: Dangjeong
 *  (#18867). The posts lean a little. Spans and heights are estimates. */
export function floatingRoof(b:Batch,d:number,l:number,r:number,half:number,hall:Hall,axis:(d:number)=>number){
  const top=hall.top+.34,under=top+5,x=(l+r)/2,w=(r-l)/2+2.4,p=(u:number,q:number,y:number)=>b.coord(d+u,axis(d+u)+x+q,y)
  const low=[[-half+1.8,-w+2.2],[half-1.8,-w+2.2],[half-1.8,w-2.2],[-half+1.8,w-2.2]] as const
  const mid=[[-half,-w,1.5],[half,-w,.9],[half,w,1.5],[-half,w,.9]] as const
  const crest=[[-half*.55,-w*.55],[half*.55,-w*.55],[half*.55,w*.55],[-half*.55,w*.55]] as const
  const A=low.map(([u,q])=>p(u,q,under)),B=mid.map(([u,q,y])=>p(u,q,under+y)),C=crest.map(([u,q])=>p(u,q,under+2.3))
  b.quad('front-panel',A[0],A[1],A[2],A[3],0x77797b,2.4)
  for(let i=0;i<4;i++){
    const j=(i+1)%4
    b.quad('front-panel',A[i],A[j],B[j],B[i],0x8d8f90,2.4)
    b.quad('front-panel',B[i],B[j],C[j],C[i],0xb9bcbd,2.4)
  }
  b.quad('front-panel',C[0],C[1],C[2],C[3],0xb9bcbd,2.4)
  const g=[half-5,w-7] as const
  for(const s of [-1,1]){
    b.box('steel',d+s*g[0],axis(d)+x,top+2.5,2*g[1],5,.1,hall.glass)
    b.box('steel',d,axis(d)+x+s*g[1],top+2.5,.1,5,2*g[0],hall.glass)
    // Glass balustrade of the open deck.
    b.box('glass',d,axis(d)+x+s*(w-2.7),top+.55,.04,1.1,2*half-3,0xb4c6c9)
    for(let i=0;i<=3;i++){
      const u=(i/3-.5)*(2*half-5)
      b.rod('steel',p(u,s*(w-4),top),p(u*1.06,s*(w-3.3),under+.1),.34,0x3b3e41)
    }
  }
}

/** Tiled front of Dongam against the bank (#24546, #18941): green half-round
 *  windows over the doors, a glazed canopy on gold ribs and a half-round name
 *  sign. Both sides carry the arches. Length and heights are estimates. */
export function dongamFront(b:Batch,d:number,x:number,s:number,axis:(d:number)=>number,name?:string,band?:string){
  const low=-1.7,top=4.7,half=15,tile=0xc9c6b6,green=0x2f6f55
  const p=(u:number,q:number,y:number)=>b.coord(d+u,axis(d+u)+x+s*q,y)
  for(let u=-half;u<half-.1;u+=6)b.box('front-panel',d+u+3,axis(d+u+3)+x-s*.5,(low+top)/2,1,top-low,6.02,tile)
  for(let u=-half;u<half-.1;u+=6)b.box('base',d+u+3,axis(d+u+3)+x-s*.4,top+.12,1.3,.26,6.02,green)
  const n=10
  for(const m of [-11,-4.4,4.4,11]){
    const r=1.75,spring=1.35
    for(let i=0;i<n;i++){
      const at=(j:number,k:number,q:number)=>p(m-r*k*Math.cos(PI*j/n),q,spring+r*k*Math.sin(PI*j/n))
      b.quad('base',at(i,1,.1),at(i+1,1,.1),at(i+1,1.22,.1),at(i,1.22,.1),green)
      b.quad('steel',p(m,.04,spring),at(i,1,.04),at(i+1,1,.04),p(m,.04,spring),0x3d6d63)
    }
    for(const k of [.25,.5,.75])b.rod('steel',p(m,.08,spring),p(m-r*Math.cos(PI*k),.08,spring+r*Math.sin(PI*k)),.06,green)
    if(Math.abs(m)<5)continue
    // The outer two reach down to the plinth.
    b.box('steel',d+m,axis(d+m)+x+s*.03,(spring-1)/2,.06,spring+1,2*r,0x3d6d63)
    for(const k of [-1,0,1])b.box('base',d+m+k*r,axis(d+m)+x+s*.07,(spring-1)/2,.1,spring+1,.14,green)
  }
  // Doors between, under the name band and the canopy.
  b.box('steel',d,axis(d)+x+s*.04,(low+.75)/2,.08,.75-low,12,0x2f3b3c)
  for(let i=0;i<=8;i++)b.box('steel',d-6+i*1.5,axis(d)+x+s*.1,(low+.75)/2,.08,.75-low,.08,0xb6babb)
  if(band){
    b.box('paint',d,axis(d)+x+s*1.5,1.3,.14,.86,7.3,0x1d57a8)
    b.face(band,d,axis(d)+x+s*1.58,1.3,7.16,.84,s*HALF)
  }
  for(let u=-7.5;u<7.4;u+=2.5){
    b.quad('glass',p(u,0,2.9),p(u+2.5,0,2.9),p(u+2.5,3.4,1.95),p(u,3.4,1.95),0x8fb9ad)
    b.rod('steel',p(u,0,2.85),p(u,3.4,1.9),.08,0xa8945c)
  }
  b.rod('steel',p(7.5,0,2.85),p(7.5,3.4,1.9),.08,0xa8945c)
  b.rod('steel',p(-7.5,3.4,1.92),p(7.5,3.4,1.92),.1,0xa8945c)
  if(name)discSign(b,d-b.course.dir*9,axis(d)+x-s*.4,top+.25,name,0xd9d8ce,green)
}

/** Byeongjeom (#24951): a round shaft of dark glass and two brown oriels hung
 *  on the front. Their places along it are estimates. */
export function byeongjeomFront(b:Batch,d:number,x:number,s:number,hall:Hall,axis:(d:number)=>number){
  const k=-s,low=-1.7,at=d+k*12
  b.pole('steel',at,axis(at)+x+s*1,(low+hall.top+1)/2,2.5,hall.top+1-low,0x34596b)
  for(let y=low+1.6;y<hall.top;y+=2.1)b.pole('steel',at,axis(at)+x+s*1,y,2.53,.07,0x8fa2aa)
  b.pole('base',at,axis(at)+x+s*1,hall.top+1.05,2.62,.18,0xc3c8ca)
  for(const u of [4.5,20]){
    const e=d+k*u,q=axis(e)+x+s*.6,y=hall.top-3.4
    b.pole('base',e,q,y+1.9,1.15,1.1,0x7a4a3c)
    b.pole('steel',e,q,y+.5,1,1.8,0x42606b)
    b.pole('base',e,q,y-.75,1.15,.8,0x7a4a3c)
    b.pole('base',e,q,y-1.6,.6,1,0x7a4a3c)
  }
}
